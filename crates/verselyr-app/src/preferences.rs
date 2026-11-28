use std::collections::HashMap;
use std::path::PathBuf;

use directories::ProjectDirs;
use verselyr_core::model::LyricPalette;
use serde::{Deserialize, Serialize};

use crate::ambient::AmbientSettings;
use crate::engine::AppState;
use crate::styles::{BackgroundPreset, LyricColorTheme, LyricFont, LyricStyle};

const MAX_TRACK_OFFSETS: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    pub style: LyricStyle,
    pub style_shuffle: bool,
    pub font: LyricFont,
    pub background: BackgroundPreset,
    pub text_scale: f64,
    pub demo_mode: bool,
    pub preferred_player: Option<String>,
    pub auto_sync_colors: bool,
    pub color_theme: LyricColorTheme,
    pub prefer_uncensored: bool,
    pub keep_awake: bool,
    pub reduced_motion: bool,
    pub high_contrast: bool,
    pub custom_palette: LyricPalette,
    pub ambient: AmbientSettings,
    pub window_width: i32,
    pub window_height: i32,
    pub track_offsets: HashMap<String, i64>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            style: LyricStyle::AppleScroll,
            style_shuffle: true,
            font: LyricFont::Display,
            background: BackgroundPreset::AlbumSync,
            text_scale: 1.0,
            demo_mode: false,
            preferred_player: None,
            auto_sync_colors: true,
            color_theme: LyricColorTheme::AlbumTint,
            prefer_uncensored: true,
            keep_awake: true,
            reduced_motion: false,
            high_contrast: false,
            custom_palette: LyricPalette::default(),
            ambient: AmbientSettings::default(),
            window_width: 1100,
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
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let mut prefs: Self = serde_json::from_str(&raw).unwrap_or_default();
        prefs.text_scale = prefs.text_scale.clamp(0.7, 1.8);
        prefs.window_width = prefs.window_width.clamp(640, 3840);
        prefs.window_height = prefs.window_height.clamp(420, 2160);
        prefs
    }

    pub fn from_state(state: &AppState, window_size: (i32, i32)) -> Self {
        let mut offsets = state.track_offsets.clone();
        while offsets.len() > MAX_TRACK_OFFSETS {
            if let Some(first) = offsets.keys().next().cloned() {
                offsets.remove(&first);
            } else {
                break;
            }
        }
        Self {
            style: state.style,
            style_shuffle: state.style_shuffle,
            font: state.font,
            background: state.background,
            text_scale: state.text_scale.clamp(0.7, 1.8),
            demo_mode: state.demo_mode,
            preferred_player: state.preferred_player.clone(),
            auto_sync_colors: state.auto_sync_colors,
            color_theme: state.color_theme,
            prefer_uncensored: state.prefer_uncensored,
            keep_awake: state.keep_awake,
            reduced_motion: state.reduced_motion,
            high_contrast: state.high_contrast,
            custom_palette: state.custom_palette,
            ambient: state.ambient,
            window_width: window_size.0.clamp(640, 3840),
            window_height: window_size.1.clamp(420, 2160),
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
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }
}
