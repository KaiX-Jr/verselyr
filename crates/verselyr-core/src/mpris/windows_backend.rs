use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::Url;
use sha2::{Digest, Sha256};
use thiserror::Error;
use windows::core::Interface;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession, GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::{DataReader, InputStreamOptions};
use windows::Win32::Foundation::{CloseHandle, S_FALSE, S_OK};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::model::{PlaybackStatus, TrackInfo};

/// Ticks (100ns intervals) between Windows FILETIME epoch (1601-01-01) and Unix epoch (1970-01-01).
const WINDOWS_TO_UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;
const TICKS_PER_MS: i64 = 10_000;
const MAX_THUMBNAIL_BYTES: u64 = 8 * 1024 * 1024;
const MAX_INTERPOLATION_MS: i64 = 10 * 60 * 1_000;
const MAX_THUMB_CACHE_ENTRIES: usize = 64;

#[derive(Debug, Error)]
pub enum MprisError {
    #[error("Windows media error: {0}")]
    WinRt(#[from] windows::core::Error),
    #[error("Windows worker task failed: {0}")]
    Join(String),
    #[error("Media session not found: {0}")]
    SessionNotFound(String),
    #[error("Unsupported media operation: {0}")]
    Unsupported(String),
}

#[derive(Debug, Clone)]
pub struct MprisSnapshot {
    pub track: TrackInfo,
    pub status: PlaybackStatus,
    pub position_ms: u64,
    pub volume: Option<f64>,
}

/// Async Windows SMTC (GlobalSystemMediaTransportControls) monitor matching `MprisMonitor`.
pub struct MprisMonitor {
    manager: GlobalSystemMediaTransportControlsSessionManager,
    thumb_cache: Arc<Mutex<HashMap<String, Option<String>>>>,
}

impl MprisMonitor {
    pub async fn connect() -> Result<Self, MprisError> {
        let manager = tokio::task::spawn_blocking(|| {
            let _com = ComGuard::init_mta();
            GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.get()
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))??;

        Ok(Self {
            manager,
            thumb_cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// List all active SMTC source application IDs (Spotify prioritized first).
    pub async fn list_players(&self) -> Result<Vec<String>, MprisError> {
        let manager = self.manager.clone();
        tokio::task::spawn_blocking(move || {
            let _com = ComGuard::init_mta();
            let sessions = manager.GetSessions()?;
            let mut players = Vec::new();
            for session in sessions {
                if let Ok(id) = session.SourceAppUserModelId() {
                    let s = id.to_string();
                    if !s.is_empty() && !players.contains(&s) {
                        players.push(s);
                    }
                }
            }
            sort_players_spotify_first(&mut players);
            Ok(players)
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))?
    }

    /// Sample the best currently active SMTC session (`Playing` preferred over `Paused`).
    pub async fn sample_active(&self) -> Result<Option<MprisSnapshot>, MprisError> {
        let players = self.list_players().await?;
        Ok(self.sample_players(&players, None).await)
    }

    /// A pinned player remains selected even while it is stopped or unavailable.
    pub async fn sample_players(
        &self,
        players: &[String],
        preferred: Option<&str>,
    ) -> Option<MprisSnapshot> {
        if let Some(bus_name) = preferred {
            if players.iter().any(|name| name == bus_name) {
                return self.sample_player(bus_name).await.ok().flatten();
            }
            return None;
        }

        let mut paused_fallback: Option<MprisSnapshot> = None;

        for bus_name in players {
            let Ok(Some(snap)) = self.sample_player(bus_name).await else {
                continue;
            };
            if snap.status == PlaybackStatus::Playing {
                return Some(snap);
            }
            if snap.status == PlaybackStatus::Paused && paused_fallback.is_none() {
                paused_fallback = Some(snap);
            }
        }
        paused_fallback
    }

    /// Invoke an SMTC transport method (`PlayPause`, `Next`, `Previous`).
    pub async fn send_transport(&self, bus_name: &str, method: &str) -> Result<(), MprisError> {
        let manager = self.manager.clone();
        let bus = bus_name.to_string();
        let verb = method.to_string();
        tokio::task::spawn_blocking(move || {
            let _com = ComGuard::init_mta();
            let session = find_session(&manager, &bus)?;
            let accepted = match verb.as_str() {
                "PlayPause" => session.TryTogglePlayPauseAsync()?.get()?,
                "Next" => session.TrySkipNextAsync()?.get()?,
                "Previous" => session.TrySkipPreviousAsync()?.get()?,
                other => return Err(MprisError::Unsupported(other.to_string())),
            };
            if !accepted {
                return Err(MprisError::Unsupported(format!(
                    "{verb} rejected by {bus}"
                )));
            }
            Ok(())
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))?
    }

    /// Set the matching application's WASAPI audio session volume in `[0.0, 1.0]`.
    pub async fn set_volume(&self, bus_name: &str, volume: f64) -> Result<(), MprisError> {
        let bus = bus_name.to_string();
        let clamped = volume.clamp(0.0, 1.0) as f32;
        tokio::task::spawn_blocking(move || {
            let _com = ComGuard::init_mta();
            set_app_session_volume(&bus, clamped)
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))?
    }

    /// Seek the active SMTC session to `target_ms`.
    pub async fn seek_to(
        &self,
        bus_name: &str,
        _track_id: Option<&str>,
        _current_ms: u64,
        target_ms: u64,
    ) -> Result<(), MprisError> {
        let manager = self.manager.clone();
        let bus = bus_name.to_string();
        tokio::task::spawn_blocking(move || {
            let _com = ComGuard::init_mta();
            let session = find_session(&manager, &bus)?;
            let target_ticks = i64::try_from(target_ms)
                .unwrap_or(i64::MAX / TICKS_PER_MS)
                .saturating_mul(TICKS_PER_MS);
            let accepted = session.TryChangePlaybackPositionAsync(target_ticks)?.get()?;
            if !accepted {
                return Err(MprisError::Unsupported(format!(
                    "Seek rejected by {bus}"
                )));
            }
            Ok(())
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))?
    }

    pub async fn sample_player(&self, bus_name: &str) -> Result<Option<MprisSnapshot>, MprisError> {
        let manager = self.manager.clone();
        let bus = bus_name.to_string();
        let thumb_cache = Arc::clone(&self.thumb_cache);

        tokio::task::spawn_blocking(move || {
            let _com = ComGuard::init_mta();
            let Ok(session) = find_session(&manager, &bus) else {
                return Ok(None);
            };
            let playback = session.GetPlaybackInfo()?;
            let status = match playback.PlaybackStatus()? {
                GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing => {
                    PlaybackStatus::Playing
                }
                GlobalSystemMediaTransportControlsSessionPlaybackStatus::Paused => {
                    PlaybackStatus::Paused
                }
                _ => PlaybackStatus::Stopped,
            };
            if status == PlaybackStatus::Stopped {
                return Ok(None);
            }

            let media_props = session.TryGetMediaPropertiesAsync()?.get()?;
            let title = media_props.Title().map(|s| s.to_string()).unwrap_or_default();
            let artist = media_props.Artist().map(|s| s.to_string()).unwrap_or_default();
            let album = media_props
                .AlbumTitle()
                .map(|s| s.to_string())
                .unwrap_or_default();

            let timeline = session.GetTimelineProperties().ok();
            let (raw_pos_ms, duration_ms, last_updated_ticks) = if let Some(tl) = timeline {
                let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
                let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
                let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
                let updated = tl.LastUpdatedTime().map(|dt| dt.UniversalTime).unwrap_or(0);
                let dur = (end > start).then(|| ((end - start) / TICKS_PER_MS) as u64);
                let p_ms = ((pos - start).max(0) / TICKS_PER_MS) as u64;
                (p_ms, dur, updated)
            } else {
                (0, None, 0)
            };

            let position_ms = interpolate_position_ms(
                raw_pos_ms,
                duration_ms,
                last_updated_ticks,
                current_filetime_ticks(),
                status,
            );

            let thumb_key = format!(
                "{bus}\x1f{}\x1f{}\x1f{}",
                title.trim().to_lowercase(),
                artist.trim().to_lowercase(),
                album.trim().to_lowercase()
            );
            let cached_art = thumb_cache
                .lock()
                .ok()
                .and_then(|map| map.get(&thumb_key).cloned());
            let artwork_url = match cached_art {
                Some(url) => url,
                None => {
                    let extracted = extract_thumbnail_file_url(&media_props, &thumb_key);
                    if let Ok(mut map) = thumb_cache.lock() {
                        if map.len() >= MAX_THUMB_CACHE_ENTRIES {
                            map.clear();
                        }
                        map.insert(thumb_key.clone(), extracted.clone());
                    }
                    extracted
                }
            };

            let volume = get_app_session_volume(&bus).ok().flatten();
            let player_name = friendly_player_name(&bus);
            let track_id = (!title.is_empty()).then(|| format!("smtc:{bus}:{}", hash_short(&thumb_key)));

            Ok(Some(MprisSnapshot {
                track: TrackInfo {
                    player_name,
                    bus_name: bus,
                    title,
                    artist,
                    album,
                    duration_ms,
                    artwork_url,
                    track_id,
                },
                status,
                position_ms,
                volume,
            }))
        })
        .await
        .map_err(|e| MprisError::Join(e.to_string()))?
    }
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn init_mta() -> Self {
        // SAFETY: Initializing COM on the current blocking worker thread is valid; we only
        // call `CoUninitialize` when this call returned `S_OK` or `S_FALSE`.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self {
            should_uninit: hr == S_OK || hr == S_FALSE,
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            // SAFETY: Paired with a successful `CoInitializeEx` on this same thread.
            unsafe {
                CoUninitialize();
            }
        }
    }
}

fn find_session(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    bus_name: &str,
) -> Result<GlobalSystemMediaTransportControlsSession, MprisError> {
    for session in manager.GetSessions()? {
        if let Ok(id) = session.SourceAppUserModelId() {
            if id == bus_name {
                return Ok(session);
            }
        }
    }
    Err(MprisError::SessionNotFound(bus_name.to_string()))
}

fn extract_thumbnail_file_url(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
    cache_key: &str,
) -> Option<String> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > MAX_THUMBNAIL_BYTES {
        return None;
    }
    let len = u32::try_from(size).ok()?;
    let input = stream.GetInputStreamAt(0).ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    let _ = reader.SetInputStreamOptions(InputStreamOptions::Partial);
    let loaded = reader.LoadAsync(len).ok()?.get().ok()?;
    if loaded == 0 {
        return None;
    }
    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).ok()?;

