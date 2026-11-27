pub mod lrclib;
pub mod netease;

use reqwest::Client;
use thiserror::Error;

use crate::cache::LyricCache;
use crate::model::{LyricLine, LyricTrack, LyricWord, TimingMode};
use crate::normalize::{normalize_title, primary_artist};
use crate::visuals::WordVisualResolver;

/// Strict duration match tolerance (`±6s`), matching Verci's candidate filtering.
pub const STRICT_DURATION_TOLERANCE_MS: i64 = 6_000;
/// Relaxed tolerance (`±18s`) for alternate edits/masters.
pub const RELAXED_DURATION_TOLERANCE_MS: i64 = 18_000;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("network request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("unexpected provider payload: {0}")]
    Parse(String),
}

#[derive(Debug, Clone)]
pub struct LookupRequest {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_ms: Option<u64>,
    pub force_refresh: bool,
    pub prefer_uncensored: bool,
}

#[derive(Debug, Clone)]
pub struct LookupOutcome {
    pub track: Option<LyricTrack>,
    pub status_label: String,
    pub from_cache: bool,
}

/// Orchestrates NetEase YRC (word-level) -> LRCLIB (line-level interpolated) lookup.
#[derive(Clone)]
pub struct LyricsResolver {
    client: Client,
    cache: Option<LyricCache>,
}

impl LyricsResolver {
    pub fn new(cache: Option<LyricCache>) -> Self {
        let client = Client::builder()
            .user_agent("Mozilla/5.0 (X11; Linux x86_64) Verselyr/0.1")
            .timeout(std::time::Duration::from_secs(8))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { client, cache }
    }

    pub fn http_client(&self) -> &Client {
        &self.client
    }

    pub async fn resolve(
        &self,
        req: &LookupRequest,
        visuals: Option<&WordVisualResolver>,
    ) -> LookupOutcome {
        let clean_title = normalize_title(&req.title);
        if clean_title.is_empty() {
            return LookupOutcome {
                track: None,
                status_label: "No lyrics without a title".into(),
                from_cache: false,
            };
        }

        let clean_artist = primary_artist(&req.artist);
        let cache_key = format!(
            "{}\x1f{}\x1f{}\x1f{}",
            clean_title.to_lowercase(),
            clean_artist.to_lowercase(),
            req.duration_ms.unwrap_or(0) / 1000,
            if req.prefer_uncensored { "raw" } else { "std" }
        );

        if !req.force_refresh {
            if let Some(cache) = &self.cache {
                if let Some(mut track) = cache.get(&cache_key) {
                    if !req.prefer_uncensored || !has_censored_tokens(&track) {
                        if let Some(v) = visuals {
                            v.annotate_track(&mut track);
                        }
                        let label = status_for_track(&track, true);
                        return LookupOutcome {
                            track: Some(track),
                            status_label: label,
                            from_cache: true,
                        };
                    }
                }
                if cache.is_recent_miss(&cache_key) {
                    return LookupOutcome {
                        track: None,
                        status_label: "No lyrics found for this song (cached miss)".into(),
                        from_cache: true,
                    };
                }
            }
        } else if let Some(cache) = &self.cache {
            cache.clear_miss(&cache_key);
        }

        // 1. Try NetEase YRC first for true word-by-word timing.
        let mut netease_word_track: Option<LyricTrack> = None;
        let mut best_line_track: Option<LyricTrack> = None;
        let mut instrumental_track: Option<LyricTrack> = None;
        let mut saw_network_error = false;

        match netease::fetch_netease(&self.client, &clean_title, &clean_artist, req.duration_ms)
            .await
        {
            Ok(Some(track)) if track.timing_mode == TimingMode::WordLevel => {
                if !req.prefer_uncensored || !has_censored_tokens(&track) {
                    return self.finish_hit(cache_key, track, visuals);
                }
                netease_word_track = Some(track);
            }
            Ok(Some(track)) if track.timing_mode == TimingMode::Instrumental => {
                // Keep as fallback; always check LRCLIB in case NetEase returned a mislabeled track.
                instrumental_track = Some(track);
            }
            Ok(Some(track)) => {
                best_line_track = Some(track);
            }
            Ok(None) => {}
            Err(_) => {
                saw_network_error = true;
            }
        }

        // 2. Query LRCLIB (also used to uncensor masked NetEase word-level lyrics).
        match lrclib::fetch_lrclib(
            &self.client,
            &clean_title,
            &clean_artist,
            req.album.as_deref(),
            req.duration_ms,
        )
        .await
        {
            Ok(Some(lrc_track)) => {
                if let Some(mut yrc_track) = netease_word_track {
                    uncensor_from_reference(&mut yrc_track, &lrc_track);
                    if !has_censored_tokens(&yrc_track) {
                        return self.finish_hit(cache_key, yrc_track, visuals);
                    }
                    if !has_censored_tokens(&lrc_track) && lrc_track.timing_mode != TimingMode::Untimed {
                        return self.finish_hit(cache_key, lrc_track, visuals);
                    }
                    return self.finish_hit(cache_key, yrc_track, visuals);
                }
                if lrc_track.timing_mode != TimingMode::Untimed || best_line_track.is_none() {
                    return self.finish_hit(cache_key, lrc_track, visuals);
                }
            }
            Ok(None) => {}
            Err(_) => {
                saw_network_error = true;
            }
        }

        if let Some(track) = netease_word_track.or(best_line_track).or(instrumental_track) {
            return self.finish_hit(cache_key, track, visuals);
        }

        if !saw_network_error {
            if let Some(cache) = &self.cache {
                cache.record_miss(&cache_key);
            }
        }

        LookupOutcome {
            track: None,
            status_label: if saw_network_error {
                "Could not reach the lyric sources".into()
            } else {
                "No lyrics found for this song".into()
            },
            from_cache: false,
        }
    }

