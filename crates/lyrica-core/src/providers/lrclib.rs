use reqwest::Client;
use serde::Deserialize;

use crate::model::{LyricSource, LyricTrack, TimingMode};
use crate::providers::{
    parse_standard_lrc, ProviderError, RELAXED_DURATION_TOLERANCE_MS,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LrcLibRecord {
    track_name: String,
    artist_name: String,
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
                    if let Some(track) = record_to_track(rec, duration_ms) {
                        return Ok(Some(track));
                    }
                }
            }
        }
    }

    // Fallback search endpoint.
    let mut search = client
        .get("https://lrclib.net/api/search")
        .query(&[("track_name", title)]);
    if !artist.is_empty() {
        search = search.query(&[("artist_name", artist)]);
    }
    let records: Vec<LrcLibRecord> = search.send().await?.json().await?;
    let mut best: Option<(i64, LyricTrack)> = None;

    for rec in records {
        if let Some(track) = record_to_track(rec, duration_ms) {
            if duration_ms.is_some() && track.duration_gap_ms.abs() > RELAXED_DURATION_TOLERANCE_MS
            {
                continue;
            }
            let score = track.duration_gap_ms.abs()
                + if track.timing_mode == TimingMode::Untimed {
                    50_000
                } else {
                    0
                };
            if best.as_ref().is_none_or(|(b, _)| score < *b) {
                best = Some((score, track));
            }
        }
    }

    Ok(best.map(|(_, t)| t))
}

fn record_to_track(rec: LrcLibRecord, target_duration_ms: Option<u64>) -> Option<LyricTrack> {
    let gap_ms = match (target_duration_ms, rec.duration) {
        (Some(target), Some(actual_secs)) => (actual_secs * 1000.0).round() as i64 - target as i64,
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
        let lines = parse_standard_lrc(&synced);
        if !lines.is_empty() {
            return Some(LyricTrack {
                title: rec.track_name,
                artist: rec.artist_name,
                source: LyricSource::LrcLib,
                timing_mode: TimingMode::Interpolated,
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
        let lines = parse_standard_lrc(lrc);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].start_ms, 10_500);
        assert_eq!(lines[0].end_ms, 14_000);
        assert_eq!(lines[0].plain_text(), "Neon lights across");
        assert!(lines[0].words.iter().any(|w| w.text == "lights"));
    }
}

