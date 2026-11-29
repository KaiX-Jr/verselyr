use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::io::AsyncReadExt;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use verselyr_core::cache::LyricCache;
use verselyr_core::clock::PlaybackClock;
use verselyr_core::model::{
    LyricLine, LyricPalette, LyricSource, LyricTrack, PlaybackStatus, PlayerChecklist, RgbColor,
    TimingMode,
};
use verselyr_core::mpris::MprisMonitor;
use verselyr_core::palette::{resolve_artwork_data, ArtworkData, ArtworkLookup};
use verselyr_core::providers::{parse_lrc, LookupOutcome, LookupRequest, LyricsResolver};
use verselyr_core::visuals::WordVisualResolver;

use crate::ambient::{monitor_audio, AmbientSettings};
use crate::preferences::UserPreferences;
use crate::styles::{BackgroundPreset, LyricColorTheme, LyricFont, LyricStyle};

const DEMO_TRACK_JSON: &str = include_str!("../../../assets/demo_track.json");

#[derive(Deserialize)]
struct DemoFile {
    title: String,
    artist: String,
    duration_ms: u64,
    palette: DemoPalette,
    lines: Vec<LyricLine>,
}

#[derive(Deserialize)]
struct DemoPalette {
    text: String,
    highlight: String,
    secondary: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum EngineCommand {
    Nudge(i64),
    ResetNudge,
    ForceRefresh,
    UseOnlineLyrics,
    PlayPause,
    Next,
    Previous,
    SetVolume(f64),
    SetUncensored(bool),
    SeekTo(u64),
    SeekToLyric { cue_ms: u64, lyrics_revision: u64 },
    SelectPlayer(Option<String>),
    ImportLyrics { path: PathBuf, track_revision: Option<u64> },
}

pub struct AppState {
    pub style: LyricStyle,
    pub style_shuffle: bool,
    pub style_shuffle_at: Instant,
    pub style_preview: Option<(LyricStyle, Instant)>,
    pub font: LyricFont,
    pub background: BackgroundPreset,
    pub text_scale: f64,
    pub demo_mode: bool,
    pub transcript_open: bool,
    pub auto_sync_colors: bool,
    pub color_theme: LyricColorTheme,
    pub prefer_uncensored: bool,
    pub keep_awake: bool,
    pub reduced_motion: bool,
    pub high_contrast: bool,
    pub custom_palette: LyricPalette,
    pub artwork_palette: LyricPalette,
    pub artwork: Option<Arc<ArtworkData>>,
    pub artwork_version: u64,
    pub ambient: AmbientSettings,
    pub ambient_level: f32,
    pub ambient_active: bool,
    pub ambient_audio_status: &'static str,
    pub pointer_norm: [f32; 2],
    pub pointer_inside: bool,
    pub pointer_down: bool,
    /// Pending click/wake ripples `[x_01, y_01_top, strength]`.
    pub pending_ripples: Vec<[f32; 3]>,
    /// Pending rain-glass wipe segments `[x0_01, y0_01, x1_01, y1_01]`.
    pub pending_wipes: Vec<[f32; 4]>,
    /// Pending ink fluid splats `[x_01, y_01_gl, vx, vy, is_drop]`.
    pub pending_splats: Vec<[f32; 5]>,
    pub demo_palette: LyricPalette,
    pub demo_track: LyricTrack,
    pub demo_duration_ms: u64,
    pub preview_clock: PlaybackClock,
    local_preview: Option<LyricTrack>,
    pub live_track: Option<LyricTrack>,
    pub live_clock: PlaybackClock,
    pub lyrics_revision: u64,
    pub track_revision: u64,
    pub players: Vec<String>,
    pub preferred_player: Option<String>,
    pub active_bus_name: Option<String>,
    pub active_track_id: Option<String>,
    pub active_track_duration_ms: Option<u64>,
    pub active_title: String,
    pub active_artist: String,
    pub active_identity_key: Option<String>,
    active_local_lyrics_key: Option<String>,
    pub track_offsets: HashMap<String, i64>,
    pub window_size: (i32, i32),
    pub toast_message: Option<(String, Instant)>,
    pub playback_status: PlaybackStatus,
    pub volume: f64,
    pub fetching_lyrics: bool,
    pub checklist: PlayerChecklist,
    pub lyrics_imported: bool,
}

impl AppState {
    pub fn new() -> Self {
        let prefs = UserPreferences::load();
        let demo: DemoFile = serde_json::from_str(DEMO_TRACK_JSON).expect("demo_track.json valid");
        let visuals = WordVisualResolver::default();
        let mut demo_track = LyricTrack {
            title: demo.title,
            artist: demo.artist,
            source: LyricSource::Demo,
            timing_mode: TimingMode::WordLevel,
            duration_gap_ms: 0,
            lines: demo.lines,
        };
        visuals.annotate_track(&mut demo_track);

        let defaults = LyricPalette::default();
        let demo_palette = LyricPalette {
            text: RgbColor::from_hex(&demo.palette.text).unwrap_or(defaults.text),
            highlight: RgbColor::from_hex(&demo.palette.highlight).unwrap_or(defaults.highlight),
            secondary: RgbColor::from_hex(&demo.palette.secondary).unwrap_or(defaults.secondary),
        };

        let mut preview_clock = PlaybackClock::default();
        preview_clock.reset_for_track(0, PlaybackStatus::Playing, Instant::now());

        let initial_style = if prefs.style_shuffle {
            LyricStyle::pick_shuffled(None, 0)
        } else {
            prefs.style
        };

        Self {
            style: initial_style,
            style_shuffle: prefs.style_shuffle,
            style_shuffle_at: Instant::now(),
            style_preview: None,
            font: prefs.font,
            background: prefs.background,
            text_scale: prefs.text_scale,
            demo_mode: prefs.demo_mode,
            transcript_open: initial_style == LyricStyle::SyncedTranscript && !prefs.style_shuffle,
            auto_sync_colors: prefs.auto_sync_colors,
            color_theme: prefs.color_theme,
            prefer_uncensored: prefs.prefer_uncensored,
            keep_awake: prefs.keep_awake,
            reduced_motion: prefs.reduced_motion,
            high_contrast: prefs.high_contrast,
            custom_palette: prefs.custom_palette,
            artwork_palette: LyricPalette::default(),
            artwork: None,
            artwork_version: 0,
            ambient: prefs.ambient,
            ambient_level: 0.0,
            ambient_active: false,
            ambient_audio_status: "",
            pointer_norm: [0.0, 0.0],
            pointer_inside: false,
            pointer_down: false,
            pending_ripples: Vec::new(),
            pending_wipes: Vec::new(),
            pending_splats: Vec::new(),
            demo_palette,
            demo_track,
            demo_duration_ms: demo.duration_ms,
            preview_clock,
            local_preview: None,
            live_track: None,
            live_clock: PlaybackClock::default(),
            lyrics_revision: 0,
            track_revision: 0,
            players: Vec::new(),
            preferred_player: prefs.preferred_player,
            active_bus_name: None,
            active_track_id: None,
            active_track_duration_ms: None,
            active_title: String::new(),
            active_artist: String::new(),
            active_identity_key: None,
            active_local_lyrics_key: None,
            track_offsets: prefs.track_offsets,
            window_size: (prefs.window_width, prefs.window_height),
            toast_message: None,
            playback_status: PlaybackStatus::Stopped,
            volume: 0.7,
            fetching_lyrics: false,
            lyrics_imported: false,
            checklist: PlayerChecklist {
                player_open: false,
                player_name: None,
                metadata_readable: false,
                track_summary: None,
                lyrics_status: "Waiting for Spotify or MPRIS2 player…".into(),
                nudge_ms: 0,
            },
        }
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast_message = Some((msg.into(), Instant::now()));
    }

