use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::model::LyricTrack;

const DEFAULT_VISUALS_JSON: &str = include_str!("../../../assets/word_visuals.json");

#[derive(Debug, Clone, Deserialize)]
pub struct VisualEntry {
    pub emoji: String,
    pub nerd: String,
    #[serde(default)]
    pub lucide: Option<String>,
}

/// Matches lyric words to icons/emojis for `Visual`, `Fisheye Visual`, and `Codestyle Visual`.
#[derive(Debug, Clone)]
pub struct WordVisualResolver {
    map: HashMap<String, VisualEntry>,
}

impl Default for WordVisualResolver {
    fn default() -> Self {
        Self::from_json(DEFAULT_VISUALS_JSON).expect("embedded word_visuals.json parses")
    }
}

impl WordVisualResolver {
    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        let map: HashMap<String, VisualEntry> = serde_json::from_str(raw)?;
        Ok(Self { map })
    }

    pub fn from_file(path: &Path) -> Option<Self> {
        let raw = fs::read_to_string(path).ok()?;
        Self::from_json(&raw).ok()
    }

    pub fn lookup(&self, word: &str) -> Option<&VisualEntry> {
        let clean = word
            .trim()
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if clean.is_empty() {
            return None;
        }
        if let Some(hit) = self.map.get(&clean) {
            return Some(hit);
        }
        for suffix in ["s", "es", "ing", "ed"] {
            if let Some(stem) = clean.strip_suffix(suffix) {
                if stem.len() >= 3 {
                    if let Some(hit) = self.map.get(stem) {
                        return Some(hit);
                    }
                }
            }
        }
        None
    }

    pub fn annotate_track(&self, track: &mut LyricTrack) {
        for line in &mut track.lines {
            for word in &mut line.words {
                if word.is_whitespace {
                    continue;
                }
                if let Some(entry) = self.lookup(&word.text) {
                    word.icon_emoji = Some(entry.emoji.clone());
                    word.icon_nerd = Some(entry.nerd.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_exact_and_stemmed_words() {
        let resolver = WordVisualResolver::default();
        assert_eq!(resolver.lookup("Star,").unwrap().emoji, "✦");
        assert_eq!(resolver.lookup("wait").unwrap().emoji, "⏳");
        assert_eq!(resolver.lookup("waiting").unwrap().emoji, "⏳");
        assert!(resolver.lookup("the").is_none());
    }
}

