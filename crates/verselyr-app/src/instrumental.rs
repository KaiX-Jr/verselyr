use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk4::{cairo, pango};
use verselyr_core::model::{LyricLine, LyricTrack, TimingMode};

use crate::lyrics_stage::RenderConfig;
use crate::typography::{create_layout, lerp_rgb, rounded_rect, set_rgb, set_stop};

/// High-level non-vocal playback state detected on the lyric stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstrumentalKind {
    /// Track is starting before the first sung line arrives.
    SongStarting,
    /// Musical break, bridge, or instrumental cue between vocal lines.
    Break,
    /// Trailing instrumental section after the final sung line.
    Outro,
    /// Pure instrumental track or active audio without synced lyrics.
    PureTune,
}

/// Active cue rendered while no vocal line is currently sung.
#[derive(Debug, Clone, PartialEq)]
pub struct InstrumentalCue {
    pub kind: InstrumentalKind,
    pub eyebrow: &'static str,
    pub headline: &'static str,
    pub next_preview: Option<String>,
    pub remaining_ms: Option<u64>,
    pub fade_alpha: f64,
}

const INTRO_PHRASES: &[&str] = &[
    "Enjoy the beat",
    "Song is starting…",
    "Feel the opening groove",
    "Dialing into the rhythm",
    "Sit back — vocals incoming",
    "Instruments opening the floor",
    "Turn it up — track just dropped",
    "Catching the first wave",
    "Bass warming up the room",
    "Hold tight — verse drops soon",
    "Sound check — right on beat",
    "Let the intro build",
];

const BREAK_PHRASES: &[&str] = &[
    "Enjoy the beat",
    "Only the music talking right now",
    "Let the melody breathe",
    "Pure instrumental break",
    "Float with the tune",
    "Instruments on center stage",
    "Stay inside the groove",
    "No words needed right here",
    "Ride out the solo",
    "Basslines taking the spotlight",
    "Catch your breath — just vibe",
    "Drifting between verses",
];

const OUTRO_PHRASES: &[&str] = &[
    "Letting the final beat fade",
    "Outro · Soak in the echo",
    "Riding out the closing groove",
    "Just the melody taking it home",
    "Closing notes drifting by",
    "Keep the feeling as it fades",
    "Final bars settling down",
    "Ending on a pure instrumental note",
];

const PURE_TUNE_PHRASES: &[&str] = &[
    "Enjoy the beat — pure instrumental",
    "Only tune, zero vocals — sit back",
    "All rhythm, all atmosphere",
    "Listening to the instruments talk",
    "Synthesizers & percussion in charge",
    "Let the frequencies speak",
    "Deep in the pocket · Audio mode",
    "No lyrics required for this track",
    "Live waveform · Pure sound",
    "Track is playing — stay locked in",
    "Lost in the melody & beat",
    "Stereo glow · Instruments only",
];

fn session_seed() -> u64 {
    static SEED: OnceLock<u64> = OnceLock::new();
    *SEED.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| u64::from(d.subsec_nanos()) ^ (d.as_secs().wrapping_mul(0x9E37_79B9_7F4A_7C15)))
            .unwrap_or(0xA5A5_5A5A)
    })
}

fn fnv1a(parts: &[&str], slot: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ session_seed();
    for s in parts {
        for &b in s.as_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h ^= slot.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^ (h >> 33)
}

fn pick_phrase(pool: &'static [&'static str], title: &str, artist: &str, slot: u64) -> &'static str {
    let idx = (fnv1a(&[title, artist], slot) as usize) % pool.len();
    pool[idx]
}

fn is_instrumental_marker(line: &LyricLine) -> bool {
    if line.words.is_empty() {
        return true;
    }
    let raw = line.plain_text();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "[instrumental]"
            | "(instrumental)"
            | "instrumental"
            | "[interlude]"
            | "(interlude)"
            | "[intro]"
            | "(intro)"
            | "[outro]"
            | "(outro)"
            | "[music]"
            | "(music)"
            | "♪"
            | "♫"
            | "~"
            | "..."
            | "•••"
    ) {
        return true;
    }
    !trimmed.chars().any(char::is_alphanumeric)
}

fn clean_preview_words(line: &LyricLine) -> Option<String> {
    if is_instrumental_marker(line) {
        return None;
    }
    let text = line.plain_text();
    let snippet: Vec<&str> = text.split_whitespace().take(6).collect();
    if snippet.is_empty() {
        return None;
    }
    let joined = snippet.join(" ");
    if text.split_whitespace().count() > 6 {
        Some(format!("{joined}…"))
    } else {
        Some(joined)
    }
}

fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    if edge1 <= edge0 {
        return 1.0;
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Detects whether playback is in an intro, instrumental break, outro, or pure-tune track.
pub fn detect_non_vocal_state(
    track: Option<&LyricTrack>,
    position_ms: u64,
    cfg: &RenderConfig,
) -> Option<InstrumentalCue> {
    let title = cfg.track_title.as_str();
    let artist = cfg.track_artist.as_str();
    let slow_slot = position_ms / 13_000;

    let Some(track) = track else {
        let kind = if cfg.fetching {
            InstrumentalKind::SongStarting
        } else {
            InstrumentalKind::PureTune
        };
        let (eyebrow, pool) = match kind {
            InstrumentalKind::SongStarting => ("SONG STARTING · TUNING STAGE", INTRO_PHRASES),
            _ => ("AUDIO ONLY · PURE TUNE", PURE_TUNE_PHRASES),
        };
        return Some(InstrumentalCue {
            kind,
            eyebrow,
            headline: pick_phrase(pool, title, artist, slow_slot),
            next_preview: None,
            remaining_ms: None,
            fade_alpha: 1.0,
        });
    };

    let t_title = if track.title.is_empty() { title } else { &track.title };
    let t_artist = if track.artist.is_empty() { artist } else { &track.artist };

    if track.lines.is_empty() || track.timing_mode == TimingMode::Instrumental {
        return Some(InstrumentalCue {
            kind: InstrumentalKind::PureTune,
            eyebrow: "AUDIO ONLY · PURE TUNE",
            headline: pick_phrase(PURE_TUNE_PHRASES, t_title, t_artist, slow_slot),
            next_preview: None,
            remaining_ms: None,
            fade_alpha: 1.0,
        });
    }

    let first = &track.lines[0];
    if position_ms < first.start_ms {
        if first.start_ms < 500 {
            return None;
        }
        let rem = first.start_ms.saturating_sub(position_ms);
        let fade_out = smoothstep(0.0, 420.0, rem as f64);
        let fade_in = smoothstep(0.0, 320.0, position_ms as f64);
        return Some(InstrumentalCue {
            kind: InstrumentalKind::SongStarting,
            eyebrow: "SONG STARTING · BEAT SYNC",
            headline: pick_phrase(INTRO_PHRASES, t_title, t_artist, slow_slot),
            next_preview: clean_preview_words(first),
            remaining_ms: Some(rem),
            fade_alpha: (fade_in * fade_out).max(0.05),
        });
    }

    let line_idx = track
        .lines
        .iter()
        .enumerate()
        .rfind(|(_, l)| position_ms >= l.start_ms)
        .map(|(i, _)| i)?;
    let line = &track.lines[line_idx];

    if is_instrumental_marker(line) {
        let next = track.lines.get(line_idx + 1);
        let rem = next.map(|n| n.start_ms.saturating_sub(position_ms));
        let fade_out = rem.map_or(1.0, |r| smoothstep(180.0, 620.0, r as f64));
        return Some(InstrumentalCue {
            kind: InstrumentalKind::Break,
            eyebrow: "INSTRUMENTAL · ONLY TUNE",
            headline: pick_phrase(BREAK_PHRASES, t_title, t_artist, 100 + line_idx as u64 + slow_slot),
            next_preview: next.and_then(clean_preview_words),
            remaining_ms: rem,
            fade_alpha: fade_out.max(0.08),
        });
    }

    if let Some(next) = track.lines.get(line_idx + 1) {
        let gap = next.start_ms.saturating_sub(line.end_ms);
        if gap >= 3_800 && position_ms >= line.end_ms + 1_300 && position_ms + 380 < next.start_ms {
            let since_gap = position_ms.saturating_sub(line.end_ms + 1_300) as f64;
            let until_next = next.start_ms.saturating_sub(position_ms);
            let fade_in = smoothstep(0.0, 500.0, since_gap);
            let fade_out = smoothstep(380.0, 900.0, until_next as f64);
            return Some(InstrumentalCue {
                kind: InstrumentalKind::Break,
                eyebrow: "INSTRUMENTAL BREAK · NO VOCALS",
                headline: pick_phrase(
                    BREAK_PHRASES,
                    t_title,
                    t_artist,
                    200 + line_idx as u64,
                ),
                next_preview: clean_preview_words(next),
                remaining_ms: Some(until_next),
                fade_alpha: (fade_in * fade_out).max(0.05),
            });
        }
        return None;
    }

    if position_ms >= line.end_ms + 2_400 {
        let since = position_ms.saturating_sub(line.end_ms + 2_400) as f64;
        let fade_in = smoothstep(0.0, 650.0, since);
        return Some(InstrumentalCue {
            kind: InstrumentalKind::Outro,
            eyebrow: "OUTRO · TUNE FADE",
            headline: pick_phrase(OUTRO_PHRASES, t_title, t_artist, 500 + slow_slot),
            next_preview: None,
            remaining_ms: None,
            fade_alpha: fade_in.max(0.08),
        });
    }

    None
}

/// Renders an audio-reactive equalizer & acoustic ring canvas with randomized vibe copy
/// whenever a track is starting or playing an instrumental section without vocals.
pub fn draw_instrumental(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    cue: &InstrumentalCue,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let alpha = cue.fade_alpha.clamp(0.0, 1.0);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let scale_dim = w.min(h);
    let t = if cfg.reduced_motion || !cfg.playing {
        0.0
    } else {
        position_ms as f64 / 1000.0
    };
    let live_energy = (cfg.audio_level * 0.5 + cfg.bass_level * 0.35 + cfg.beat_level * 0.35).clamp(0.0, 1.4);

    // 1. Soft center radial glow & concentric acoustic rings
    let glow_r = scale_dim * (0.34 + 0.08 * live_energy);
    let rad = cairo::RadialGradient::new(cx, cy - h * 0.03, 0.0, cx, cy - h * 0.03, glow_r);
    set_stop(&rad, 0.0, cfg.palette.highlight, (0.20 + live_energy * 0.14) * alpha);
    set_stop(&rad, 0.55, cfg.palette.secondary, (0.08 + cfg.mid_level * 0.06) * alpha);
    set_stop(&rad, 1.0, cfg.palette.highlight, 0.0);
    let _ = cr.set_source(&rad);
    let _ = cr.paint();

    let ring_count = if cfg.reduced_motion { 2 } else { 3 };
    for ring_i in 0..ring_count {
        let phase = if cfg.reduced_motion {
            ring_i as f64 * 0.32
        } else {
            ((t * 0.42) + (ring_i as f64 / ring_count as f64)).fract()
        };
        let radius = scale_dim * (0.14 + phase * 0.28 + cfg.beat_level * 0.025);
        let ring_alpha = (1.0 - phase) * (0.16 + cfg.bass_level * 0.18) * alpha;
        let col = lerp_rgb(cfg.palette.secondary, cfg.palette.highlight, phase);
        set_rgb(cr, col, ring_alpha);
        cr.set_line_width(1.2);
        cr.arc(cx, cy - h * 0.04, radius, 0.0, TAU);
        let _ = cr.stroke();
    }

    // 2. Symmetric 28-bar multi-band spectrum above headline
    let bars = 28usize;
    let bar_w = (w * 0.0085).clamp(4.0, 8.0);
    let bar_gap = (w * 0.009).clamp(4.0, 9.0);
    let total_bar_w = bars as f64 * bar_w + (bars.saturating_sub(1) as f64) * bar_gap;
    let start_x = cx - total_bar_w * 0.5;
    let eq_base_y = cy - (h * 0.11).clamp(38.0, 82.0);
    let max_bar_h = (h * 0.11).clamp(32.0, 74.0);

    for i in 0..bars {
        let dist_center = ((i as f64 + 0.5) / bars as f64 - 0.5).abs() * 2.0; // 0 center .. 1 edge
        let band_energy = if dist_center < 0.35 {
            cfg.bass_level * 0.72 + cfg.beat_level * 0.42
        } else if dist_center < 0.72 {
            cfg.mid_level * 0.78 + cfg.audio_level * 0.30
        } else {
            cfg.treble_level * 0.85 + cfg.mid_level * 0.22
        };

        let harmonic = if cfg.reduced_motion || !cfg.playing {
            0.35 + 0.25 * (1.0 - dist_center)
        } else {
            let fi = i as f64;
            let wave1 = (t * 2.9 + fi * 0.42).sin() * 0.5 + 0.5;
            let wave2 = (t * 4.7 - fi * 0.27).cos() * 0.5 + 0.5;
            (wave1 * 0.62 + wave2 * 0.38) * (1.0 - dist_center * 0.48)
        };
        let norm_h = (0.14 + harmonic * 0.46 + band_energy * 0.62).clamp(0.10, 1.0);
        let bh = max_bar_h * norm_h;
        let bx = start_x + i as f64 * (bar_w + bar_gap);
        let by = eq_base_y - bh * 0.5;
        let col = lerp_rgb(cfg.palette.highlight, cfg.palette.secondary, dist_center);
        set_rgb(cr, col, (0.42 + norm_h * 0.50) * alpha);
        rounded_rect(cr, bx, by, bar_w, bh, bar_w * 0.5);
        let _ = cr.fill();
    }

    // 3. Top eyebrow + track context
    let eyebrow_txt = if cfg.track_title.is_empty() {
        cue.eyebrow.to_string()
    } else if cfg.track_artist.is_empty() {
        format!("{} · {}", cue.eyebrow, cfg.track_title.to_uppercase())
    } else {
        format!(
            "{} · {} — {}",
            cue.eyebrow,
            cfg.track_title.to_uppercase(),
            cfg.track_artist.to_uppercase()
        )
    };
    let eb_pt = (scale_dim * 0.020).clamp(10.5, 14.5) * cfg.text_scale.clamp(0.8, 1.25);
    let eb_layout = create_layout(cr, cfg.font, eb_pt, pango::Weight::Bold, false);
    eb_layout.set_width((w * 0.80 * f64::from(pango::SCALE)) as i32);
    eb_layout.set_alignment(pango::Alignment::Center);
    eb_layout.set_ellipsize(pango::EllipsizeMode::End);
    eb_layout.set_text(&eyebrow_txt);
    let (_, eb_h) = eb_layout.pixel_size();
    let eb_y = eq_base_y + max_bar_h * 0.5 + (h * 0.032).clamp(14.0, 26.0);
    set_rgb(cr, cfg.palette.highlight, 0.88 * alpha);
    cr.move_to(w * 0.10, eb_y);
    pangocairo::functions::show_layout(cr, &eb_layout);

    // 4. Hero randomized vibe headline
    let hero_pt = ((scale_dim * 0.068).clamp(24.0, 52.0) * cfg.text_scale).clamp(20.0, 74.0);
    let hero_layout = create_layout(cr, cfg.font, hero_pt, pango::Weight::Bold, false);
    hero_layout.set_width((w * 0.80 * f64::from(pango::SCALE)) as i32);
    hero_layout.set_alignment(pango::Alignment::Center);
    hero_layout.set_wrap(pango::WrapMode::WordChar);
    hero_layout.set_text(cue.headline);
    let (_, hero_h) = hero_layout.pixel_size();
    let hero_y = eb_y + f64::from(eb_h) + (h * 0.020).clamp(10.0, 18.0);

    // Soft glow under hero headline
    set_rgb(cr, cfg.palette.highlight, (0.16 + cfg.beat_level * 0.14) * alpha);
    cr.move_to(w * 0.10, hero_y + 1.5);
    pangocairo::functions::show_layout(cr, &hero_layout);

    set_rgb(cr, cfg.palette.text, 0.96 * alpha);
    cr.move_to(w * 0.10, hero_y);
    pangocairo::functions::show_layout(cr, &hero_layout);

    // 5. Up-next vocal countdown OR gentle ambient wave below hero
    let footer_y = hero_y + f64::from(hero_h) + (h * 0.036).clamp(16.0, 28.0);
    if let Some(rem) = cue.remaining_ms {
        let secs = ((rem + 500) / 1000).max(1);
        let hint = match &cue.next_preview {
            Some(line) => format!("Vocals in {secs}s · “{line}”"),
            None => format!("Vocals in {secs}s"),
        };
        let hint_pt = (scale_dim * 0.023).clamp(12.0, 16.5) * cfg.text_scale.clamp(0.85, 1.2);
        let hl = create_layout(cr, cfg.font, hint_pt, pango::Weight::Medium, false);
        hl.set_width((w * 0.72 * f64::from(pango::SCALE)) as i32);
        hl.set_alignment(pango::Alignment::Center);
        hl.set_ellipsize(pango::EllipsizeMode::End);
        hl.set_text(&hint);
        let (hw, hh) = hl.pixel_size();
        let pill_w = (f64::from(hw) + 28.0).min(w * 0.82);
        let pill_h = f64::from(hh) + 14.0;
        let px = cx - pill_w * 0.5;
        rounded_rect(cr, px, footer_y, pill_w, pill_h, pill_h * 0.5);
        set_rgb(cr, cfg.palette.secondary, 0.12 * alpha);
        let _ = cr.fill_preserve();
        set_rgb(cr, cfg.palette.highlight, 0.28 * alpha);
        cr.set_line_width(1.0);
        let _ = cr.stroke();

        set_rgb(cr, cfg.palette.secondary, 0.90 * alpha);
        cr.move_to(w * 0.14, footer_y + 7.0);
        pangocairo::functions::show_layout(cr, &hl);
    } else {
        // Flowing baseline ribbon when in pure tune / outro mode
        let wave_w = (w * 0.42).clamp(220.0, 480.0);
        let x0 = cx - wave_w * 0.5;
        let wy = footer_y + 12.0;
        cr.set_line_width(1.6);
        let steps = 48usize;
        for s in 0..=steps {
            let u = s as f64 / steps as f64;
            let env = (u * PI).sin();
            let amp = (5.0 + live_energy * 11.0) * env;
            let y_off = if cfg.reduced_motion {
                0.0
            } else {
                (u * 10.0 - t * 3.6).sin() * amp
            };
            let px = x0 + u * wave_w;
            if s == 0 {
                cr.move_to(px, wy + y_off);
            } else {
                cr.line_to(px, wy + y_off);
            }
        }
        set_rgb(cr, cfg.palette.highlight, 0.55 * alpha);
        let _ = cr.stroke();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styles::{LyricFont, LyricStyle};
    use verselyr_core::model::{LyricPalette, LyricSource, LyricWord};

    fn make_cfg() -> RenderConfig {
        RenderConfig {
            style: LyricStyle::DepthFocus,
            font: LyricFont::SfPro,
            text_scale: 1.0,
            palette: LyricPalette::default(),
            audio_level: 0.4,
            bass_level: 0.55,
            mid_level: 0.45,
            treble_level: 0.35,
            beat_level: 0.6,
            reduced_motion: false,
            playing: true,
            fetching: false,
            track_title: "Midnight Signals".into(),
            track_artist: "Nova".into(),
        }
    }

    fn make_word(text: &str, start_ms: u64, end_ms: u64) -> LyricWord {
        LyricWord {
            text: text.into(),
            start_ms,
            end_ms,
            is_whitespace: text.trim().is_empty(),
            icon_emoji: None,
            icon_nerd: None,
        }
    }

    #[test]
    fn intro_break_and_outro_cues_detect_cleanly() {
        let cfg = make_cfg();
        let track = LyricTrack {
            title: "Midnight Signals".into(),
            artist: "Nova".into(),
            source: LyricSource::Demo,
            timing_mode: TimingMode::WordLevel,
            duration_gap_ms: 0,
            lines: vec![
                LyricLine {
                    start_ms: 8_000,
                    end_ms: 10_000,
                    words: vec![make_word("First ", 8_000, 9_000), make_word("verse", 9_000, 10_000)],
                },
                LyricLine {
                    start_ms: 18_000,
                    end_ms: 20_000,
                    words: vec![make_word("Second ", 18_000, 19_000), make_word("verse", 19_000, 20_000)],
                },
            ],
        };

        let intro = detect_non_vocal_state(Some(&track), 2_000, &cfg).expect("intro cue");
        assert_eq!(intro.kind, InstrumentalKind::SongStarting);
        assert_eq!(intro.next_preview.as_deref(), Some("First verse"));

        assert!(detect_non_vocal_state(Some(&track), 9_000, &cfg).is_none());

        let mid = detect_non_vocal_state(Some(&track), 14_000, &cfg).expect("break cue");
        assert_eq!(mid.kind, InstrumentalKind::Break);
        assert_eq!(mid.next_preview.as_deref(), Some("Second verse"));

        let outro = detect_non_vocal_state(Some(&track), 24_000, &cfg).expect("outro cue");
        assert_eq!(outro.kind, InstrumentalKind::Outro);

        let pure = detect_non_vocal_state(None, 5_000, &cfg).expect("pure tune cue");
        assert_eq!(pure.kind, InstrumentalKind::PureTune);
    }

    #[test]
    fn instrumental_renders_pixels_cleanly() {
        let cfg = make_cfg();
        let cue = detect_non_vocal_state(None, 3_500, &cfg).unwrap();
        let mut surf = cairo::ImageSurface::create(cairo::Format::ARgb32, 640, 360).unwrap();
        {
            let cr = cairo::Context::new(&surf).unwrap();
            draw_instrumental(&cr, 640.0, 360.0, &cue, 3_500, &cfg);
        }
        surf.flush();
        let data = surf.data().unwrap();
        let lit = data.chunks_exact(4).filter(|px| px[0] > 20 || px[1] > 20 || px[2] > 20).count();
        assert!(lit > 120, "Expected instrumental canvas pixels ({lit})");
    }
}