    fn finish_hit(
        &self,
        cache_key: String,
        mut track: LyricTrack,
        visuals: Option<&WordVisualResolver>,
    ) -> LookupOutcome {
        if let Some(cache) = &self.cache {
            cache.put(&cache_key, &track);
        }
        if let Some(v) = visuals {
            v.annotate_track(&mut track);
        }
        let status_label = status_for_track(&track, false);
        LookupOutcome {
            track: Some(track),
            status_label,
            from_cache: false,
        }
    }
}

fn status_for_track(track: &LyricTrack, cached: bool) -> String {
    let mode = match track.timing_mode {
        TimingMode::WordLevel => "word by word",
        TimingMode::Interpolated => "line by line (interpolated words)",
        TimingMode::LineOnly => "line by line",
        TimingMode::Untimed => "untimed",
        TimingMode::Instrumental => "instrumental",
    };
    let suffix = if cached { " [cached]" } else { "" };
    if track.duration_gap_ms.abs() > STRICT_DURATION_TOLERANCE_MS {
        format!(
            "Lyrics found ({mode}), version {:+.1}s{suffix}",
            track.duration_gap_ms as f64 / 1000.0
        )
    } else {
        format!("Lyrics found, timed {mode}{suffix}")
    }
}

/// Split an LRC string (`[mm:ss.xx]text`) into timed lines with weighted word interpolation.
pub fn parse_standard_lrc(lrc: &str) -> Vec<LyricLine> {
    static LINE_RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let line_re = LINE_RE.get_or_init(|| {
        regex::Regex::new(r"\[(\d{1,3}):(\d{2})(?:\.(\d{1,3}))?\]").expect("valid LRC regex")
    });
    let mut raw_entries: Vec<(u64, String)> = Vec::new();

    for raw_line in lrc.lines() {
        let mut timestamps = Vec::new();
        let mut last_end = 0;
        for cap in line_re.captures_iter(raw_line) {
            let Some(m) = cap.get(0) else {
                continue;
            };
            last_end = m.end();
            let mins: u64 = cap[1].parse().unwrap_or(0);
            let secs: u64 = cap[2].parse().unwrap_or(0);
            let frac_str = cap.get(3).map(|g| g.as_str()).unwrap_or("0");
            let frac_ms: u64 = match frac_str.len() {
                1 => frac_str.parse::<u64>().unwrap_or(0) * 100,
                2 => frac_str.parse::<u64>().unwrap_or(0) * 10,
                3 => frac_str.parse::<u64>().unwrap_or(0),
                _ => frac_str.get(..3).unwrap_or(frac_str).parse::<u64>().unwrap_or(0),
            };
            timestamps.push(mins * 60_000 + secs * 1_000 + frac_ms);
        }
        if timestamps.is_empty() {
            continue;
        }
        let text = raw_line.get(last_end..).unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        for ts in timestamps {
            raw_entries.push((ts, text.to_string()));
        }
    }

    raw_entries.sort_by_key(|(ts, _)| *ts);

    let mut lines = Vec::with_capacity(raw_entries.len());
    for i in 0..raw_entries.len() {
        let (start_ms, ref text) = raw_entries[i];
        let next_start = raw_entries
            .get(i + 1)
            .map(|(t, _)| *t)
            .unwrap_or(start_ms + 4_500);
        let end_ms = next_start.max(start_ms + 400).min(start_ms + 8_000);
        let words = interpolate_words(text, start_ms, end_ms);
        if !words.is_empty() {
            lines.push(LyricLine {
                start_ms,
                end_ms,
                words,
            });
        }
    }
    lines
}

