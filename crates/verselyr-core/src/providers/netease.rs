use regex::Regex;
use reqwest::Client;
use serde::Deserialize;

use crate::model::{LyricLine, LyricSource, LyricTrack, LyricWord, TimingMode};
use crate::normalize::normalize_title;
use crate::providers::{
    parse_standard_lrc, ProviderError, RELAXED_DURATION_TOLERANCE_MS,
    STRICT_DURATION_TOLERANCE_MS,
};

#[derive(Debug, Deserialize)]
struct SearchResponse {
    code: i64,
    result: Option<SearchResult>,
}

#[derive(Debug, Deserialize)]
struct SearchResult {
    songs: Option<Vec<SongCandidate>>,
}

#[derive(Debug, Deserialize)]
struct SongCandidate {
    id: u64,
    name: String,
    duration: u64,
    #[serde(default)]
    artists: Vec<ArtistInfo>,
}

#[derive(Debug, Deserialize)]
struct ArtistInfo {
    name: String,
}

#[derive(Debug, Deserialize)]
struct LyricResponse {
    #[serde(default)]
    code: i64,
    #[serde(rename = "pureMusic", default)]
    pure_music: bool,
    #[serde(default)]
    nolyric: bool,
    yrc: Option<LyricBlob>,
    lrc: Option<LyricBlob>,
}

#[derive(Debug, Deserialize)]
struct LyricBlob {
    lyric: Option<String>,
}

pub async fn fetch_netease(
    client: &Client,
    title: &str,
    artist: &str,
    duration_ms: Option<u64>,
) -> Result<Option<LyricTrack>, ProviderError> {
    let query = if artist.is_empty() {
        title.to_string()
    } else {
        format!("{title} {artist}")
    };

    let resp: SearchResponse = client
        .post("https://music.163.com/api/search/get")
        .header("Referer", "https://music.163.com/")
        .form(&[("s", query.as_str()), ("type", "1"), ("limit", "8"), ("offset", "0")])
        .send()
        .await?
        .json()
        .await?;

    if resp.code != 200 {
        return Ok(None);
    }

    let songs = resp.result.and_then(|r| r.songs).unwrap_or_default();
    let candidates = rank_candidates(&songs, title, artist, duration_ms);

    let mut fallback_lrc: Option<LyricTrack> = None;

    for (song, gap_ms) in candidates.into_iter().take(4) {
        let lyric_resp: LyricResponse = client
            .get("https://music.163.com/api/song/lyric/v1")
            .header("Referer", "https://music.163.com/")
            .query(&[
                ("id", song.id.to_string()),
                ("lv", "1".to_string()),
                ("yv", "1".to_string()),
                ("tv", "-1".to_string()),
                ("rv", "-1".to_string()),
            ])
            .send()
            .await?
            .json()
            .await?;

        if lyric_resp.code != 200 {
            continue;
        }
        if lyric_resp.pure_music || lyric_resp.nolyric {
            return Ok(Some(build_track(song, TimingMode::Instrumental, gap_ms, Vec::new())));
        }

        if let Some(yrc_text) = lyric_resp.yrc.and_then(|b| b.lyric) {
            let lines = parse_yrc(&yrc_text);
            if !lines.is_empty() {
                return Ok(Some(build_track(song, TimingMode::WordLevel, gap_ms, lines)));
            }
        }

        if fallback_lrc.is_none() {
            if let Some(lrc_text) = lyric_resp.lrc.and_then(|b| b.lyric) {
                let lines = parse_standard_lrc(&lrc_text);
                if !lines.is_empty() {
                    fallback_lrc = Some(build_track(song, TimingMode::Interpolated, gap_ms, lines));
                }
            }
        }
    }

    Ok(fallback_lrc)
}

fn build_track(
    song: &SongCandidate,
    timing_mode: TimingMode,
    duration_gap_ms: i64,
    lines: Vec<LyricLine>,
) -> LyricTrack {
    LyricTrack {
        title: song.name.clone(),
        artist: song
            .artists
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_default(),
        source: LyricSource::NetEase,
        timing_mode,
        duration_gap_ms,
        lines,
    }
}