    pub fn save_preferences(&self) {
        UserPreferences::from_state(self, self.window_size).save();
    }

    pub fn effective_palette(&self, use_demo: bool) -> LyricPalette {
        if self.high_contrast {
            return LyricPalette {
                text: RgbColor::new(255, 255, 255),
                highlight: RgbColor::new(255, 214, 102),
                secondary: RgbColor::new(209, 213, 219),
            };
        }
        if let Some(fixed) = self.color_theme.fixed_palette() {
            return fixed;
        }
        if self.color_theme == LyricColorTheme::Custom || !self.auto_sync_colors {
            return self.custom_palette;
        }
        if use_demo {
            self.demo_palette
        } else {
            self.artwork_palette
        }
    }

    pub fn effective_background(&self) -> BackgroundPreset {
        if self.reduced_motion || self.high_contrast {
            BackgroundPreset::SolidDark
        } else {
            self.background
        }
    }

    fn set_artwork(&mut self, artwork: Option<ArtworkData>) {
        self.artwork_palette = artwork.as_ref().map_or_else(LyricPalette::default, |art| art.palette);
        self.artwork = artwork.map(Arc::new);
        self.artwork_version = self.artwork_version.wrapping_add(1);
    }

    pub fn advance_shuffled_style(&mut self, now: Instant) -> LyricStyle {
        let next = LyricStyle::pick_shuffled(Some(self.style), self.artwork_version);
        self.style = next;
        self.style_shuffle_at = now;
        next
    }