    let dir = smtc_art_dir();
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.img", hash_short(cache_key)));
    std::fs::write(&path, &bytes).ok()?;
    Url::from_file_path(&path).ok().map(|u| u.to_string())
}

fn smtc_art_dir() -> PathBuf {
    std::env::temp_dir().join("verselyr-smtc-art")
}

fn hash_short(key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    let mut out = String::with_capacity(16);
    for b in &digest[..8] {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn current_filetime_ticks() -> i64 {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let unix_ticks = (dur.as_nanos() / 100) as i64;
    unix_ticks.saturating_add(WINDOWS_TO_UNIX_EPOCH_TICKS)
}

fn with_matching_audio_volume<T>(
    bus_name: &str,
    f: impl FnOnce(&ISimpleAudioVolume) -> Result<T, MprisError>,
) -> Result<Option<T>, MprisError> {
    let target_token = normalize_app_match_token(bus_name);
    if target_token.is_empty() {
        return Ok(None);
    }

    // SAFETY: All COM interfaces are created, queried, and dropped on this MTA worker thread.
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let mgr: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let sessions = mgr.GetSessionEnumerator()?;
        let count = sessions.GetCount()?;

        for idx in 0..count {
            let Ok(ctrl) = sessions.GetSession(idx) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = ctrl2.GetProcessId() else {
                continue;
            };
            if pid == 0 {
                continue;
            }
            let Some(exe_name) = process_image_stem(pid) else {
                continue;
            };
            if exe_name.contains(&target_token) || target_token.contains(&exe_name) {
                if let Ok(simple_vol) = ctrl.cast::<ISimpleAudioVolume>() {
                    return Ok(Some(f(&simple_vol)?));
                }
            }
        }
    }
    Ok(None)
}

fn get_app_session_volume(bus_name: &str) -> Result<Option<f64>, MprisError> {
    with_matching_audio_volume(bus_name, |vol| {
        // SAFETY: Valid COM pointer inside `with_matching_audio_volume`.
        let level = unsafe { vol.GetMasterVolume()? };
        Ok(f64::from(level).clamp(0.0, 1.0))
    })
}

fn set_app_session_volume(bus_name: &str, level: f32) -> Result<(), MprisError> {
    let updated = with_matching_audio_volume(bus_name, |vol| {
        // SAFETY: Valid COM pointer inside `with_matching_audio_volume`.
        unsafe { vol.SetMasterVolume(level, std::ptr::null())? };
        Ok(())
    })?;
    if updated.is_none() {
        return Err(MprisError::SessionNotFound(format!(
            "No audio session matching {bus_name}"
        )));
    }
    Ok(())
}

fn process_image_stem(pid: u32) -> Option<String> {
    // SAFETY: Process handle is checked for errors and always closed before returning.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let stem = std::path::Path::new(&path)
            .file_stem()?
            .to_string_lossy()
            .to_ascii_lowercase();
        Some(stem)
    }
}

pub(crate) fn sort_players_spotify_first(players: &mut [String]) {
    players.sort_by_key(|n| {
        let low = n.to_ascii_lowercase();
        if low.contains("spotify") {
            0
        } else if low.contains("applemusic") || low.contains("cider") {
            1
        } else {
            2
        }
    });
}

pub(crate) fn interpolate_position_ms(
    raw_pos_ms: u64,
    duration_ms: Option<u64>,
    last_updated_ticks: i64,
    now_ticks: i64,
    status: PlaybackStatus,
) -> u64 {
    if status != PlaybackStatus::Playing || last_updated_ticks <= 0 {
        return duration_ms.map_or(raw_pos_ms, |d| raw_pos_ms.min(d));
    }
    let elapsed_ms = now_ticks.saturating_sub(last_updated_ticks) / TICKS_PER_MS;
    let adjusted = if (0..=MAX_INTERPOLATION_MS).contains(&elapsed_ms) {
        raw_pos_ms.saturating_add(elapsed_ms as u64)
    } else {
        raw_pos_ms
    };
    duration_ms.map_or(adjusted, |d| adjusted.min(d))
}

pub(crate) fn normalize_app_match_token(app_id: &str) -> String {
    let low = app_id.to_ascii_lowercase();
    if low.contains("spotify") {
        return "spotify".to_string();
    }
    if low.contains("applemusic") {
        return "applemusic".to_string();
    }
    if low.contains("chrome") {
        return "chrome".to_string();
    }
    if low.contains("msedge") || low.contains("edge") {
        return "msedge".to_string();
    }
    if low.contains("firefox") {
        return "firefox".to_string();
    }
    if low.contains("brave") {
        return "brave".to_string();
    }
    if low.contains("vlc") {
        return "vlc".to_string();
    }
    if low.contains("mpv") {
        return "mpv".to_string();
    }
    let core = if let Some((pkg, entry)) = low.split_once('!') {
        if entry == "app" {
            pkg.split('_').next().unwrap_or(pkg)
        } else {
            entry
        }
    } else {
        low.as_str()
    };
    let core = core.strip_suffix(".exe").unwrap_or(core);
    let parts: Vec<&str> = core.split('.').filter(|s| !s.is_empty()).collect();
    let is_rdns = parts.len() >= 2
        && matches!(
            parts[0],
            "com" | "org" | "net" | "io" | "dev" | "app" | "xyz" | "co" | "me"
        );
    let seg = if low.contains('!') || is_rdns {
        parts.last().copied().unwrap_or(core)
    } else {
        parts.first().copied().unwrap_or(core)
    };
    seg.strip_suffix("-desktop")
        .or_else(|| seg.strip_suffix("-app"))
        .unwrap_or(seg)
        .to_string()
}

pub(crate) fn friendly_player_name(app_id: &str) -> String {
    let low = app_id.to_ascii_lowercase();
    if low.contains("spotify") {
        "spotify".to_string()
    } else if low.contains("applemusic") || low.contains("cider") {
        "apple-music".to_string()
    } else if low.contains("msedge") || low.contains("edge") {
        "edge".to_string()
    } else if low.contains("chrome") || low.contains("chromium") {
        "chrome".to_string()
    } else if low.contains("firefox") {
        "firefox".to_string()
    } else if low.contains("brave") {
        "brave".to_string()
    } else if low.contains("vlc") {
        "vlc".to_string()
    } else if low.contains("mpv") {
        "mpv".to_string()
    } else {
        normalize_app_match_token(app_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_spotify_first() {
        let mut list = vec![
            "vlc.exe".to_string(),
            "chrome.exe".to_string(),
            "SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify".to_string(),
        ];
        sort_players_spotify_first(&mut list);
        assert!(list[0].contains("Spotify"));
    }

    #[test]
    fn interpolates_playing_position_and_clamps_to_duration() {
        let base = WINDOWS_TO_UNIX_EPOCH_TICKS + 1_000 * TICKS_PER_MS;
        let now = base + 2_500 * TICKS_PER_MS;
        assert_eq!(
            interpolate_position_ms(10_000, Some(60_000), base, now, PlaybackStatus::Playing),
            12_500
        );
        assert_eq!(
            interpolate_position_ms(59_000, Some(60_000), base, now, PlaybackStatus::Playing),
            60_000
        );
        assert_eq!(
            interpolate_position_ms(10_000, Some(60_000), base, now, PlaybackStatus::Paused),
            10_000
        );
    }

    #[test]
    fn normalizes_windows_app_ids_for_volume_matching() {
        assert_eq!(
            normalize_app_match_token("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            "spotify"
        );
        assert_eq!(
            normalize_app_match_token("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
            "applemusic"
        );
        assert_eq!(normalize_app_match_token("msedge.exe"), "msedge");
        assert_eq!(normalize_app_match_token("com.lastwave.lastwave-desktop"), "lastwave");
        assert_eq!(
            normalize_app_match_token("Facebook.InstagramBeta_8xx8rvfyw5nnt!App"),
            "instagrambeta"
        );
    }
}
