use std::f64::consts::{PI, TAU};

use gtk4::{cairo, pango};
use verselyr_core::model::{LyricLine, LyricTrack, LyricWord, RgbColor};

use crate::lyrics_stage::{non_space_tokens, word_progress, RenderConfig};
use crate::styles::{LyricFont, LyricStyle};
use crate::typography::{create_layout, ease_out_cubic, lerp_rgb, rounded_rect, set_rgb, spring_bump};

struct MeasuredWord<'a> {
    wi: usize,
    word: &'a LyricWord,
    label: String,
    w: f64,
    h: f64,
}

fn measure_tokens<'a>(
    cr: &cairo::Context,
    line: &'a LyricLine,
    font: LyricFont,
    pt: f64,
    weight: pango::Weight,
    uppercase: bool,
) -> Vec<MeasuredWord<'a>> {
    non_space_tokens(line)
        .into_iter()
        .map(|(wi, word)| {
            let trimmed = word.text.trim();
            let label = if uppercase {
                trimmed.to_uppercase()
            } else {
                trimmed.to_string()
            };
            let l = create_layout(cr, font, pt, weight, false);
            l.set_text(&label);
            let (lw, lh) = l.pixel_size();
            MeasuredWord {
                wi,
                word,
                label,
                w: f64::from(lw),
                h: f64::from(lh),
            }
        })
        .collect()
}

