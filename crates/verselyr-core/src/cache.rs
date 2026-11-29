use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::model::LyricTrack;

const MISS_TTL_SECS: u64 = 24 * 60 * 60;
const MAX_CACHE_FILE_BYTES: u64 = 2 * 1024 * 1024;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Serialize, Deserialize)]
struct CachedEntry {
    cached_at_secs: u64,
    track: LyricTrack,
}

/// Disk cache for resolved lyric tracks and negative lookup memory.
#[derive(Debug, Clone)]
pub struct LyricCache {
    dir: PathBuf,
}

impl LyricCache {
    pub fn open_default() -> Option<Self> {
        let dirs = ProjectDirs::from("xyz", "verselyr", "verselyr")?;
        let dir = dirs.cache_dir().join("lyrics");
        fs::create_dir_all(&dir).ok()?;
        Some(Self { dir })
    }

    pub fn with_dir(dir: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(Self { dir })
    }

    pub fn open_local_library() -> Option<Self> {
        let dirs = ProjectDirs::from("xyz", "verselyr", "verselyr")?;
        Self::with_dir(dirs.data_dir().join("lyrics")).ok()
    }

    pub fn get(&self, key: &str) -> Option<LyricTrack> {
        let path = self.entry_path(key);
        let meta = fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > MAX_CACHE_FILE_BYTES {
            return None;
        }
        let data = fs::read_to_string(path).ok()?;
        let entry: CachedEntry = serde_json::from_str(&data).ok()?;
        Some(entry.track)
    }

    pub fn put(&self, key: &str, track: &LyricTrack) {
        let _ = self.store(key, track);
    }

    pub fn store(&self, key: &str, track: &LyricTrack) -> std::io::Result<()> {
        let entry = CachedEntry {
            cached_at_secs: now_secs(),
            track: track.clone(),
        };
        let json = serde_json::to_vec(&entry)?;
        if json.len() as u64 > MAX_CACHE_FILE_BYTES {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Lyric entry is too large"));
        }
        write_atomic(&self.entry_path(key), &json)
    }

    pub fn remove(&self, key: &str) -> std::io::Result<()> {
        match fs::remove_file(self.entry_path(key)) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    pub fn is_recent_miss(&self, key: &str) -> bool {
        let misses = self.load_misses();
        let hashed = hash_key(key);
        misses
            .get(&hashed)
            .is_some_and(|&ts| now_secs().saturating_sub(ts) < MISS_TTL_SECS)
    }

    pub fn record_miss(&self, key: &str) {
        let mut misses = self.load_misses();
        let now = now_secs();
        misses.retain(|_, ts| now.saturating_sub(*ts) < MISS_TTL_SECS);
        misses.insert(hash_key(key), now);
        if let Ok(json) = serde_json::to_string(&misses) {
            let _ = write_atomic(&self.misses_path(), json.as_bytes());
        }
    }

    pub fn clear_miss(&self, key: &str) {
        let mut misses = self.load_misses();
        if misses.remove(&hash_key(key)).is_some() {
            if let Ok(json) = serde_json::to_string(&misses) {
                let _ = write_atomic(&self.misses_path(), json.as_bytes());
            }
        }
    }

    fn load_misses(&self) -> HashMap<String, u64> {
        let path = self.misses_path();
        let Ok(meta) = fs::metadata(&path) else {
            return HashMap::new();
        };
        if !meta.is_file() || meta.len() > MAX_CACHE_FILE_BYTES {
            return HashMap::new();
        }
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn entry_path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{}.json", hash_key(key)))
    }

    fn misses_path(&self) -> PathBuf {
        self.dir.join("misses.json")
    }
}

fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("cache.json");
    let tmp_path = path.with_file_name(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));
    fs::write(&tmp_path, data)?;
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

fn hash_key(key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{LyricSource, TimingMode};

    #[test]
    fn negative_miss_cache_hits_and_clears_consistently() {
        let dir = std::env::temp_dir().join(format!("verselyr-cache-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let cache = LyricCache::with_dir(dir.clone()).expect("temp cache dir");

        let key = "artist::song::180000";
        assert!(!cache.is_recent_miss(key));

        cache.record_miss(key);
        assert!(cache.is_recent_miss(key));

        cache.clear_miss(key);
        assert!(!cache.is_recent_miss(key));

        let track = LyricTrack {
            title: "Song".into(),
            artist: "Artist".into(),
            source: LyricSource::Demo,
            timing_mode: TimingMode::LineOnly,
            duration_gap_ms: 0,
            lines: Vec::new(),
        };
        cache.put(key, &track);
        assert_eq!(cache.get(key).map(|t| t.title), Some("Song".into()));
        cache.remove(key).unwrap();
        cache.remove(key).unwrap();
        assert!(cache.get(key).is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
