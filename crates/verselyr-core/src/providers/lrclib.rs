use reqwest::Client;
use serde::Deserialize;

use crate::model::{LyricSource, LyricTrack, TimingMode};
use crate::normalize::{comparison_key, primary_artist, recording_artist_key, recording_title, recording_title_key};
use crate::providers::{parse_lrc, ProviderError, RELAXED_DURATION_TOLERANCE_MS};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibRecord {
    track_name: String,
    artist_name: String,
    #[serde(default)]
    album_name: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    #[serde(default)]
    synced_lyrics: Option<String>,
    #[serde(default)]
    plain_lyrics: Option<String>,
}

pub async fn fetch_lrclib(
    client: &Client,
    title: &str,
    artist: &str,
    album: Option<&str>,
    duration_ms: Option<u64>,
) -> Result<Option<LyricTrack>, ProviderError> {
    let title_key = recording_title_key(title);
    let artist_key = recording_artist_key(artist);
    let album_key = album.map(comparison_key);
    if !artist.is_empty() {
        let mut req = client
            .get("https://lrclib.net/api/get")
            .query(&[("track_name", title), ("artist_name", artist)]);
        if let Some(alb) = album.filter(|a| !a.is_empty()) {
            req = req.query(&[("album_name", alb)]);
        }
        if let Some(dur) = duration_ms {
            let secs = (dur as f64 / 1000.0).round() as u64;
            req = req.query(&[("duration", secs.to_string())]);
        }

        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(rec) = resp.json::<LrcLibRecord>().await {
                    if matches_recording(&rec, &title_key, &artist_key) {
                        if let Some(track) = record_to_track(rec, duration_ms) {
                            if track.duration_gap_ms.abs() <= RELAXED_DURATION_TOLERANCE_MS {
                                return Ok(Some(track));
                            }
                        }
                    }
                }
            }
        }
    }

    // Fallback search endpoint.
    let search_title = recording_title(title);
    let search_artist = primary_artist(artist.strip_suffix(" - Topic").unwrap_or(artist));
    let mut search = client
        .get("https://lrclib.net/api/search")
        .query(&[("track_name", search_title)]);
    if !search_artist.is_empty() {
        search = search.query(&[("artist_name", search_artist)]);
    }
    let records: Vec<LrcLibRecord> = search.send().await?.error_for_status()?.json().await?;
    Ok(select_recording(records, &title_key, &artist_key, album_key.as_deref(), duration_ms))
}

fn matches_recording(record: &LrcLibRecord, title_key: &str, artist_key: &str) -> bool {
    recording_title_key(&record.track_name) == title_key
        && (artist_key.is_empty() || recording_artist_key(&record.artist_name) == artist_key)
}

fn select_recording(
    records: Vec<LrcLibRecord>,
    title_key: &str,
    artist_key: &str,
    album_key: Option<&str>,
    duration_ms: Option<u64>,
) -> Option<LyricTrack> {
    let mut best = None;

    for rec in records {
        if !matches_recording(&rec, title_key, artist_key) {
            continue;
        }
        let album_mismatch =
            album_key.is_some_and(|key| rec.album_name.as_deref().map(comparison_key).as_deref() != Some(key));
        let unknown_duration = duration_ms.is_some() && rec.duration.is_none();
        if let Some(track) = record_to_track(rec, duration_ms) {
            if duration_ms.is_some() && track.duration_gap_ms.abs() > RELAXED_DURATION_TOLERANCE_MS
            {
                continue;
            }
            let timing_priority = match track.timing_mode {
                TimingMode::Untimed => 2,
                TimingMode::Instrumental => 1,
                _ => 0,
            };
            let score = (timing_priority, unknown_duration, album_mismatch, track.duration_gap_ms.abs());
            if best.as_ref().is_none_or(|(b, _)| score < *b) {
                best = Some((score, track));
            }
        }
    }

    best.map(|(_, track)| track)
}

fn record_to_track(rec: LrcLibRecord, target_duration_ms: Option<u64>) -> Option<LyricTrack> {
    let gap_ms = match (target_duration_ms, rec.duration) {
        (Some(target), Some(actual_secs)) if actual_secs.is_finite() && actual_secs >= 0.0 => {
            let target = i64::try_from(target).unwrap_or(i64::MAX);
            (actual_secs * 1000.0).round() as i64 - target
        }
        _ => 0,
    };

    if rec.instrumental {
        return Some(LyricTrack {
            title: rec.track_name,
            artist: rec.artist_name,
            source: LyricSource::LrcLib,
            timing_mode: TimingMode::Instrumental,
            duration_gap_ms: gap_ms,
            lines: Vec::new(),
        });
    }

    if let Some(synced) = rec.synced_lyrics.filter(|s| !s.trim().is_empty()) {
        let (lines, timing_mode) = parse_lrc(&synced);
        if !lines.is_empty() {
            return Some(LyricTrack {
                title: rec.track_name,
                artist: rec.artist_name,
                source: LyricSource::LrcLib,
                timing_mode,
                duration_gap_ms: gap_ms,
                lines,
            });
        }
    }

    if let Some(plain) = rec.plain_lyrics.filter(|s| !s.trim().is_empty()) {
        let lines = plain
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| crate::model::LyricLine {
                start_ms: 0,
                end_ms: 0,
                words: crate::providers::interpolate_words(l, 0, 1000),
            })
            .collect();
        return Some(LyricTrack {
            title: rec.track_name,
            artist: rec.artist_name,
            source: LyricSource::LrcLib,
            timing_mode: TimingMode::Untimed,
            duration_gap_ms: gap_ms,
            lines,
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_into_interpolated_words() {
        let lrc = "[00:10.50]Neon lights across\n[00:14.00]The city sky";
        let (lines, mode) = parse_lrc(lrc);
        assert_eq!(mode, TimingMode::Interpolated);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].start_ms, 10_500);
        assert_eq!(lines[0].end_ms, 14_000);
        assert_eq!(lines[0].plain_text(), "Neon lights across");
        assert!(lines[0].words.iter().any(|w| w.text == "lights"));
    }

    #[test]
    fn fallback_keeps_recording_and_artist_identity() {
        let record = |title: &str, artist: &str, duration| LrcLibRecord {
            track_name: title.into(),
            artist_name: artist.into(),
            album_name: None,
            duration: Some(duration),
            instrumental: false,
            synced_lyrics: Some("[00:01]One".into()),
            plain_lyrics: None,
        };
        let originals = vec![
            record("Signal", "Artist", 100.0),
            record("Signal - Live", "Other Artist", 100.0),
        ];
        assert!(select_recording(originals, "signal live", "artist", None, Some(100_000)).is_none());
        let live = vec![record("Signal - Live", "Artist", 102.0)];
        let track = select_recording(live, "signal live", "artist", None, Some(100_000)).unwrap();
        assert_eq!(track.duration_gap_ms, 2_000);
    }
}
