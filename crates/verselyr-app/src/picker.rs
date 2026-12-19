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

use crate::ambience::{monitor_audio, AudioBands};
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
pub enum PickerCommand {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerBrand {
    Spotify,
    AppleMusic,
    Browser,
    MediaPlayer,
}

impl PlayerBrand {
    pub fn from_bus(bus_name: &str) -> Self {
        let low = bus_name.to_ascii_lowercase();
        if low.contains("spotify") {
            Self::Spotify
        } else if low.contains("cider") || low.contains("apple") || low.contains("zunemusic") || (low.contains("music") && !low.contains("youtube")) {
            Self::AppleMusic
        } else if low.contains("chromium")
            || low.contains("chrome")
            || low.contains("firefox")
            || low.contains("msedge")
            || low.contains("edge")
            || low.contains("brave")
            || low.contains("vivaldi")
            || low.contains("ytm")
            || low.contains("youtube")
        {
            Self::Browser
        } else {
            Self::MediaPlayer
        }
    }

    pub fn display_name(bus_name: &str) -> String {
        let low_full = bus_name.to_ascii_lowercase();
        if low_full.contains("spotify") {
            return "Spotify".to_string();
        }
        if low_full.contains("applemusic") {
            return "Apple Music".to_string();
        }
        if low_full.contains("cider") {
            return "Apple Music (Cider)".to_string();
        }
        if low_full.contains("youtube-music") || low_full.contains("ytmusic") || low_full.contains("pear-desktop") {
            return "YouTube Music".to_string();
        }
        if low_full.contains("zunemusic") || low_full.contains("microsoft.media.player") {
            return "Windows Media Player".to_string();
        }
        if low_full.contains("msedge") || low_full.contains("microsoftedge") {
            return "Microsoft Edge".to_string();
        }
        if low_full.contains("chromium") {
            return "Chromium".to_string();
        }
        if low_full.contains("chrome") {
            return "Google Chrome".to_string();
        }
        if low_full.contains("firefox") {
            return "Firefox".to_string();
        }
        if low_full.contains("brave") {
            return "Brave".to_string();
        }
        if low_full.contains("vlc") {
            return "VLC".to_string();
        }
        if low_full.contains("mpv") {
            return "mpv".to_string();
        }
        if low_full.contains("playerctld") {
            return "System Player (playerctld)".to_string();
        }
        let raw = bus_name
            .strip_prefix("org.mpris.MediaPlayer2.")
            .unwrap_or(bus_name);
        let core = if let Some((pkg, entry)) = raw.split_once('!') {
            if entry.eq_ignore_ascii_case("app") {
                pkg.split('_').next().unwrap_or(pkg)
            } else {
                entry
            }
        } else {
            raw
        };
        let core = core.strip_suffix(".exe").unwrap_or(core);
        let seg = {
            let parts: Vec<&str> = core.split('.').filter(|s| !s.is_empty()).collect();
            let is_rdns = parts.len() >= 2
                && matches!(
                    parts[0].to_ascii_lowercase().as_str(),
                    "com" | "org" | "net" | "io" | "dev" | "app" | "xyz" | "co" | "me"
                );
            if raw.contains('!') || is_rdns {
                parts.last().copied().unwrap_or(core)
            } else {
                parts.first().copied().unwrap_or(core)
            }
        };
        let cleaned = seg
            .strip_suffix("-desktop")
            .or_else(|| seg.strip_suffix("-app"))
            .unwrap_or(seg);
        let words: Vec<String> = cleaned
            .split(['-', '_'])
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            })
            .collect();
        if words.is_empty() {
            "Media Player".to_string()
        } else {
            words.join(" ")
        }
    }
}