fn rank_candidates<'a>(
    songs: &'a [SongCandidate],
    title: &str,
    artist: &str,
    duration_ms: Option<u64>,
) -> Vec<(&'a SongCandidate, i64)> {
    let target_title = title.to_lowercase();
    let target_artist = artist.to_lowercase();

    let mut scored: Vec<(&SongCandidate, i64, i64)> = songs
        .iter()
        .filter_map(|s| {
            let raw_lower = s.name.to_lowercase();
            let is_karaoke_cover = raw_lower.contains("karaoke")
                || raw_lower.contains("originally performed by")
                || raw_lower.contains("made famous by")
                || s.artists.iter().any(|a| {
                    let al = a.name.to_lowercase();
                    al.contains("karaoke") || al.contains("tribute")
                });
            if is_karaoke_cover && !target_title.contains("karaoke") {
                return None;
            }

            let gap = duration_ms
                .map(|d| s.duration as i64 - d as i64)
                .unwrap_or(0);
            if duration_ms.is_some() && gap.abs() > RELAXED_DURATION_TOLERANCE_MS {
                return None;
            }
            let cand_title = normalize_title(&s.name).to_lowercase();
            let title_match = cand_title == target_title
                || cand_title.contains(&target_title)
                || target_title.contains(&cand_title);
            if !title_match {
                return None;
            }
            let artist_match = target_artist.is_empty()
                || s.artists.iter().any(|a| {
                    let al = a.name.to_lowercase();
                    al.contains(&target_artist) || target_artist.contains(&al)
                });
            if !target_artist.is_empty() && !artist_match {
                return None;
            }
            let penalty = (if gap.abs() > STRICT_DURATION_TOLERANCE_MS {
                10_000
            } else {
                0
            }) + gap.abs();
            Some((s, gap, penalty))
        })
        .collect();

    scored.sort_by_key(|(_, _, penalty)| *penalty);
    scored.into_iter().map(|(s, gap, _)| (s, gap)).collect()
}

/// Parse NetEase YRC lines: `[lineStart,lineDur](wordStart,wordDur,0)word...`
pub fn parse_yrc(raw: &str) -> Vec<LyricLine> {
    static LINE_HEADER: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    static WORD_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let line_header = LINE_HEADER
        .get_or_init(|| Regex::new(r"^\[(\d+),(\d+)\](.*)$").expect("valid YRC line regex"));
    let word_re = WORD_RE
        .get_or_init(|| Regex::new(r"\((\d+),(\d+),\d+\)([^(]*)").expect("valid YRC word regex"));
    let mut lines = Vec::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('{') {
            continue;
        }
        let Some(cap) = line_header.captures(trimmed) else {
            continue;
        };
        let line_start: u64 = cap[1].parse().unwrap_or(0);
        let line_dur: u64 = cap[2].parse().unwrap_or(0);
        let body = &cap[3];

        let mut words = Vec::new();
        for wcap in word_re.captures_iter(body) {
            let w_start: u64 = wcap[1].parse().unwrap_or(line_start);
            let w_dur: u64 = wcap[2].parse().unwrap_or(0);
            let w_text = &wcap[3];
            if w_text.is_empty() {
                continue;
            }
            let is_ws = w_text.trim().is_empty();
            words.push(LyricWord {
                text: w_text.to_string(),
                start_ms: w_start,
                end_ms: w_start.saturating_add(w_dur),
                is_whitespace: is_ws,
                icon_emoji: None,
                icon_nerd: None,
            });
        }

        if words.iter().any(|w| !w.is_whitespace) {
            let end_ms = words
                .last()
                .map(|w| w.end_ms)
                .unwrap_or(line_start + line_dur)
                .max(line_start + line_dur);
            lines.push(LyricLine {
                start_ms: line_start,
                end_ms,
                words,
            });
        }
    }

    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_netease_yrc_words() {
        let yrc = r#"{"t":0,"c":[{"tx":"Credit"}]}
[1000,2200](1000,400,0)Neon (1400,600,0)lights (2000,1200,0)shine"#;
        let lines = parse_yrc(yrc);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].start_ms, 1000);
        assert_eq!(lines[0].words.len(), 3);
        assert_eq!(lines[0].words[0].text, "Neon ");
        assert_eq!(lines[0].words[1].start_ms, 1400);
        assert_eq!(lines[0].words[2].end_ms, 3200);
    }
}