/// Distribute line duration across words weighted by visible character length.
pub fn interpolate_words(text: &str, start_ms: u64, end_ms: u64) -> Vec<LyricWord> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let total_chars: usize = tokens.iter().map(|t| t.chars().count().max(1)).sum();
    let total_dur = end_ms.saturating_sub(start_ms).max(200);
    let mut cursor = start_ms;
    let mut words = Vec::with_capacity(tokens.len() * 2);

    for (idx, tok) in tokens.iter().enumerate() {
        if idx > 0 {
            words.push(LyricWord {
                text: " ".to_string(),
                start_ms: cursor,
                end_ms: cursor,
                is_whitespace: true,
                icon_emoji: None,
                icon_nerd: None,
            });
        }
        let weight = tok.chars().count().max(1) as f64 / total_chars as f64;
        let dur = if idx + 1 == tokens.len() {
            end_ms.saturating_sub(cursor)
        } else {
            ((total_dur as f64) * weight).round() as u64
        };
        let w_end = cursor.saturating_add(dur.max(60)).min(end_ms);
        words.push(LyricWord {
            text: (*tok).to_string(),
            start_ms: cursor,
            end_ms: w_end,
            is_whitespace: false,
            icon_emoji: None,
            icon_nerd: None,
        });
        cursor = w_end;
    }
    words
}

/// Detect masked/censored explicit tokens (`***`, `f**k`, `s*it`, etc.).
pub fn is_censored_token(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    trimmed.contains("**")
        || (trimmed.contains('*')
            && trimmed.chars().any(|c| c.is_ascii_alphabetic()))
}

pub fn has_censored_tokens(track: &LyricTrack) -> bool {
    track
        .lines
        .iter()
        .flat_map(|l| l.words.iter())
        .any(|w| !w.is_whitespace && is_censored_token(&w.text))
}

/// Replace masked NetEase tokens with matching uncensored words from `reference` while keeping word timings.
pub fn uncensor_from_reference(target: &mut LyricTrack, reference: &LyricTrack) {
    let ref_is_untimed = reference.timing_mode == TimingMode::Untimed;

    for line in &mut target.lines {
        if !line
            .words
            .iter()
            .any(|w| !w.is_whitespace && is_censored_token(&w.text))
        {
            continue;
        }

        let target_clean: Vec<String> = line
            .words
            .iter()
            .filter(|w| !w.is_whitespace)
            .map(|w| clean_alpha(&w.text))
            .filter(|s| !s.is_empty())
            .collect();

        // Pick best matching line in reference by shared words (+ time proximity if synced).
        let ref_line = reference
            .lines
            .iter()
            .filter(|rl| {
                ref_is_untimed || (rl.start_ms as i64 - line.start_ms as i64).abs() <= 6_000
            })
            .max_by_key(|rl| {
                let ref_clean: Vec<String> = rl
                    .words
                    .iter()
                    .filter(|w| !w.is_whitespace)
                    .map(|w| clean_alpha(&w.text))
                    .collect();
                let overlap = target_clean
                    .iter()
                    .filter(|tw| ref_clean.iter().any(|rw| rw == *tw))
                    .count() as i64;
                let time_bonus = if ref_is_untimed {
                    0
                } else {
                    10 - ((rl.start_ms as i64 - line.start_ms as i64).abs() / 1_000)
                };
                overlap * 100 + time_bonus
            });

        let Some(ref_line) = ref_line else {
            continue;
        };

        let target_words: Vec<usize> = line
            .words
            .iter()
            .enumerate()
            .filter(|(_, w)| !w.is_whitespace)
            .map(|(i, _)| i)
            .collect();
        let ref_words: Vec<&str> = ref_line
            .words
            .iter()
            .filter(|w| !w.is_whitespace)
            .map(|w| w.text.as_str())
            .collect();

        if ref_words.is_empty() {
            continue;
        }

        for (slot_idx, &w_idx) in target_words.iter().enumerate() {
            let raw = line.words[w_idx].text.clone();
            if !is_censored_token(&raw) {
                continue;
            }

            let candidate = find_uncensored_match(&target_words, &line.words, slot_idx, &ref_words);
            if let Some(replacement) = candidate {
                let lead_ws: String = raw.chars().take_while(|c| c.is_whitespace()).collect();
                let trail_ws: String = raw
                    .chars()
                    .rev()
                    .take_while(|c| c.is_whitespace())
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                let trimmed = raw.trim();
                let trail_punct: String = trimmed
                    .chars()
                    .rev()
                    .take_while(|c| !c.is_alphanumeric() && *c != '*')
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect();
                let clean_repl = replacement
                    .trim()
                    .trim_end_matches(|c: char| !c.is_alphanumeric());
                line.words[w_idx].text = format!("{lead_ws}{clean_repl}{trail_punct}{trail_ws}");
            }
        }
    }
}