pub struct AppState {
    pub style: LyricStyle,
    pub pinned_styles: Vec<LyricStyle>,
    pub intra_song_switch: bool,
    pub shuffle_pinned_only: bool,
    pub style_preview: Option<(LyricStyle, Instant)>,
    pub font: LyricFont,
    pub background: BackgroundPreset,
    pub color_theme: LyricColorTheme,
    pub auto_sync_colors: bool,
    pub custom_palette: LyricPalette,
    pub artwork_palette: LyricPalette,
    pub artwork: Option<Arc<ArtworkData>>,
    pub artwork_version: u64,
    pub text_scale: f64,
    pub standby_mode: bool,
    pub anchored_clock: bool,
    pub edge_aura: bool,
    pub radial_streaks: bool,
    pub word_bloom: bool,
    pub minimal_hud: bool,
    pub audio_reactive: bool,
    pub audio_active: bool,
    pub audio: AudioBands,
    pub audio_status: &'static str,
    pub keep_awake: bool,
    pub reduced_motion: bool,
    pub prefer_uncensored: bool,
    pub demo_mode: bool,
    pub setup_completed: bool,
    pub transcript_open: bool,
    pub pointer_norm: [f32; 2],
    pub pointer_inside: bool,
    pub demo_palette: LyricPalette,
    pub demo_track: Arc<LyricTrack>,
    pub demo_duration_ms: u64,
    pub preview_clock: PlaybackClock,
    local_preview: Option<Arc<LyricTrack>>,
    pub live_track: Option<Arc<LyricTrack>>,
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
    pub lyrics_imported: bool,
    pub checklist: PlayerChecklist,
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

