use std::f64::consts::{PI, TAU};

use gtk4::{cairo, pango};
use verselyr_core::model::{LyricLine, LyricPalette, LyricTrack, LyricWord, RgbColor};

use crate::styles::{LyricFont, LyricStyle};
use crate::typography::{
    create_layout, draw_vector_glyph, ease_out_cubic, lerp_rgb, rounded_rect, set_rgb, set_stop,
    spring_bump, word_visual_kind,
};

#[derive(Clone)]
pub struct RenderConfig {
    pub style: LyricStyle,
    pub font: LyricFont,
    pub text_scale: f64,
    pub palette: LyricPalette,
    pub audio_level: f64,
    pub bass_level: f64,
    pub mid_level: f64,
    pub treble_level: f64,
    pub beat_level: f64,
    pub reduced_motion: bool,
}

pub fn draw_lyrics(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: Option<&LyricTrack>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    cr.set_antialias(cairo::Antialias::Fast);
    let Some(track) = track else {
        draw_message(cr, w, h, "Play a song or enable Demo mode", cfg);
        return;
    };
    if track.lines.is_empty() {
        draw_message(cr, w, h, "No timed lyrics for this track", cfg);
        return;
    }

    let Some((line_idx, word_idx)) = track.active_at(position_ms) else {
        return;
    };

    if cfg.reduced_motion {
        draw_static_lyric(cr, w, h, &track.lines[line_idx], word_idx, cfg);
        return;
    }

    match cfg.style {
        LyricStyle::DepthFocus => {
            draw_depth_focus(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::PosterLockup => {
            draw_poster_lockup(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::MetroPath => {
            draw_metro_path(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::MagazineStamp => {
            draw_magazine_stamp(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::Ship => draw_ship(cr, w, h, track, line_idx, word_idx, position_ms, cfg),
        LyricStyle::Fisheye => {
            draw_fisheye(cr, w, h, track, line_idx, word_idx, position_ms, cfg, false)
        }
        LyricStyle::FisheyeVisual => {
            draw_fisheye(cr, w, h, track, line_idx, word_idx, position_ms, cfg, true)
        }
        LyricStyle::Visual => draw_visual(cr, w, h, track, line_idx, word_idx, position_ms, cfg),
        LyricStyle::Codestyle => {
            draw_codestyle(cr, w, h, track, line_idx, word_idx, position_ms, cfg, false)
        }
        LyricStyle::CodestyleVisual => {
            draw_codestyle(cr, w, h, track, line_idx, word_idx, position_ms, cfg, true)
        }
        LyricStyle::Branches => {
            draw_branches(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::Web => draw_web(cr, w, h, track, line_idx, word_idx, position_ms, cfg),
        LyricStyle::Constellation => {
            draw_constellation(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::NativeDesign => {
            draw_native_design(cr, w, h, track, line_idx, word_idx, position_ms, cfg)
        }
        LyricStyle::SyncedTranscript => {
            draw_static_lyric(cr, w, h, &track.lines[line_idx], word_idx, cfg)
        }
        LyricStyle::SpotlightReveal
        | LyricStyle::DuetSplit
        | LyricStyle::MarqueeTape
        | LyricStyle::SplitBoard
        | LyricStyle::WaveBaseline
        | LyricStyle::EchoTrail
        | LyricStyle::AudioStagger
        | LyricStyle::TerminalStream
        | LyricStyle::PianoRoll
        | LyricStyle::OrbitalRing
        | LyricStyle::NotificationStack => {
            let _ = crate::styles_extended::draw_extended_style(
                cr,
                w,
                h,
                track,
                line_idx,
                word_idx,
                position_ms,
                cfg,
            );
        }
    }
}

/// Render a miniature Verci-style gradient card thumbnail for the All Styles gallery.
pub fn draw_style_tile(cr: &cairo::Context, w: f64, h: f64, style: LyricStyle, font: LyricFont) {
    let g = style.tile_gradient();
    rounded_rect(cr, 0.0, 0.0, w, h, 10.0);
    cr.clip();

    // Base 135-deg linear gradient
    let lin = cairo::LinearGradient::new(0.0, 0.0, w, h);
    let add_lin = |off: f64, c: RgbColor| {
        lin.add_color_stop_rgb(
            off,
            f64::from(c.r) / 255.0,
            f64::from(c.g) / 255.0,
            f64::from(c.b) / 255.0,
        );
    };
    add_lin(0.0, g.start);
    add_lin(0.48, g.mid);
    add_lin(1.0, g.end);
    let _ = cr.set_source(&lin);
    let _ = cr.paint();

    // Corner radial glow matching Verci's radial-gradient(120% 130% at 100% 100%, ...)
    let rad = cairo::RadialGradient::new(w, h, 0.0, w, h, w.hypot(h) * 0.72);
    set_stop(&rad, 0.0, g.glow, 0.85);
    set_stop(&rad, 0.60, g.glow, 0.0);
    let _ = cr.set_source(&rad);
    let _ = cr.paint();

    // Miniature motif per style
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.90);
    match style {
        LyricStyle::MetroPath => {
            cr.set_line_width(1.6);
            cr.move_to(w * 0.16, h * 0.56);
            cr.line_to(w * 0.52, h * 0.56);
            cr.line_to(w * 0.84, h * 0.44);
            let _ = cr.stroke();
            cr.arc(w * 0.54, h * 0.55, 4.0, 0.0, TAU);
            let _ = cr.fill();
        }
        LyricStyle::PosterLockup | LyricStyle::MagazineStamp => {
            let l = create_layout(cr, font, (h * 0.22).clamp(10.0, 18.0), pango::Weight::Heavy, false);
            l.set_text("LYRICS");
            let (tw, th) = l.pixel_size();
            cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
        LyricStyle::NativeDesign => {
            rounded_rect(cr, w * 0.14, h * 0.28, w * 0.44, h * 0.18, 5.0);
            cr.set_source_rgba(0.15, 0.15, 0.17, 0.92);
            let _ = cr.fill();
            rounded_rect(cr, w * 0.40, h * 0.54, w * 0.46, h * 0.20, 5.0);
            cr.set_source_rgba(0.0, 0.48, 1.0, 0.96);
            let _ = cr.fill();
        }
        LyricStyle::Constellation | LyricStyle::Branches | LyricStyle::Web => {
            cr.set_line_width(1.2);
            let pts = [(0.22, 0.62), (0.45, 0.36), (0.68, 0.58), (0.82, 0.34)];
            for (i, &(px, py)) in pts.iter().enumerate() {
                if i == 0 {
                    cr.move_to(w * px, h * py);
                } else {
                    cr.line_to(w * px, h * py);
                }
            }
            let _ = cr.stroke();
            for &(px, py) in &pts {
                cr.arc(w * px, h * py, 2.8, 0.0, TAU);
                let _ = cr.fill();
            }
        }
        LyricStyle::Codestyle | LyricStyle::CodestyleVisual => {
            let l = create_layout(cr, font, (h * 0.17).clamp(9.0, 14.0), pango::Weight::Semibold, false);
            l.set_text("let cue = now;");
            let (tw, th) = l.pixel_size();
            cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
        LyricStyle::SpotlightReveal
        | LyricStyle::DuetSplit
        | LyricStyle::MarqueeTape
        | LyricStyle::SplitBoard
        | LyricStyle::WaveBaseline
        | LyricStyle::EchoTrail
        | LyricStyle::AudioStagger
        | LyricStyle::TerminalStream
        | LyricStyle::PianoRoll
        | LyricStyle::OrbitalRing
        | LyricStyle::NotificationStack => {
            let _ = crate::styles_extended::draw_extended_tile(cr, w, h, style, font);
        }
        _ => {
            let l = create_layout(cr, font, (h * 0.22).clamp(11.0, 18.0), pango::Weight::Bold, false);
            l.set_text("Aa");
            let (tw, th) = l.pixel_size();
            cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
        }
    }
}

fn draw_message(cr: &cairo::Context, w: f64, h: f64, msg: &str, cfg: &RenderConfig) {
    let l = create_layout(cr, cfg.font, 18.0 * cfg.text_scale, pango::Weight::Medium, false);
    l.set_text(msg);
    let (tw, th) = l.pixel_size();
    set_rgb(cr, cfg.palette.secondary, 0.78);
    cr.move_to((w - f64::from(tw)) * 0.5, (h - f64::from(th)) * 0.5);
    pangocairo::functions::show_layout(cr, &l);
}

fn draw_static_lyric(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    line: &LyricLine,
    active_word: Option<usize>,
    cfg: &RenderConfig,
) {
    let pt = ((w.min(h) * 0.068).clamp(22.0, 52.0) * cfg.text_scale).min(76.0);
    let layout = create_layout(cr, cfg.font, pt, pango::Weight::Semibold, false);
    layout.set_width((w * 0.82 * f64::from(pango::SCALE)) as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_wrap(pango::WrapMode::WordChar);
    layout.set_text(&line.plain_text());
    if let Some(idx) = active_word {
        let start = line.words[..idx].iter().map(|wd| wd.text.len()).sum::<usize>();
        let end = start + line.words[idx].text.len();
        let mut attr = pango::AttrColor::new_foreground(
            u16::from(cfg.palette.highlight.r) * 257,
            u16::from(cfg.palette.highlight.g) * 257,
            u16::from(cfg.palette.highlight.b) * 257,
        );
        attr.set_start_index(start as u32);
        attr.set_end_index(end as u32);
        let attrs = layout.attributes().unwrap_or_default();
        attrs.insert(attr);
        layout.set_attributes(Some(&attrs));
    }
    let (_, th) = layout.pixel_size();
    set_rgb(cr, cfg.palette.text, 0.98);
    cr.move_to(w * 0.09, (h - f64::from(th)) * 0.5);
    pangocairo::functions::show_layout(cr, &layout);
}

pub(crate) fn non_space_tokens(line: &LyricLine) -> Vec<(usize, &LyricWord)> {
    line.words
        .iter()
        .enumerate()
        .filter(|(_, w)| !w.is_whitespace && !w.text.trim().is_empty())
        .collect()
}

pub(crate) fn word_progress(word: &LyricWord, position_ms: u64) -> f64 {
    let dur = word.end_ms.saturating_sub(word.start_ms).max(120) as f64;
    (position_ms.saturating_sub(word.start_ms) as f64 / dur).clamp(0.0, 1.0)
}

fn draw_kinetic_row_line(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    max_w: f64,
    line: &LyricLine,
    is_current: bool,
    active_word: Option<usize>,
    position_ms: u64,
    pt: f64,
    line_alpha: f64,
    cfg: &RenderConfig,
    mixed_italics: bool,
    invert_active_pill: bool,
    show_icons: bool,
) {
    let tokens = non_space_tokens(line);
    if tokens.is_empty() {
        return;
    }

    struct Tok<'a> {
        wi: usize,
        word: &'a LyricWord,
        label: &'a str,
        italic: bool,
        weight: pango::Weight,
        w: f64,
        h: f64,
        has_icon: bool,
    }

    let gap = pt * 0.28;
    let mut items = Vec::with_capacity(tokens.len());
    for (ti, &(wi, word)) in tokens.iter().enumerate() {
        let label = word.text.trim();
        let is_active = is_current && active_word == Some(wi);
        let italic = mixed_italics && (label.len() <= 4 || ti % 3 == 1) && !is_active;
        let weight = if is_active {
            pango::Weight::Bold
        } else if mixed_italics && ti % 2 == 0 {
            pango::Weight::Semibold
        } else {
            cfg.font.weight()
        };
        let l = create_layout(cr, cfg.font, pt, weight, italic);
        l.set_text(label);
        let (lw, lh) = l.pixel_size();
        let has_icon = show_icons && word_visual_kind(word).is_some();
        let extra = if has_icon { pt * 0.95 } else { 0.0 };
        items.push(Tok {
            wi,
            word,
            label,
            italic,
            weight,
            w: f64::from(lw) + extra,
            h: f64::from(lh),
            has_icon,
        });
    }

    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut rw = 0.0;
    for (i, it) in items.iter().enumerate() {
        let need = if rows.last().unwrap().is_empty() { it.w } else { gap + it.w };
        if !rows.last().unwrap().is_empty() && rw + need > max_w {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += if rows.last().unwrap().is_empty() { it.w } else { gap + it.w };
        rows.last_mut().unwrap().push(i);
    }

    let row_h = pt * 1.40;
    let start_y = cy - (rows.len() as f64 * row_h) * 0.5;

    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|&i| items[i].w).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64;
        let mut x = cx - total_w * 0.5;
        let ry = start_y + (ri as f64 + 0.5) * row_h;

        for &i in row {
            let it = &items[i];
            let is_active = is_current && active_word == Some(it.wi);
            let is_sung = is_current && active_word.is_some_and(|aw| it.wi < aw);
            let age = position_ms.saturating_sub(it.word.start_ms) as f64;
            let enter = ease_out_cubic((age / 190.0).clamp(0.0, 1.0));
            let pop = spring_bump((age / 250.0).clamp(0.0, 1.0));

            let (dy, scale, col, alpha) = if is_active {
                (
                    (1.0 - enter) * 6.0 - 2.2 * pop,
                    1.0 + 0.055 * pop,
                    if invert_active_pill { cfg.palette.text } else { cfg.palette.highlight },
                    line_alpha,
                )
            } else if is_sung {
                (0.0, 1.0, cfg.palette.text, line_alpha * 0.92)
            } else if is_current {
                let until = it.word.start_ms.saturating_sub(position_ms) as f64;
                let pre = (1.0 - (until / 220.0).clamp(0.0, 1.0)).powi(2);
                (
                    1.5 * (1.0 - pre),
                    0.985 + 0.015 * pre,
                    lerp_rgb(cfg.palette.secondary, cfg.palette.highlight, pre * 0.45),
                    line_alpha * (0.52 + 0.28 * pre),
                )
            } else {
                (0.0, 1.0, cfg.palette.secondary, line_alpha)
            };

            let _ = cr.save();
            cr.translate(x + it.w * 0.5, ry + dy);
            cr.scale(scale, scale);

            if is_active && invert_active_pill {
                let pad_x = pt * 0.22;
                let pad_y = pt * 0.10;
                rounded_rect(
                    cr,
                    -it.w * 0.5 - pad_x,
                    -it.h * 0.5 - pad_y,
                    it.w + pad_x * 2.0,
                    it.h + pad_y * 2.0,
                    8.0,
                );
                set_rgb(cr, cfg.palette.text, 0.96 * alpha);
                let _ = cr.fill();
                cr.set_source_rgba(14.0 / 255.0, 14.0 / 255.0, 18.0 / 255.0, alpha);
            } else {
                set_rgb(cr, col, alpha);
            }

            let l = create_layout(cr, cfg.font, pt, it.weight, it.italic);
            l.set_text(it.label);
            let (lw, lh) = l.pixel_size();
            let icon_w = if it.has_icon { pt * 0.95 } else { 0.0 };
            cr.move_to(-it.w * 0.5, -f64::from(lh) * 0.5);
            pangocairo::functions::show_layout(cr, &l);

            if it.has_icon {
                if let Some(kind) = word_visual_kind(it.word) {
                    let glyph_col = if is_active && invert_active_pill {
                        RgbColor::new(14, 14, 18)
                    } else if is_active {
                        cfg.palette.highlight
                    } else {
                        col
                    };
                    draw_vector_glyph(
                        cr,
                        kind,
                        -it.w * 0.5 + f64::from(lw) + icon_w * 0.55,
                        0.0,
                        pt * 0.78,
                        glyph_col,
                        alpha,
                    );
                }
            }
            let _ = cr.restore();
            x += it.w + gap;
        }
    }
}

/// Reel 1 (@needlemacb): Z-Depth Kinetic Blur with razor-sharp foreground + soft Z-space blur trails.
#[allow(clippy::too_many_arguments)]
fn draw_depth_focus(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(line.start_ms) as f64;
    let enter = ease_out_cubic((age / 320.0).clamp(0.0, 1.0));
    let base_pt = (h * 0.084).clamp(20.0, 60.0) * cfg.text_scale * (1.0 + 0.035 * cfg.bass_level.clamp(0.0, 1.0));
    let cy = h * 0.54;

    for offset in [-1isize, 2, 1, 0] {
        let idx = line_idx as isize + offset;
        if idx < 0 || idx >= track.lines.len() as isize {
            continue;
        }
        let idx = idx as usize;
        let is_cur = offset == 0;
        let depth = (offset as f64) + (1.0 - enter);
        let z_scale = if depth < 0.0 {
            1.0 + (-depth) * 0.28
        } else {
            (1.0 - depth * 0.21).clamp(0.42, 1.0)
        };
        let y = if depth < 0.0 {
            cy + (-depth) * h * 0.22
        } else {
            cy - depth * h * 0.17
        };
        let alpha = if depth < 0.0 {
            (1.0 + depth * 0.85).clamp(0.0, 0.42)
        } else if is_cur {
            0.90 + 0.10 * enter
        } else {
            (0.54 - depth * 0.16).clamp(0.12, 0.56)
        };

        if !is_cur && alpha > 0.08 {
            // Single soft directional motion-blur ghost for out-of-plane depth
            let blur_dy = if depth < 0.0 { 2.6 } else { -2.2 };
            let _ = cr.save();
            cr.translate(0.0, blur_dy);
            draw_kinetic_row_line(
                cr,
                w * 0.5,
                y,
                w * 0.84,
                &track.lines[idx],
                false,
                None,
                position_ms,
                base_pt * z_scale,
                alpha * 0.28,
                cfg,
                true,
                false,
                false,
            );
            let _ = cr.restore();
        }

        draw_kinetic_row_line(
            cr,
            w * 0.5,
            y,
            w * 0.84,
            &track.lines[idx],
            is_cur,
            if is_cur { word_idx } else { None },
            position_ms,
            base_pt * z_scale,
            alpha,
            cfg,
            true,
            false,
            false,
        );
    }
}

/// Reel 2 (@needledesktop): Bold condensed + solid accent pill + italic connectors + hollow outline + stamp.
#[allow(clippy::too_many_arguments)]
fn draw_poster_lockup(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let line = &track.lines[line_idx];
    let tokens = non_space_tokens(line);
    if tokens.is_empty() {
        return;
    }

    let is_connector = |s: &str| -> bool {
        let clean = s.trim().trim_matches(|c: char| !c.is_alphanumeric());
        matches!(
            clean.to_ascii_lowercase().as_str(),
            "into" | "with" | "and" | "the" | "in" | "on" | "of" | "to" | "a" | "an" | "my" | "your" | "for" | "at" | "by"
        )
    };

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Kind {
        Connector,
        Pill,
        Outline,
        Solid,
    }
    struct Item {
        wi: usize,
        label: String,
        kind: Kind,
        font: LyricFont,
        weight: pango::Weight,
        italic: bool,
        pt: f64,
        bw: f64,
        bh: f64,
        th: f64,
    }

    let base_pt = (w.min(h) * 0.088).clamp(20.0, 62.0) * cfg.text_scale;
    let gap = base_pt * 0.28;
    let pad_x = base_pt * 0.26;
    let pad_y = base_pt * 0.12;
    let max_w = w * 0.84;

    let mut measured = Vec::with_capacity(tokens.len());
    for (ti, &(wi, word)) in tokens.iter().enumerate() {
        let raw = word.text.trim();
        let kind = if word_idx == Some(wi) {
            Kind::Pill
        } else if is_connector(raw) {
            Kind::Connector
        } else if (ti + line_idx) % 3 == 2 {
            Kind::Outline
        } else {
            Kind::Solid
        };
        let (label, font, weight, italic, pt) = match kind {
            Kind::Connector => (raw.to_lowercase(), LyricFont::Didot, pango::Weight::Normal, true, base_pt * 0.72),
            Kind::Pill => (raw.to_uppercase(), LyricFont::Futura, pango::Weight::Heavy, false, base_pt * 0.96),
            Kind::Outline => (raw.to_uppercase(), LyricFont::SfPro, pango::Weight::Bold, false, base_pt * 1.02),
            Kind::Solid => (raw.to_uppercase(), LyricFont::Futura, pango::Weight::Heavy, false, base_pt),
        };
        let l = create_layout(cr, font, pt, weight, italic);
        l.set_text(&label);
        let (tw, th) = l.pixel_size();
        let tw = f64::from(tw);
        let th = f64::from(th);
        let (bw, bh) = if kind == Kind::Pill {
            (tw + pad_x * 2.0, th + pad_y * 2.0)
        } else {
            (tw, th)
        };
        measured.push(Item {
            wi,
            label,
            kind,
            font,
            weight,
            italic,
            pt,
            bw,
            bh,
            th,
        });
    }

    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut rw = 0.0;
    for (i, it) in measured.iter().enumerate() {
        let need = if rows.last().unwrap().is_empty() { it.bw } else { gap + it.bw };
        if !rows.last().unwrap().is_empty() && rw + need > max_w {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += if rows.last().unwrap().is_empty() { it.bw } else { gap + it.bw };
        rows.last_mut().unwrap().push(i);
    }

    let row_h = base_pt * 1.42;
    let total_h = rows.len() as f64 * row_h;
    let start_y = h * 0.50 - total_h * 0.5;
    let stamp = base_pt * 0.50;

    for (ri, row) in rows.iter().enumerate() {
        let last_row = ri + 1 == rows.len();
        let row_w: f64 = row.iter().map(|&i| measured[i].bw).sum::<f64>()
            + gap * row.len().saturating_sub(1) as f64
            + if last_row { gap + stamp } else { 0.0 };
        let mut x = (w - row_w) * 0.5;
        let cy = start_y + (ri as f64 + 0.5) * row_h;

        for &i in row {
            let it = &measured[i];
            let word = &line.words[it.wi];
            let is_active = word_idx == Some(it.wi);
            let is_sung = word_idx.is_some_and(|aw| it.wi < aw);
            let age = position_ms.saturating_sub(word.start_ms) as f64;
            let pop = if is_active {
                1.0 + 0.055 * spring_bump((age / 240.0).clamp(0.0, 1.0))
            } else {
                1.0
            };

            let _ = cr.save();
            cr.translate(x + it.bw * 0.5, cy);
            cr.scale(pop, pop);
            cr.translate(-it.bw * 0.5, -it.bh * 0.5);

            let l = create_layout(cr, it.font, it.pt, it.weight, it.italic);
            l.set_text(&it.label);

            match it.kind {
                Kind::Pill => {
                    rounded_rect(cr, 0.0, 0.0, it.bw, it.bh, 6.0);
                    set_rgb(cr, cfg.palette.highlight, 0.96);
                    let _ = cr.fill();
                    cr.set_source_rgba(12.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 0.98);
                    cr.move_to(pad_x, pad_y);
                    pangocairo::functions::show_layout(cr, &l);
                }
                Kind::Outline => {
                    set_rgb(cr, cfg.palette.text, if is_sung { 0.90 } else { 0.70 });
                    cr.move_to(0.0, (it.bh - it.th) * 0.5);
                    pangocairo::functions::layout_path(cr, &l);
                    cr.set_line_width((it.pt * 0.036).clamp(1.2, 2.8));
                    let _ = cr.stroke();
                }
                Kind::Connector => {
                    set_rgb(cr, cfg.palette.secondary, if is_sung { 0.88 } else { 0.68 });
                    cr.move_to(0.0, (it.bh - it.th) * 0.5);
                    pangocairo::functions::show_layout(cr, &l);
                }
                Kind::Solid => {
                    set_rgb(cr, cfg.palette.text, if is_sung { 0.95 } else { 0.56 });
                    cr.move_to(0.0, (it.bh - it.th) * 0.5);
                    pangocairo::functions::show_layout(cr, &l);
                }
            }
            let _ = cr.restore();
            x += it.bw + gap;
        }

        if last_row {
            rounded_rect(cr, x, cy - stamp * 0.5, stamp, stamp, 4.0);
            set_rgb(cr, cfg.palette.highlight, 0.92);
            let _ = cr.fill();
        }
    }
}

/// Reel 2 (@needledesktop): Horizontal connected node-graph with angled elbow bend and glowing orb.
#[allow(clippy::too_many_arguments)]
fn draw_metro_path(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }

    let n = tokens.len();
    let split = n > 6;
    let first_n = if split { n.div_ceil(2) } else { n };
    let margin_x = w * 0.12;
    let span = (w - margin_x * 2.0).max(160.0);

    let mut nodes: Vec<(f64, f64, usize, &LyricWord)> = Vec::with_capacity(n);
    if !split {
        let y0 = h * 0.54;
        let bend_idx = (n * 2 / 3).max(1);
        for (i, &(wi, word)) in tokens.iter().enumerate() {
            let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
            let ny = if i >= bend_idx && n >= 4 {
                y0 - h * 0.08 * ((i - bend_idx + 1) as f64 / (n - bend_idx) as f64)
            } else {
                y0
            };
            nodes.push((margin_x + t * span, ny, wi, word));
        }
    } else {
        let y0 = h * 0.42;
        let y1 = h * 0.60;
        let rem = n - first_n;
        for (i, &(wi, word)) in tokens.iter().take(first_n).enumerate() {
            let t = if first_n <= 1 { 0.5 } else { i as f64 / (first_n - 1) as f64 };
            nodes.push((margin_x + t * span, y0, wi, word));
        }
        for (j, &(wi, word)) in tokens.iter().skip(first_n).enumerate() {
            let t = if rem <= 1 { 0.5 } else { j as f64 / (rem - 1) as f64 };
            // Snaking left-to-right or right-angled continuation
            nodes.push((margin_x + t * span, y1, wi, word));
        }
    }

    let orb_pos = if let Some(aw) = word_idx {
        let ti = tokens.iter().position(|(wi, _)| *wi == aw).unwrap_or(0);
        let wd = tokens[ti].1;
        let dur = wd.end_ms.saturating_sub(wd.start_ms).max(1) as f64;
        let frac = (position_ms.saturating_sub(wd.start_ms) as f64 / dur).clamp(0.0, 1.0);
        let next = (ti + 1).min(n - 1);
        ti as f64 + (next - ti) as f64 * frac * 0.85
    } else {
        0.0
    };

    let oi = (orb_pos.floor() as usize).min(n - 1);
    let ofrac = orb_pos - orb_pos.floor();
    let (ox, oy) = if oi + 1 < n {
        let (x0, y0, _, _) = nodes[oi];
        let (x1, y1, _, _) = nodes[oi + 1];
        (x0 + (x1 - x0) * ofrac, y0 + (y1 - y0) * ofrac)
    } else {
        (nodes[oi].0, nodes[oi].1)
    };

    // Base line
    set_rgb(cr, cfg.palette.secondary, 0.30);
    cr.set_line_width(2.2);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    for (i, &(nx, ny, _, _)) in nodes.iter().enumerate() {
        if i == 0 {
            cr.move_to(nx, ny);
        } else {
            cr.line_to(nx, ny);
        }
    }
    let _ = cr.stroke();

    // Lit active path
    set_rgb(cr, cfg.palette.highlight, 0.88);
    cr.set_line_width(2.8);
    cr.move_to(nodes[0].0, nodes[0].1);
    for &(nx, ny, _, _) in nodes.iter().skip(1).take(oi) {
        cr.line_to(nx, ny);
    }
    cr.line_to(ox, oy);
    let _ = cr.stroke();

    let pt = ((w.min(h) * 0.036).clamp(13.0, 26.0) * cfg.text_scale).min(36.0);
    for (i, &(nx, ny, wi, word)) in nodes.iter().enumerate() {
        let is_active = word_idx == Some(wi);
        let is_sung = word_idx.is_some_and(|aw| wi < aw);
        let r = if is_active { 6.2 } else if is_sung { 4.2 } else { 3.2 };

        cr.arc(nx, ny, r, 0.0, TAU);
        set_rgb(
            cr,
            if is_active || is_sung { cfg.palette.highlight } else { cfg.palette.secondary },
            if is_active { 1.0 } else if is_sung { 0.80 } else { 0.45 },
        );
        let _ = cr.fill();

        let l = create_layout(
            cr,
            cfg.font,
            if is_active { pt * 1.24 } else { pt },
            if is_active { pango::Weight::Bold } else { pango::Weight::Medium },
            false,
        );
        l.set_text(word.text.trim());
        let (lw, lh) = l.pixel_size();
        let ly = if i % 2 == 0 { ny - f64::from(lh) - 16.0 } else { ny + 16.0 };
        set_rgb(
            cr,
            if is_active || is_sung { cfg.palette.text } else { cfg.palette.secondary },
            if is_active { 1.0 } else if is_sung { 0.78 } else { 0.45 },
        );
        cr.move_to(nx - f64::from(lw) * 0.5, ly);
        pangocairo::functions::show_layout(cr, &l);
    }

    let halo = 20.0 + 10.0 * cfg.audio_level.clamp(0.0, 1.0);
    let grad = cairo::RadialGradient::new(ox, oy, 2.0, ox, oy, halo);
    set_stop(&grad, 0.0, cfg.palette.text, 0.96);
    set_stop(&grad, 0.35, cfg.palette.highlight, 0.65);
    set_stop(&grad, 1.0, cfg.palette.highlight, 0.0);
    let _ = cr.set_source(&grad);
    cr.arc(ox, oy, halo, 0.0, TAU);
    let _ = cr.fill();

    cr.arc(ox, oy, 5.2, 0.0, TAU);
    set_rgb(cr, cfg.palette.text, 1.0);
    let _ = cr.fill();
}

/// Reel 2 (@needledesktop): Magazine / Stamp Lockup with stacked mixed-type blocks + rotated edge pill.
#[allow(clippy::too_many_arguments)]
fn draw_magazine_stamp(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }

    let base_pt = (w.min(h) * 0.095).clamp(22.0, 66.0) * cfg.text_scale;
    // Chunk into 2-3 word editorial rows
    let mut chunks: Vec<&[(usize, &LyricWord)]> = Vec::new();
    let per_row = if tokens.len() <= 4 { 2 } else { 3 };
    for ch in tokens.chunks(per_row) {
        chunks.push(ch);
    }

    let row_h = base_pt * 1.24;
    let total_h = chunks.len() as f64 * row_h;
    let start_y = h * 0.50 - total_h * 0.5;
    let left_x = w * 0.14;

    for (ri, ch) in chunks.iter().enumerate() {
        let cy = start_y + (ri as f64 + 0.5) * row_h;
        let mut x = left_x;
        for (ci, &(wi, word)) in ch.iter().enumerate() {
            let is_active = word_idx == Some(wi);
            let is_sung = word_idx.is_some_and(|aw| wi < aw);
            let italic = (ri + ci) % 3 == 1 && !is_active;
            let txt = if italic {
                word.text.trim().to_lowercase()
            } else {
                word.text.trim().to_uppercase()
            };
            let pt = if is_active { base_pt * 1.06 } else if italic { base_pt * 0.78 } else { base_pt };
            let l = create_layout(
                cr,
                if italic { LyricFont::Didot } else { LyricFont::Futura },
                pt,
                if is_active { pango::Weight::Heavy } else { pango::Weight::Bold },
                italic,
            );
            l.set_text(&txt);
            let (lw, lh) = l.pixel_size();
            let col = if is_active {
                cfg.palette.highlight
            } else if is_sung {
                cfg.palette.text
            } else {
                cfg.palette.secondary
            };
            let alpha = if is_active { 1.0 } else if is_sung { 0.92 } else { 0.52 };
            set_rgb(cr, col, alpha);
            cr.move_to(x, cy - f64::from(lh) * 0.5);
            pangocairo::functions::show_layout(cr, &l);
            x += f64::from(lw) + base_pt * 0.24;
        }
    }

    // Rotated vertical accent stamp pill along the right edge
    let pill_label = tokens
        .iter()
        .find(|(wi, _)| word_idx == Some(*wi))
        .or_else(|| tokens.last())
        .map(|(_, w)| w.text.trim().to_uppercase())
        .unwrap_or_else(|| "LIVE".into());
    let stamp_pt = (base_pt * 0.28).clamp(11.0, 18.0);
    let sl = create_layout(cr, LyricFont::Futura, stamp_pt, pango::Weight::Bold, false);
    sl.set_text(&pill_label);
    let (stw, sth) = sl.pixel_size();
    let pw = f64::from(stw) + 24.0;
    let ph = f64::from(sth) + 12.0;
    let _ = cr.save();
    let age = position_ms.saturating_sub(track.lines[line_idx].start_ms) as f64;
    let slide = ease_out_cubic((age / 280.0).clamp(0.0, 1.0));
    cr.translate(w * 0.87 + (1.0 - slide) * 18.0, h * 0.50);
    cr.rotate(-PI * 0.5);
    rounded_rect(cr, -pw * 0.5, -ph * 0.5, pw, ph, ph * 0.5);
    set_rgb(cr, cfg.palette.highlight, 0.94);
    let _ = cr.fill();
    cr.set_source_rgba(12.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 0.98);
    cr.move_to(-f64::from(stw) * 0.5, -f64::from(sth) * 0.5);
    pangocairo::functions::show_layout(cr, &sl);
    let _ = cr.restore();
}

/// Verci 2 Ship: 3D drifting lyric wall with inverted light highlight box on active word.
#[allow(clippy::too_many_arguments)]
fn draw_ship(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(line.start_ms) as f64;
    let enter = ease_out_cubic((age / 360.0).clamp(0.0, 1.0));
    let base_pt = (h * 0.072).clamp(18.0, 52.0) * cfg.text_scale;

    for offset in [-1isize, 2, 1, 0] {
        let idx = line_idx as isize + offset;
        if idx < 0 || idx >= track.lines.len() as isize {
            continue;
        }
        let idx = idx as usize;
        let is_cur = offset == 0;
        let shift = (offset as f64) + (1.0 - enter);
        let scale = (1.0 - shift.abs() * 0.14).clamp(0.62, 1.0);
        let x_drift = w * 0.5 + shift * w * 0.035;
        let y = h * 0.50 + shift * h * 0.17;
        let alpha = if is_cur { 0.96 } else { (0.48 - shift.abs() * 0.14).clamp(0.14, 0.50) };

        draw_kinetic_row_line(
            cr,
            x_drift,
            y,
            w * 0.80,
            &track.lines[idx],
            is_cur,
            if is_cur { word_idx } else { None },
            position_ms,
            base_pt * scale,
            alpha,
            cfg,
            false,
            is_cur,
            false,
        );
    }
}

/// Verci 2 Fisheye & FisheyeVisual: 5-word cylindrical lens stack.
#[allow(clippy::too_many_arguments)]
fn draw_fisheye(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
    show_icons: bool,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }
    let center_ti = word_idx
        .and_then(|aw| tokens.iter().position(|(wi, _)| *wi == aw))
        .unwrap_or(0);
    let base_pt = (h * 0.105).clamp(24.0, 74.0) * cfg.text_scale;

    for off in [-2isize, 2, -1, 1, 0] {
        let ti = center_ti as isize + off;
        if ti < 0 || ti >= tokens.len() as isize {
            continue;
        }
        let (_wi, word) = tokens[ti as usize];
        let is_cur = off == 0;
        let d = off.abs() as f64;
        let scale_x = (1.0 - d * 0.16).clamp(0.55, 1.0);
        let scale_y = (1.0 - d * 0.28).clamp(0.38, 1.0);
        let y = h * 0.50 + (off as f64) * h * (0.145 - d * 0.015);
        let alpha = if is_cur { 1.0 } else { (0.62 - d * 0.20).clamp(0.18, 0.70) };

        let _ = cr.save();
        cr.translate(w * 0.5, y);
        cr.scale(scale_x, scale_y);

        let l = create_layout(
            cr,
            cfg.font,
            base_pt,
            if is_cur { pango::Weight::Heavy } else { pango::Weight::Semibold },
            false,
        );
        l.set_text(word.text.trim());
        let (lw, lh) = l.pixel_size();
        let has_icon = show_icons && word_visual_kind(word).is_some();
        let extra = if has_icon { base_pt * 0.95 } else { 0.0 };
        let total_w = f64::from(lw) + extra;

        let age = position_ms.saturating_sub(word.start_ms) as f64;
        let pop = if is_cur { 1.0 + 0.04 * spring_bump((age / 220.0).clamp(0.0, 1.0)) } else { 1.0 };
        cr.scale(pop, pop);

        set_rgb(
            cr,
            if is_cur { cfg.palette.highlight } else { cfg.palette.secondary },
            alpha,
        );
        cr.move_to(-total_w * 0.5, -f64::from(lh) * 0.5);
        pangocairo::functions::show_layout(cr, &l);

        if has_icon {
            if let Some(kind) = word_visual_kind(word) {
                draw_vector_glyph(
                    cr,
                    kind,
                    -total_w * 0.5 + f64::from(lw) + extra * 0.55,
                    0.0,
                    base_pt * 0.78,
                    if is_cur { cfg.palette.highlight } else { cfg.palette.secondary },
                    alpha,
                );
            }
        }
        let _ = cr.restore();
    }
}

/// Verci 2 Visual: centered kinetic phrase stack with matched vector icons.
#[allow(clippy::too_many_arguments)]
fn draw_visual(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.080).clamp(20.0, 56.0) * cfg.text_scale;
    draw_kinetic_row_line(
        cr,
        w * 0.5,
        h * 0.48,
        w * 0.84,
        &track.lines[line_idx],
        true,
        word_idx,
        position_ms,
        base_pt,
        0.98,
        cfg,
        false,
        true,
        true,
    );
    if let Some(next) = track.lines.get(line_idx + 1) {
        draw_kinetic_row_line(
            cr,
            w * 0.5,
            h * 0.68,
            w * 0.78,
            next,
            false,
            None,
            position_ms,
            base_pt * 0.56,
            0.42,
            cfg,
            false,
            false,
            true,
        );
    }
}

/// Verci 2 Codestyle & CodestyleVisual: multi-line TypeScript IDE canvas with blinking red caret.
#[allow(clippy::too_many_arguments)]
fn draw_codestyle(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
    show_icons: bool,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }
    let pt = ((w.min(h) * 0.044).clamp(15.0, 32.0) * cfg.text_scale).min(46.0);
    let card_w = (w * 0.76).min(860.0);
    let card_h = (h * 0.46).min(340.0);
    let x0 = (w - card_w) * 0.5;
    let y0 = (h - card_h) * 0.5;

    rounded_rect(cr, x0, y0, card_w, card_h, 16.0);
    cr.set_source_rgba(11.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0, 0.84);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.12);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Window dots
    for (i, (r, g, b)) in [(0.98, 0.38, 0.35), (0.98, 0.74, 0.25), (0.20, 0.80, 0.42)].iter().enumerate() {
        cr.set_source_rgba(*r, *g, *b, 0.90);
        cr.arc(x0 + 22.0 + i as f64 * 16.0, y0 + 20.0, 4.5, 0.0, TAU);
        let _ = cr.fill();
    }

    let mono = LyricFont::SfPro;
    let line_h = pt * 1.55;
    let code_x = x0 + 54.0;
    let mut y = y0 + 54.0;

    // Comment header
    let comment_l = create_layout(cr, mono, pt * 0.74, pango::Weight::Normal, true);
    comment_l.set_text(&format!("// {} — {}", track.title, track.artist));
    set_rgb(cr, cfg.palette.secondary, 0.55);
    cr.move_to(code_x, y);
    pangocairo::functions::show_layout(cr, &comment_l);
    y += line_h * 0.95;

    // Active highlight row
    rounded_rect(cr, x0 + 12.0, y - 4.0, card_w - 24.0, line_h * 1.35, 8.0);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.055);
    let _ = cr.fill();

    // Line numbers
    for n in 1..=3 {
        let num_l = create_layout(cr, mono, pt * 0.74, pango::Weight::Normal, false);
        num_l.set_text(&format!("{n}"));
        set_rgb(cr, cfg.palette.secondary, 0.35);
        cr.move_to(x0 + 22.0, y + (n - 1) as f64 * line_h * 0.92);
        pangocairo::functions::show_layout(cr, &num_l);
    }

    let kw_l = create_layout(cr, mono, pt, pango::Weight::Semibold, false);
    kw_l.set_text("const lyric = \"");
    let (kw_w, _) = kw_l.pixel_size();
    set_rgb(cr, cfg.palette.highlight, 0.92);
    cr.move_to(code_x, y);
    pangocairo::functions::show_layout(cr, &kw_l);

    let mut cx = code_x + f64::from(kw_w);
    let max_cx = x0 + card_w - 36.0;
    for &(wi, word) in &tokens {
        let is_active = word_idx == Some(wi);
        let is_sung = word_idx.is_none_or(|aw| wi <= aw);
        if !is_sung {
            break;
        }
        let txt = if is_active {
            let dur = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
            let frac = (position_ms.saturating_sub(word.start_ms) as f64 / dur).clamp(0.05, 1.0);
            let chars = word.text.trim().chars().count();
            let take = ((chars as f64) * frac).ceil() as usize;
            word.text.trim().chars().take(take.max(1)).collect::<String>()
        } else {
            word.text.trim().to_string()
        };

        let wl = create_layout(cr, mono, pt, pango::Weight::Medium, false);
        wl.set_text(&txt);
        let (ww, wh) = wl.pixel_size();
        if cx + f64::from(ww) > max_cx {
            cx = code_x + 24.0;
            y += line_h * 0.92;
        }
        set_rgb(cr, cfg.palette.text, if is_active { 1.0 } else { 0.85 });
        cr.move_to(cx, y);
        pangocairo::functions::show_layout(cr, &wl);
        cx += f64::from(ww) + pt * 0.25;

        if show_icons {
            if let Some(kind) = word_visual_kind(word) {
                draw_vector_glyph(cr, kind, cx + pt * 0.25, y + f64::from(wh) * 0.5, pt * 0.72, cfg.palette.highlight, 0.9);
                cx += pt * 0.75;
            }
        }
    }

    // Blinking red/coral cursor
    let blink = ((position_ms / 380) % 2) == 0;
    if blink {
        cr.set_source_rgba(251.0 / 255.0, 110.0 / 255.0, 144.0 / 255.0, 0.95);
        rounded_rect(cr, cx, y + 3.0, 3.0, pt * 1.12, 1.5);
        let _ = cr.fill();
    }
}

/// Verci 2 Branches: Organic line draws itself and lights a node per word.
#[allow(clippy::too_many_arguments)]
fn draw_branches(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    _position_ms: u64,
    cfg: &RenderConfig,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }
    let n = tokens.len();
    let margin_x = w * 0.14;
    let span = (w - margin_x * 2.0).max(160.0);
    let cy = h * 0.52;
    let mut pts = Vec::with_capacity(n);
    for (i, &(wi, word)) in tokens.iter().enumerate() {
        let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
        let nx = margin_x + t * span;
        let ny = cy + ((i as f64 * 1.45 + line_idx as f64).sin()) * h * 0.09;
        pts.push((nx, ny, wi, word));
    }

    set_rgb(cr, cfg.palette.secondary, 0.34);
    cr.set_line_width(2.0);
    for (i, &(nx, ny, _, _)) in pts.iter().enumerate() {
        if i == 0 {
            cr.move_to(nx, ny);
        } else {
            let (px, py, _, _) = pts[i - 1];
            let mx = (px + nx) * 0.5;
            cr.curve_to(mx, py, mx, ny, nx, ny);
        }
    }
    let _ = cr.stroke();

    let pt = ((w.min(h) * 0.038).clamp(14.0, 26.0) * cfg.text_scale).min(38.0);
    for (i, &(nx, ny, wi, word)) in pts.iter().enumerate() {
        let active = word_idx == Some(wi);
        let sung = word_idx.is_some_and(|aw| wi < aw);
        cr.arc(nx, ny, if active { 6.5 } else { 3.5 }, 0.0, TAU);
        set_rgb(
            cr,
            if active || sung { cfg.palette.highlight } else { cfg.palette.secondary },
            if active { 1.0 } else if sung { 0.78 } else { 0.45 },
        );
        let _ = cr.fill();

        let l = create_layout(cr, cfg.font, if active { pt * 1.25 } else { pt }, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
        l.set_text(word.text.trim());
        let (lw, lh) = l.pixel_size();
        let ly = if i % 2 == 0 { ny - f64::from(lh) - 14.0 } else { ny + 14.0 };
        set_rgb(cr, if active || sung { cfg.palette.text } else { cfg.palette.secondary }, if active { 1.0 } else if sung { 0.80 } else { 0.46 });
        cr.move_to(nx - f64::from(lw) * 0.5, ly);
        pangocairo::functions::show_layout(cr, &l);
    }
}

/// Verci 2 Web: Each line spun into a spider's web, one strand per word.
#[allow(clippy::too_many_arguments)]
fn draw_web(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    _position_ms: u64,
    cfg: &RenderConfig,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }
    let cx = w * 0.5;
    let cy = h * 0.52;
    let n = tokens.len().max(3);
    let rad = w.min(h) * 0.30;

    set_rgb(cr, cfg.palette.secondary, 0.24);
    cr.set_line_width(1.2);
    for ring in [0.35, 0.65, 1.0] {
        for i in 0..n {
            let a0 = (i as f64 / n as f64) * TAU - PI * 0.5;
            let a1 = (((i + 1) % n) as f64 / n as f64) * TAU - PI * 0.5;
            cr.move_to(cx + a0.cos() * rad * ring, cy + a0.sin() * rad * ring);
            cr.line_to(cx + a1.cos() * rad * ring, cy + a1.sin() * rad * ring);
        }
    }
    let _ = cr.stroke();

    let pt = ((w.min(h) * 0.036).clamp(13.0, 25.0) * cfg.text_scale).min(36.0);
    for (i, &(wi, word)) in tokens.iter().enumerate() {
        let a = (i as f64 / tokens.len() as f64) * TAU - PI * 0.5;
        let px = cx + a.cos() * rad;
        let py = cy + a.sin() * rad * 0.84;
        let active = word_idx == Some(wi);
        let sung = word_idx.is_some_and(|aw| wi < aw);

        set_rgb(
            cr,
            if active || sung { cfg.palette.highlight } else { cfg.palette.secondary },
            if active { 0.85 } else if sung { 0.45 } else { 0.18 },
        );
        cr.set_line_width(if active { 2.0 } else { 1.1 });
        cr.move_to(cx, cy);
        cr.line_to(px, py);
        let _ = cr.stroke();

        let l = create_layout(cr, cfg.font, if active { pt * 1.25 } else { pt }, if active { pango::Weight::Bold } else { pango::Weight::Medium }, false);
        l.set_text(word.text.trim());
        let (lw, lh) = l.pixel_size();
        set_rgb(cr, if active || sung { cfg.palette.text } else { cfg.palette.secondary }, if active { 1.0 } else if sung { 0.80 } else { 0.45 });
        cr.move_to(px - f64::from(lw) * 0.5, py - f64::from(lh) * 0.5);
        pangocairo::functions::show_layout(cr, &l);
    }
}

/// Verci 2 Constellation: 4-point diamond stars joined by thin lines, active word enlarged under its star.
#[allow(clippy::too_many_arguments)]
fn draw_constellation(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    _position_ms: u64,
    cfg: &RenderConfig,
) {
    let tokens = non_space_tokens(&track.lines[line_idx]);
    if tokens.is_empty() {
        return;
    }
    let n = tokens.len();
    let margin_x = w * 0.15;
    let span = (w - margin_x * 2.0).max(160.0);
    let mut stars = Vec::with_capacity(n);
    for (i, &(wi, word)) in tokens.iter().enumerate() {
        let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
        let sx = margin_x + t * span;
        let sy = h * 0.46 + ((i as f64 * 2.1 + line_idx as f64 * 0.7).cos()) * h * 0.11;
        stars.push((sx, sy, wi, word));
    }

    set_rgb(cr, cfg.palette.secondary, 0.30);
    cr.set_line_width(1.2);
    for (i, &(sx, sy, _, _)) in stars.iter().enumerate() {
        if i == 0 {
            cr.move_to(sx, sy);
        } else {
            cr.line_to(sx, sy);
        }
    }
    let _ = cr.stroke();

    let pt = ((w.min(h) * 0.036).clamp(13.0, 26.0) * cfg.text_scale).min(38.0);
    for &(sx, sy, wi, word) in &stars {
        let active = word_idx == Some(wi);
        let sung = word_idx.is_some_and(|aw| wi < aw);
        draw_vector_glyph(
            cr,
            "star",
            sx,
            sy,
            if active { 22.0 } else { 11.0 },
            if active || sung { cfg.palette.highlight } else { cfg.palette.secondary },
            if active { 1.0 } else if sung { 0.80 } else { 0.45 },
        );
        let l = create_layout(
            cr,
            cfg.font,
            if active { pt * 1.32 } else { pt },
            if active { pango::Weight::Bold } else { pango::Weight::Medium },
            false,
        );
        l.set_text(word.text.trim());
        let (lw, _) = l.pixel_size();
        set_rgb(cr, if active || sung { cfg.palette.text } else { cfg.palette.secondary }, if active { 1.0 } else if sung { 0.78 } else { 0.45 });
        cr.move_to(sx - f64::from(lw) * 0.5, sy + if active { 18.0 } else { 14.0 });
        pangocairo::functions::show_layout(cr, &l);
    }
}

/// Verci 2 Native Design: iOS iMessage thread preserving Apple native bubble colors.
#[allow(clippy::too_many_arguments)]
fn draw_native_design(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let sheet_w = (w * 0.62).clamp(320.0, 580.0);
    let x0 = (w - sheet_w) * 0.5;
    let pt = ((w.min(h) * 0.032).clamp(14.0, 22.0) * cfg.text_scale).min(30.0);

    // Subtle dark header chip ("Now Playing · Artist")
    let hdr_l = create_layout(cr, LyricFont::SfPro, 12.5, pango::Weight::Semibold, false);
    let hdr_txt = if track.artist.is_empty() {
        track.title.clone()
    } else {
        format!("{} · {}", track.title, track.artist)
    };
    hdr_l.set_text(&hdr_txt);
    let (hw, hh) = hdr_l.pixel_size();
    let pill_w = (f64::from(hw) + 28.0).min(sheet_w);
    rounded_rect(cr, (w - pill_w) * 0.5, h * 0.16, pill_w, f64::from(hh) + 12.0, 99.0);
    cr.set_source_rgba(38.0 / 255.0, 38.0 / 255.0, 41.0 / 255.0, 0.85);
    let _ = cr.fill();
    cr.set_source_rgba(244.0 / 255.0, 244.0 / 255.0, 245.0 / 255.0, 0.82);
    cr.move_to((w - f64::from(hw)) * 0.5, h * 0.16 + 6.0);
    pangocairo::functions::show_layout(cr, &hdr_l);

    let first = line_idx.saturating_sub(2);
    let last = (line_idx + 1).min(track.lines.len().saturating_sub(1));
    let mut y = h * 0.29;

    for idx in first..=last {
        let line = &track.lines[idx];
        let is_cur = idx == line_idx;
        let outgoing = idx % 2 == 1;
        let alpha = if is_cur { 1.0 } else if idx < line_idx { 0.62 } else { 0.42 };

        let l = create_layout(cr, LyricFont::SfPro, pt, pango::Weight::Medium, false);
        l.set_width(((sheet_w * 0.72) * f64::from(pango::SCALE)) as i32);
        l.set_wrap(pango::WrapMode::WordChar);
        l.set_text(&line.plain_text());
        if is_cur {
            if let Some(wi) = word_idx {
                let start = line.words[..wi].iter().map(|wd| wd.text.len()).sum::<usize>();
                let end = start + line.words[wi].text.len();
                let mut bold = pango::AttrInt::new_weight(pango::Weight::Bold);
                bold.set_start_index(start as u32);
                bold.set_end_index(end as u32);
                let attrs = l.attributes().unwrap_or_default();
                attrs.insert(bold);
                l.set_attributes(Some(&attrs));
            }
        }
        let (tw, th) = l.pixel_size();
        let bw = f64::from(tw) + 28.0;
        let bh = f64::from(th) + 18.0;
        let bx = if outgoing { x0 + sheet_w - bw } else { x0 };
        let age = position_ms.saturating_sub(line.start_ms) as f64;
        let slide_y = if is_cur { (1.0 - ease_out_cubic((age / 220.0).clamp(0.0, 1.0))) * 10.0 } else { 0.0 };

        rounded_rect(cr, bx, y + slide_y, bw, bh, 18.0);
        if outgoing {
            cr.set_source_rgba(10.0 / 255.0, 132.0 / 255.0, 1.0, alpha);
        } else {
            cr.set_source_rgba(38.0 / 255.0, 38.0 / 255.0, 41.0 / 255.0, alpha * 0.94);
        }
        let _ = cr.fill();

        // Subtle curved iMessage tail on bubble corner
        let tail_x = if outgoing { bx + bw - 3.0 } else { bx + 3.0 };
        let tail_dir = if outgoing { 1.0 } else { -1.0 };
        let ty = y + slide_y + bh;
        cr.move_to(tail_x - tail_dir * 8.0, ty - 6.0);
        cr.curve_to(tail_x, ty, tail_x + tail_dir * 7.0, ty + 2.0, tail_x + tail_dir * 7.0, ty + 1.0);
        cr.curve_to(tail_x + tail_dir * 1.0, ty - 2.0, tail_x, ty - 9.0, tail_x, ty - 14.0);
        cr.close_path();
        let _ = cr.fill();

        cr.set_source_rgba(1.0, 1.0, 1.0, alpha);
        cr.move_to(bx + 14.0, y + slide_y + 9.0);
        pangocairo::functions::show_layout(cr, &l);

        y += bh + 12.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verselyr_core::model::{LyricSource, TimingMode};

    fn demo_track() -> LyricTrack {
        let mk = |text: &str, start_ms: u64, end_ms: u64| LyricWord {
            text: text.to_string(),
            start_ms,
            end_ms,
            is_whitespace: text.trim().is_empty(),
            icon_emoji: None,
            icon_nerd: None,
        };
        LyricTrack {
            title: "Midnight".into(),
            artist: "Nova".into(),
            source: LyricSource::Demo,
            timing_mode: TimingMode::WordLevel,
            duration_gap_ms: 0,
            lines: vec![
                LyricLine {
                    start_ms: 0,
                    end_ms: 2_000,
                    words: vec![
                        mk("Cut ", 0, 500),
                        mk("into ", 500, 1_000),
                        mk("neon ", 1_000, 1_500),
                        mk("lights", 1_500, 2_000),
                    ],
                },
                LyricLine {
                    start_ms: 2_000,
                    end_ms: 4_000,
                    words: vec![mk("Star ", 2_000, 3_000), mk("bright", 3_000, 4_000)],
                },
            ],
        }
    }

    #[test]
    fn all_26_styles_render_pixels_cleanly() {
        let track = demo_track();
        for style in LyricStyle::ALL {
            let mut surf = cairo::ImageSurface::create(cairo::Format::ARgb32, 640, 360).unwrap();
            {
                let cr = cairo::Context::new(&surf).unwrap();
                let cfg = RenderConfig {
                    style,
                    font: LyricFont::SfPro,
                    text_scale: 1.0,
                    palette: LyricPalette::default(),
                    audio_level: 0.4,
                    bass_level: 0.5,
                    mid_level: 0.45,
                    treble_level: 0.35,
                    beat_level: 0.6,
                    reduced_motion: false,
                };
                draw_lyrics(&cr, 640.0, 360.0, Some(&track), 700, &cfg);
            }
            surf.flush();
            let data = surf.data().unwrap();
            let lit = data.chunks_exact(4).filter(|px| px[0] > 20 || px[1] > 20 || px[2] > 20).count();
            assert!(lit > 40, "Style {:?} rendered too few pixels ({lit})", style);
        }
    }
}
