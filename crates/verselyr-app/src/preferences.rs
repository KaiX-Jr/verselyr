use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use directories::ProjectDirs;
use serde::{Deserialize, Deserializer, Serialize};
use verselyr_core::model::LyricPalette;

use crate::picker::AppState;
use crate::styles::{BackgroundPreset, LyricColorTheme, LyricFont, LyricStyle};

const MAX_TRACK_OFFSETS: usize = 200;
static SAVE_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    #[serde(deserialize_with = "deserialize_style_lenient")]
    pub style: LyricStyle,
    pub pinned_styles: Vec<LyricStyle>,
    pub intra_song_switch: bool,
    pub shuffle_pinned_only: bool,
    #[serde(deserialize_with = "deserialize_font_lenient")]
    pub font: LyricFont,
    #[serde(deserialize_with = "deserialize_bg_lenient")]
    pub background: BackgroundPreset,
    #[serde(deserialize_with = "deserialize_theme_lenient")]
    pub color_theme: LyricColorTheme,
    pub auto_sync_colors: bool,
    pub custom_palette: LyricPalette,
    pub text_scale: f64,
    pub standby_mode: bool,
    pub anchored_clock: bool,
    pub edge_aura: bool,
    pub radial_streaks: bool,
    pub word_bloom: bool,
    pub minimal_hud: bool,
    pub audio_reactive: bool,
    pub keep_awake: bool,
    pub reduced_motion: bool,
    pub prefer_uncensored: bool,
    pub demo_mode: bool,
    pub setup_completed: bool,
    pub preferred_player: Option<String>,
    pub window_width: i32,
    pub window_height: i32,
    pub track_offsets: HashMap<String, i64>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            style: LyricStyle::DepthFocus,
            pinned_styles: vec![
                LyricStyle::DepthFocus,
                LyricStyle::PosterLockup,
                LyricStyle::MetroPath,
                LyricStyle::NativeDesign,
            ],
            intra_song_switch: false,
            shuffle_pinned_only: false,
            font: LyricFont::SfPro,
            background: BackgroundPreset::AlbumAura,
            color_theme: LyricColorTheme::AlbumMatch,
            auto_sync_colors: true,
            custom_palette: LyricPalette::default(),
            text_scale: 1.0,
            standby_mode: true,
            anchored_clock: true,
            edge_aura: true,
            radial_streaks: true,
            word_bloom: true,
            minimal_hud: false,
            audio_reactive: true,
            keep_awake: true,
            reduced_motion: false,
            prefer_uncensored: true,
            demo_mode: false,
            setup_completed: false,
            preferred_player: None,
            window_width: 1120,
            window_height: 760,
            track_offsets: HashMap::new(),
        }
    }
}

impl UserPreferences {
    pub fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("xyz", "verselyr", "Verselyr")
            .map(|dirs| dirs.config_dir().join("settings.json"))
    }

    pub fn load() -> Self {
        let force_setup = std::env::var_os("VERSELYR_FORCE_SETUP")
            .is_some_and(|v| v == "1" || v == "true");
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let raw_val = serde_json::from_str::<serde_json::Value>(&raw).ok();
        let has_setup_flag = raw_val
            .as_ref()
            .and_then(|v| v.get("setup_completed"))
            .is_some();
        let mut prefs: Self = serde_json::from_str(&raw).unwrap_or_default();
        if !has_setup_flag && prefs.demo_mode {
            // Respect pre-seeded headless/demo configs (e.g. AppImage smoke tests)
            prefs.setup_completed = true;
        }
        if force_setup {
            prefs.setup_completed = false;
        }
        prefs.text_scale = prefs.text_scale.clamp(0.7, 1.8);
        prefs.window_width = prefs.window_width.clamp(680, 3840);
        prefs.window_height = prefs.window_height.clamp(440, 2160);
        prefs
    }

    pub fn from_state(state: &AppState, window_size: (i32, i32)) -> Self {
        let mut offsets = state.track_offsets.clone();
        while offsets.len() > MAX_TRACK_OFFSETS {
            if let Some(key) = offsets.keys().next().cloned() {
                offsets.remove(&key);
            } else {
                break;
            }
        }
        Self {
            style: state.style,
            pinned_styles: state.pinned_styles.clone(),
            intra_song_switch: state.intra_song_switch,
            shuffle_pinned_only: state.shuffle_pinned_only,
            font: state.font,
            background: state.background,
            color_theme: state.color_theme,
            auto_sync_colors: state.auto_sync_colors,
            custom_palette: state.custom_palette,
            text_scale: state.text_scale.clamp(0.7, 1.8),
            standby_mode: state.standby_mode,
            anchored_clock: state.anchored_clock,
            edge_aura: state.edge_aura,
            radial_streaks: state.radial_streaks,
            word_bloom: state.word_bloom,
            minimal_hud: state.minimal_hud,
            audio_reactive: state.audio_reactive,
            keep_awake: state.keep_awake,
            reduced_motion: state.reduced_motion,
            prefer_uncensored: state.prefer_uncensored,
            demo_mode: state.demo_mode,
            setup_completed: state.setup_completed,
            preferred_player: state.preferred_player.clone(),
            window_width: window_size.0.clamp(680, 3840),
            window_height: window_size.1.clamp(440, 2160),
            track_offsets: offsets,
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let seq = SAVE_SEQ.fetch_add(1, Ordering::Relaxed);
            let tmp = path.with_extension(format!("json.tmp.{}.{seq}", std::process::id()));
            if std::fs::write(&tmp, json.as_bytes()).is_ok() {
                if std::fs::rename(&tmp, &path).is_err() {
                    let _ = std::fs::remove_file(&tmp);
                }
            }
        }
    }
}

fn deserialize_style_lenient<'de, D>(deserializer: D) -> Result<LyricStyle, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(val).unwrap_or(LyricStyle::DepthFocus))
}

fn deserialize_font_lenient<'de, D>(deserializer: D) -> Result<LyricFont, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(val).unwrap_or(LyricFont::SfPro))
}

fn deserialize_bg_lenient<'de, D>(deserializer: D) -> Result<BackgroundPreset, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(val).unwrap_or(BackgroundPreset::AlbumAura))
}

fn deserialize_theme_lenient<'de, D>(deserializer: D) -> Result<LyricColorTheme, D::Error>
where
    D: Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(val).unwrap_or(LyricColorTheme::AlbumMatch))
}