        Self {
            style: prefs.style,
            pinned_styles: prefs.pinned_styles,
            intra_song_switch: prefs.intra_song_switch,
            shuffle_pinned_only: prefs.shuffle_pinned_only,
            style_preview: None,
            font: prefs.font,
            background: prefs.background,
            color_theme: prefs.color_theme,
            auto_sync_colors: prefs.auto_sync_colors,
            custom_palette: prefs.custom_palette,
            artwork_palette: LyricPalette::default(),
            artwork: None,
            artwork_version: 0,
            text_scale: prefs.text_scale,
            standby_mode: prefs.standby_mode,
            anchored_clock: prefs.anchored_clock,
            edge_aura: prefs.edge_aura,
            radial_streaks: prefs.radial_streaks,
            word_bloom: prefs.word_bloom,
            minimal_hud: prefs.minimal_hud,
            audio_reactive: prefs.audio_reactive,
            audio_active: false,
            audio: AudioBands::default(),
            audio_status: "Idle",
            keep_awake: prefs.keep_awake,
            reduced_motion: prefs.reduced_motion,
            prefer_uncensored: prefs.prefer_uncensored,
            demo_mode: prefs.demo_mode,
            setup_completed: prefs.setup_completed,
            transcript_open: prefs.style == LyricStyle::SyncedTranscript,
            pointer_norm: [0.0, 0.0],
            pointer_inside: false,
            demo_palette,
            demo_track: Arc::new(demo_track),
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
                lyrics_status: "Open Spotify, Apple Music, or a player".into(),
                nudge_ms: 0,
            },
        }
    }

    pub fn is_pinned(&self, style: LyricStyle) -> bool {
        self.pinned_styles.contains(&style)
    }

    pub fn toggle_pin(&mut self, style: LyricStyle) {
        if let Some(pos) = self.pinned_styles.iter().position(|s| *s == style) {
            self.pinned_styles.remove(pos);
        } else {
            self.pinned_styles.push(style);
        }
        self.save_preferences();
    }

    /// Resolve active style for rendering, honoring Reel 2 intra-song phrase switching when enabled.
    pub fn resolved_render_style(&self, position_ms: u64, track: Option<&LyricTrack>) -> LyricStyle {
        if let Some((preview_style, _)) = self.style_preview {
            return preview_style;
        }
        if self.transcript_open || self.style == LyricStyle::SyncedTranscript {
            return LyricStyle::SyncedTranscript;
        }
        if !self.intra_song_switch || self.reduced_motion {
            return self.style;
        }
        let Some(trk) = track else {
            return self.style;
        };
        let Some((line_idx, _)) = trk.active_at(position_ms) else {
            return self.style;
        };
        let pool: Vec<LyricStyle> = if self.shuffle_pinned_only {
            self.pinned_styles
                .iter()
                .copied()
                .filter(|s| *s != LyricStyle::SyncedTranscript)
                .collect()
        } else {
            LyricStyle::REEL_CYCLE_POOL.to_vec()
        };
        if pool.is_empty() {
            return self.style;
        }
        let phrase_slot = line_idx / 2;
        let idx = (phrase_slot + (self.track_revision as usize % pool.len())) % pool.len();
        pool[idx]
    }

    pub fn save_preferences(&self) {
        UserPreferences::from_state(self, self.window_size).save();
    }

    pub fn using_preview(&self) -> bool {
        self.demo_mode || self.local_preview.is_some()
    }

    pub fn preview_track(&self) -> &Arc<LyricTrack> {
        self.local_preview.as_ref().unwrap_or(&self.demo_track)
    }

    pub fn active_duration_ms(&self, use_demo: bool) -> u64 {
        if use_demo {
            if let Some(local) = &self.local_preview {
                local.lines.last().map_or(self.demo_duration_ms, |l| l.end_ms + 1_200)
            } else {
                self.demo_duration_ms
            }
        } else {
            self.active_track_duration_ms.unwrap_or(0)
        }
    }

    pub fn set_local_preview(&mut self, track: LyricTrack) {
        self.local_preview = Some(Arc::new(track));
        self.lyrics_revision = self.lyrics_revision.wrapping_add(1);
        self.preview_clock
            .reset_for_track(0, PlaybackStatus::Playing, Instant::now());
    }

    pub fn effective_palette(&self, use_demo: bool) -> LyricPalette {
        if self.auto_sync_colors {
            if use_demo {
                self.demo_palette
            } else {
                self.artwork_palette
            }
        } else if let Some(fixed) = self.color_theme.fixed_palette() {
            fixed
        } else {
            self.custom_palette
        }
    }

    pub fn set_live_track(&mut self, track: Option<LyricTrack>) {
        self.live_track = track.map(Arc::new);
        self.lyrics_revision = self.lyrics_revision.wrapping_add(1);
    }

    pub fn set_artwork(&mut self, artwork: Option<ArtworkData>) {
        if let Some(art) = artwork {
            self.artwork_palette = art.palette;
            self.artwork = Some(Arc::new(art));
        } else {
            self.artwork_palette = LyricPalette::default();
            self.artwork = None;
        }
        self.artwork_version = self.artwork_version.wrapping_add(1);
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast_message = Some((msg.into(), Instant::now()));
    }

    pub fn tick_preview(&mut self, now: Instant) -> u64 {
        let dur = self.active_duration_ms(true).max(1);
        let pos = self.preview_clock.effective_position_ms(now);
        if pos >= dur {
            self.preview_clock
                .reset_for_track(0, PlaybackStatus::Playing, now);
            return 0;
        }
        pos
    }

    pub fn toggle_preview_playback(&mut self) -> PlaybackStatus {
        let now = Instant::now();
        let next = if self.preview_clock.is_playing() {
            PlaybackStatus::Paused
        } else {
            PlaybackStatus::Playing
        };
        self.preview_clock.set_status(next, now);
        next
    }

    pub fn active_nudge_ms(&self) -> i64 {
        if self.using_preview() {
            self.preview_clock.nudge_ms()
        } else {
            self.live_clock.nudge_ms()
        }
    }

    pub fn clear_player(&mut self, status_msg: &str, now: Instant) {
        let had = self.active_bus_name.is_some()
            || self.live_track.is_some()
            || self.artwork.is_some();
        self.active_bus_name = None;
        self.active_track_id = None;
        self.active_track_duration_ms = None;
        self.active_title.clear();
        self.active_artist.clear();
        self.active_identity_key = None;
        self.active_local_lyrics_key = None;
        self.fetching_lyrics = false;
        self.lyrics_imported = false;
        self.playback_status = PlaybackStatus::Stopped;
        self.live_clock
            .reset_for_track(0, PlaybackStatus::Stopped, now);
        self.checklist = PlayerChecklist {
            player_open: false,
            player_name: None,
            metadata_readable: false,
            track_summary: None,
            lyrics_status: status_msg.into(),
            nudge_ms: 0,
        };
        if had {
            self.track_revision = self.track_revision.wrapping_add(1);
            self.set_live_track(None);
            self.set_artwork(None);
        }
    }
}

