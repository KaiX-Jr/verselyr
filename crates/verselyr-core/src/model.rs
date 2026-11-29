use serde::{Deserialize, Serialize};

/// Playback status reported by an MPRIS2 media player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlaybackStatus {
    Playing,
    Paused,
    Stopped,
}

/// Active media track metadata sampled from MPRIS2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackInfo {
    pub player_name: String,
    pub bus_name: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: Option<u64>,
    pub artwork_url: Option<String>,
    pub track_id: Option<String>,
}

impl TrackInfo {
    /// Stable lookup key used for caching and track-change detection.
    pub fn identity_key(&self) -> String {
        format!(
            "{}\x1f{}\x1f{}",
            self.title.trim().to_lowercase(),
            self.artist.trim().to_lowercase(),
            self.duration_ms.unwrap_or(0) / 1000
        )
    }
}

/// Source that supplied a resolved lyric track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricSource {
    NetEase,
    LrcLib,
    Demo,
    None,
    LocalFile,
}

/// Granularity of timestamps inside a `LyricTrack`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimingMode {
    WordLevel,
    Interpolated,
    LineOnly,
    Untimed,
    Instrumental,
}

/// Single word or whitespace token within a lyric line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    #[serde(default)]
    pub is_whitespace: bool,
    #[serde(default)]
    pub icon_emoji: Option<String>,
    #[serde(default)]
    pub icon_nerd: Option<String>,
}

/// One synchronized lyric line containing timed words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricLine {
    pub start_ms: u64,
    pub end_ms: u64,
    pub words: Vec<LyricWord>,
}

impl LyricLine {
    pub fn plain_text(&self) -> String {
        self.words.iter().map(|w| w.text.as_str()).collect()
    }
}

/// Complete resolved lyrics payload for a track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricTrack {
    pub title: String,
    pub artist: String,
    pub source: LyricSource,
    pub timing_mode: TimingMode,
    pub duration_gap_ms: i64,
    pub lines: Vec<LyricLine>,
}

impl LyricTrack {
    /// Locate the active line index and active word index at `position_ms`.
    pub fn active_at(&self, position_ms: u64) -> Option<(usize, Option<usize>)> {
        if self.lines.is_empty() {
            return None;
        }
        let line_idx = self
            .lines
            .iter()
            .enumerate()
            .rfind(|(_, l)| position_ms >= l.start_ms)
            .map(|(i, _)| i)?;
        let line = &self.lines[line_idx];
        if line.words.is_empty() {
            return None;
        }
        if position_ms > line.end_ms + 800 && line_idx + 1 < self.lines.len() {
            return Some((line_idx, None));
        }
        let word_idx = line
            .words
            .iter()
            .enumerate()
            .rfind(|(_, w)| !w.is_whitespace && position_ms >= w.start_ms)
            .map(|(i, _)| i);
        Some((line_idx, word_idx))
    }
}

/// 3-color palette derived from album artwork or user preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.strip_prefix('#').unwrap_or(hex);
        if s.len() != 6 || !s.is_ascii() {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricPalette {
    pub text: RgbColor,
    pub highlight: RgbColor,
    pub secondary: RgbColor,
}

impl Default for LyricPalette {
    fn default() -> Self {
        Self {
            text: RgbColor::new(245, 247, 250),
            highlight: RgbColor::new(251, 110, 144),
            secondary: RgbColor::new(142, 154, 175),
        }
    }
}

/// Diagnostic checklist mirroring Verci's Player Status popover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerChecklist {
    pub player_open: bool,
    pub player_name: Option<String>,
    pub metadata_readable: bool,
    pub track_summary: Option<String>,
    pub lyrics_status: String,
    pub nudge_ms: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_hex_rejects_non_ascii_without_panicking() {
        assert_eq!(RgbColor::from_hex("#ff6e90"), Some(RgbColor::new(255, 110, 144)));
        assert_eq!(RgbColor::from_hex("#ééé"), None);
        assert_eq!(RgbColor::from_hex("😀aa"), None);
    }
}