    pub fn using_preview(&self) -> bool {
        self.demo_mode || self.local_preview.is_some()
    }

    pub fn preview_track(&self) -> &LyricTrack {
        self.local_preview.as_ref().unwrap_or(&self.demo_track)
    }

    pub fn set_demo_mode(&mut self, active: bool) {
        self.local_preview = None;
        self.demo_mode = active;
        if active {
            self.preview_clock.reset_for_track(0, PlaybackStatus::Playing, Instant::now());
        }
        self.lyrics_revision = self.lyrics_revision.wrapping_add(1);
    }

    pub fn tick_preview(&mut self, now: Instant) -> u64 {
        let duration = self.active_duration_ms(true);
        let end = self.preview_clock.raw_position_ms(now) >= duration;
        if end && self.preview_clock.is_playing() {
            if self.demo_mode {
                self.preview_clock.reset_for_track(0, PlaybackStatus::Playing, now);
            } else {
                self.preview_clock.seek_to(duration, now);
                self.preview_clock.set_status(PlaybackStatus::Paused, now);
            }
        }
        self.preview_clock.effective_position_ms(now)
    }

    fn toggle_preview_play(&mut self, now: Instant) {
        let next = if self.preview_clock.is_playing() {
            PlaybackStatus::Paused
        } else {
            if self.preview_clock.raw_position_ms(now) >= self.active_duration_ms(true) {
                self.preview_clock.seek_to(0, now);
            }
            PlaybackStatus::Playing
        };
        self.preview_clock.set_status(next, now);
    }

    fn handle_preview_transport(&mut self, command: &EngineCommand, now: Instant) -> bool {
        if !self.using_preview() {
            return false;
        }
        match command {
            EngineCommand::PlayPause => self.toggle_preview_play(now),
            EngineCommand::Previous | EngineCommand::Next => self.preview_clock.seek_to(0, now),
            EngineCommand::SeekTo(position) => {
                self.preview_clock.seek_to((*position).min(self.active_duration_ms(true)), now);
            }
            EngineCommand::SeekToLyric { cue_ms, lyrics_revision } => {
                if *lyrics_revision == self.lyrics_revision {
                    self.preview_clock.seek_to((*cue_ms).min(self.active_duration_ms(true)), now);
                }
            }
            EngineCommand::SetVolume(_) => {}
            _ => return false,
        }
        true
    }

    pub fn active_duration_ms(&self, use_preview: bool) -> u64 {
        if use_preview {
            return self.local_preview.as_ref()
                .and_then(|track| track.lines.last().map(|line| line.end_ms.max(1)))
                .unwrap_or(self.demo_duration_ms.max(1));
        }
        if let Some(d) = self.active_track_duration_ms.filter(|&d| d > 0) {
            return d;
        }
        self.live_track
            .as_ref()
            .and_then(|t| t.lines.last().map(|l| l.end_ms))
            .unwrap_or(1)
            .max(1)
    }

    fn set_live_track(&mut self, track: Option<LyricTrack>) {
        self.live_track = track;
        self.lyrics_revision = self.lyrics_revision.wrapping_add(1);
    }