fn wrap_indices(items: &[MeasuredWord<'_>], gap: f64, max_w: f64) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut rw = 0.0;
    for (i, it) in items.iter().enumerate() {
        let need = if rows.last().unwrap().is_empty() {
            it.w
        } else {
            gap + it.w
        };
        if !rows.last().unwrap().is_empty() && rw + need > max_w {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += if rows.last().unwrap().is_empty() {
            it.w
        } else {
            gap + it.w
        };
        rows.last_mut().unwrap().push(i);
    }
    rows
}

fn fallback_band(cfg_val: f64, position_ms: u64, phase: f64) -> f64 {
    if cfg_val > 0.02 {
        return cfg_val.clamp(0.0, 1.0);
    }
    let t = position_ms as f64 * 0.0042 + phase;
    (0.28 + 0.22 * t.sin().abs() + 0.12 * (t * 1.9).cos().abs()).clamp(0.0, 1.0)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_extended_style(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) -> bool {
    match cfg.style {
        LyricStyle::SpotlightReveal => {
            draw_spotlight_reveal(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::DuetSplit => {
            draw_duet_split(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::MarqueeTape => {
            draw_marquee_tape(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::SplitBoard => {
            draw_split_board(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::WaveBaseline => {
            draw_wave_baseline(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::EchoTrail => {
            draw_echo_trail(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::AudioStagger => {
            draw_audio_stagger(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::TerminalStream => {
            draw_terminal_stream(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::PianoRoll => {
            draw_piano_roll(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::OrbitalRing => {
            draw_orbital_ring(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::NotificationStack => {
            draw_notification_stack(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        _ => return false,
    }
    true
}

pub fn draw_extended_tile(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    style: LyricStyle,
    font: LyricFont,
) -> bool {
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.90);
    match style {
        LyricStyle::SpotlightReveal => {
            let grad = cairo::RadialGradient::new(w * 0.56, h * 0.48, 2.0, w * 0.56, h * 0.48, w * 0.34);
            grad.add_color_stop_rgba(0.0, 1.0, 0.92, 0.65, 0.85);
            grad.add_color_stop_rgba(1.0, 1.0, 0.92, 0.65, 0.0);
            let _ = cr.set_source(&grad);
            let _ = cr.paint();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.94);
            let l = create_layout(cr, font, (h * 0.22).clamp(11.0, 17.0), pango::Weight::Bold, false);
            l.set_text("BEAM");
            let (tw, th) = l.pixel_size();
            cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
        LyricStyle::DuetSplit => {
            cr.set_line_width(1.2);
            cr.move_to(w * 0.16, h * 0.5);
            cr.line_to(w * 0.84, h * 0.5);
            let _ = cr.stroke();
            rounded_rect(cr, w * 0.18, h * 0.25, w * 0.36, h * 0.14, 4.0);
            let _ = cr.fill();
            rounded_rect(cr, w * 0.46, h * 0.61, w * 0.36, h * 0.14, 4.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.50);
            let _ = cr.fill();
        }
        LyricStyle::MarqueeTape => {
            for (y, alpha) in [(h * 0.28, 0.26), (h * 0.50, 0.88), (h * 0.72, 0.26)] {
                cr.set_source_rgba(1.0, 1.0, 1.0, alpha);
                rounded_rect(cr, w * 0.12, y - 5.0, w * 0.76, 10.0, 3.0);
                let _ = cr.fill();
            }
        }
        LyricStyle::SplitBoard => {
            for (i, sx) in [0.16, 0.40, 0.64].iter().enumerate() {
                rounded_rect(cr, w * sx, h * 0.30, w * 0.20, h * 0.40, 4.0);
                if i == 1 {
                    cr.set_source_rgba(1.0, 1.0, 1.0, 0.94);
                } else {
                    cr.set_source_rgba(1.0, 1.0, 1.0, 0.28);
                }
                let _ = cr.fill();
            }
        }
        LyricStyle::WaveBaseline => {
            cr.set_line_width(2.0);
            for step in 0..=24 {
                let t = step as f64 / 24.0;
                let px = w * (0.12 + 0.76 * t);
                let py = h * 0.54 + (t * TAU * 1.4).sin() * h * 0.14;
                if step == 0 {
                    cr.move_to(px, py);
                } else {
                    cr.line_to(px, py);
                }
            }
            let _ = cr.stroke();
        }
        LyricStyle::EchoTrail => {
            let l = create_layout(cr, font, (h * 0.22).clamp(11.0, 17.0), pango::Weight::Bold, false);
            l.set_text("ECHO");
            let (tw, th) = l.pixel_size();
            for (k, a) in [(2.0, 0.20), (1.0, 0.45), (0.0, 0.96)] {
                cr.set_source_rgba(1.0, 1.0, 1.0, a);
                cr.move_to((w - f64::from(tw)) * 0.5 + k * 5.0, (h - f64::from(th)) * 0.5 - k * 4.0);
                pangocairo::functions::show_layout(cr, &l);
            }
        }
        LyricStyle::AudioStagger => {
            for (i, ratio) in [0.45, 0.85, 0.62, 0.95, 0.52].iter().enumerate() {
                let bh = h * 0.48 * ratio;
                rounded_rect(cr, w * (0.20 + i as f64 * 0.13), h * 0.76 - bh, w * 0.08, bh, 3.0);
                let _ = cr.fill();
            }
        }
        LyricStyle::TerminalStream => {
            rounded_rect(cr, w * 0.14, h * 0.22, w * 0.72, h * 0.56, 6.0);
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.50);
            let _ = cr.fill();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.90);
            let l = create_layout(cr, LyricFont::SfPro, (h * 0.18).clamp(9.0, 14.0), pango::Weight::Bold, false);
            l.set_text("$ sing_");
            let (tw, th) = l.pixel_size();
            cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
        LyricStyle::PianoRoll => {
            cr.set_line_width(1.6);
            cr.move_to(w * 0.5, h * 0.18);
            cr.line_to(w * 0.5, h * 0.82);
            let _ = cr.stroke();
            rounded_rect(cr, w * 0.16, h * 0.30, w * 0.26, h * 0.14, 4.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.45);
            let _ = cr.fill();
            rounded_rect(cr, w * 0.44, h * 0.48, w * 0.32, h * 0.14, 4.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.96);
            let _ = cr.fill();
            rounded_rect(cr, w * 0.58, h * 0.66, w * 0.24, h * 0.14, 4.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.45);
            let _ = cr.fill();
        }
        LyricStyle::OrbitalRing => {
            cr.set_line_width(1.4);
            cr.arc(w * 0.5, h * 0.5, h * 0.30, 0.0, TAU);
            let _ = cr.stroke();
            cr.arc(w * 0.5, h * 0.20, 4.0, 0.0, TAU);
            let _ = cr.fill();
        }
        LyricStyle::NotificationStack => {
            rounded_rect(cr, w * 0.16, h * 0.22, w * 0.68, h * 0.22, 6.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.38);
            let _ = cr.fill();
            rounded_rect(cr, w * 0.16, h * 0.50, w * 0.68, h * 0.26, 6.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.92);
            let _ = cr.fill();
        }
        _ => return false,
    }
    true
}

/// Spotlight Beam: Etched stanza revealed inside a smooth radial spotlight tracking each word.
#[allow(clippy::too_many_arguments)]
fn draw_spotlight_reveal(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = ((w.min(h) * 0.062).clamp(22.0, 48.0) * cfg.text_scale).min(72.0);
    let max_w = w * 0.78;
    let gap = pt * 0.28;

    // Context neighbor lines subtly etched above and below
    for (offset, y_ratio) in [(-1_isize, 0.29), (1_isize, 0.74)] {
        let Some(idx) = line_idx.checked_add_signed(offset) else {
            continue;
        };
        let Some(ctx_line) = track.lines.get(idx) else {
            continue;
        };
        let l = create_layout(cr, cfg.font, pt * 0.56, pango::Weight::Medium, false);
        l.set_width((max_w * f64::from(pango::SCALE)) as i32);
        l.set_alignment(pango::Alignment::Center);
        l.set_wrap(pango::WrapMode::WordChar);
        l.set_text(&ctx_line.plain_text());
        let (_, lh) = l.pixel_size();
        set_rgb(cr, cfg.palette.secondary, 0.20);
        cr.move_to((w - max_w) * 0.5, h * y_ratio - f64::from(lh) * 0.5);
        pangocairo::functions::show_layout(cr, &l);
    }

    let line = &track.lines[line_idx];
    let items = measure_tokens(cr, line, cfg.font, pt, pango::Weight::Bold, false);
    if items.is_empty() {
        return;
    }
    let rows = wrap_indices(&items, gap, max_w);
    let row_h = pt * 1.38;
    let start_y = h * 0.52 - (rows.len() as f64 * row_h) * 0.5;

    let mut positions = vec![(0.0_f64, 0.0_f64); items.len()];
    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|&i| items[i].w).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64;
        let mut x = (w - total_w) * 0.5;
        let ry = start_y + (ri as f64 + 0.5) * row_h;
        for &i in row {
            positions[i] = (x + items[i].w * 0.5, ry);
            x += items[i].w + gap;
        }
    }

    let (beam_x, beam_y) = if let Some(wi) = word_idx {
        if let Some(pos_idx) = items.iter().position(|it| it.wi == wi) {
            let p0 = positions[pos_idx];
            let p1 = positions.get(pos_idx + 1).copied().unwrap_or(p0);
            let prog = word_progress(items[pos_idx].word, position_ms);
            (p0.0 + (p1.0 - p0.0) * prog * 0.45, p0.1 + (p1.1 - p0.1) * prog * 0.45)
        } else {
            (w * 0.5, h * 0.52)
        }
    } else {
        (w * 0.5, h * 0.52)
    };

    let cone_r = (pt * 3.8).clamp(120.0, w * 0.36);
    let cone = cairo::RadialGradient::new(beam_x, beam_y, pt * 0.25, beam_x, beam_y, cone_r);
    cone.add_color_stop_rgba(
        0.0,
        f64::from(cfg.palette.highlight.r) / 255.0,
        f64::from(cfg.palette.highlight.g) / 255.0,
        f64::from(cfg.palette.highlight.b) / 255.0,
        0.26,
    );
    cone.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
    let _ = cr.set_source(&cone);
    cr.arc(beam_x, beam_y, cone_r, 0.0, TAU);
    let _ = cr.fill();

    for (i, it) in items.iter().enumerate() {
        let (px, py) = positions[i];
        let dx = px - beam_x;
        let dy = py - beam_y;
        let prox = (-(dx * dx + dy * dy) / (2.0 * (cone_r * 0.46).powi(2))).exp();
        let active = word_idx == Some(it.wi);
        let alpha = (0.20 + 0.80 * prox).max(if active { 1.0 } else { 0.0 });
        let col = if active {
            lerp_rgb(cfg.palette.text, cfg.palette.highlight, 0.78)
        } else {
            lerp_rgb(cfg.palette.secondary, cfg.palette.text, prox)
        };
        let scale = if active { 1.07 } else { 1.0 + 0.02 * prox };

        let _ = cr.save();
        cr.translate(px, py);
        cr.scale(scale, scale);
        set_rgb(cr, col, alpha);
        let l = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
        l.set_text(&it.label);
        cr.move_to(-it.w * 0.5, -it.h * 0.5);
        pangocairo::functions::show_layout(cr, &l);
        let _ = cr.restore();
    }
}

/// Duet Split: Flush-left / flush-right alternating phrases split across a thin hairline rule.
#[allow(clippy::too_many_arguments)]
fn draw_duet_split(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let x0 = w * 0.14;
    let x1 = w * 0.86;
    let span = (x1 - x0).max(200.0);
    let cy = h * 0.52;
    let pt = ((w.min(h) * 0.056).clamp(20.0, 44.0) * cfg.text_scale).min(64.0);

    // Center rule + beat diamond
    set_rgb(cr, cfg.palette.secondary, 0.28);
    cr.set_line_width(1.0);
    cr.move_to(x0, cy);
    cr.line_to(x1, cy);
    let _ = cr.stroke();
    let pulse = 4.0 + 5.0 * fallback_band(cfg.beat_level, position_ms, 0.2);
    set_rgb(cr, cfg.palette.highlight, 0.85);
    cr.arc((x0 + x1) * 0.5, cy, pulse * 0.55, 0.0, TAU);
    let _ = cr.fill();

    let pair_base = (line_idx / 2) * 2;
    for slot in 0..2 {
        let Some(line) = track.lines.get(pair_base + slot) else {
            continue;
        };
        let is_cur = pair_base + slot == line_idx;
        let align_right = slot == 1;
        let items = measure_tokens(
            cr,
            line,
            cfg.font,
            if is_cur { pt } else { pt * 0.82 },
            if is_cur { pango::Weight::Bold } else { pango::Weight::Medium },
            false,
        );
        if items.is_empty() {
            continue;
        }
        let gap = pt * 0.26;
        let rows = wrap_indices(&items, gap, span * 0.88);
        let row_h = pt * (if is_cur { 1.34 } else { 1.12 });
        let base_y = if slot == 0 {
            cy - 26.0 - rows.len() as f64 * row_h
        } else {
            cy + 28.0
        };

        for (ri, row) in rows.iter().enumerate() {
            let total_w: f64 = row.iter().map(|&i| items[i].w).sum::<f64>()
                + gap * row.len().saturating_sub(1) as f64;
            let mut rx = if align_right { x1 - total_w } else { x0 };
            let ry = base_y + (ri as f64 + 0.5) * row_h;

            for &i in row {
                let it = &items[i];
                let active = is_cur && word_idx == Some(it.wi);
                let sung = is_cur && word_idx.is_some_and(|aw| it.wi < aw);
                let alpha = if active {
                    1.0
                } else if sung {
                    0.90
                } else if is_cur {
                    0.46
                } else {
                    0.30
                };
                if active {
                    rounded_rect(cr, rx - 8.0, ry - it.h * 0.5 - 4.0, it.w + 16.0, it.h + 8.0, 6.0);
                    set_rgb(cr, cfg.palette.highlight, 0.94);
                    let _ = cr.fill();
                    cr.set_source_rgba(12.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 1.0);
                } else {
                    set_rgb(
                        cr,
                        if is_cur { cfg.palette.text } else { cfg.palette.secondary },
                        alpha,
                    );
                }
                let l = create_layout(
                    cr,
                    cfg.font,
                    if is_cur { pt } else { pt * 0.82 },
                    if is_cur { pango::Weight::Bold } else { pango::Weight::Medium },
                    false,
                );
                l.set_text(&it.label);
                cr.move_to(rx, ry - it.h * 0.5);
                pangocairo::functions::show_layout(cr, &l);
                rx += it.w + gap;
            }
        }
    }
}

/// Marquee Tape: Multi-band horizontal ticker bands moving at foreground & background speeds.
#[allow(clippy::too_many_arguments)]
fn draw_marquee_tape(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let sub_pt = ((w.min(h) * 0.032).clamp(13.0, 22.0) * cfg.text_scale).min(30.0);
    for (offset, y_ratio, dir) in [(-1_isize, 0.31, -1.0), (1_isize, 0.72, 1.0)] {
        let Some(idx) = line_idx.checked_add_signed(offset) else {
            continue;
        };
        let Some(ctx_line) = track.lines.get(idx) else {
            continue;
        };
        let ribbon = format!("{}   •   ", ctx_line.plain_text().to_uppercase());
        let l = create_layout(cr, cfg.font, sub_pt, pango::Weight::Semibold, false);
        l.set_text(&ribbon);
        let (lw, lh) = l.pixel_size();
        let unit = f64::from(lw).max(160.0);
        let shift = ((position_ms as f64 * 0.045 * dir) % unit + unit) % unit;
        set_rgb(cr, cfg.palette.secondary, 0.34);
        let mut x = -shift - unit;
        while x < w + unit {
            cr.move_to(x, h * y_ratio - f64::from(lh) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
            x += unit;
        }
    }

    // Center hero carriage framed by hairline rails
    let cy = h * 0.52;
    let pt = ((w.min(h) * 0.072).clamp(24.0, 58.0) * cfg.text_scale).min(86.0);
    let band_h = pt * 1.45;
    set_rgb(cr, cfg.palette.secondary, 0.25);
    cr.set_line_width(1.0);
    for ry in [cy - band_h * 0.56, cy + band_h * 0.56] {
        cr.move_to(w * 0.06, ry);
        cr.line_to(w * 0.94, ry);
    }
    let _ = cr.stroke();

    let items = measure_tokens(cr, &track.lines[line_idx], cfg.font, pt, pango::Weight::Heavy, true);
    if items.is_empty() {
        return;
    }
    let gap = pt * 0.38;
    let total_w: f64 = items.iter().map(|it| it.w).sum::<f64>()
        + gap * items.len().saturating_sub(1) as f64;
    let focus_center = if let Some(wi) = word_idx {
        let mut cursor = 0.0;
        let mut target = total_w * 0.5;
        for it in &items {
            if it.wi == wi {
                let p = word_progress(it.word, position_ms);
                target = cursor + it.w * (0.35 + 0.30 * p);
                break;
            }
            cursor += it.w + gap;
        }
        target
    } else {
        total_w * 0.5
    };
    let origin_x = if total_w <= w * 0.86 {
        (w - total_w) * 0.5
    } else {
        (w * 0.5 - focus_center).clamp(w * 0.92 - total_w, w * 0.08)
    };

    let mut x = origin_x;
    for it in &items {
        let active = word_idx == Some(it.wi);
        let sung = word_idx.is_some_and(|aw| it.wi < aw);
        if active {
            rounded_rect(cr, x - 12.0, cy - it.h * 0.5 - 6.0, it.w + 24.0, it.h + 12.0, 7.0);
            set_rgb(cr, cfg.palette.highlight, 0.96);
            let _ = cr.fill();
            cr.set_source_rgba(10.0 / 255.0, 10.0 / 255.0, 14.0 / 255.0, 1.0);
        } else {
            set_rgb(
                cr,
                if sung { cfg.palette.text } else { cfg.palette.secondary },
                if sung { 0.90 } else { 0.42 },
            );
        }
        let l = create_layout(cr, cfg.font, pt, pango::Weight::Heavy, false);
        l.set_text(&it.label);
        cr.move_to(x, cy - it.h * 0.5);
        pangocairo::functions::show_layout(cr, &l);
        x += it.w + gap;
    }
}

/// Split Flap: Mechanical condensed uppercase tiles flipping onto the active word.
#[allow(clippy::too_many_arguments)]
fn draw_split_board(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = ((w.min(h) * 0.052).clamp(18.0, 42.0) * cfg.text_scale).min(60.0);
    let pad_x = pt * 0.44;
    let pad_y = pt * 0.24;
    let gap = pt * 0.34;
    let items = measure_tokens(cr, &track.lines[line_idx], cfg.font, pt, pango::Weight::Bold, true);
    if items.is_empty() {
        return;
    }
    let tile_widths: Vec<f64> = items.iter().map(|it| it.w + pad_x * 2.0).collect();
    let max_w = w * 0.86;
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut rw = 0.0;
    for (i, &tw) in tile_widths.iter().enumerate() {
        let need = if rows.last().unwrap().is_empty() { tw } else { gap + tw };
        if !rows.last().unwrap().is_empty() && rw + need > max_w {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += if rows.last().unwrap().is_empty() { tw } else { gap + tw };
        rows.last_mut().unwrap().push(i);
    }

    let tile_h = items[0].h + pad_y * 2.0;
    let row_step = tile_h + pt * 0.38;
    let start_y = h * 0.52 - (rows.len() as f64 * row_step - pt * 0.38) * 0.5;

    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|&i| tile_widths[i]).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64;
        let mut x = (w - total_w) * 0.5;
        let ry = start_y + ri as f64 * row_step;

        for &i in row {
            let it = &items[i];
            let tw = tile_widths[i];
            let active = word_idx == Some(it.wi);
            let sung = word_idx.is_some_and(|aw| it.wi < aw);
            let age = position_ms.saturating_sub(it.word.start_ms) as f64;
            let flip = if active {
                0.28 + 0.72 * ease_out_cubic((age / 145.0).clamp(0.0, 1.0))
            } else {
                1.0
            };

            let _ = cr.save();
            cr.translate(x + tw * 0.5, ry + tile_h * 0.5);
            cr.scale(1.0, flip);

            rounded_rect(cr, -tw * 0.5, -tile_h * 0.5, tw, tile_h, 7.0);
            if active {
                set_rgb(cr, cfg.palette.highlight, 0.96);
            } else if sung {
                cr.set_source_rgba(24.0 / 255.0, 24.0 / 255.0, 30.0 / 255.0, 0.92);
            } else {
                cr.set_source_rgba(14.0 / 255.0, 14.0 / 255.0, 18.0 / 255.0, 0.78);
            }
            let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, if active { 0.45 } else { 0.14 });
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            if active {
                cr.set_source_rgba(10.0 / 255.0, 10.0 / 255.0, 14.0 / 255.0, 1.0);
            } else {
                set_rgb(
                    cr,
                    if sung { cfg.palette.text } else { cfg.palette.secondary },
                    if sung { 0.95 } else { 0.52 },
                );
            }
            let l = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
            l.set_text(&it.label);
            cr.move_to(-it.w * 0.5, -it.h * 0.5);
            pangocairo::functions::show_layout(cr, &l);

            // Split-flap horizontal mechanical hinge seam
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.42);
            cr.set_line_width(1.2);
            cr.move_to(-tw * 0.48, 0.0);
            cr.line_to(tw * 0.48, 0.0);
            let _ = cr.stroke();
            let _ = cr.restore();

            x += tw + gap;
        }
    }
}

/// Wave Baseline: Multi-band oscilloscope ribbon with words pinned along its crest.
#[allow(clippy::too_many_arguments)]
fn draw_wave_baseline(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let bass = fallback_band(cfg.bass_level, position_ms, 0.0);
    let mid = fallback_band(cfg.mid_level, position_ms, 1.3);
    let t = position_ms as f64 * 0.0028;
    let x0 = w * 0.10;
    let x1 = w * 0.90;
    let span = (x1 - x0).max(200.0);
    let cy = h * 0.56;
    let amp = h * (0.042 + 0.075 * (bass * 0.65 + mid * 0.35));

    let wave_y = |u: f64| -> f64 {
        let env = (u * PI).sin().powf(0.75);
        cy + amp * env * ((u * 5.2 + t).sin() * 0.65 + (u * 10.5 - t * 1.45).cos() * 0.35)
    };

    // Draw glow underlay + crisp oscilloscope stroke
    for (lw, col, alpha) in [(6.0, cfg.palette.highlight, 0.22), (2.2, cfg.palette.highlight, 0.92)] {
        set_rgb(cr, col, alpha);
        cr.set_line_width(lw);
        for s in 0..=64 {
            let u = s as f64 / 64.0;
            let px = x0 + u * span;
            let py = wave_y(u);
            if s == 0 {
                cr.move_to(px, py);
            } else {
                cr.line_to(px, py);
            }
        }
        let _ = cr.stroke();
    }

    let items = measure_tokens(
        cr,
        &track.lines[line_idx],
        cfg.font,
        ((w.min(h) * 0.048).clamp(16.0, 36.0) * cfg.text_scale).min(52.0),
        pango::Weight::Semibold,
        false,
    );
    if items.is_empty() {
        return;
    }
    let pt = ((w.min(h) * 0.048).clamp(16.0, 36.0) * cfg.text_scale).min(52.0);
    let n = items.len();
    for (i, it) in items.iter().enumerate() {
        let u = if n == 1 { 0.5 } else { 0.08 + 0.84 * (i as f64 / (n - 1) as f64) };
        let px = x0 + u * span;
        let py = wave_y(u);
        let slope = ((wave_y((u + 0.015).min(1.0)) - wave_y((u - 0.015).max(0.0))) / (span * 0.03)).atan().clamp(-0.34, 0.34);
        let active = word_idx == Some(it.wi);
        let sung = word_idx.is_some_and(|aw| it.wi < aw);
        let scale = if active { 1.24 + 0.12 * bass } else { 1.0 };

        let _ = cr.save();
        cr.translate(px, py - 18.0 - it.h * 0.5);
        cr.rotate(slope);
        cr.scale(scale, scale);

        set_rgb(
            cr,
            if active { cfg.palette.highlight } else if sung { cfg.palette.text } else { cfg.palette.secondary },
            if active { 1.0 } else if sung { 0.88 } else { 0.45 },
        );
        let l = create_layout(cr, cfg.font, pt, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
        l.set_text(&it.label);
        cr.move_to(-it.w * 0.5, -it.h * 0.5);
        pangocairo::functions::show_layout(cr, &l);
        let _ = cr.restore();
    }
}

/// Echo Trail: Beat-triggered expanding echo ghosts trailing behind spoken words.
#[allow(clippy::too_many_arguments)]
fn draw_echo_trail(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = ((w.min(h) * 0.068).clamp(22.0, 54.0) * cfg.text_scale).min(78.0);
    let gap = pt * 0.30;
    let items = measure_tokens(cr, &track.lines[line_idx], cfg.font, pt, pango::Weight::Bold, false);
    if items.is_empty() {
        return;
    }
    let rows = wrap_indices(&items, gap, w * 0.80);
    let row_h = pt * 1.40;
    let start_y = h * 0.52 - (rows.len() as f64 * row_h) * 0.5;
    let beat = fallback_band(cfg.beat_level, position_ms, 0.5);

    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|&i| items[i].w).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64;
        let mut x = (w - total_w) * 0.5;
        let ry = start_y + (ri as f64 + 0.5) * row_h;

        for &i in row {
            let it = &items[i];
            let active = word_idx == Some(it.wi);
            let sung = word_idx.is_some_and(|aw| it.wi < aw);
            let age = position_ms.saturating_sub(it.word.start_ms) as f64;
            let echo_decay = if active {
                (0.72 + 0.28 * (-age / 480.0).exp()).clamp(0.0, 1.0)
            } else if sung && age < 600.0 {
                (-age / 420.0).exp().clamp(0.0, 1.0)
            } else {
                0.0
            };

            let cx_tok = x + it.w * 0.5;
            if echo_decay > 0.03 {
                for layer in (1..=3).rev() {
                    let k = f64::from(layer);
                    let scale = 1.0 + k * (0.14 + 0.12 * beat);
                    let dx = (cx_tok - w * 0.5) * 0.045 * k;
                    let dy = -k * (11.0 + 9.0 * beat);
                    let col = lerp_rgb(cfg.palette.highlight, cfg.palette.secondary, (k - 1.0) / 3.0);

                    let _ = cr.save();
                    cr.translate(cx_tok + dx, ry + dy);
                    cr.scale(scale, scale);
                    set_rgb(cr, col, (0.48 / k) * echo_decay);
                    let l = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
                    l.set_text(&it.label);
                    cr.move_to(-it.w * 0.5, -it.h * 0.5);
                    pangocairo::functions::show_layout(cr, &l);
                    let _ = cr.restore();
                }
            }

            let pop = spring_bump((age / 240.0).clamp(0.0, 1.0));
            let _ = cr.save();
            cr.translate(cx_tok, ry);
            cr.scale(1.0 + 0.08 * pop, 1.0 + 0.08 * pop);
            set_rgb(
                cr,
                if active { cfg.palette.highlight } else if sung { cfg.palette.text } else { cfg.palette.secondary },
                if active { 1.0 } else if sung { 0.88 } else { 0.44 },
            );
            let l = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
            l.set_text(&it.label);
            cr.move_to(-it.w * 0.5, -it.h * 0.5);
            pangocairo::functions::show_layout(cr, &l);
            let _ = cr.restore();

            x += it.w + gap;
        }
    }
}

/// Audio Equalizer: Multi-band beat stagger with miniature live EQ bars beneath each word.
#[allow(clippy::too_many_arguments)]
fn draw_audio_stagger(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = ((w.min(h) * 0.058).clamp(20.0, 44.0) * cfg.text_scale).min(66.0);
    let gap = pt * 0.34;
    let items = measure_tokens(cr, &track.lines[line_idx], cfg.font, pt, pango::Weight::Bold, false);
    if items.is_empty() {
        return;
    }
    let rows = wrap_indices(&items, gap, w * 0.84);
    let row_h = pt * 1.65;
    let start_y = h * 0.50 - (rows.len() as f64 * row_h) * 0.5;

    let bass = fallback_band(cfg.bass_level, position_ms, 0.1);
    let mid = fallback_band(cfg.mid_level, position_ms, 1.4);
    let treble = fallback_band(cfg.treble_level, position_ms, 2.7);
    let n = items.len().max(2);

    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|&i| items[i].w).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64;
        let mut x = (w - total_w) * 0.5;
        let ry = start_y + (ri as f64 + 0.5) * row_h;

        for &i in row {
            let it = &items[i];
            let frac = i as f64 / (n - 1) as f64;
            let band = if frac < 0.5 {
                bass * (1.0 - frac * 2.0) + mid * (frac * 2.0)
            } else {
                mid * (2.0 - frac * 2.0) + treble * (frac * 2.0 - 1.0)
            };
            let active = word_idx == Some(it.wi);
            let sung = word_idx.is_some_and(|aw| it.wi < aw);
            let lift = -band * (10.0 + 12.0 * cfg.text_scale) - if active { 8.0 } else { 0.0 };

            let _ = cr.save();
            cr.translate(x + it.w * 0.5, ry + lift);
            let scale = 1.0 + band * 0.08 + if active { 0.12 } else { 0.0 };
            cr.scale(scale, scale);

            set_rgb(
                cr,
                if active { cfg.palette.highlight } else if sung { cfg.palette.text } else { cfg.palette.secondary },
                if active { 1.0 } else if sung { 0.90 } else { 0.45 },
            );
            let l = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
            l.set_text(&it.label);
            cr.move_to(-it.w * 0.5, -it.h * 0.5);
            pangocairo::functions::show_layout(cr, &l);
            let _ = cr.restore();

            // 3 micro EQ bars directly underneath word baseline
            for b in 0..3_u8 {
                let bh = (7.0 + band * 26.0 * (0.65 + 0.35 * ((i + usize::from(b)) % 2) as f64))
                    * if active { 1.45 } else { 0.85 };
                let bx = x + it.w * 0.5 + (f64::from(b) - 1.0) * 8.0 - 2.5;
                rounded_rect(cr, bx, ry + it.h * 0.52 + 12.0 - bh * 0.5, 5.0, bh, 2.5);
                set_rgb(
                    cr,
                    if active || sung { cfg.palette.highlight } else { cfg.palette.secondary },
                    if active { 0.96 } else if sung { 0.62 } else { 0.28 },
                );
                let _ = cr.fill();
            }
            x += it.w + gap;
        }
    }
}

/// Terminal Stream: Live interactive CLI session streaming lyrics + inline level meter.
#[allow(clippy::too_many_arguments)]
fn draw_terminal_stream(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let box_w = (w * 0.72).clamp(360.0, 820.0);
    let box_h = (h * 0.48).clamp(190.0, 380.0);
    let x0 = (w - box_w) * 0.5;
    let y0 = (h - box_h) * 0.52;

    rounded_rect(cr, x0, y0, box_w, box_h, 14.0);
    cr.set_source_rgba(11.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 0.90);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Traffic lights + prompt header + live audio sparkline
    for (i, (r, g, b)) in [(0.98, 0.38, 0.35), (0.98, 0.74, 0.20), (0.20, 0.78, 0.35)].iter().enumerate() {
        cr.set_source_rgba(*r, *g, *b, 0.9);
        cr.arc(x0 + 22.0 + i as f64 * 16.0, y0 + 20.0, 4.5, 0.0, TAU);
        let _ = cr.fill();
    }
    let hdr = create_layout(cr, LyricFont::SfPro, 12.0, pango::Weight::Medium, false);
    hdr.set_text(&format!("verselyr — {} ({})", track.title, track.artist));
    set_rgb(cr, cfg.palette.secondary, 0.72);
    cr.move_to(x0 + 78.0, y0 + 12.0);
    pangocairo::functions::show_layout(cr, &hdr);

    let level = fallback_band(cfg.audio_level, position_ms, 0.6);
    for bi in 0..8 {
        let bar_h = 4.0 + (12.0 * level * ((bi as f64 * 0.8 + position_ms as f64 * 0.01).sin().abs() * 0.5 + 0.5));
        rounded_rect(cr, x0 + box_w - 86.0 + bi as f64 * 8.0, y0 + 24.0 - bar_h, 4.0, bar_h, 1.5);
        set_rgb(cr, cfg.palette.highlight, 0.82);
        let _ = cr.fill();
    }

    let pt = ((w.min(h) * 0.028).clamp(13.0, 22.0) * cfg.text_scale).min(28.0);
    let mut ty = y0 + 54.0;
    for prev_off in (1..=2).rev() {
        if let Some(pidx) = line_idx.checked_sub(prev_off) {
            let l = create_layout(cr, cfg.font, pt * 0.86, pango::Weight::Normal, false);
            l.set_width(((box_w - 48.0) * f64::from(pango::SCALE)) as i32);
            l.set_text(&format!("$ echo \"{}\"", track.lines[pidx].plain_text()));
            set_rgb(cr, cfg.palette.secondary, 0.45);
            cr.move_to(x0 + 24.0, ty);
            pangocairo::functions::show_layout(cr, &l);
            let (_, lh) = l.pixel_size();
            ty += f64::from(lh) + 12.0;
        }
    }

    let prompt = create_layout(cr, cfg.font, pt, pango::Weight::Bold, false);
    prompt.set_text("▸ ");
    let (pw, _) = prompt.pixel_size();
    set_rgb(cr, cfg.palette.highlight, 0.96);
    cr.move_to(x0 + 24.0, ty + 6.0);
    pangocairo::functions::show_layout(cr, &prompt);

    let line = &track.lines[line_idx];
    let items = measure_tokens(cr, line, cfg.font, pt, pango::Weight::Semibold, false);
    let mut cx_cur = x0 + 24.0 + f64::from(pw);
    let mut cy_cur = ty + 6.0;
    let gap = pt * 0.30;
    let right_limit = x0 + box_w - 28.0;

    for it in &items {
        if word_idx.is_some_and(|aw| it.wi > aw) {
            continue;
        }
        if cx_cur + it.w > right_limit {
            cx_cur = x0 + 24.0 + f64::from(pw);
            cy_cur += it.h * 1.25;
        }
        let active = word_idx == Some(it.wi);
        set_rgb(cr, if active { cfg.palette.highlight } else { cfg.palette.text }, if active { 1.0 } else { 0.88 });
        let wl = create_layout(cr, cfg.font, pt, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
        wl.set_text(&it.label);
        cr.move_to(cx_cur, cy_cur);
        pangocairo::functions::show_layout(cr, &wl);
        cx_cur += it.w + gap;
    }

    if (position_ms / 400) % 2 == 0 || word_idx.is_some() {
        rounded_rect(cr, cx_cur + 2.0, cy_cur + 2.0, 9.0, pt * 1.12, 2.0);
        set_rgb(cr, cfg.palette.highlight, 0.92);
        let _ = cr.fill();
    }
}

/// Piano Roll: Word-duration capsules gliding past a centered vertical DAW playhead.
#[allow(clippy::too_many_arguments)]
fn draw_piano_roll(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    _word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let lanes = 4_usize;
    let top_y = h * 0.30;
    let lane_h = (h * 0.44) / lanes as f64;
    let center_x = w * 0.50;
    let px_per_ms = (w * 0.24 / 1000.0).clamp(0.14, 0.34);

    // Subtle DAW lane guides
    cr.set_line_width(1.0);
    for l in 0..=lanes {
        let ly = top_y + l as f64 * lane_h;
        set_rgb(cr, cfg.palette.secondary, 0.14);
        cr.move_to(w * 0.06, ly);
        cr.line_to(w * 0.94, ly);
        let _ = cr.stroke();
    }

    let pt = ((w.min(h) * 0.032).clamp(13.0, 24.0) * cfg.text_scale).min(34.0);
    let from = line_idx.saturating_sub(1);
    let to = (line_idx + 2).min(track.lines.len().saturating_sub(1));

    for l_idx in from..=to {
        for (ti, (_, word)) in non_space_tokens(&track.lines[l_idx]).into_iter().enumerate() {
            let sx = center_x + (word.start_ms as f64 - position_ms as f64) * px_per_ms;
            let cap_w = ((word.end_ms.saturating_sub(word.start_ms) as f64) * px_per_ms).max(54.0);
            if sx + cap_w < 0.0 || sx > w {
                continue;
            }
            let lane = (l_idx * 3 + ti * 5) % lanes;
            let cy = top_y + (lane as f64 + 0.5) * lane_h;
            let cap_h = (lane_h * 0.62).clamp(28.0, 56.0);
            let active = position_ms >= word.start_ms && position_ms <= word.end_ms;
            let past = position_ms > word.end_ms;

            rounded_rect(cr, sx, cy - cap_h * 0.5, cap_w, cap_h, 10.0);
            if active {
                set_rgb(cr, cfg.palette.highlight, 0.94);
            } else if past {
                cr.set_source_rgba(24.0 / 255.0, 24.0 / 255.0, 32.0 / 255.0, 0.62);
            } else {
                cr.set_source_rgba(32.0 / 255.0, 32.0 / 255.0, 42.0 / 255.0, 0.85);
            }
            let _ = cr.fill_preserve();
            set_rgb(cr, if active { cfg.palette.highlight } else { cfg.palette.secondary }, if active { 1.0 } else { 0.25 });
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            let l = create_layout(cr, cfg.font, pt, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
            l.set_text(word.text.trim());
            let (lw, lh) = l.pixel_size();
            if active {
                cr.set_source_rgba(12.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 1.0);
            } else {
                set_rgb(cr, cfg.palette.text, if past { 0.52 } else { 0.92 });
            }
            cr.move_to(sx + (cap_w - f64::from(lw)).max(16.0) * 0.5, cy - f64::from(lh) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
    }

    // Center vertical DAW playhead line + cap
    set_rgb(cr, cfg.palette.highlight, 0.92);
    cr.set_line_width(2.0);
    cr.move_to(center_x, top_y - 16.0);
    cr.line_to(center_x, top_y + lanes as f64 * lane_h + 16.0);
    let _ = cr.stroke();
    cr.arc(center_x, top_y - 16.0, 4.5, 0.0, TAU);
    let _ = cr.fill();
}

/// Orbital Ring: Words orbit cleanly around a center beat core toward 12 o'clock.
#[allow(clippy::too_many_arguments)]
fn draw_orbital_ring(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let cx = w * 0.5;
    let cy = h * 0.53;
    let rad = (w.min(h) * 0.28).clamp(110.0, 280.0);
    let beat = fallback_band(cfg.beat_level, position_ms, 0.8);

    set_rgb(cr, cfg.palette.secondary, 0.22);
    cr.set_line_width(1.2);
    cr.arc(cx, cy, rad, 0.0, TAU);
    let _ = cr.stroke();
    cr.arc(cx, cy, 14.0 + 16.0 * beat, 0.0, TAU);
    set_rgb(cr, cfg.palette.highlight, 0.22 + 0.35 * beat);
    let _ = cr.fill();

    let items = measure_tokens(
        cr,
        &track.lines[line_idx],
        cfg.font,
        ((w.min(h) * 0.036).clamp(13.0, 26.0) * cfg.text_scale).min(38.0),
        pango::Weight::Medium,
        false,
    );
    if items.is_empty() {
        return;
    }
    let n = items.len();
    let focus_slot = word_idx
        .and_then(|wi| items.iter().position(|it| it.wi == wi))
        .map(|pos| pos as f64 + word_progress(items[pos].word, position_ms) * 0.35)
        .unwrap_or(0.0);
    let base_pt = ((w.min(h) * 0.036).clamp(13.0, 26.0) * cfg.text_scale).min(38.0);

    for (i, it) in items.iter().enumerate() {
        let angle = ((i as f64 - focus_slot) / n as f64) * TAU - PI * 0.5;
        let px = cx + angle.cos() * rad;
        let py = cy + angle.sin() * rad * 0.82;
        let active = word_idx == Some(it.wi);
        let topness = (-angle.sin()).clamp(0.0, 1.0);
        let scale = if active { 1.38 } else { 0.88 + 0.22 * topness };

        let _ = cr.save();
        cr.translate(px, py);
        cr.scale(scale, scale);
        set_rgb(
            cr,
            if active { cfg.palette.highlight } else { cfg.palette.text },
            if active { 1.0 } else { 0.35 + 0.55 * topness },
        );
        let l = create_layout(cr, cfg.font, base_pt, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
        l.set_text(&it.label);
        cr.move_to(-it.w * 0.5, -it.h * 0.5);
        pangocairo::functions::show_layout(cr, &l);
        let _ = cr.restore();
    }
}

/// Notification Stack: Frosted Verci lock-screen notification cards sliding upward line-by-line.
#[allow(clippy::too_many_arguments)]
fn draw_notification_stack(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let card_w = (w * 0.58).clamp(320.0, 560.0);
    let x0 = (w - card_w) * 0.5;
    let pt = ((w.min(h) * 0.029).clamp(13.0, 20.0) * cfg.text_scale).min(28.0);
    let first = line_idx.saturating_sub(1);
    let last = (line_idx + 1).min(track.lines.len().saturating_sub(1));
    let mut y = h * 0.33;

    for idx in first..=last {
        let line = &track.lines[idx];
        let is_cur = idx == line_idx;
        let alpha = if is_cur { 1.0 } else { 0.52 };
        let body = create_layout(cr, LyricFont::SfPro, pt, pango::Weight::Medium, false);
        body.set_width(((card_w - 72.0) * f64::from(pango::SCALE)) as i32);
        body.set_wrap(pango::WrapMode::WordChar);
        body.set_text(&line.plain_text());
        if is_cur {
            if let Some(wi) = word_idx {
                let start = line.words[..wi].iter().map(|wd| wd.text.len()).sum::<usize>();
                let end = start + line.words[wi].text.len();
                let mut col_attr = pango::AttrColor::new_foreground(
                    u16::from(cfg.palette.highlight.r) * 257,
                    u16::from(cfg.palette.highlight.g) * 257,
                    u16::from(cfg.palette.highlight.b) * 257,
                );
                col_attr.set_start_index(start as u32);
                col_attr.set_end_index(end as u32);
                let mut bold = pango::AttrInt::new_weight(pango::Weight::Bold);
                bold.set_start_index(start as u32);
                bold.set_end_index(end as u32);
                let attrs = body.attributes().unwrap_or_default();
                attrs.insert(col_attr);
                attrs.insert(bold);
                body.set_attributes(Some(&attrs));
            }
        }
        let (_, bh_txt) = body.pixel_size();
        let card_h = f64::from(bh_txt) + 46.0;
        let age = position_ms.saturating_sub(line.start_ms) as f64;
        let slide = if is_cur { (1.0 - ease_out_cubic((age / 240.0).clamp(0.0, 1.0))) * 12.0 } else { 0.0 };

        rounded_rect(cr, x0, y + slide, card_w, card_h, 18.0);
        cr.set_source_rgba(18.0 / 255.0, 19.0 / 255.0, 24.0 / 255.0, 0.88 * alpha);
        let _ = cr.fill_preserve();
        cr.set_source_rgba(1.0, 1.0, 1.0, if is_cur { 0.20 } else { 0.08 });
        cr.set_line_width(1.0);
        let _ = cr.stroke();

        // Mini accent artwork badge + timestamp tag
        rounded_rect(cr, x0 + 14.0, y + slide + 14.0, 30.0, 30.0, 8.0);
        set_rgb(cr, if is_cur { cfg.palette.highlight } else { cfg.palette.secondary }, alpha * 0.85);
        let _ = cr.fill();

        let secs = line.start_ms / 1000;
        let meta = create_layout(cr, LyricFont::SfPro, 11.5, pango::Weight::Semibold, false);
        meta.set_text(&format!("{} · {:02}:{:02}", track.title, secs / 60, secs % 60));
        set_rgb(cr, RgbColor::new(161, 161, 170), alpha);
        cr.move_to(x0 + 54.0, y + slide + 12.0);
        pangocairo::functions::show_layout(cr, &meta);

        set_rgb(cr, cfg.palette.text, alpha);
        cr.move_to(x0 + 54.0, y + slide + 30.0);
        pangocairo::functions::show_layout(cr, &body);

        y += card_h + 12.0;
    }
}