struct Latest<T>(Option<(JoinHandle<T>, u64)>);

impl<T: Send + 'static> Latest<T> {
    fn start(&mut self, task: JoinHandle<T>, rev: u64) {
        if let Some((old, _)) = self.0.take() {
            old.abort();
        }
        self.0 = Some((task, rev));
    }

    fn cancel(&mut self) {
        if let Some((old, _)) = self.0.take() {
            old.abort();
        }
    }

    async fn finish(&mut self) -> Option<(u64, Option<T>)> {
        let Some((handle, rev)) = self.0.as_mut() else {
            return std::future::pending().await;
        };
        let r = *rev;
        let result = handle.await.ok();
        self.0 = None;
        Some((r, result))
    }
}

async fn read_lrc_file(path: &Path, fallback_title: String, fallback_artist: String) -> Result<LyricTrack, &'static str> {
    let meta = tokio::fs::metadata(path)
        .await
        .map_err(|_| "Could not read that lyric file")?;
    if !meta.is_file() || meta.len() > 2 * 1024 * 1024 {
        return Err("Choose a valid .lrc file under 2 MB");
    }
    let file = tokio::fs::File::open(path)
        .await
        .map_err(|_| "Could not open that lyric file")?;
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(2 * 1024 * 1024));
    file.take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| "Could not read that lyric file")?;
    let content = std::str::from_utf8(&bytes).map_err(|_| "File must be UTF-8 text")?;
    let (lines, timing_mode) = parse_lrc(content);
    if lines.is_empty() {
        return Err("No timed lines found in .lrc");
    }
    let mut track = LyricTrack {
        title: fallback_title,
        artist: fallback_artist,
        lines,
        source: LyricSource::LocalFile,
        timing_mode,
        duration_gap_ms: 0,
    };
    WordVisualResolver::default().annotate_track(&mut track);
    Ok(track)
}