    fn clear_player(&mut self, status: &str, now: Instant) {
        if self.active_bus_name.take().is_some() {
            self.track_revision = self.track_revision.wrapping_add(1);
            self.set_live_track(None);
        }
        self.lyrics_imported = false;
        self.fetching_lyrics = false;
        self.active_track_id = None;
        self.active_track_duration_ms = None;
        self.active_title.clear();
        self.active_artist.clear();
        self.active_identity_key = None;
        self.active_local_lyrics_key = None;
        self.playback_status = PlaybackStatus::Stopped;
        if self.artwork.is_some() {
            self.set_artwork(None);
        }
        self.live_clock.reset_for_track(0, PlaybackStatus::Stopped, now);
        self.checklist = PlayerChecklist {
            player_open: false,
            player_name: None,
            metadata_readable: false,
            track_summary: None,
            lyrics_status: status.into(),
            nudge_ms: 0,
        };
    }
}

// Only the newest task in each slot can publish. Dropping an ordinary
// JoinHandle would detach it, so explicitly abort superseded requests.
struct Latest<T>(Option<JoinHandle<T>>);

impl<T> Latest<T> {
    fn cancel(&mut self) {
        if let Some(task) = self.0.take() {
            task.abort();
        }
    }

    fn start(&mut self, work: impl std::future::Future<Output = T> + Send + 'static)
    where
        T: Send + 'static,
    {
        self.cancel();
        self.0 = Some(tokio::spawn(work));
    }

    async fn finish(&mut self) -> Option<T> {
        let output = match self.0.as_mut() {
            Some(task) => task.await.ok(),
            None => std::future::pending().await,
        };
        self.0 = None;
        output
    }
}

impl<T> Drop for Latest<T> {
    fn drop(&mut self) {
        self.cancel();
    }
}

async fn read_local_lyrics(
    path: &Path,
    title: String,
    artist: String,
    visuals: &WordVisualResolver,
) -> Result<LyricTrack, &'static str> {
    const LIMIT: u64 = 1024 * 1024;
    let metadata = tokio::fs::metadata(path).await.map_err(|_| "Could not open the lyric file")?;
    if !metadata.is_file() || metadata.len() > LIMIT {
        return Err("Choose a lyric file smaller than 1 MiB");
    }
    let file = tokio::fs::File::open(path).await.map_err(|_| "Could not open the lyric file")?;
    let mut content = String::new();
    file.take(LIMIT + 1).read_to_string(&mut content).await
        .map_err(|_| "Could not read the lyric file as UTF-8")?;
    if content.len() as u64 > LIMIT {
        return Err("Choose a lyric file smaller than 1 MiB");
    }
    parse_local_lyrics(&content, title, artist, visuals)
}

fn parse_local_lyrics(
    content: &str,
    title: String,
    artist: String,
    visuals: &WordVisualResolver,
) -> Result<LyricTrack, &'static str> {
    let (lines, timing_mode) = parse_lrc(content);
    if lines.is_empty() {
        return Err("This file has no timed LRC lines");
    }
    let mut track = LyricTrack {
        title,
        artist,
        lines,
        source: LyricSource::LocalFile,
        timing_mode,
        duration_gap_ms: 0,
    };
    visuals.annotate_track(&mut track);
    Ok(track)
}