fn clean_alpha(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn mask_matches_word(candidate_clean: &str, masked_raw: &str) -> bool {
    let trimmed = masked_raw
        .trim()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '*')
        .to_ascii_lowercase();
    let Some(first_star) = trimmed.find('*') else {
        return true;
    };
    let Some(last_star) = trimmed.rfind('*') else {
        return true;
    };
    let prefix = &trimmed[..first_star];
    let suffix = &trimmed[last_star + 1..];
    if !prefix.is_empty() && !candidate_clean.starts_with(prefix) {
        return false;
    }
    if !suffix.is_empty()
        && !candidate_clean.ends_with(suffix)
        && !(suffix == "in" && candidate_clean.ends_with("ing"))
    {
        return false;
    }
    let min_len = prefix.len() + suffix.len() + (last_star - first_star + 1).saturating_sub(1);
    candidate_clean.len() >= min_len.min(candidate_clean.len() + 1)
        && candidate_clean.len() >= prefix.len() + suffix.len() + 1
}

fn find_uncensored_match<'a>(
    target_indices: &[usize],
    target_line: &[LyricWord],
    slot_idx: usize,
    ref_words: &[&'a str],
) -> Option<&'a str> {
    let masked = target_line[target_indices[slot_idx]].text.trim();

    // 1. Try exact slot index if line word counts match.
    if target_indices.len() == ref_words.len() {
        let cand = ref_words[slot_idx];
        if !is_censored_token(cand) && mask_matches_word(&clean_alpha(cand), masked) {
            return Some(cand);
        }
    }

    // 2. Anchor by preceding or following non-censored word.
    let prev_clean = slot_idx
        .checked_sub(1)
        .map(|i| clean_alpha(&target_line[target_indices[i]].text))
        .filter(|s| !s.is_empty() && !s.contains('*'));
    let next_clean = target_indices
        .get(slot_idx + 1)
        .map(|&idx| clean_alpha(&target_line[idx].text))
        .filter(|s| !s.is_empty() && !s.contains('*'));

    for (ri, &rw) in ref_words.iter().enumerate() {
        if is_censored_token(rw) {
            continue;
        }
        let rw_clean = clean_alpha(rw);
        if !mask_matches_word(&rw_clean, masked) {
            continue;
        }
        let prev_ok = prev_clean
            .as_ref()
            .is_some_and(|p| ri > 0 && clean_alpha(ref_words[ri - 1]) == *p);
        let next_ok = next_clean
            .as_ref()
            .is_some_and(|n| ri + 1 < ref_words.len() && clean_alpha(ref_words[ri + 1]) == *n);
        if prev_ok || next_ok {
            return Some(rw);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::LyricSource;

    #[test]
    fn uncensors_masked_words_preserving_word_timings() {
        let mut target = LyricTrack {
            title: "Test".into(),
            artist: "Artist".into(),
            source: LyricSource::NetEase,
            timing_mode: TimingMode::WordLevel,
            duration_gap_ms: 0,
            lines: vec![LyricLine {
                start_ms: 30_280,
                end_ms: 33_580,
                words: vec![
                    LyricWord { text: "with ".into(), start_ms: 30_280, end_ms: 30_600, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                    LyricWord { text: "my ".into(), start_ms: 30_600, end_ms: 30_900, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                    LyricWord { text: " b***,".into(), start_ms: 30_900, end_ms: 31_400, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                    LyricWord { text: " security".into(), start_ms: 31_400, end_ms: 32_000, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                    LyricWord { text: " ****in'".into(), start_ms: 32_000, end_ms: 32_600, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                    LyricWord { text: " miles".into(), start_ms: 32_600, end_ms: 33_100, is_whitespace: false, icon_emoji: None, icon_nerd: None },
                ],
            }],
        };
        let reference = LyricTrack {
            title: "Test".into(),
            artist: "Artist".into(),
            source: LyricSource::LrcLib,
            timing_mode: TimingMode::Untimed,
            duration_gap_ms: 0,
            lines: vec![LyricLine {
                start_ms: 0,
                end_ms: 0,
                words: interpolate_words("just me and with my bitch, security goin fuckin' miles", 0, 1000),
            }],
        };
        assert!(has_censored_tokens(&target));
        uncensor_from_reference(&mut target, &reference);
        assert!(!has_censored_tokens(&target));
        assert_eq!(target.lines[0].words[2].text, " bitch,");
        assert_eq!(target.lines[0].words[2].start_ms, 30_900);
        assert_eq!(target.lines[0].words[4].text, " fuckin'");
    }
}