pub fn spawn_picker_engine(state: Arc<Mutex<AppState>>) -> mpsc::UnboundedSender<PickerCommand> {
    let (tx, mut rx) = mpsc::unbounded_channel::<PickerCommand>();

    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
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
            let mut poll_tick = tokio::time::interval(Duration::from_millis(250));
            poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            let mut lyrics = Latest::<LookupOutcome>(None);
            let mut artwork = Latest::<Option<ArtworkData>>(None);
            let mut local = Latest::<(Option<u64>, Result<LyricTrack, &'static str>)>(None);

            loop {
                let mut force_refresh = false;
                tokio::select! {
                    _ = poll_tick.tick() => {},
                    Some((rev, res)) = lyrics.finish() => {
                        let mut guard = state.lock().unwrap();
                        if guard.track_revision == rev {
                            guard.fetching_lyrics = false;
                            if let Some(outcome) = res {
                                guard.lyrics_imported = outcome.track.as_ref().is_some_and(|t| t.source == LyricSource::LocalFile);
                                guard.set_live_track(outcome.track);
                                guard.checklist.lyrics_status = outcome.status_label;
                            } else {
                                guard.checklist.lyrics_status = "Lyric lookup interrupted".into();
                            }
                        }
                        continue;
                    }
                    Some((rev, res)) = artwork.finish() => {
                        if let Some(Some(art)) = res {
                            let mut guard = state.lock().unwrap();
                            if guard.track_revision == rev {
                                guard.set_artwork(Some(art));
                            }
                        }
                        continue;
                    }
                    Some((_, res)) = local.finish() => {
                        let mut guard = state.lock().unwrap();
                        match res {
                            Some((Some(rev), _)) if guard.track_revision != rev => {
                                guard.set_toast("Song changed — choose the .lrc file again");
                            }
                            Some((Some(_), Ok(track))) => {
                                if let (Some(lib), Some(key)) = (&local_library, guard.active_local_lyrics_key.as_deref()) {
                                    lib.put(key, &track);
                                }
                                guard.lyrics_imported = true;
                                guard.fetching_lyrics = false;
                                guard.set_live_track(Some(track));
                                guard.checklist.lyrics_status = "Loaded local .lrc file".into();
                                guard.set_toast("Loaded local lyrics");
                            }
                            Some((None, Ok(track))) => {
                                guard.set_local_preview(track);
                                guard.set_toast("Previewing local .lrc");
                            }
                            Some((_, Err(msg))) => guard.set_toast(msg),
                            None => guard.set_toast("Could not read .lrc file"),
                        }
                        continue;
                    }
                    maybe_cmd = rx.recv() => {
                        let Some(cmd) = maybe_cmd else { break };
                        let mut cmds = vec![cmd];
                        while let Ok(next_cmd) = rx.try_recv() {
                            cmds.push(next_cmd);
                        }
                        for cmd in cmds {
                            match cmd {
                                PickerCommand::Nudge(delta) => {
                                    let mut guard = state.lock().unwrap();
                                    if guard.using_preview() {
                                        let nudged = guard.preview_clock.nudge_by(delta);
                                        guard.checklist.nudge_ms = nudged;
                                    } else {
                                        let nudged = guard.live_clock.nudge_by(delta);
                                        guard.checklist.nudge_ms = nudged;
                                        if let Some(key) = guard.active_identity_key.clone() {
                                            if nudged == 0 {
                                                guard.track_offsets.remove(&key);
                                            } else {
                                                guard.track_offsets.insert(key, nudged);
                                            }
                                            guard.save_preferences();
                                        }
                                    }
                                    continue;
                                }
                                PickerCommand::ResetNudge => {
                                    let mut guard = state.lock().unwrap();
                                    if guard.using_preview() {
                                        guard.preview_clock.reset_nudge();
                                    } else {
                                        guard.live_clock.reset_nudge();
                                        if let Some(key) = guard.active_identity_key.clone() {
                                            guard.track_offsets.remove(&key);
                                            guard.save_preferences();
                                        }
                                    }
                                    guard.checklist.nudge_ms = 0;
                                    continue;
                                }
                                PickerCommand::ForceRefresh => {
                                    force_refresh = true;
                                }
                                PickerCommand::UseOnlineLyrics => {
                                    let mut guard = state.lock().unwrap();
                                    if let (Some(lib), Some(key)) = (&local_library, guard.active_local_lyrics_key.as_deref()) {
                                        let _ = lib.remove(key);
                                    }
                                    guard.lyrics_imported = false;
                                    guard.set_live_track(None);
                                    force_refresh = true;
                                }
                                PickerCommand::SetUncensored(val) => {
                                    let mut guard = state.lock().unwrap();
                                    guard.prefer_uncensored = val;
                                    guard.save_preferences();
                                    force_refresh = true;
                                }
                                PickerCommand::SelectPlayer(player) => {
                                    let mut guard = state.lock().unwrap();
                                    guard.preferred_player = player;
                                    guard.save_preferences();
                                    force_refresh = true;
                                }
                                PickerCommand::ImportLyrics { path, track_revision } => {
                                    let (title, artist) = {
                                        let guard = state.lock().unwrap();
                                        if track_revision.is_some() {
                                            (guard.active_title.clone(), guard.active_artist.clone())
                                        } else {
                                            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Local Track");
                                            (stem.to_string(), "Local .lrc".to_string())
                                        }
                                    };
                                    let handle = tokio::spawn(async move {
                                        (track_revision, read_lrc_file(&path, title, artist).await)
                                    });
                                    local.start(handle, 0);
                                    continue;
                                }
                                PickerCommand::SeekTo(target_ms)
                                | PickerCommand::SeekToLyric { cue_ms: target_ms, .. } => {
                                    let now = Instant::now();
                                    let (using_prev, bus, track_id, current, target_ms) = {
                                        let guard = state.lock().unwrap();
                                        let target = match cmd {
                                            PickerCommand::SeekToLyric { lyrics_revision, .. } => {
                                                if lyrics_revision != guard.lyrics_revision {
                                                    continue;
                                                }
                                                guard.live_clock.player_position_for_lyric(target_ms)
                                            }
                                            _ => target_ms,
                                        };
                                        (
                                            guard.using_preview(),
                                            guard.active_bus_name.clone(),
                                            guard.active_track_id.clone(),
                                            guard.live_clock.raw_position_ms(now),
                                            guard.active_track_duration_ms.filter(|l| *l > 0).map_or(target, |l| target.min(l)),
                                        )
                                    };
                                    if using_prev {
                                        let mut guard = state.lock().unwrap();
                                        let st = if guard.preview_clock.is_playing() { PlaybackStatus::Playing } else { PlaybackStatus::Paused };
                                        guard.preview_clock.reset_for_track(target_ms, st, now);
                                        continue;
                                    }
                                    if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                        let res = tokio::time::timeout(
                                            Duration::from_secs(1),
                                            mon.seek_to(&bus, track_id.as_deref(), current, target_ms),
                                        ).await;
                                        let mut guard = state.lock().unwrap();
                                        if matches!(res, Ok(Ok(()))) {
                                            let now = Instant::now();
                                            seek_at = Some(now);
                                            guard.live_clock.seek_to(target_ms, now);
                                        } else {
                                            guard.set_toast("Player did not accept seek");
                                        }
                                    }
                                }
                                PickerCommand::PlayPause => {
                                    let (using_prev, bus) = {
                                        let guard = state.lock().unwrap();
                                        (guard.using_preview(), guard.active_bus_name.clone())
                                    };
                                    if using_prev {
                                        state.lock().unwrap().toggle_preview_playback();
                                        continue;
                                    }
                                    if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                        if mon.send_transport(&bus, "PlayPause").await.is_ok() {
                                            tokio::time::sleep(Duration::from_millis(35)).await;
                                        }
                                    }
                                }
                                PickerCommand::Next | PickerCommand::Previous => {
                                    let method = if matches!(cmd, PickerCommand::Next) { "Next" } else { "Previous" };
                                    let bus = state.lock().unwrap().active_bus_name.clone();
                                    if let (Some(mon), Some(bus)) = (&monitor, bus) {
                                        if mon.send_transport(&bus, method).await.is_ok() {
                                            tokio::time::sleep(Duration::from_millis(35)).await;
                                        }
                                    }
                                }
                                PickerCommand::SetVolume(vol) => {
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
                }

                if monitor.is_none() {
                    monitor = MprisMonitor::connect().await.ok();
                }
                let Some(mon) = &monitor else {
                    #[cfg(target_os = "windows")]
                    let msg = "Windows media control (SMTC) unavailable";
                    #[cfg(not(target_os = "windows"))]
                    let msg = "Session D-Bus unavailable";
                    state.lock().unwrap().checklist.lyrics_status = msg.into();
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
                    #[cfg(target_os = "windows")]
                    let msg = "Windows media control (SMTC) unavailable";
                    #[cfg(not(target_os = "windows"))]
                    let msg = "Session D-Bus unavailable";
                    guard.clear_player(msg, now);
                    continue;
                };

                let preferred = state.lock().unwrap().preferred_player.clone();
                let snapshot = mon.sample_players(&players, preferred.as_deref()).await;
                let unavailable = preferred.as_ref().is_some_and(|p| !players.contains(p));
                state.lock().unwrap().players = players;

                match snapshot {
                    Some(snap) => {
                        let key = snap.track.identity_key();
                        let local_key = format!("{key}\x1f{}", snap.track.album.trim().to_lowercase());
                        let artwork_changed = snap.track.artwork_url != active_art;
                        let (track_changed, prefer_uncensored, rev) = {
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
                                if let Some(&offset) = guard.track_offsets.get(&key) {
                                    guard.live_clock.set_nudge(offset);
                                }
                                guard.set_live_track(None);
                                guard.lyrics_imported = false;
                                guard.fetching_lyrics = true;
                                guard.checklist.lyrics_status = "Searching for lyrics…".into();
                            } else {
                                let in_seek_grace = seek_at.is_some_and(|t| now.duration_since(t) < Duration::from_millis(850));
                                if in_seek_grace {
                                    let expected = guard.live_clock.raw_position_ms(now) as i64;
                                    if (snap.position_ms as i64 - expected).abs() <= 450 {
                                        seek_at = None;
                                        guard.live_clock.sync_sample(snap.position_ms, snap.status, now);
                                    } else {
                                        guard.live_clock.set_status(snap.status, now);
                                    }
                                } else {
                                    seek_at = None;
                                    guard.live_clock.sync_sample(snap.position_ms, snap.status, now);
                                }
                            }

                            guard.active_bus_name = Some(snap.track.bus_name.clone());
                            guard.active_track_id = snap.track.track_id.clone();
                            guard.active_track_duration_ms = snap.track.duration_ms;
                            guard.active_title = snap.track.title.clone();
                            guard.active_artist = snap.track.artist.clone();
                            guard.playback_status = snap.status;
                            if let Some(vol) = snap.volume {
                                if last_volume_write.is_none_or(|t| t.elapsed() > Duration::from_millis(1200)) {
                                    guard.volume = vol;
                                }
                            }
                            guard.checklist.player_open = true;
                            guard.checklist.player_name = Some(PlayerBrand::display_name(&snap.track.bus_name));
                            guard.checklist.metadata_readable = !snap.track.title.trim().is_empty();
                            guard.checklist.track_summary = if snap.track.title.is_empty() {
                                None
                            } else if snap.track.artist.is_empty() {
                                Some(snap.track.title.clone())
                            } else {
                                Some(format!("{} — {}", snap.track.title, snap.track.artist))
                            };
                            guard.checklist.nudge_ms = guard.live_clock.nudge_ms();
                            (track_changed, guard.prefer_uncensored, guard.track_revision)
                        };

                        if track_changed || force_refresh {
                            if let Some(mut local_track) = local_library.as_ref().and_then(|lib| lib.get(&local_key)) {
                                visuals.annotate_track(&mut local_track);
                                let mut guard = state.lock().unwrap();
                                guard.lyrics_imported = true;
                                guard.fetching_lyrics = false;
                                guard.set_live_track(Some(local_track));
                                guard.checklist.lyrics_status = "Loaded local .lrc file".into();
                                lyrics.cancel();
                            } else {
                                {
                                    let mut guard = state.lock().unwrap();
                                    guard.fetching_lyrics = true;
                                    guard.checklist.lyrics_status = "Searching for lyrics…".into();
                                }
                                let res_c = resolver.clone();
                                let vis_c = visuals.clone();
                                let req = LookupRequest {
                                    title: snap.track.title.clone(),
                                    artist: snap.track.artist.clone(),
                                    album: (!snap.track.album.is_empty()).then(|| snap.track.album.clone()),
                                    duration_ms: snap.track.duration_ms,
                                    force_refresh,
                                    prefer_uncensored,
                                };
                                lyrics.start(
                                    tokio::spawn(async move { res_c.resolve(&req, Some(&vis_c)).await }),
                                    rev,
                                );
                            }
                        }

                        if track_changed || artwork_changed {
                            active_art = snap.track.artwork_url.clone();
                            let client = resolver.http_client().clone();
                            let lookup = ArtworkLookup {
                                title: snap.track.title.clone(),
                                artist: snap.track.artist.clone(),
                                album: (!snap.track.album.is_empty()).then(|| snap.track.album.clone()),
                                mpris_art_url: snap.track.artwork_url.clone(),
                                track_id: snap.track.track_id.clone(),
                            };
                            if track_changed {
                                state.lock().unwrap().set_artwork(None);
                            }
                            artwork.start(
                                tokio::spawn(async move { resolve_artwork_data(&client, &lookup).await }),
                                rev,
                            );
                        }
                    }
                    None => {
                        active_art = None;
                        lyrics.cancel();
                        artwork.cancel();
                        let msg = if unavailable {
                            "Selected player is not open"
                        } else if state.lock().unwrap().players.is_empty() {
                            "No active media player detected"
                        } else {
                            "Player is stopped — start a track"
                        };
                        state.lock().unwrap().clear_player(msg, now);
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

    #[test]
    fn recognizes_player_brands_and_display_names() {
        assert_eq!(PlayerBrand::from_bus("org.mpris.MediaPlayer2.spotify"), PlayerBrand::Spotify);
        assert_eq!(PlayerBrand::from_bus("org.mpris.MediaPlayer2.cider"), PlayerBrand::AppleMusic);
        assert_eq!(PlayerBrand::from_bus("org.mpris.MediaPlayer2.chromium.instance12"), PlayerBrand::Browser);
        assert_eq!(PlayerBrand::display_name("org.mpris.MediaPlayer2.spotify"), "Spotify");
        assert_eq!(
            PlayerBrand::from_bus("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            PlayerBrand::Spotify
        );
        assert_eq!(
            PlayerBrand::display_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            "Spotify"
        );
        assert_eq!(
            PlayerBrand::from_bus("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
            PlayerBrand::AppleMusic
        );
        assert_eq!(
            PlayerBrand::display_name("AppleInc.AppleMusicWin_nzyj5cx40ttqa!App"),
            "Apple Music"
        );
        assert_eq!(PlayerBrand::from_bus("msedge.exe"), PlayerBrand::Browser);
        assert_eq!(PlayerBrand::display_name("msedge.exe"), "Microsoft Edge");
        assert_eq!(PlayerBrand::display_name("com.lastwave.lastwave-desktop"), "Lastwave");
        assert_eq!(
            PlayerBrand::display_name("Facebook.InstagramBeta_8xx8rvfyw5nnt!App"),
            "InstagramBeta"
        );
    }

    #[test]
    fn intra_song_cycle_switches_templates_across_phrases() {
        let mut st = AppState::new();
        st.intra_song_switch = true;
        st.reduced_motion = false;
        st.transcript_open = false;
        st.style = LyricStyle::DepthFocus;
        st.track_revision = 0;

        let trk = st.demo_track.clone();
        // demo_track has 4 lines: line 0 at 500ms, line 2 at 10_200ms
        let s0 = st.resolved_render_style(700, Some(trk.as_ref()));
        let s2 = st.resolved_render_style(10_500, Some(trk.as_ref()));
        assert_ne!(s0, s2, "Expected Reel 2 intra-song cycle to switch style between phrases");
    }

    #[test]
    fn intra_song_cycle_respects_pinned_pool() {
        let mut st = AppState::new();
        st.intra_song_switch = true;
        st.shuffle_pinned_only = true;
        st.reduced_motion = false;
        st.transcript_open = false;
        st.track_revision = 0;
        st.pinned_styles = vec![LyricStyle::WaveBaseline, LyricStyle::PianoRoll];

        let trk = st.demo_track.clone();
        let s0 = st.resolved_render_style(700, Some(trk.as_ref()));
        let s2 = st.resolved_render_style(10_500, Some(trk.as_ref()));
        assert_eq!(s0, LyricStyle::WaveBaseline);
        assert_eq!(s2, LyricStyle::PianoRoll);
    }

    #[test]
    fn lenient_preferences_migrate_retired_values() {
        let raw = r#"{"style":"OldRetiredStyle","font":"OldFont","background":"OldBg","text_scale":1.2}"#;
        let prefs: UserPreferences = serde_json::from_str(raw).expect("lenient migration");
        assert_eq!(prefs.style, LyricStyle::DepthFocus);
        assert_eq!(prefs.font, LyricFont::SfPro);
        assert_eq!(prefs.background, BackgroundPreset::AlbumAura);
        assert!((prefs.text_scale - 1.2).abs() < 1e-6);
    }
}