pub fn spawn_engine(state: Arc<Mutex<AppState>>) -> mpsc::UnboundedSender<EngineCommand> {
    let (tx, mut rx) = mpsc::unbounded_channel::<EngineCommand>();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");

        rt.block_on(async move {
            tokio::spawn(monitor_audio(Arc::clone(&state)));
            let mut monitor = MprisMonitor::connect().await.ok();
            let resolver = LyricsResolver::new(LyricCache::open_default());
            let local_library = LyricCache::open_local_library();
            let visuals = WordVisualResolver::default();

            let mut active_art: Option<String> = None;
            let mut last_volume_write: Option<Instant> = None;
            let mut seek_at: Option<Instant> = None;
            let mut poll_tick = tokio::time::interval(Duration::from_millis(600));
            poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            let mut lyrics = Latest::<LookupOutcome>(None);
            let mut artwork = Latest::<Option<ArtworkData>>(None);
            let mut local = Latest::<(Option<u64>, Result<LyricTrack, &'static str>)>(None);

            loop {
                let mut force_refresh = false;
                tokio::select! {
                    _ = poll_tick.tick() => {},
                    result = lyrics.finish() => {
                        let mut guard = state.lock().unwrap();
                        guard.fetching_lyrics = false;
                        if let Some(outcome) = result {
                            guard.lyrics_imported = outcome.track.as_ref()
                                .is_some_and(|track| track.source == LyricSource::LocalFile);
                            guard.set_live_track(outcome.track);
                            guard.checklist.lyrics_status = outcome.status_label;
                        } else {
                            guard.checklist.lyrics_status = "Lyric lookup was interrupted".into();
                        }
                        continue;
                    }
                    result = artwork.finish() => {
                        if let Some(Some(art)) = result {
                            state.lock().unwrap().set_artwork(Some(art));
                        }
                        continue;
                    }
                    result = local.finish() => {
                        let mut guard = state.lock().unwrap();
                        match result {
                            Some((Some(revision), _)) if guard.track_revision != revision => {
                                guard.set_toast("The song changed. Choose the lyric file again.");
                            }
                            Some((Some(_), Ok(track))) => {
                                lyrics.cancel();
                                let key = guard.active_local_lyrics_key.clone();
                                drop(guard);
                                let saved = local_library.as_ref().zip(key.as_deref())
                                    .is_some_and(|(library, key)| library.store(key, &track).is_ok());
                                let mut guard = state.lock().unwrap();
                                guard.set_demo_mode(false);
                                guard.save_preferences();
                                guard.set_live_track(Some(track));
                                guard.lyrics_imported = true;
                                guard.fetching_lyrics = false;
                                guard.checklist.lyrics_status = if saved {
                                    "Using saved local lyrics".into()
                                } else {
                                    guard.set_toast("Could not save lyrics. Using them for this session.");
                                    "Using local lyrics for this session".into()
                                };
                            }
                            Some((None, Ok(track))) => {
                                guard.set_demo_mode(false);
                                guard.save_preferences();
                                guard.local_preview = Some(track);
                                guard.preview_clock.reset_for_track(0, PlaybackStatus::Paused, Instant::now());
                                guard.set_toast("Lyric file loaded. Press Play to preview.");
                            }
                            Some((_, Err(message))) => guard.set_toast(message),
                            None => guard.set_toast("Could not load the lyric file"),
                        }
                        continue;
                    }
                    cmd = rx.recv() => {
                        let Some(cmd) = cmd else { break };
                        if state.lock().unwrap().handle_preview_transport(&cmd, Instant::now()) {
                            continue;
                        }
                        match cmd {
                            EngineCommand::Nudge(delta) => {
                                let mut guard = state.lock().unwrap();
                                if guard.using_preview() || guard.active_bus_name.is_none() {
                                    continue;
                                }
                                let nudge = guard.live_clock.nudge_by(delta);
                                guard.checklist.nudge_ms = nudge;
                                if let Some(key) = guard.active_identity_key.clone() {
                                    if nudge == 0 {
                                        guard.track_offsets.remove(&key);
                                    } else {
                                        guard.track_offsets.insert(key, nudge);
                                    }
                                    guard.save_preferences();
                                }
                            }
                            EngineCommand::ResetNudge => {
                                let mut guard = state.lock().unwrap();
                                if guard.using_preview() || guard.active_bus_name.is_none() {
                                    continue;
                                }
                                guard.live_clock.reset_nudge();
                                guard.checklist.nudge_ms = 0;
                                if let Some(key) = guard.active_identity_key.clone() {
                                    guard.track_offsets.remove(&key);
                                    guard.save_preferences();
                                }
                                guard.set_toast("Sync offset reset");
                            }
                            EngineCommand::ForceRefresh => {
                                let mut guard = state.lock().unwrap();
                                if !guard.using_preview() && guard.lyrics_imported {
                                    guard.set_toast("Choose Use online lyrics to replace the saved lyrics");
                                } else {
                                    force_refresh = !guard.using_preview();
                                }
                            }
                            EngineCommand::UseOnlineLyrics => {
                                let key = {
                                    let guard = state.lock().unwrap();
                                    if guard.using_preview() {
                                        continue;
                                    }
                                    if !guard.lyrics_imported {
                                        continue;
                                    }
                                    guard.active_local_lyrics_key.clone()
                                };
                                if let Some((library, key)) = local_library.as_ref().zip(key.as_deref()) {
                                    if library.remove(key).is_err() {
                                        state.lock().unwrap().set_toast("Could not remove saved lyrics");
                                        continue;
                                    }
                                }
                                local.cancel();
                                force_refresh = true;
                            }
                            EngineCommand::SetUncensored(val) => {
                                let mut guard = state.lock().unwrap();
                                guard.prefer_uncensored = val;
                                force_refresh = !guard.lyrics_imported;
                            }
                            EngineCommand::SelectPlayer(preferred) => {
                                let mut guard = state.lock().unwrap();
                                if preferred != guard.preferred_player {
                                    guard.preferred_player = preferred;
                                    guard.save_preferences();
                                    lyrics.cancel();
                                    artwork.cancel();
                                    active_art = None;
                                    guard.clear_player("Switching players…", Instant::now());
                                }
                            }
                            EngineCommand::ImportLyrics { path, track_revision } => {
                                let (title, artist) = {
                                    let mut guard = state.lock().unwrap();
                                    if track_revision.is_some_and(|revision| revision != guard.track_revision) {
                                        guard.set_toast("The song changed. Choose the lyric file again.");
                                        continue;
                                    }
                                    if track_revision.is_some() {
                                        (guard.active_title.clone(), guard.active_artist.clone())
                                    } else {
                                        let title = path.file_stem()
                                            .map(|name| name.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| "Local lyrics".into());
                                        (title, String::new())
                                    }
                                };
                                let visuals = visuals.clone();
                                local.start(async move {
                                    (track_revision, read_local_lyrics(&path, title, artist, &visuals).await)
                                });
                                continue;
                            }
                            EngineCommand::SeekTo(target_ms)
                            | EngineCommand::SeekToLyric { cue_ms: target_ms, .. } => {
                                let now = Instant::now();
                                let (bus, track_id, current, target_ms) = {
                                    let guard = state.lock().unwrap();
                                    let target = match cmd {
                                        EngineCommand::SeekToLyric { lyrics_revision, .. } => {
                                            if lyrics_revision != guard.lyrics_revision {
                                                continue;
                                            }
                                            guard.live_clock.player_position_for_lyric(target_ms)
                                        }
                                        _ => target_ms,
                                    };
                                    (
                                        guard.active_bus_name.clone(),
                                        guard.active_track_id.clone(),
                                        guard.live_clock.raw_position_ms(now),
                                        guard.active_track_duration_ms.filter(|length| *length > 0)
                                            .map_or(target, |length| target.min(length)),
                                    )
                                };
                                if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                    let result = tokio::time::timeout(
                                        Duration::from_secs(1),
                                        mon.seek_to(&bus, track_id.as_deref(), current, target_ms),
                                    ).await;
                                    let mut guard = state.lock().unwrap();
                                    if matches!(result, Ok(Ok(()))) {
                                        let now = Instant::now();
                                        seek_at = Some(now);
                                        guard.live_clock.seek_to(target_ms, now);
                                    } else {
                                        guard.set_toast("This player could not seek");
                                    }
                                }
                            }
                            EngineCommand::PlayPause => {
                                let bus = state.lock().unwrap().active_bus_name.clone();
                                if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                    let _ = mon.send_transport(&bus, "PlayPause").await;
                                }
                            }
                            EngineCommand::Next | EngineCommand::Previous => {
                                let method = if matches!(cmd, EngineCommand::Next) {
                                    "Next"
                                } else {
                                    "Previous"
                                };
                                let bus = state.lock().unwrap().active_bus_name.clone();
                                if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                    let _ = mon.send_transport(&bus, method).await;
                                }
                            }
                            EngineCommand::SetVolume(vol) => {
                                let clamped = vol.clamp(0.0, 1.0);
                                last_volume_write = Some(Instant::now());
                                let bus = {
                                    let mut guard = state.lock().unwrap();
                                    guard.volume = clamped;
                                    guard.active_bus_name.clone()
                                };
                                if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                    let _ = mon.set_volume(&bus, clamped).await;
                                }
                            }
                        }
                    }
                }

                if monitor.is_none() {
                    monitor = MprisMonitor::connect().await.ok();
                }
                let Some(mon) = &monitor else {
                    state.lock().unwrap().checklist.lyrics_status = "Session D-Bus unavailable".into();
                    continue;
                };

                let now = Instant::now();
                let Ok(players) = mon.list_players().await else {
                    monitor = None;
                    active_art = None;
                    lyrics.cancel();
                    artwork.cancel();
                    let mut guard = state.lock().unwrap();
                    guard.players.clear();
                    guard.clear_player("Session D-Bus unavailable", now);
                    continue;
                };
                let preferred = state.lock().unwrap().preferred_player.clone();
                let snapshot = mon.sample_players(&players, preferred.as_deref()).await;
                let unavailable = preferred.as_ref().is_some_and(|name| !players.contains(name));
                state.lock().unwrap().players = players;
                match snapshot {
                    Some(snap) => {
                        let key = snap.track.identity_key();
                        let local_key = format!("{key}\x1f{}", snap.track.album.trim().to_lowercase());
                        let artwork_changed = snap.track.artwork_url != active_art;
                        let (track_changed, prefer_uncensored) = {
                            let mut guard = state.lock().unwrap();
                            let track_changed = guard.active_identity_key.as_ref() != Some(&key)
                                || guard.active_local_lyrics_key.as_ref() != Some(&local_key)
                                || guard.active_bus_name.as_ref() != Some(&snap.track.bus_name)
                                || guard.active_track_id != snap.track.track_id;
                            if track_changed {
                                seek_at = None;
                                guard.track_revision = guard.track_revision.wrapping_add(1);
                                guard.active_identity_key = Some(key.clone());
                                guard.active_local_lyrics_key = Some(local_key.clone());
                                guard.live_clock.reset_for_track(snap.position_ms, snap.status, now);
                                if let Some(&saved_nudge) = guard.track_offsets.get(&key) {
                                    guard.live_clock.set_nudge(saved_nudge);
                                }
                                guard.set_live_track(None);
                                guard.lyrics_imported = false;
                                guard.fetching_lyrics = true;
                                guard.checklist.lyrics_status = "Looking for lyrics…".into();
                                if guard.style_shuffle
                                    && !guard.reduced_motion
                                    && !guard.using_preview()
                                    && !guard.transcript_open
                                    && guard.style_preview.is_none()
                                {
                                    guard.advance_shuffled_style(now);
                                }
                            } else if !seek_at.is_some_and(|start| {
                                now.duration_since(start) < Duration::from_millis(850)
                                    && snap.position_ms.abs_diff(guard.live_clock.raw_position_ms(now)) > 350
                            }) {
                                seek_at = None;
                                guard.live_clock.sync_sample(snap.position_ms, snap.status, now);
                            } else if snap.status != guard.playback_status {
                                guard.live_clock.set_status(snap.status, now);
                            }
                            if track_changed && guard.artwork.is_some() {
                                guard.set_artwork(None);
                            }
                            guard.active_bus_name = Some(snap.track.bus_name.clone());
                            guard.active_track_id = snap.track.track_id.clone();
                            guard.active_track_duration_ms = snap.track.duration_ms;
                            guard.active_title = snap.track.title.clone();
                            guard.active_artist = snap.track.artist.clone();
                            guard.playback_status = snap.status;
                            if let Some(vol) = snap.volume {
                                if last_volume_write
                                    .is_none_or(|t| t.elapsed() > Duration::from_millis(1200))
                                {
                                    guard.volume = vol;
                                }
                            }
                            guard.checklist.player_open = true;
                            guard.checklist.player_name = Some(snap.track.player_name.clone());
                            guard.checklist.metadata_readable = !snap.track.title.is_empty();
                            guard.checklist.track_summary = if snap.track.artist.is_empty() {
                                Some(snap.track.title.clone())
                            } else {
                                Some(format!("{} — {}", snap.track.artist, snap.track.title))
                            };
                            guard.checklist.nudge_ms = guard.live_clock.nudge_ms();
                            (track_changed, guard.prefer_uncensored)
                        };

                        let refresh_lyrics = track_changed || force_refresh;
                        let refresh_artwork = track_changed || artwork_changed || force_refresh;
                        if force_refresh {
                            let mut guard = state.lock().unwrap();
                            guard.lyrics_imported = false;
                            guard.fetching_lyrics = true;
                            guard.checklist.lyrics_status = "Looking for lyrics…".into();
                        }

                        if refresh_artwork {
                            active_art = snap.track.artwork_url.clone();
                            let req = ArtworkLookup {
                                title: snap.track.title.clone(),
                                artist: snap.track.artist.clone(),
                                album: (!snap.track.album.is_empty()).then(|| snap.track.album.clone()),
                                mpris_art_url: active_art.clone(),
                                track_id: snap.track.track_id.clone(),
                            };
                            let client = resolver.http_client().clone();
                            artwork.start(async move { resolve_artwork_data(&client, &req).await });
                        }
                        if refresh_lyrics {
                            let req = LookupRequest {
                                title: snap.track.title,
                                artist: snap.track.artist,
                                album: Some(snap.track.album),
                                duration_ms: snap.track.duration_ms,
                                force_refresh,
                                prefer_uncensored,
                            };
                            let resolver = resolver.clone();
                            let local_library = local_library.clone();
                            let visuals = visuals.clone();
                            lyrics.start(async move {
                                if !req.force_refresh {
                                    if let Some(track) = local_library.and_then(|lib| lib.get(&local_key)) {
                                        return LookupOutcome {
                                            track: Some(track),
                                            status_label: "Using saved local lyrics".into(),
                                            from_cache: true,
                                        };
                                    }
                                }
                                resolver.resolve(&req, Some(&visuals)).await
                            });
                        }
                    }
                    None => {
                        active_art = None;
                        lyrics.cancel();
                        artwork.cancel();
                        let status = if unavailable {
                            "Selected player is unavailable"
                        } else if preferred.is_some() {
                            "Selected player is idle"
                        } else {
                            "No playing or paused MPRIS2 player found"
                        };
                        state.lock().unwrap().clear_player(status, now);
                    }
                }
            }
        });
    });

    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test]
    async fn pending_lookup_leaves_commands_ready_and_only_the_latest_lookup_can_publish() {
        let mut lookup = Latest(None);
        let (mut old_result, wait_old) = oneshot::channel::<&str>();
        lookup.start(async move { wait_old.await.unwrap() });
        let (tx, mut commands) = mpsc::unbounded_channel();
        tx.send(EngineCommand::PlayPause).unwrap();

        tokio::select! {
            result = lookup.finish() => panic!("Pending lookup completed: {result:?}"),
            command = commands.recv() => assert!(matches!(command, Some(EngineCommand::PlayPause))),
        }

        lookup.start(async { "next song" });
        assert_eq!(lookup.finish().await, Some("next song"));
        tokio::time::timeout(Duration::from_secs(1), old_result.closed())
            .await
            .expect("superseded lookup was aborted");
    }

    #[test]
    fn an_explicit_demo_uses_its_own_clock_even_with_a_live_player() {
        let mut state = AppState::new();
        let now = Instant::now();
        state.active_bus_name = Some("org.mpris.MediaPlayer2.test".into());
        state.live_clock.reset_for_track(12_000, PlaybackStatus::Paused, now);
        state.set_demo_mode(true);
        assert!(state.handle_preview_transport(&EngineCommand::SeekTo(2_200), now));
        assert!(state.handle_preview_transport(&EngineCommand::PlayPause, now));
        assert_eq!(state.preview_clock.raw_position_ms(now), 2_200);
        assert!(!state.preview_clock.is_playing());
        assert_eq!(state.live_clock.raw_position_ms(now), 12_000);
        state.set_demo_mode(false);
        assert!(!state.handle_preview_transport(&EngineCommand::PlayPause, now));
    }

    #[test]
    fn local_lrc_uses_the_existing_word_interpolation_and_rejects_untimed_files() {
        let visuals = WordVisualResolver::default();
        let lrc = "\u{feff}[00:01.25]First line\n[00:04.00]Second line";
        let track = parse_local_lyrics(lrc, "Test".into(), String::new(), &visuals).unwrap();
        assert_eq!(track.source, LyricSource::LocalFile);
        assert_eq!(track.timing_mode, TimingMode::Interpolated);
        assert_eq!(track.lines[0].start_ms, 1_250);
        assert_eq!(track.lines[0].end_ms, 4_000);
        assert!(parse_local_lyrics("No time tags", "Test".into(), String::new(), &visuals).is_err());
    }
}
