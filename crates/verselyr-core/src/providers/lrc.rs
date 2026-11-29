use std::sync::OnceLock;

use regex::{Captures, Regex};

use crate::model::{LyricLine, LyricWord, TimingMode};
use crate::providers::interpolate_words;

/// Parse plain or enhanced LRC. Positive LRC offsets advance the display.
pub fn parse_lrc(lrc: &str) -> (Vec<LyricLine>, TimingMode) {
    static LINE: OnceLock<Regex> = OnceLock::new();
    static WORD: OnceLock<Regex> = OnceLock::new();
    static OFFSET: OnceLock<Regex> = OnceLock::new();
    let stamp = r"([0-9]{1,3}):([0-5][0-9])(?:[.:]([0-9]{1,3}))?";
    let line_tag = LINE.get_or_init(|| Regex::new(&format!(r"^\[{stamp}\]")).unwrap());
    let word_tag = WORD.get_or_init(|| Regex::new(&format!(r"<{stamp}>")).unwrap());
    let offset_tag = OFFSET.get_or_init(|| Regex::new(r"(?i)^\[offset:\s*([+-]?[0-9]+)\s*\]$").unwrap());
    let lrc = lrc.trim_start_matches('\u{feff}');
    let offset = lrc
        .lines()
        .filter_map(|line| offset_tag.captures(line.trim())?[1].parse::<i64>().ok())
        .last()
        .unwrap_or(0);

    let mut entries = Vec::new();
    for line in lrc.lines() {
        let mut timestamps = Vec::new();
        let mut body = line.trim();
        while let Some(tag) = line_tag.captures(body) {
            timestamps.push(timestamp(&tag));
            body = body[tag[0].len()..].trim_start();
        }
        if let Some(&first) = timestamps.first() {
            entries.extend(timestamps.into_iter().map(|start| (start, first, body)));
        }
    }
    entries.sort_by_key(|(start, _, _)| *start);

    let mut has_interpolated = false;
    let mut has_words = false;
    let mut lines = Vec::with_capacity(entries.len());
    for &(raw_start, first, body) in &entries {
        let next = entries.partition_point(|(start, _, _)| *start <= raw_start);
        let next_start = entries.get(next).map_or(raw_start + 4_500, |entry| entry.0);
        let start_ms = apply_offset(raw_start, offset);
        let mut end_ms = apply_offset(next_start.min(raw_start + 8_000), offset).max(start_ms);

        let words = if word_tag.is_match(body) {
            let shift = raw_start as i64 - first as i64;
            let mut parts = Vec::new();
            let mut last_byte = 0;
            let mut part_start = raw_start;
            for tag in word_tag.captures_iter(body) {
                let span = tag.get(0).unwrap();
                if span.start() > last_byte {
                    parts.push((part_start, &body[last_byte..span.start()]));
                }
                part_start = timestamp(&tag).saturating_add_signed(shift).max(part_start);
                last_byte = span.end();
            }
            if last_byte < body.len() {
                parts.push((part_start, &body[last_byte..]));
            }
            // A final tag can also mark the end of the last word.
            let authored_end = apply_offset(part_start, offset);
            end_ms = if last_byte == body.len() {
                authored_end
            } else {
                end_ms.max(authored_end)
            };
            parts
                .iter()
                .enumerate()
                .map(|(index, &(start, text))| LyricWord {
                    text: text.to_string(),
                    start_ms: apply_offset(start, offset),
                    end_ms: parts.get(index + 1).map_or(end_ms, |part| apply_offset(part.0, offset)),
                    is_whitespace: text.trim().is_empty(),
                    icon_emoji: None,
                    icon_nerd: None,
                })
                .collect()
        } else if body.is_empty() {
            Vec::new()
        } else {
            has_interpolated = true;
            interpolate_words(body, start_ms, end_ms)
        };
        has_words |= words.iter().any(|word| !word.is_whitespace);
        lines.push(LyricLine { start_ms, end_ms, words });
    }

    if !has_words {
        lines.clear();
    }
    let mode = if has_words && !has_interpolated {
        TimingMode::WordLevel
    } else {
        TimingMode::Interpolated
    };
    (lines, mode)
}

fn timestamp(tag: &Captures<'_>) -> u64 {
    let minutes = tag[1].parse::<u64>().unwrap();
    let seconds = tag[2].parse::<u64>().unwrap();
    let millis = tag.get(3).map_or(0, |part| {
        let digits = part.as_str();
        digits.parse::<u64>().unwrap() * 10u64.pow(3 - digits.len() as u32)
    });
    minutes * 60_000 + seconds * 1_000 + millis
}

fn apply_offset(timestamp: u64, offset: i64) -> u64 {
    if offset < 0 {
        timestamp.saturating_add(offset.unsigned_abs())
    } else {
        timestamp.saturating_sub(offset as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enhanced_lrc_keeps_word_cues_offsets_repeats_and_silence() {
        let (lines, mode) = parse_lrc(
            "\u{feff}[offset:+500]\n[00:02.00][00:06.00]<00:02.00>第一 <00:02.50>ضوء<00:03.00>\n[00:03.50]",
        );
        assert_eq!(mode, TimingMode::WordLevel);
        assert_eq!(lines[0].plain_text(), "第一 ضوء");
        assert_eq!((lines[0].start_ms, lines[0].end_ms), (1_500, 2_500));
        assert_eq!(lines[0].words[1].start_ms, 2_000);
        assert_eq!(lines[1].start_ms, 3_000);
        assert!(lines[1].words.is_empty());
        assert_eq!(lines[2].start_ms, 5_500);
        assert_eq!(lines[2].words[1].start_ms, 6_000);
    }

    #[test]
    fn plain_and_mixed_lrc_keep_existing_interpolation() {
        let (lines, mode) = parse_lrc("[00:01.00]<00:01.00>One\n[00:04.00]Two");
        assert_eq!(mode, TimingMode::Interpolated);
        assert_eq!(lines[0].end_ms, 4_000);
        assert_eq!(lines[1].plain_text(), "Two");
        assert!(parse_lrc("[00:10.00]\nNo timed text").0.is_empty());
    }

    #[test]
    fn a_blank_cue_clears_the_previous_lyric() {
        use crate::model::{LyricSource, LyricTrack};

        let (lines, timing_mode) = parse_lrc("[00:01]<00:01>One\n[00:02]\n[00:03]<00:03>Two");
        let track = LyricTrack {
            title: "Test".into(),
            artist: String::new(),
            source: LyricSource::LocalFile,
            duration_gap_ms: 0,
            timing_mode,
            lines,
        };
        assert_eq!(track.active_at(1_500), Some((0, Some(0))));
        assert_eq!(track.active_at(2_500), None);
        assert_eq!(track.active_at(3_500), Some((2, Some(0))));
    }
}
