use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::sync::mpsc;

use verselyr_core::cache::LyricCache;
use verselyr_core::clock::PlaybackClock;
use verselyr_core::model::{
    LyricLine, LyricPalette, LyricSource, LyricTrack, PlaybackStatus, PlayerChecklist, RgbColor,
    TimingMode,
};
use verselyr_core::mpris::MprisMonitor;
use verselyr_core::palette::{resolve_artwork_data, ArtworkData, ArtworkLookup};
use verselyr_core::providers::{LookupRequest, LyricsResolver};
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
    PlayPause,
    Next,
    Previous,
    SetVolume(f64),
    SetUncensored(bool),
    SeekTo(u64),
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
    pub demo_clock: PlaybackClock,
    pub live_track: Option<LyricTrack>,
    pub live_clock: PlaybackClock,
    pub active_bus_name: Option<String>,
    pub active_track_id: Option<String>,
    pub active_track_duration_ms: Option<u64>,
    pub active_title: String,
    pub active_artist: String,
    pub active_identity_key: Option<String>,
    pub track_offsets: HashMap<String, i64>,
    pub window_size: (i32, i32),
    pub toast_message: Option<(String, Instant)>,
    pub playback_status: PlaybackStatus,
    pub volume: f64,
    pub fetching_lyrics: bool,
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

        let mut demo_clock = PlaybackClock::default();
        demo_clock.reset_for_track(0, PlaybackStatus::Playing, Instant::now());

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
            demo_clock,
            live_track: None,
            live_clock: PlaybackClock::default(),
            active_bus_name: None,
            active_track_id: None,
            active_track_duration_ms: None,
            active_title: String::new(),
            active_artist: String::new(),
            active_identity_key: None,
            track_offsets: prefs.track_offsets,
            window_size: (prefs.window_width, prefs.window_height),
            toast_message: None,
            playback_status: PlaybackStatus::Stopped,
            volume: 0.7,
            fetching_lyrics: false,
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

    pub fn tick_demo(&mut self, now: Instant) -> u64 {
        if self.demo_clock.raw_position_ms(now) >= self.demo_duration_ms {
            self.demo_clock
                .reset_for_track(0, PlaybackStatus::Playing, now);
        }
        self.demo_clock.effective_position_ms(now)
    }

    pub fn toggle_demo_play(&mut self, now: Instant) {
        let next = if self.demo_clock.is_playing() {
            PlaybackStatus::Paused
        } else {
            PlaybackStatus::Playing
        };
        self.demo_clock.set_status(next, now);
    }

    pub fn active_duration_ms(&self, use_demo: bool) -> u64 {
        if use_demo {
            return self.demo_duration_ms.max(1);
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
            let monitor = MprisMonitor::connect().await.ok();
            let resolver = LyricsResolver::new(LyricCache::open_default());
            let visuals = WordVisualResolver::default();

            let mut active_key: Option<String> = None;
            let mut active_art: Option<String> = None;
            let mut last_volume_write: Option<Instant> = None;
            let mut poll_tick = tokio::time::interval(Duration::from_millis(600));

            loop {
                let mut force_refresh = false;
                tokio::select! {
                    _ = poll_tick.tick() => {},
                    Some(cmd) = rx.recv() => {
                        match cmd {
                            EngineCommand::Nudge(delta) => {
                                let mut guard = state.lock().unwrap();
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
                                guard.live_clock.reset_nudge();
                                guard.checklist.nudge_ms = 0;
                                if let Some(key) = guard.active_identity_key.clone() {
                                    guard.track_offsets.remove(&key);
                                    guard.save_preferences();
                                }
                                guard.set_toast("Sync offset reset");
                            }
                            EngineCommand::ForceRefresh => {
                                force_refresh = true;
                            }
                            EngineCommand::SetUncensored(val) => {
                                state.lock().unwrap().prefer_uncensored = val;
                                force_refresh = true;
                            }
                            EngineCommand::SeekTo(target_ms) => {
                                let now = Instant::now();
                                let (bus_opt, tid_opt, cur_ms, is_demo) = {
                                    let mut guard = state.lock().unwrap();
                                    let use_demo = guard.demo_mode || guard.live_track.is_none();
                                    if use_demo && guard.active_bus_name.is_none() {
                                        guard.demo_clock.seek_to(target_ms, now);
                                        (None, None, target_ms, true)
                                    } else {
                                        let cur = guard.live_clock.raw_position_ms(now);
                                        guard.live_clock.seek_to(target_ms, now);
                                        (
                                            guard.active_bus_name.clone(),
                                            guard.active_track_id.clone(),
                                            cur,
                                            guard.demo_mode,
                                        )
                                    }
                                };
                                if !is_demo {
                                    if let (Some(ref mon), Some(ref bus)) = (&monitor, &bus_opt) {
                                        let _ = mon.seek_to(bus, tid_opt.as_deref(), cur_ms, target_ms).await;
                                    }
                                }
                            }
                            EngineCommand::PlayPause => {
                                let (bus_opt, is_demo) = {
                                    let mut guard = state.lock().unwrap();
                                    let use_demo = guard.demo_mode || guard.live_track.is_none();
                                    if use_demo && guard.active_bus_name.is_none() {
                                        guard.toggle_demo_play(Instant::now());
                                    }
                                    (guard.active_bus_name.clone(), guard.demo_mode)
                                };
                                if !is_demo {
                                    if let (Some(ref mon), Some(ref bus)) = (&monitor, &bus_opt) {
                                        let _ = mon.send_transport(bus, "PlayPause").await;
                                    }
                                }
                            }
                            EngineCommand::Next | EngineCommand::Previous => {
                                let method = if matches!(cmd, EngineCommand::Next) {
                                    "Next"
                                } else {
                                    "Previous"
                                };
                                let (bus_opt, is_demo) = {
                                    let mut guard = state.lock().unwrap();
                                    let use_demo = guard.demo_mode || guard.live_track.is_none();
                                    if use_demo && guard.active_bus_name.is_none() {
                                        guard.demo_clock.seek_to(0, Instant::now());
                                    }
                                    (guard.active_bus_name.clone(), guard.demo_mode)
                                };
                                if !is_demo {
                                    if let (Some(ref mon), Some(ref bus)) = (&monitor, &bus_opt) {
                                        let _ = mon.send_transport(bus, method).await;
                                    }
                                }
                            }
                            EngineCommand::SetVolume(vol) => {
                                let clamped = vol.clamp(0.0, 1.0);
                                last_volume_write = Some(Instant::now());
                                let (bus_opt, is_demo) = {
                                    let mut guard = state.lock().unwrap();
                                    guard.volume = clamped;
                                    (guard.active_bus_name.clone(), guard.demo_mode)
                                };
                                if !is_demo {
                                    if let (Some(ref mon), Some(ref bus)) = (&monitor, &bus_opt) {
                                        let _ = mon.set_volume(bus, clamped).await;
                                    }
                                }
                            }
                        }
                    }
                }

                let Some(ref mon) = monitor else {
                    let mut guard = state.lock().unwrap();
                    guard.checklist.player_open = false;
                    guard.checklist.lyrics_status = "Session D-Bus unavailable".into();
                    continue;
                };

                let now = Instant::now();
                match mon.sample_active().await {
                    Ok(Some(snap)) => {
                        let key = snap.track.identity_key();
                        let track_changed = active_key.as_ref() != Some(&key);
                        let artwork_changed = snap.track.artwork_url != active_art;
                        let prefer_uncensored = {
                            let mut guard = state.lock().unwrap();
                            if track_changed {
                                active_key = Some(key.clone());
                                guard.active_identity_key = Some(key.clone());
                                guard.live_clock.reset_for_track(snap.position_ms, snap.status, now);
                                if let Some(&saved_nudge) = guard.track_offsets.get(&key) {
                                    guard.live_clock.set_nudge(saved_nudge);
                                }
                                guard.live_track = None;
                                guard.fetching_lyrics = true;
                                guard.checklist.lyrics_status = "Looking for lyrics…".into();
                                if guard.style_shuffle
                                    && !guard.transcript_open
                                    && guard.style_preview.is_none()
                                {
                                    guard.advance_shuffled_style(now);
                                }
                            } else {
                                guard.live_clock.sync_sample(snap.position_ms, snap.status, now);
                            }
                            if (track_changed || artwork_changed) && guard.artwork.is_some() {
                                if track_changed {
                                    guard.set_artwork(None);
                                }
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
                            guard.prefer_uncensored
                        };

                        let refresh_lyrics = track_changed || force_refresh;
                        let refresh_artwork = track_changed || artwork_changed || force_refresh;
                        if force_refresh {
                            state.lock().unwrap().fetching_lyrics = true;
                        }
                        if artwork_changed {
                            active_art = snap.track.artwork_url.clone();
                        }

                        let update_artwork = async {
                            if refresh_artwork {
                                let art_req = ArtworkLookup {
                                    title: snap.track.title.clone(),
                                    artist: snap.track.artist.clone(),
                                    album: (!snap.track.album.is_empty())
                                        .then(|| snap.track.album.clone()),
                                    mpris_art_url: active_art.clone(),
                                    track_id: snap.track.track_id.clone(),
                                };
                                if let Some(art) =
                                    resolve_artwork_data(resolver.http_client(), &art_req).await
                                {
                                    state.lock().unwrap().set_artwork(Some(art));
                                }
                            }
                        };
                        let update_lyrics = async {
                            if refresh_lyrics {
                                let req = LookupRequest {
                                    title: snap.track.title.clone(),
                                    artist: snap.track.artist.clone(),
                                    album: Some(snap.track.album.clone()),
                                    duration_ms: snap.track.duration_ms,
                                    force_refresh,
                                    prefer_uncensored,
                                };
                                let outcome = resolver.resolve(&req, Some(&visuals)).await;
                                let mut guard = state.lock().unwrap();
                                guard.fetching_lyrics = false;
                                guard.live_track = outcome.track;
                                guard.checklist.lyrics_status = outcome.status_label;
                            }
                        };
                        tokio::join!(update_artwork, update_lyrics);
                    }
                    Ok(None) => {
                        active_key = None;
                        active_art = None;
                        let mut guard = state.lock().unwrap();
                        guard.fetching_lyrics = false;
                        guard.live_track = None;
                        guard.active_bus_name = None;
                        guard.active_track_id = None;
                        guard.active_track_duration_ms = None;
                        guard.active_title.clear();
                        guard.active_artist.clear();
                        guard.active_identity_key = None;
                        guard.playback_status = PlaybackStatus::Stopped;
                        if guard.artwork.is_some() {
                            guard.set_artwork(None);
                        }
                        guard.live_clock.set_status(PlaybackStatus::Stopped, now);
                        guard.checklist = PlayerChecklist {
                            player_open: false,
                            player_name: None,
                            metadata_readable: false,
                            track_summary: None,
                            lyrics_status: "No playing or paused MPRIS2 player found".into(),
                            nudge_ms: 0,
                        };
                    }
                    Err(_) => {}
                }
            }
        });
    });

    tx
}
