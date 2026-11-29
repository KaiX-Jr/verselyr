use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use gtk4::cairo;
use gtk4::pango;
use verselyr_core::model::{LyricLine, LyricPalette, LyricTrack, LyricWord, RgbColor, TimingMode};
use verselyr_core::palette::ArtworkData;

use crate::styles::{LyricFont, LyricStyle};

pub struct RenderConfig {
    pub style: LyricStyle,
    pub font: LyricFont,
    pub text_scale: f64,
    pub palette: LyricPalette,
    pub audio_level: f64,
    pub artwork: Option<Arc<ArtworkData>>,
    pub duration_ms: Option<u64>,
    pub reduced_motion: bool,
}

/// Convert premultiplied/straight `ArtworkData` RGBA into a Cairo ARGB32 image surface.
pub fn artwork_to_cairo_surface(art: &ArtworkData) -> Option<cairo::ImageSurface> {
    let mut pixels = Vec::with_capacity(art.rgba.len());
    for rgba in art.rgba.chunks_exact(4) {
        let a = u32::from(rgba[3]);
        let pm = |v| (u32::from(v) * a + 127) / 255;
        let native = a << 24 | pm(rgba[0]) << 16 | pm(rgba[1]) << 8 | pm(rgba[2]);
        pixels.extend_from_slice(&native.to_ne_bytes());
    }
    cairo::ImageSurface::create_for_data(
        pixels,
        cairo::Format::ARgb32,
        art.width as i32,
        art.height as i32,
        art.width as i32 * 4,
    )
    .ok()
}

/// Export a standalone 1600x900 PNG card of the current synced frame for sharing.
pub fn export_lyric_card_png(
    path: &std::path::Path,
    track: Option<&LyricTrack>,
    position_ms: u64,
    cfg: &RenderConfig,
) -> Result<(), String> {
    let w = 1600i32;
    let h = 900i32;
    let mut surf = cairo::ImageSurface::create(cairo::Format::ARgb32, w, h)
        .map_err(|e| format!("Failed to allocate image surface: {e}"))?;
    {
        let cr = cairo::Context::new(&surf).map_err(|e| format!("Cairo context error: {e}"))?;
        let wf = f64::from(w);
        let hf = f64::from(h);

        let bg = cairo::LinearGradient::new(0.0, 0.0, wf, hf);
        let p = cfg.palette;
        bg.add_color_stop_rgb(
            0.0,
            (f64::from(p.secondary.r) * 0.14 / 255.0).max(0.035),
            (f64::from(p.secondary.g) * 0.14 / 255.0).max(0.038),
            (f64::from(p.secondary.b) * 0.14 / 255.0).max(0.055),
        );
        bg.add_color_stop_rgb(0.52, 0.038, 0.042, 0.058);
        bg.add_color_stop_rgb(
            1.0,
            (f64::from(p.highlight.r) * 0.18 / 255.0).max(0.045),
            (f64::from(p.highlight.g) * 0.18 / 255.0).max(0.042),
            (f64::from(p.highlight.b) * 0.18 / 255.0).max(0.062),
        );
        let _ = cr.set_source(&bg);
        let _ = cr.paint();

        let glow = cairo::RadialGradient::new(wf * 0.5, hf * 0.45, 20.0, wf * 0.5, hf * 0.48, wf * 0.52);
        set_rgb_stop(&glow, 0.0, p.highlight, 0.16);
        set_rgb_stop(&glow, 1.0, p.secondary, 0.0);
        let _ = cr.set_source(&glow);
        let _ = cr.paint();

        draw_lyrics(&cr, wf, hf, track, position_ms, cfg);

        if let Some(t) = track {
            let sig = if t.artist.is_empty() {
                t.title.clone()
            } else {
                format!("{} — {}   ·   Verselyr", t.artist, t.title)
            };
            let foot = create_styled_layout(&cr, LyricFont::Sans, 14.0, pango::Weight::Medium);
            foot.set_text(&sig);
            let (fw, fh) = foot.pixel_size();
            set_rgb(&cr, p.secondary, 0.56);
            cr.move_to((wf - f64::from(fw)) * 0.5, hf - f64::from(fh) - 28.0);
            pangocairo::functions::show_layout(&cr, &foot);
        }
    }
    surf.flush();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create export folder: {e}"))?;
    }
    let stride = surf.stride() as usize;
    let data = surf
        .data()
        .map_err(|e| format!("Could not lock surface pixels: {e}"))?;
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let src = y * stride + x * 4;
            let dst = (y * w as usize + x) * 4;
            let b = data[src];
            let g = data[src + 1];
            let r = data[src + 2];
            let a = data[src + 3];
            if a == 255 {
                rgba[dst] = r;
                rgba[dst + 1] = g;
                rgba[dst + 2] = b;
                rgba[dst + 3] = 255;
            } else if a > 0 {
                let af = f32::from(a);
                rgba[dst] = ((f32::from(r) * 255.0) / af).round().clamp(0.0, 255.0) as u8;
                rgba[dst + 1] = ((f32::from(g) * 255.0) / af).round().clamp(0.0, 255.0) as u8;
                rgba[dst + 2] = ((f32::from(b) * 255.0) / af).round().clamp(0.0, 255.0) as u8;
                rgba[dst + 3] = a;
            }
        }
    }
    let img = image::RgbaImage::from_raw(w as u32, h as u32, rgba)
        .ok_or_else(|| "Invalid RGBA buffer size".to_string())?;
    img.save(path)
        .map_err(|e| format!("PNG write error: {e}"))?;
    Ok(())
}

fn set_rgb_stop(grad: &cairo::RadialGradient, offset: f64, c: RgbColor, alpha: f64) {
    grad.add_color_stop_rgba(
        offset,
        f64::from(c.r) / 255.0,
        f64::from(c.g) / 255.0,
        f64::from(c.b) / 255.0,
        alpha,
    );
}

fn sung_trail_color(palette: LyricPalette, active_word: Option<usize>, wi: usize) -> RgbColor {
    let trail = match active_word.map(|aw| aw.saturating_sub(wi)) {
        Some(1) => 0.46,
        Some(2) => 0.20,
        _ => 0.0,
    };
    lerp_rgb(palette.text, palette.highlight, trail)
}

/// Render the active lyric frame onto a Cairo surface (`width x height`).
pub fn draw_lyrics(
    cr: &cairo::Context,
    width: f64,
    height: f64,
    track: Option<&LyricTrack>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    cr.set_antialias(cairo::Antialias::Best);
    let Some(track) = track else {
        draw_centered_message(cr, width, height, "Play a song or toggle Demo mode", cfg);
        return;
    };

    if track.lines.is_empty() {
        let message = if track.timing_mode == TimingMode::Instrumental {
            "Instrumental track"
        } else {
            "No timed lyrics for this track"
        };
        draw_centered_message(cr, width, height, message, cfg);
        return;
    }

    let Some((active_line_idx, active_word_idx)) = track.active_at(position_ms) else {
        return;
    };

    if cfg.reduced_motion {
        draw_static_lyric(cr, width, height, &track.lines[active_line_idx], active_word_idx, cfg);
        return;
    }

    match cfg.style {
        LyricStyle::Ship => draw_ship(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Visual => draw_visual(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Fisheye | LyricStyle::FisheyeVisual => draw_fisheye_word_stack(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Codestyle | LyricStyle::CodestyleVisual => draw_codestyle(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Constellation | LyricStyle::Branches | LyricStyle::Web => draw_motion_scene(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::NativeDesign => draw_native_design_cards(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::MessagesThread => draw_native_chat(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Glitch => draw_glitch_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::SplitFlap => draw_split_flap(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::DynamicText => draw_dynamic_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::ShimmerText => draw_shimmer_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Typewriter => draw_typewriter_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::MatrixText => draw_matrix_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::SlicedText => draw_sliced_text(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::LiquidMorph => draw_liquid_morph(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::NeonPulse => draw_neon_pulse(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::DepthTunnel => draw_depth_tunnel(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::Spotlight => draw_spotlight(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::AppleScroll => draw_apple_scroll(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::EditorialSplit => draw_editorial_split(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::WaveRider => draw_wave_rider(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::CinemaFade => draw_cinema_fade(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::LinerNotes => draw_liner_notes(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::PulseRibbon => draw_pulse_ribbon(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::VinylSpin => draw_vinyl_spin(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::CassetteTape => draw_cassette_tape(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::PolaroidCard => draw_polaroid_card(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::SpectrumStage => draw_spectrum_stage(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::KaraokeSweep => draw_karaoke_sweep(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::KineticPoster => draw_kinetic_poster(
            cr,
            width,
            height,
            track,
            active_line_idx,
            active_word_idx,
            position_ms,
            cfg,
        ),
        LyricStyle::SyncedTranscript => {
            draw_transcript_preview(cr, width, height, track, active_line_idx, active_word_idx, cfg);
        }
    }
}

fn draw_static_lyric(
    cr: &cairo::Context,
    width: f64,
    height: f64,
    line: &LyricLine,
    active_word: Option<usize>,
    cfg: &RenderConfig,
) {
    let pt = ((width.min(height) * 0.066).clamp(22.0, 51.0) * cfg.text_scale).min(74.0);
    let layout = create_styled_layout(cr, cfg.font, pt, pango::Weight::Semibold);
    layout.set_width((width * 0.82 * f64::from(pango::SCALE)) as i32);
    layout.set_height((height * 0.65 * f64::from(pango::SCALE)) as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_wrap(pango::WrapMode::WordChar);
    layout.set_ellipsize(pango::EllipsizeMode::End);
    layout.set_text(&line.plain_text());
    if let Some(index) = active_word {
        let start = line.words[..index].iter().map(|word| word.text.len()).sum::<usize>();
        let end = start + line.words[index].text.len();
        let color = cfg.palette.highlight;
        let mut highlight = pango::AttrColor::new_foreground(
            u16::from(color.r) * 257, u16::from(color.g) * 257, u16::from(color.b) * 257,
        );
        highlight.set_start_index(start as u32);
        highlight.set_end_index(end as u32);
        let attrs = layout.attributes().unwrap_or_default();
        attrs.insert(highlight);
        layout.set_attributes(Some(&attrs));
    }
    let (_, text_height) = layout.pixel_size();
    set_rgb(cr, cfg.palette.text, 1.0);
    cr.move_to(width * 0.09, (height - f64::from(text_height)) * 0.5);
    pangocairo::functions::show_layout(cr, &layout);
}

fn draw_centered_message(cr: &cairo::Context, w: f64, h: f64, msg: &str, cfg: &RenderConfig) {
    let layout = create_styled_layout(cr, cfg.font, 20.0 * cfg.text_scale, pango::Weight::Medium);
    layout.set_text(msg);
    let (tw, th) = layout.pixel_size();
    set_rgb(cr, cfg.palette.secondary, 0.80);
    cr.move_to((w - tw as f64) * 0.5, (h - th as f64) * 0.5);
    pangocairo::functions::show_layout(cr, &layout);
}

fn measure_kinetic_line_height(
    cr: &cairo::Context,
    max_width: f64,
    line: &LyricLine,
    pt: f64,
    font: LyricFont,
) -> f64 {
    let tmp = create_styled_layout(cr, font, pt, font.weight());
    let mut rows = 1usize;
    let mut row_w = 0.0;
    for word in &line.words {
        tmp.set_text(&word.text);
        let (ww, _) = tmp.pixel_size();
        let ww = ww as f64;
        if row_w > 0.0 && row_w + ww > max_width && !word.is_whitespace {
            rows += 1;
            row_w = 0.0;
        }
        row_w += ww;
    }
    rows as f64 * pt * 1.38
}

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
    let base_pt = (h * 0.076).clamp(18.0, 56.0) * cfg.text_scale;
    let max_w = w * 0.84;

    // Smooth vertical spring scroll-in at line onset (320ms ease-out).
    let active_line = &track.lines[line_idx];
    let line_age = position_ms.saturating_sub(active_line.start_ms) as f64;
    let line_enter = ease_out_cubic((line_age / 320.0).clamp(0.0, 1.0));
    let scroll_offset = (1.0 - line_enter) * base_pt * 0.72;

    let center_y = h * 0.50 + scroll_offset;
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, base_pt, cfg.font);
    let pad = base_pt * 0.62;

    for offset in -1isize..=1 {
        let idx = line_idx as isize + offset;
        if idx < 0 || idx >= track.lines.len() as isize {
            continue;
        }
        let idx = idx as usize;
        let is_current = idx == line_idx;

        let scale = if is_current {
            1.0
        } else if offset < 0 {
            0.70
        } else {
            0.74
        };
        let alpha = if is_current {
            0.78 + 0.22 * line_enter
        } else if offset < 0 {
            0.28
        } else {
            0.34
        };

        let y = if is_current {
            center_y
        } else {
            let side_h =
                measure_kinetic_line_height(cr, max_w, &track.lines[idx], base_pt * scale, cfg.font);
            center_y + (offset as f64) * (active_h * 0.5 + side_h * 0.5 + pad)
        };

        let _ = !is_current;

        draw_kinetic_word_line(
            cr,
            w * 0.5,
            y,
            max_w,
            &track.lines[idx],
            is_current,
            word_idx,
            position_ms,
            base_pt * scale,
            alpha,
            cfg,
            false,
        );
    }
}

/// Verci "Visual" style: dynamically stacked phrase hierarchy, slanted highlight banner, and bold vector icons.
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
    let line = &track.lines[line_idx];
    let words: Vec<(usize, &LyricWord)> = line
        .words
        .iter()
        .enumerate()
        .filter(|(_, wd)| !wd.is_whitespace)
        .collect();
    if words.is_empty() {
        return;
    }

    let current = word_idx
        .and_then(|active| words.iter().position(|&(idx, _)| idx == active))
        .unwrap_or_else(|| if position_ms >= line.end_ms { words.len() - 1 } else { 0 });
    let start = (current / 3 * 3).min(words.len().saturating_sub(3));
    let phrase = &words[start..(start + 3).min(words.len())];
    let age = position_ms.saturating_sub(phrase[0].1.start_ms) as f64;
    let enter = ease_out_cubic((age / 220.0).clamp(0.0, 1.0));
    let hero = ((h * 0.16).clamp(28.0, 88.0) * cfg.text_scale).min(h * 0.24);

    for (row, &(idx, word)) in phrase.iter().enumerate() {
        let active = word_idx == Some(idx);
        let sung = word_idx.is_some_and(|active| idx < active);
        let (scale, tilt) = match (phrase.len(), row) {
            (3, 0) => (0.62, -0.018),
            (3, 2) => (0.68, 0.014),
            _ => (1.0, 0.0),
        };
        let pt = hero * scale;
        let icon = word_symbol(word);
        let icon_space = if icon.is_some() { pt * 0.90 } else { 0.0 };
        let layout = create_styled_layout(cr, cfg.font, pt, pango::Weight::Semibold);
        layout.set_text(word.text.trim());
        layout.set_width((w * 0.78 - icon_space).max(1.0) as i32 * pango::SCALE);
        layout.set_ellipsize(pango::EllipsizeMode::End);
        let (tw, th) = layout.pixel_size();
        let x = -(tw as f64 + icon_space) * 0.5;
        let y = -(th as f64) * 0.5;
        let center = h * 0.50 + (row as f64 - (phrase.len() - 1) as f64 * 0.5) * hero * 1.12;
        let _ = cr.save();
        cr.translate(w * 0.5, center + (1.0 - enter) * 10.0);
        cr.rotate(tilt);

        let alpha = if active {
            1.0
        } else if sung {
            0.82
        } else {
            0.40
        };
        let word_col = if active {
            cfg.palette.highlight
        } else if sung {
            sung_trail_color(cfg.palette, word_idx, idx)
        } else {
            cfg.palette.secondary
        };

        cr.set_source_rgba(0.0, 0.0, 0.0, 0.35 * alpha);
        cr.move_to(x, y + 1.5);
        fill_vector_layout(cr, &layout);

        set_rgb(cr, word_col, alpha);
        cr.move_to(x, y);
        fill_vector_layout(cr, &layout);

        if active {
            let line_y = y + th as f64 + 4.0;
            rounded_rect(cr, x, line_y, tw as f64, 2.5, 1.25);
            set_rgb(cr, cfg.palette.highlight, 0.90);
            let _ = cr.fill();
        }
        if let Some(kind) = icon {
            let icon_x = x + tw as f64 + pt * 0.58;
            draw_verci_vector_icon(cr, kind, icon_x, 0.0, pt * 0.28, word_col, alpha);
        }
        let _ = cr.restore();
    }
}

/// Cylindrical radial lens: curved perspective scale, compression, and depth blur.
#[allow(clippy::too_many_arguments)]
fn draw_fisheye_word_stack(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let mut flat: Vec<(usize, usize, &LyricWord)> = Vec::new();
    let start_l = line_idx.saturating_sub(1);
    let end_l = (line_idx + 2).min(track.lines.len());
    for li in start_l..end_l {
        for (wi, wd) in track.lines[li].words.iter().enumerate() {
            if !wd.is_whitespace {
                flat.push((li, wi, wd));
            }
        }
    }
    if flat.is_empty() {
        return;
    }

    let current_flat = word_idx
        .and_then(|wi| flat.iter().position(|&(li, w_i, _)| li == line_idx && w_i == wi))
        .unwrap_or_else(|| {
            flat.iter()
                .position(|&(li, _, _)| li == line_idx)
                .unwrap_or(0)
        });

    let active_word = flat[current_flat].2;
    let age = position_ms.saturating_sub(active_word.start_ms) as f64;
    let enter = ease_out_cubic((age / 185.0).clamp(0.0, 1.0));
    let pop = spring_bump((age / 250.0).clamp(0.0, 1.0));

    let hero_pt = (h * 0.145).clamp(24.0, 84.0) * cfg.text_scale;
    let center_y = h * 0.50;
    let step_y = hero_pt * 1.04;
    let slide_y = (1.0 - enter) * (step_y * 0.36);

    let lens = cairo::RadialGradient::new(
        w * 0.5,
        center_y,
        10.0,
        w * 0.5,
        center_y,
        hero_pt * 3.8,
    );
    let hi = cfg.palette.highlight;
    lens.add_color_stop_rgba(0.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.22);
    lens.add_color_stop_rgba(1.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.0);
    let _ = cr.set_source(&lens);
    let _ = cr.paint();

    for offset in -1isize..=1 {
        let fi = current_flat as isize + offset;
        if fi < 0 || fi >= flat.len() as isize {
            continue;
        }
        let word = flat[fi as usize].2;
        let clean = word.text.trim();
        let is_center = offset == 0;

        let (pt, y_curve, squash_y, alpha) = match offset {
            0 => (hero_pt * (1.0 + 0.08 * pop), 0.0, 1.0, 1.0),
            _ => (hero_pt * 0.64, (offset as f64) * step_y * 0.88, 0.86, if offset < 0 { 0.55 } else { 0.40 }),
        };
        let y = center_y + y_curve + slide_y;

        let layout = create_styled_layout(cr, cfg.font, pt, pango::Weight::Semibold);
        layout.set_text(clean);
        layout.set_width((w * 0.70).max(1.0) as i32 * pango::SCALE);
        layout.set_ellipsize(pango::EllipsizeMode::End);
        let (tw, th) = layout.pixel_size();
        let icon = if cfg.style == LyricStyle::FisheyeVisual { word_symbol(word) } else { None };
        let icon_space = if icon.is_some() { pt * 0.85 } else { 0.0 };
        let x = (w - tw as f64 - icon_space) * 0.5;
        let top = y - th as f64 * 0.5;

        let _ = cr.save();
        cr.translate(w * 0.5, y);
        cr.scale(1.0, squash_y);
        cr.translate(-w * 0.5, -y);

        if is_center {
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.42 * enter);
            cr.move_to(x, top + 2.5);
            fill_vector_layout(cr, &layout);

            let c = lerp_rgb(cfg.palette.text, cfg.palette.highlight, 0.45 + 0.55 * enter);
            set_rgb(cr, c, 1.0);
            cr.move_to(x, top);
            fill_vector_layout(cr, &layout);
        } else {
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.34 * alpha);
            cr.move_to(x, top + 2.0);
            fill_vector_layout(cr, &layout);

            let col = if offset < 0 {
                lerp_rgb(cfg.palette.text, cfg.palette.highlight, 0.32)
            } else {
                cfg.palette.secondary
            };
            set_rgb(cr, col, alpha);
            cr.move_to(x, top);
            fill_vector_layout(cr, &layout);
        }
        if let Some(kind) = icon {
            draw_verci_vector_icon(
                cr, kind, x + tw as f64 + pt * 0.50, y, pt * 0.31, cfg.palette.highlight, alpha,
            );
        }
        let _ = cr.restore();
    }
}

/// Measure and render each word independently with smooth lift, scale pop, and glow bloom.
#[allow(clippy::too_many_arguments)]
fn draw_kinetic_word_line(
    cr: &cairo::Context,
    cx: f64,
    cy: f64,
    max_width: f64,
    line: &LyricLine,
    is_current_line: bool,
    active_word: Option<usize>,
    position_ms: u64,
    pt: f64,
    line_alpha: f64,
    cfg: &RenderConfig,
    show_icons: bool,
) {
    // Wrap words into visual rows so long lines stay balanced and centered.
    let mut measured: Vec<(usize, &LyricWord, f64, f64)> = Vec::with_capacity(line.words.len());
    let tmp_layout = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());

    for (wi, word) in line.words.iter().enumerate() {
        tmp_layout.set_text(&word.text);
        let (ww, wh) = tmp_layout.pixel_size();
        let icon_extra = if show_icons && !word.is_whitespace && word_symbol(word).is_some() {
            pt * 1.05
        } else {
            0.0
        };
        measured.push((wi, word, ww as f64 + icon_extra, wh as f64));
    }

    let mut rows: Vec<Vec<(usize, &LyricWord, f64, f64)>> = vec![Vec::new()];
    let mut row_w = 0.0;
    for item in measured {
        if !rows.last().unwrap().is_empty() && row_w + item.2 > max_width && !item.1.is_whitespace {
            rows.push(Vec::new());
            row_w = 0.0;
        }
        row_w += item.2;
        rows.last_mut().unwrap().push(item);
    }

    let row_h = pt * 1.38;
    let total_h = rows.len() as f64 * row_h;
    let start_y = cy - total_h * 0.5;

    for (r_idx, row) in rows.iter().enumerate() {
        let total_row_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cursor_x = cx - total_row_w * 0.5;
        let row_y = start_y + (r_idx as f64 + 0.5) * row_h;

        for &(wi, word, slot_w, word_h) in row {
            if word.is_whitespace {
                cursor_x += slot_w;
                continue;
            }

            let is_active = is_current_line && active_word == Some(wi);
            let is_sung = is_current_line && active_word.is_some_and(|aw| wi < aw);

            let (lift_y, scale, color, alpha, glow_alpha) = if is_active {
                let age = position_ms.saturating_sub(word.start_ms) as f64;
                let enter = ease_out_cubic((age / 180.0).clamp(0.0, 1.0));
                let pop = spring_bump((age / 260.0).clamp(0.0, 1.0));
                let dur = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
                let sweep = ((position_ms.saturating_sub(word.start_ms)) as f64 / dur).clamp(0.0, 1.0);
                let hold_swell = if dur > 420.0 {
                    (sweep * PI).sin() * ((dur - 420.0) / 900.0).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let c = lerp_rgb(cfg.palette.highlight, cfg.palette.text, sweep * 0.16);
                (
                    (1.0 - enter) * 7.5 - 2.4 * pop - 1.8 * hold_swell,
                    1.0 + 0.045 * pop + 0.025 * hold_swell,
                    c,
                    line_alpha,
                    0.36 * enter + 0.24 * hold_swell,
                )
            } else if is_sung {
                (0.0, 1.0, sung_trail_color(cfg.palette, active_word, wi), line_alpha * 0.96, 0.0)
            } else if is_current_line {
                // Upcoming words anticipate smoothly ~220ms before onset
                let until = word.start_ms.saturating_sub(position_ms) as f64;
                let pre = (1.0 - (until / 220.0).clamp(0.0, 1.0)).powi(2);
                let col = lerp_rgb(cfg.palette.secondary, cfg.palette.highlight, pre * 0.42);
                (2.0 * (1.0 - pre), 0.985 + 0.015 * pre, col, line_alpha * (0.58 + 0.24 * pre), 0.0)
            } else {
                (0.0, 1.0, cfg.palette.secondary, line_alpha, 0.0)
            };

            let w_layout = create_styled_layout(cr, cfg.font, pt * scale, cfg.font.weight());
            w_layout.set_text(&word.text);
            let (lw, lh) = w_layout.pixel_size();
            let draw_x = cursor_x + (slot_w - lw as f64) * 0.5;
            let draw_y = row_y - lh as f64 * 0.5 + lift_y;

            // Crisp readability shadow
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.46 * alpha);
            cr.move_to(draw_x, draw_y + 2.2);
            fill_vector_layout(cr, &w_layout);

            let _ = glow_alpha;
            set_rgb(cr, color, alpha);
            cr.move_to(draw_x, draw_y);
            fill_vector_layout(cr, &w_layout);

            // Matched SF/Material-style outlined vector icon for Visual styles
            if show_icons {
                if let Some(kind) = word_symbol(word) {
                    let icon_alpha = if is_active {
                        1.0
                    } else if is_sung {
                        0.78
                    } else {
                        0.36
                    };
                    let ix = draw_x + lw as f64 + pt * 0.56;
                    let iy = row_y + lift_y;
                    draw_verci_vector_icon(
                        cr,
                        kind,
                        ix,
                        iy,
                        pt * 0.34 * scale,
                        if is_active { cfg.palette.highlight } else { color },
                        icon_alpha * alpha,
                    );
                }
            }

            let _ = word_h;
            cursor_x += slot_w;
        }
    }
}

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
) {
    let pt = ((h * 0.047).clamp(13.0, 23.0) * cfg.text_scale).min(h * 0.075);
    let step = pt * 1.43;
    let header = pt * 1.9;
    let box_w = (w * 0.76).min(800.0);
    let box_h = header + step * 6.85;
    let x0 = (w - box_w) * 0.5;
    let y0 = (h - box_h) * 0.5;
    let gutter = pt * 3.1;
    let code_x = x0 + gutter + pt * 0.8;
    let body_y = y0 + header + step * 0.38;
    let code_w = (x0 + box_w - code_x - pt).max(1.0);

    rounded_rect(cr, x0, y0, box_w, box_h, pt * 0.8);
    cr.set_source_rgba(0.045, 0.048, 0.065, 0.93);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.17);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    let hdr_layout = create_styled_layout(cr, LyricFont::Mono, pt * 0.62, pango::Weight::Medium);
    hdr_layout.set_text("TS   lyrics.ts");
    cr.set_source_rgb(0.62, 0.75, 0.95);
    cr.move_to(x0 + pt, y0 + pt * 0.55);
    pangocairo::functions::show_layout(cr, &hdr_layout);

    cr.set_source_rgba(1.0, 1.0, 1.0, 0.08);
    cr.move_to(x0, y0 + header);
    cr.line_to(x0 + box_w, y0 + header);
    cr.move_to(x0 + gutter, body_y);
    cr.line_to(x0 + gutter, y0 + box_h - step * 0.35);
    let _ = cr.stroke();

    let line = &track.lines[line_idx];
    let mut typed = String::new();
    if let Some(active) = word_idx {
        for word in &line.words[..active] {
            typed.push_str(&word.text);
        }
        let word = &line.words[active];
        let duration = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
        let progress = (position_ms.saturating_sub(word.start_ms) as f64 / duration).clamp(0.0, 1.0);
        let count = (word.text.chars().count() as f64 * progress).ceil().max(1.0) as usize;
        typed.extend(word.text.chars().take(count));
    } else if position_ms >= line.end_ms {
        typed = line.plain_text();
    }
    let escaped_lyric = typed.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    let title = glib_escape(&format!("// {} · {}", track.title, track.artist));
    let previous = line_idx.checked_sub(1).map_or_else(String::new, |idx| {
        glib_escape(&format!("// {}", track.lines[idx].plain_text()))
    });
    let rows = [
        format!("<span foreground='#8591ae'>{title}</span>"),
        "<span foreground='#c9a5ef'>export const</span> <span foreground='#8dccff'>verse</span> = [".to_owned(),
        format!("    <span foreground='#8591ae'>{previous}</span>"),
        format!("    <span foreground='#a7dfbd'>\"{}\"</span>,", glib_escape(&escaped_lyric)),
        "];".to_owned(),
        "<span foreground='#c9a5ef'>await</span> <span foreground='#8dccff'>sing</span>(verse);".to_owned(),
    ];

    let layout = create_styled_layout(cr, LyricFont::Mono, pt * 0.85, pango::Weight::Normal);
    layout.set_single_paragraph_mode(true);
    let numbers = create_styled_layout(cr, LyricFont::Mono, pt * 0.72, pango::Weight::Normal);
    for (idx, markup) in rows.iter().enumerate() {
        let y = body_y + idx as f64 * step;
        let active_row = idx == 3;
        if active_row {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.055);
            cr.rectangle(x0 + 1.0, y - pt * 0.09, box_w - 2.0, step);
            let _ = cr.fill();
        }
        numbers.set_text(&format!("{:02}", idx + 1));
        cr.set_source_rgba(0.74, 0.80, 0.94, if active_row { 0.95 } else { 0.46 });
        cr.move_to(x0 + pt, y + pt * 0.10);
        pangocairo::functions::show_layout(cr, &numbers);

        layout.set_markup(markup);
        let _ = cr.save();
        cr.rectangle(code_x, y, code_w, step);
        cr.clip();
        let caret = if active_row {
            layout.cursor_pos((5 + escaped_lyric.len()) as i32).0.x() as f64 / pango::SCALE as f64
        } else {
            0.0
        };
        let icon = word_idx
            .filter(|_| active_row && cfg.style == LyricStyle::CodestyleVisual)
            .and_then(|word| word_symbol(&line.words[word]));
        let trailing = if icon.is_some() { 3.4 } else { 1.8 };
        let offset = (caret + pt * trailing - code_w).max(0.0);
        cr.set_source_rgb(0.88, 0.91, 0.97);
        cr.move_to(code_x - offset, y);
        pangocairo::functions::show_layout(cr, &layout);
        let caret_x = code_x + caret - offset;
        if active_row && position_ms % 1000 < 600 {
            cr.set_source_rgb(1.0, 0.32, 0.37);
            cr.rectangle(caret_x, y + pt * 0.09, (pt * 0.10).max(1.0), pt);
            let _ = cr.fill();
        }
        if let Some(kind) = icon {
            draw_verci_vector_icon(
                cr, kind, caret_x + pt * 1.9, y + pt * 0.52, pt * 0.32, cfg.palette.highlight, 0.94,
            );
        }
        let _ = cr.restore();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_motion_scene(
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
    let words: Vec<(usize, &LyricWord)> = line
        .words
        .iter()
        .enumerate()
        .filter(|(_, word)| !word.is_whitespace)
        .collect();
    if words.is_empty() {
        return;
    }

    let base_y = h * 0.50;
    let span_w = (w * 0.78).min(900.0);
    let x_start = (w - span_w) * 0.5;
    let n = words.len();
    let pt = (h * 0.052).clamp(16.0, 28.0) * cfg.text_scale;
    let radius_x = span_w * 0.46;
    let radius_y = h * 0.29;
    let wave = h * 0.15;

    let mut pts = Vec::with_capacity(n);
    for (i, _) in words.iter().enumerate() {
        let t = if n == 1 { 0.5 } else { i as f64 / (n - 1) as f64 };
        let point = match cfg.style {
            LyricStyle::Web => {
                let angle = -PI * 0.5 + i as f64 * TAU / n as f64;
                (w * 0.5 + radius_x * angle.cos(), base_y + radius_y * angle.sin())
            }
            LyricStyle::Branches => (
                x_start + span_w * t,
                base_y + wave * (0.7 - 1.4 * t + (t * TAU).sin() * 0.46),
            ),
            _ => (
                x_start + span_w * t,
                base_y + (i as f64 * 1.45 + line_idx as f64 * 0.9).sin() * wave,
            ),
        };
        pts.push(point);
    }

    if cfg.style == LyricStyle::Constellation {
        for star in 0..26 {
            let sx = ((star * 173 + 47) % 100) as f64 / 100.0 * w;
            let sy = ((star * 97 + 29) % 100) as f64 / 100.0 * h;
            let twinkle = 0.14 + 0.27 * (position_ms as f64 / 650.0 + star as f64).sin().abs();
            set_rgb(cr, cfg.palette.text, twinkle);
            cr.arc(sx, sy, 1.2, 0.0, TAU);
            let _ = cr.fill();
        }
    } else if cfg.style == LyricStyle::Web {
        set_rgb(cr, cfg.palette.secondary, 0.23);
        cr.set_line_width(1.0);
        let spokes = n.max(6);
        for ring in [0.28, 0.52, 0.76, 1.0] {
            for idx in 0..spokes {
                let angle = -PI * 0.5 + idx as f64 * TAU / spokes as f64;
                let x = w * 0.5 + radius_x * ring * angle.cos();
                let y = base_y + radius_y * ring * angle.sin();
                if idx == 0 {
                    cr.move_to(x, y);
                } else {
                    cr.line_to(x, y);
                }
            }
            cr.close_path();
        }
        let _ = cr.stroke();
    }

    cr.set_line_cap(cairo::LineCap::Round);
    for (i, &(x, y)) in pts.iter().enumerate() {
        let from = if cfg.style == LyricStyle::Web {
            (w * 0.5, base_y)
        } else if i > 0 {
            pts[i - 1]
        } else if cfg.style == LyricStyle::Branches {
            (x - span_w * 0.09, y + wave * 0.4)
        } else {
            continue;
        };
        let lit = word_idx.is_some_and(|active| words[i].0 <= active);
        set_rgb(
            cr,
            if lit { cfg.palette.highlight } else { cfg.palette.secondary },
            if lit { 0.88 } else { 0.20 },
        );
        cr.set_line_width(if lit { 2.6 } else { 1.0 });
        cr.move_to(from.0, from.1);
        let mid_x = (from.0 + x) * 0.5;
        cr.curve_to(mid_x, from.1, mid_x, y, x, y);
        let _ = cr.stroke();

        if cfg.style == LyricStyle::Branches {
            let direction = if i % 2 == 0 { -1.0 } else { 1.0 };
            cr.move_to(x, y);
            cr.curve_to(
                x + pt * 0.24, y + pt * 0.08 * direction,
                x + pt * 0.67, y + pt * 0.92 * direction,
                x + pt * 1.25, y + pt * 0.98 * direction,
            );
            let _ = cr.stroke();
        }
    }

    let layout = create_styled_layout(cr, cfg.font, pt, pango::Weight::Semibold);
    layout.set_width((span_w / n.min(7) as f64).max(22.0) as i32 * pango::SCALE);
    layout.set_ellipsize(pango::EllipsizeMode::End);
    for (i, &(orig_idx, word)) in words.iter().enumerate() {
        let is_current = word_idx == Some(orig_idx);
        let is_sung = word_idx.is_some_and(|aw| orig_idx <= aw);
        let (x, y) = pts[i];

        if is_current {
            let pulse = 1.0 + 0.22 * (position_ms as f64 / 180.0).sin().abs();
            set_rgb(cr, cfg.palette.highlight, 0.22);
            cr.arc(x, y, 18.0 * pulse, 0.0, TAU);
            let _ = cr.fill();
            set_rgb(cr, cfg.palette.highlight, 0.42);
            cr.arc(x, y, 10.0, 0.0, TAU);
            let _ = cr.fill();
        }

        set_rgb(
            cr,
            if is_current {
                cfg.palette.highlight
            } else if is_sung {
                cfg.palette.text
            } else {
                cfg.palette.secondary
            },
            if is_sung { 1.0 } else { 0.48 },
        );
        cr.arc(x, y, if is_current { 6.0 } else { 3.8 }, 0.0, TAU);
        let _ = cr.fill();

        layout.set_text(word.text.trim());
        let (tw, th) = layout.pixel_size();
        let above = if cfg.style == LyricStyle::Web { y < base_y } else { i % 2 == 0 };
        let label_y = if above { y - th as f64 - pt * 0.85 } else { y + pt * 0.85 };

        cr.set_source_rgba(0.0, 0.0, 0.0, 0.45);
        cr.move_to(x - tw as f64 * 0.5, label_y + 1.5);
        fill_vector_layout(cr, &layout);

        set_rgb(
            cr,
            if is_current { cfg.palette.highlight } else if is_sung { cfg.palette.text } else { cfg.palette.secondary },
            if is_current || is_sung { 1.0 } else { 0.50 },
        );
        cr.move_to(x - tw as f64 * 0.5, label_y);
        fill_vector_layout(cr, &layout);
    }
}

fn draw_transcript_preview(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    cfg: &RenderConfig,
) {
    let pt = (h * 0.069).clamp(15.0, 28.0) * cfg.text_scale;
    let layout = create_styled_layout(cr, cfg.font, pt, pango::Weight::Semibold);
    layout.set_width((w * 0.66).max(1.0) as i32 * pango::SCALE);
    layout.set_ellipsize(pango::EllipsizeMode::End);
    layout.set_single_paragraph_mode(true);
    for (idx, line) in track.lines.iter().enumerate().skip(line_idx.saturating_sub(1)).take_while(|(idx, _)| *idx <= line_idx + 2) {
        let current = idx == line_idx;
        let y = h * 0.43 + (idx as f64 - line_idx as f64) * pt * 1.62;
        let x = w * 0.18;
        if current {
            let mut markup = String::new();
            for (i, word) in line.words.iter().enumerate() {
                let escaped = glib_escape(&word.text);
                if word_idx == Some(i) {
                    markup.push_str(&format!(
                        "<span underline='single' underline_color='{}'>{escaped}</span>",
                        cfg.palette.highlight.to_hex()
                    ));
                } else {
                    markup.push_str(&escaped);
                }
            }
            layout.set_markup(&markup);
        } else {
            layout.set_text(&line.plain_text());
        }
        set_rgb(cr, cfg.palette.text, if current { 1.0 } else { 0.35 });
        cr.move_to(x, y);
        pangocairo::functions::show_layout(cr, &layout);
    }
}

/// Render inline synced phrase markup for Native Design OS cards.
fn set_native_card_markup(
    layout: &pango::Layout,
    line: &LyricLine,
    word_idx: Option<usize>,
    position_ms: u64,
    light_surface: bool,
) {
    let mut markup = String::new();
    let full = if light_surface { "#161820" } else { "#F5F7FA" };
    for (wi, word) in line.words.iter().enumerate() {
        let esc = glib_escape(&word.text);
        if word_idx == Some(wi) {
            markup.push_str(&format!("<span weight='semibold' foreground='{full}' alpha='100%'>{esc}</span>"));
        } else if position_ms >= word.end_ms || word_idx.is_some_and(|aw| wi < aw) {
            markup.push_str(&format!("<span foreground='{full}' alpha='92%'>{esc}</span>"));
        } else {
            markup.push_str(&format!("<span foreground='{full}' alpha='42%'>{esc}</span>"));
        }
    }
    layout.set_markup(&markup);
}

#[allow(clippy::too_many_arguments)]
fn draw_native_design_cards(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    // Verci Native Design OS Showcase: morphing Apple Maps, Wallet confirm sheets,
    // iridescent Pearl Cash card + popping iMessage bubble, and Dynamic Music/Heart pills.
    let line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(line.start_ms) as f64;
    let enter = ease_out_cubic((age / 240.0).clamp(0.0, 1.0));
    let dur = line.end_ms.saturating_sub(line.start_ms).max(1) as f64;
    let line_prog = (age / dur).clamp(0.0, 1.0);
    let rise = (1.0 - enter) * 14.0;
    let scale = 0.94 + 0.06 * enter;
    let cx = w * 0.5;
    let cy = h * 0.5 + rise;
    let hi = cfg.palette.highlight;

    let _ = cr.save();
    cr.translate(cx, cy);
    cr.scale(scale, scale);
    cr.translate(-cx, -cy);

    match line_idx % 4 {
        0 => {
            // Card 0: Dark Apple Maps Location Card with pulsing route pin + auto-expanding footer
            let cw = (w * 0.48).clamp(260.0, 500.0);
            let map_h = (cw * 0.24).clamp(60.0, 118.0);
            let pt = (h * 0.032).clamp(13.5, 22.0) * cfg.text_scale;
            let text_w = (cw - 92.0).max(80.0);
            let l_lay = create_styled_layout(cr, LyricFont::Display, pt, pango::Weight::Semibold);
            l_lay.set_width((text_w * pango::SCALE as f64) as i32);
            l_lay.set_wrap(pango::WrapMode::WordChar);
            set_native_card_markup(&l_lay, line, word_idx, position_ms, false);
            let (_, lh) = l_lay.pixel_size();
            let foot_h = (f64::from(lh) + 46.0).max(58.0);
            let ch = map_h + foot_h;
            let x = cx - cw * 0.5;
            let y = cy - ch * 0.5;
            let r = 20.0_f64.min(ch * 0.25);

            // Outer drop shadow
            rounded_rect(cr, x, y + 6.0, cw, ch, r);
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.42 * enter);
            let _ = cr.fill();

            // Clip inner card
            let _ = cr.save();
            rounded_rect(cr, x, y, cw, ch, r);
            cr.clip();

            // Dark night map sector
            cr.set_source_rgba(0.095, 0.145, 0.220, 0.96 * enter);
            cr.rectangle(x, y, cw, map_h);
            let _ = cr.fill();

            // Subtle park block + teal-navy avenues
            cr.set_source_rgba(0.090, 0.210, 0.195, 0.65 * enter);
            rounded_rect(cr, x + cw * 0.56, y + map_h * 0.14, cw * 0.34, map_h * 0.58, 10.0);
            let _ = cr.fill();

            cr.set_source_rgba(0.20, 0.30, 0.45, 0.55 * enter);
            cr.set_line_width(4.0);
            cr.move_to(x - 10.0, y + map_h * 0.72);
            cr.line_to(x + cw + 10.0, y + map_h * 0.24);
            cr.move_to(x + cw * 0.28, y - 6.0);
            cr.line_to(x + cw * 0.54, y + map_h + 6.0);
            let _ = cr.stroke();

            // Center glowing map pin
            let px = x + cw * 0.50;
            let py = y + map_h * 0.48;
            let halo = 16.0 + 5.0 * (line_prog * TAU).sin().abs();
            cr.new_sub_path();
            cr.arc(px, py, halo, 0.0, TAU);
            set_rgb(cr, hi, 0.24 * enter);
            let _ = cr.fill();
            cr.new_sub_path();
            cr.arc(px, py, 9.0, 0.0, TAU);
            set_rgb(cr, hi, 0.96 * enter);
            let _ = cr.fill();
            cr.new_sub_path();
            cr.arc(px, py, 3.5, 0.0, TAU);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.98 * enter);
            let _ = cr.fill();

            // Obsidian info footer
            cr.set_source_rgba(0.078, 0.082, 0.106, 0.98 * enter);
            cr.rectangle(x, y + map_h, cw, foot_h);
            let _ = cr.fill();
            let _ = cr.restore();

            rounded_rect(cr, x + 0.5, y + 0.5, cw - 1.0, ch - 1.0, r);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16 * enter);
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            cr.move_to(x + 18.0, y + map_h + 12.0);
            pangocairo::functions::show_layout(cr, &l_lay);

            let sub = create_styled_layout(cr, LyricFont::Sans, (pt * 0.62).max(10.0), pango::Weight::Normal);
            sub.set_text(&format!("{} · Live", if track.artist.is_empty() { track.title.as_str() } else { track.artist.as_str() }));
            sub.set_width((text_w * pango::SCALE as f64) as i32);
            sub.set_ellipsize(pango::EllipsizeMode::End);
            cr.set_source_rgba(0.62, 0.66, 0.74, 0.85 * enter);
            cr.move_to(x + 18.0, y + ch - 23.0);
            pangocairo::functions::show_layout(cr, &sub);

            let badge = create_styled_layout(cr, LyricFont::Sans, 11.5, pango::Weight::Semibold);
            badge.set_text("Maps");
            let (bw, bh) = badge.pixel_size();
            cr.set_source_rgba(0.95, 0.96, 0.98, 0.90 * enter);
            cr.move_to(x + cw - f64::from(bw) - 18.0, y + map_h + (foot_h - f64::from(bh)) * 0.5);
            pangocairo::functions::show_layout(cr, &badge);
        }
        1 => {
            // Card 1: Stacked Apple Wallet Confirm Sheet with auto-sizing lyric cards + clean progress ring
            let cw = (w * 0.50).clamp(276.0, 540.0);
            let pt = (h * 0.032).clamp(14.0, 22.0) * cfg.text_scale;
            let text_w = (cw - 94.0).max(80.0);
            let prev_opt = line_idx.checked_sub(1).and_then(|i| track.lines.get(i));

            let (p_lay, c1_h) = if let Some(prev) = prev_opt {
                let lay = create_styled_layout(cr, LyricFont::Sans, (pt * 0.78).max(12.5), pango::Weight::Medium);
                lay.set_text(&prev.plain_text());
                lay.set_width((text_w * pango::SCALE as f64) as i32);
                lay.set_wrap(pango::WrapMode::WordChar);
                let (_, ph) = lay.pixel_size();
                (Some(lay), (f64::from(ph) + 34.0).max(56.0))
            } else {
                (None, 0.0)
            };

            let main_l = create_styled_layout(cr, LyricFont::Display, pt, pango::Weight::Semibold);
            main_l.set_width((text_w * pango::SCALE as f64) as i32);
            main_l.set_wrap(pango::WrapMode::WordChar);
            set_native_card_markup(&main_l, line, word_idx, position_ms, false);
            let (_, mh) = main_l.pixel_size();
            let c2_h = (f64::from(mh) + 46.0).max(80.0);

            let gap = if p_lay.is_some() { 10.0 } else { 0.0 };
            let total_h = c1_h + gap + c2_h;
            let x = cx - cw * 0.5;
            let y1 = cy - total_h * 0.5;
            let y2 = y1 + c1_h + gap;

            if let Some(ref lay) = p_lay {
                rounded_rect(cr, x, y1, cw, c1_h, 16.0);
                cr.set_source_rgba(0.086, 0.090, 0.118, 0.92 * enter);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.11 * enter);
                cr.set_line_width(1.0);
                let _ = cr.stroke();

                cr.set_source_rgba(0.92, 0.94, 0.98, 0.88 * enter);
                cr.move_to(x + 18.0, y1 + 11.0);
                pangocairo::functions::show_layout(cr, lay);

                let s_lay = create_styled_layout(cr, LyricFont::Sans, 10.5, pango::Weight::Normal);
                s_lay.set_text(&track.title);
                s_lay.set_width((text_w * pango::SCALE as f64) as i32);
                s_lay.set_ellipsize(pango::EllipsizeMode::End);
                cr.set_source_rgba(0.58, 0.62, 0.70, 0.78 * enter);
                cr.move_to(x + 18.0, y1 + c1_h - 21.0);
                pangocairo::functions::show_layout(cr, &s_lay);

                let pay_lbl = create_styled_layout(cr, LyricFont::Sans, 11.5, pango::Weight::Semibold);
                pay_lbl.set_text("Pay");
                let (pw, ph) = pay_lbl.pixel_size();
                cr.set_source_rgba(0.94, 0.95, 0.98, 0.88 * enter);
                cr.move_to(x + cw - f64::from(pw) - 18.0, y1 + (c1_h - f64::from(ph)) * 0.5);
                pangocairo::functions::show_layout(cr, &pay_lbl);
            }

            rounded_rect(cr, x, y2, cw, c2_h, 18.0);
            cr.set_source_rgba(0.095, 0.102, 0.132, 0.96 * enter);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16 * enter);
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            let eye = create_styled_layout(cr, LyricFont::Sans, 11.0, pango::Weight::Normal);
            eye.set_text(&format!("Playing {}", if track.artist.is_empty() { track.title.as_str() } else { track.artist.as_str() }));
            eye.set_width((text_w * pango::SCALE as f64) as i32);
            eye.set_ellipsize(pango::EllipsizeMode::End);
            cr.set_source_rgba(0.64, 0.68, 0.76, 0.86 * enter);
            cr.move_to(x + 18.0, y2 + 13.0);
            pangocairo::functions::show_layout(cr, &eye);

            cr.move_to(x + 18.0, y2 + 32.0);
            pangocairo::functions::show_layout(cr, &main_l);

            // Confirm side-button progress ring (new_sub_path prevents accidental stroke bridges)
            let rx = x + cw - 34.0;
            let ry = y2 + c2_h * 0.5;
            cr.new_sub_path();
            cr.arc(rx, ry, 14.0, 0.0, TAU);
            cr.set_source_rgba(0.18, 0.45, 0.95, 0.28 * enter);
            cr.set_line_width(2.0);
            let _ = cr.stroke();
            cr.new_sub_path();
            cr.arc(rx, ry, 14.0, -TAU * 0.25, -TAU * 0.25 + TAU * line_prog);
            cr.set_source_rgba(0.15, 0.56, 1.0, 0.96 * enter);
            cr.set_line_width(2.2);
            let _ = cr.stroke();
            draw_verci_vector_icon(cr, "note", rx, ry, 6.2, RgbColor::new(235, 242, 255), 0.95 * enter);
        }
        2 => {
            // Card 2: Iridescent Pearl Cash Card + separate bottom-right iMessage bubble with tail
            let cw = (w * 0.42).clamp(236.0, 440.0);
            let pt = (h * 0.030).clamp(13.5, 21.0) * cfg.text_scale;
            let p_lay = create_styled_layout(cr, LyricFont::Display, pt, pango::Weight::Semibold);
            p_lay.set_width(((cw - 36.0).max(80.0) * pango::SCALE as f64) as i32);
            p_lay.set_wrap(pango::WrapMode::WordChar);
            set_native_card_markup(&p_lay, line, word_idx, position_ms, true);
            let (_tw, th) = p_lay.pixel_size();
            let ch = (f64::from(th) + 64.0).clamp(118.0, 230.0);
            let x = cx - cw * 0.5;
            let y = cy - ch * 0.5 - 12.0;

            rounded_rect(cr, x, y + 6.0, cw, ch, 20.0);
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.40 * enter);
            let _ = cr.fill();

            let pearl = cairo::LinearGradient::new(x, y, x + cw, y + ch);
            pearl.add_color_stop_rgba(0.0, 0.88, 0.90, 0.95, enter);
            pearl.add_color_stop_rgba(0.45, 0.78, 0.80, 0.92, enter);
            pearl.add_color_stop_rgba(
                0.85,
                (0.75 + 0.22 * (hi.r as f64 / 255.0)).min(1.0),
                0.68,
                (0.78 + 0.16 * (hi.b as f64 / 255.0)).min(1.0),
                enter,
            );
            pearl.add_color_stop_rgba(1.0, 0.92, 0.76, 0.80, enter);
            rounded_rect(cr, x, y, cw, ch, 20.0);
            let _ = cr.set_source(&pearl);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.55 * enter);
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            let chip_lbl = create_styled_layout(cr, LyricFont::Sans, 11.0, pango::Weight::Semibold);
            chip_lbl.set_text("Cash");
            cr.set_source_rgba(0.12, 0.13, 0.18, 0.78 * enter);
            cr.move_to(x + cw - 46.0, y + 16.0);
            pangocairo::functions::show_layout(cr, &chip_lbl);

            cr.move_to(x + 18.0, y + ch - f64::from(th) - 18.0);
            pangocairo::functions::show_layout(cr, &p_lay);

            // Standalone popping Apple iMessage blue bubble cleanly below-right
            let pop_text = word_idx
                .and_then(|wi| line.words.get(wi))
                .map(|wd| wd.text.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("…");
            let b_lay = create_styled_layout(cr, LyricFont::Sans, (pt * 0.88).clamp(12.5, 18.0), pango::Weight::Semibold);
            b_lay.set_text(pop_text);
            let (bw_txt, bh_txt) = b_lay.pixel_size();
            let bw = (f64::from(bw_txt) + 28.0).clamp(54.0, 220.0);
            let bh = f64::from(bh_txt) + 14.0;
            let bx = x + cw - bw * 0.68;
            let by = y + ch + 10.0;
            let br = (bh * 0.5).min(18.0);
            let bgrad = cairo::LinearGradient::new(bx, by, bx, by + bh);
            bgrad.add_color_stop_rgba(0.0, 0.106, 0.545, 1.0, enter);
            bgrad.add_color_stop_rgba(1.0, 0.0, 0.443, 0.961, enter);
            rounded_rect(cr, bx, by, bw, bh, br);
            let _ = cr.set_source(&bgrad);
            let _ = cr.fill();
            // Outgoing tail at bottom-right corner
            cr.new_sub_path();
            cr.move_to(bx + bw - 8.0, by + bh - 4.0);
            cr.curve_to(bx + bw - 2.0, by + bh + 3.0, bx + bw + 5.0, by + bh + 4.0, bx + bw + 6.0, by + bh + 2.0);
            cr.curve_to(bx + bw + 2.0, by + bh - 2.0, bx + bw + 1.0, by + bh - 7.0, bx + bw - 2.0, by + bh - 11.0);
            cr.close_path();
            let _ = cr.fill();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.98 * enter);
            cr.move_to(bx + (bw - f64::from(bw_txt)) * 0.5, by + (bh - f64::from(bh_txt)) * 0.5);
            pangocairo::functions::show_layout(cr, &b_lay);
        }
        _ => {
            // Card 3: Double-stacked Done + Dark Action Card + Hold Progress Bar (all words shown)
            let cw = (w * 0.48).clamp(260.0, 500.0);
            let pt = (h * 0.032).clamp(14.0, 22.0) * cfg.text_scale;
            let l_lay = create_styled_layout(cr, LyricFont::Display, pt, pango::Weight::Semibold);
            l_lay.set_width(((cw - 74.0).max(80.0) * pango::SCALE as f64) as i32);
            l_lay.set_wrap(pango::WrapMode::WordChar);
            set_native_card_markup(&l_lay, line, word_idx, position_ms, false);
            let (_, th) = l_lay.pixel_size();
            let top_h = 26.0;
            let gap = 8.0;
            let ch = (f64::from(th) + 42.0).max(68.0);
            let x = cx - cw * 0.5;
            let ty = cy - (top_h + gap + ch) * 0.5;
            let y = ty + top_h + gap;

            // Emerald "Done" confirmation bar (reference frame_06)
            let badge_c = RgbColor::new(52, 211, 153);
            rounded_rect(cr, x + cw * 0.06, ty, cw * 0.88, top_h, 13.0);
            cr.set_source_rgba(0.055, 0.165, 0.115, 0.88 * enter);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(0.20, 0.82, 0.58, 0.34 * enter);
            cr.set_line_width(1.0);
            let _ = cr.stroke();
            let done_l = create_styled_layout(cr, LyricFont::Sans, 10.5, pango::Weight::Medium);
            done_l.set_text("Done");
            let (dw, dh) = done_l.pixel_size();
            set_rgb(cr, badge_c, 0.92 * enter);
            cr.move_to(cx - f64::from(dw) * 0.5, ty + (top_h - f64::from(dh)) * 0.5);
            pangocairo::functions::show_layout(cr, &done_l);

            rounded_rect(cr, x, y, cw, ch, 18.0);
            cr.set_source_rgba(0.088, 0.095, 0.122, 0.95 * enter);
            let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.15 * enter);
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            draw_verci_vector_icon(cr, "heart", x + 28.0, y + (ch - 14.0) * 0.5, 10.0, badge_c, 0.96 * enter);

            cr.move_to(x + 50.0, y + 14.0);
            pangocairo::functions::show_layout(cr, &l_lay);

            // Progress slider track at bottom of pill
            let bar_w = cw - 36.0;
            let bar_y = y + ch - 13.0;
            rounded_rect(cr, x + 18.0, bar_y, bar_w, 4.0, 2.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.14 * enter);
            let _ = cr.fill();
            rounded_rect(cr, x + 18.0, bar_y, (bar_w * line_prog).max(8.0), 4.0, 2.0);
            set_rgb(cr, badge_c, 0.94 * enter);
            let _ = cr.fill();
        }
    }

    let _ = cr.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_native_chat(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    // Verci Native Design showcase: framed dark iMessage conversation window with artist contact
    // header, sculpted grouped blue/graphite bubbles, sequential active-word highlight, delivery
    // receipt, and subtle typing indicator between incoming phrases.
    let compact = h < 310.0;
    let pt = ((h * 0.044).clamp(15.0, 24.0) * cfg.text_scale).min(h * 0.095);
    let card_w = if compact { w * 0.86 } else { (w * 0.56).clamp(360.0, 580.0) };
    let card_x = (w - card_w) * 0.5;
    let card_top = if compact { h * 0.06 } else { (h * 0.14).clamp(72.0, 118.0) };
    let card_bot = if compact { h * 0.94 } else { h * 0.90 };
    let card_h = (card_bot - card_top).max(120.0);
    let header_h = if compact { 0.0 } else { 54.0 };

    if !compact {
        // Subtle macOS Messages translucent glass window frame
        rounded_rect(cr, card_x, card_top, card_w, card_h, 22.0);
        let card_bg = cairo::LinearGradient::new(card_x, card_top, card_x, card_bot);
        card_bg.add_color_stop_rgba(0.0, 22.0 / 255.0, 24.0 / 255.0, 32.0 / 255.0, 0.68);
        card_bg.add_color_stop_rgba(1.0, 14.0 / 255.0, 16.0 / 255.0, 22.0 / 255.0, 0.78);
        let _ = cr.set_source(&card_bg);
        let _ = cr.fill_preserve();

        let rim = cairo::LinearGradient::new(card_x, card_top, card_x, card_bot);
        rim.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.22);
        rim.add_color_stop_rgba(0.5, 1.0, 1.0, 1.0, 0.09);
        rim.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.05);
        let _ = cr.set_source(&rim);
        cr.set_line_width(1.0);
        let _ = cr.stroke();

        // Contact header inside top of conversation card (centered avatar + artist + track title)
        let cx = card_x + card_w * 0.5;
        let av_r = 14.0;
        let av_y = card_top + 24.0;
        let max_txt_w = (card_w - 84.0).max(80.0);

        let contact = if track.artist.is_empty() {
            track.title.as_str()
        } else {
            track.artist.as_str()
        };
        let contact_layout = create_styled_layout(cr, LyricFont::Sans, 12.5, pango::Weight::Semibold);
        contact_layout.set_text(contact);
        contact_layout.set_width((max_txt_w * pango::SCALE as f64) as i32);
        contact_layout.set_ellipsize(pango::EllipsizeMode::End);
        let (cw, ch) = contact_layout.pixel_size();

        let sub_layout = create_styled_layout(cr, LyricFont::Sans, 10.0, pango::Weight::Normal);
        sub_layout.set_text(&track.title);
        sub_layout.set_width((max_txt_w * pango::SCALE as f64) as i32);
        sub_layout.set_ellipsize(pango::EllipsizeMode::End);
        let (sw, _sh) = sub_layout.pixel_size();

        let txt_w = f64::from(cw.max(sw));
        let group_w = av_r * 2.0 + 10.0 + txt_w;
        let av_cx = cx - group_w * 0.5 + av_r;
        let txt_x = av_cx + av_r + 10.0;

        let av_grad = cairo::LinearGradient::new(av_cx, av_y - av_r, av_cx, av_y + av_r);
        let hi = cfg.palette.highlight;
        av_grad.add_color_stop_rgba(0.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.92);
        av_grad.add_color_stop_rgba(1.0, 0.16, 0.42, 0.88, 0.92);
        cr.arc(av_cx, av_y, av_r, 0.0, TAU);
        let _ = cr.set_source(&av_grad);
        let _ = cr.fill();

        let initial = contact
            .trim()
            .chars()
            .next()
            .unwrap_or('L')
            .to_uppercase()
            .to_string();
        let init_layout = create_styled_layout(cr, LyricFont::Sans, 12.0, pango::Weight::Semibold);
        init_layout.set_text(&initial);
        let (iw, ih) = init_layout.pixel_size();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.96);
        cr.move_to(av_cx - f64::from(iw) * 0.5, av_y - f64::from(ih) * 0.5);
        pangocairo::functions::show_layout(cr, &init_layout);

        cr.set_source_rgba(0.96, 0.97, 0.99, 0.94);
        cr.move_to(txt_x, av_y - f64::from(ch) * 0.5 - 5.0);
        pangocairo::functions::show_layout(cr, &contact_layout);

        cr.set_source_rgba(0.64, 0.68, 0.76, 0.80);
        cr.move_to(txt_x, av_y + 3.0);
        pangocairo::functions::show_layout(cr, &sub_layout);

        cr.set_source_rgba(1.0, 1.0, 1.0, 0.08);
        cr.rectangle(card_x + 16.0, card_top + header_h - 4.0, card_w - 32.0, 1.0);
        let _ = cr.fill();
    }

    let pad_x = if compact { 12.0 } else { 22.0 };
    let thread_x = card_x + pad_x;
    let thread_w = (card_w - pad_x * 2.0).max(160.0);
    let inset = pt * 0.82;
    let vertical_pad = pt * 0.44;
    let active_line = &track.lines[line_idx];
    let enter = ease_out_cubic(
        (position_ms.saturating_sub(active_line.start_ms) as f64 / 260.0).clamp(0.0, 1.0),
    );
    let outgoing = |idx: usize| matches!(idx % 5, 1 | 2 | 4);
    let layout = create_styled_layout(cr, LyricFont::Sans, pt, pango::Weight::Medium);
    layout.set_width((thread_w * 0.78 - inset * 2.0).max(1.0) as i32 * pango::SCALE);
    layout.set_wrap(pango::WrapMode::WordChar);

    let show_typing = !compact
        && line_idx + 1 < track.lines.len()
        && position_ms > active_line.end_ms.saturating_sub(180)
        && !outgoing(line_idx + 1);

    let clip_top = card_top + header_h;
    let receipt_space = if !compact && outgoing(line_idx) { 18.0 } else { 0.0 };
    let typing_space = if show_typing { pt * 1.9 } else { 0.0 };
    let mut bottom = card_bot - (if compact { 10.0 } else { 18.0 }) - receipt_space - typing_space;

    let _ = cr.save();
    cr.rectangle(card_x, clip_top, card_w, (card_bot - clip_top).max(1.0));
    cr.clip();
    cr.push_group();

    if show_typing {
        let tbw = pt * 3.1;
        let tbh = pt * 1.65;
        let tby = card_bot - 16.0 - tbh;
        rounded_rect(cr, thread_x, tby, tbw, tbh, tbh * 0.5);
        cr.set_source_rgb(0.157, 0.161, 0.180);
        let _ = cr.fill();
        let phase = position_ms as f64 * 0.008;
        for d in 0..3 {
            let pulse = 0.42 + 0.50 * (0.5 + 0.5 * (phase - d as f64 * 0.95).sin());
            cr.set_source_rgba(0.86, 0.88, 0.92, pulse);
            cr.arc(
                thread_x + tbw * (0.28 + d as f64 * 0.22),
                tby + tbh * 0.5,
                pt * 0.13,
                0.0,
                TAU,
            );
            let _ = cr.fill();
        }
    }

    for idx in (line_idx.saturating_sub(5)..=line_idx).rev() {
        let is_current = idx == line_idx;
        let line = &track.lines[idx];
        let is_outgoing = outgoing(idx);
        let mut markup = String::new();
        for (wi, word) in line.words.iter().enumerate() {
            let esc = glib_escape(&word.text);
            if !is_current {
                markup.push_str(&format!("<span alpha='92%'>{esc}</span>"));
            } else if word_idx == Some(wi) {
                markup.push_str(&format!(
                    "<span weight='semibold' foreground='#FFFFFF' alpha='100%'>{esc}</span>"
                ));
            } else if position_ms >= word.end_ms || word_idx.is_some_and(|aw| wi < aw) {
                markup.push_str(&format!("<span alpha='96%'>{esc}</span>"));
            } else {
                markup.push_str(&format!("<span alpha='44%'>{esc}</span>"));
            }
        }
        layout.set_markup(&markup);

        let (tw, th) = layout.pixel_size();
        let bw = (tw as f64 + 2.0 * inset).max(pt * 2.2);
        let bh = th as f64 + 2.0 * vertical_pad;
        let bx = if is_outgoing {
            thread_x + thread_w - bw
        } else {
            thread_x
        };
        let same_sender_below = idx < line_idx && outgoing(idx + 1) == is_outgoing;
        let gap = if same_sender_below { pt * 0.22 } else { pt * 0.64 };
        if is_current && idx > 0 {
            bottom += (1.0 - enter) * (bh + pt * 0.52);
        }
        let by = bottom - bh;
        if bottom < clip_top - 12.0 {
            break;
        }
        let bubble_alpha = if is_current { 0.35 + 0.65 * enter } else { 1.0 };
        let radius = (pt * 0.94).min(bh * 0.5).min(bw * 0.5);

        if is_outgoing {
            let grad = cairo::LinearGradient::new(bx, by, bx, bottom);
            grad.add_color_stop_rgba(0.0, 0.106, 0.545, 1.0, bubble_alpha);
            grad.add_color_stop_rgba(1.0, 0.0, 0.443, 0.961, bubble_alpha);
            let _ = cr.set_source(&grad);
        } else {
            cr.set_source_rgba(0.157, 0.161, 0.180, bubble_alpha);
        }
        rounded_rect(cr, bx, by, bw, bh, radius);
        let _ = cr.fill();

        if is_current || outgoing(idx + 1) != is_outgoing {
            let edge = if is_outgoing { bx + bw } else { bx };
            let direction = if is_outgoing { 1.0 } else { -1.0 };
            let tail = pt * direction;
            cr.move_to(edge - tail * 0.04, bottom - pt * 0.62);
            cr.curve_to(
                edge - tail * 0.17, bottom - pt * 0.24,
                edge - tail * 0.14, bottom + pt * 0.13,
                edge + tail * 0.16, bottom + pt * 0.30,
            );
            cr.curve_to(
                edge - tail * 0.26, bottom + pt * 0.31,
                edge - tail * 0.62, bottom + pt * 0.04,
                edge - tail * 0.78, bottom - pt * 0.21,
            );
            cr.close_path();
            let _ = cr.fill();
        }

        rounded_rect(cr, bx + 0.5, by + 0.5, bw - 1.0, bh - 1.0, (radius - 0.5).max(1.0));
        cr.set_source_rgba(1.0, 1.0, 1.0, (if is_outgoing { 0.20 } else { 0.09 }) * bubble_alpha);
        cr.set_line_width(1.0);
        let _ = cr.stroke();

        cr.set_source_rgba(0.985, 0.99, 1.0, bubble_alpha);
        cr.move_to(bx + inset, by + vertical_pad);
        pangocairo::functions::show_layout(cr, &layout);

        // Subtle iOS iMessage outlined Tapback reaction pill on expressive lyric lines
        if !compact && (!is_current || enter > 0.75) {
            if let Some(kind) = line.words.iter().find_map(word_symbol) {
                let tap_r = (pt * 0.56).clamp(9.5, 13.5);
                let tap_cx = if is_outgoing { bx + 4.0 } else { bx + bw - 4.0 };
                let tap_cy = by + 2.0;
                cr.arc(tap_cx, tap_cy, tap_r, 0.0, TAU);
                cr.set_source_rgba(0.14, 0.15, 0.19, 0.96 * bubble_alpha);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.20 * bubble_alpha);
                cr.set_line_width(1.0);
                let _ = cr.stroke();
                draw_verci_vector_icon(
                    cr,
                    kind,
                    tap_cx,
                    tap_cy,
                    tap_r * 0.54,
                    cfg.palette.highlight,
                    0.96 * bubble_alpha,
                );
            }
        }

        if is_current && is_outgoing && !compact {
            let status_txt = if position_ms + 220 >= line.end_ms {
                "Read"
            } else {
                "Delivered"
            };
            let st_layout = create_styled_layout(cr, LyricFont::Sans, 10.0, pango::Weight::Medium);
            st_layout.set_text(status_txt);
            let (sw, _) = st_layout.pixel_size();
            cr.set_source_rgba(0.64, 0.68, 0.76, 0.76 * enter);
            cr.move_to(bx + bw - f64::from(sw) - 4.0, bottom + 4.0);
            pangocairo::functions::show_layout(cr, &st_layout);
        }

        bottom = by - gap;
    }

    let _ = cr.pop_group_to_source();
    let fade = cairo::LinearGradient::new(0.0, clip_top, 0.0, card_bot);
    fade.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 0.0);
    fade.add_color_stop_rgba(0.16, 0.0, 0.0, 0.0, 1.0);
    fade.add_color_stop_rgba(0.96, 0.0, 0.0, 0.0, 1.0);
    fade.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.0);
    let _ = cr.mask(&fade);
    let _ = cr.restore();
}

// ---------------------------------------------------------------------------
// Kokonut UI Lyric Styles: Glitch Text, Split Flap, Dynamic Text
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn draw_glitch_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.072).clamp(18.0, 52.0) * cfg.text_scale;
    let line_gap = base_pt * 1.95;
    let line = &track.lines[line_idx];

    // Dimmed context lines above and below
    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            draw_kinetic_word_line(
                cr,
                w * 0.5,
                h * 0.5 + (offset as f64) * line_gap,
                w * 0.84,
                &track.lines[idx as usize],
                false,
                None,
                position_ms,
                base_pt * 0.72,
                0.35,
                cfg,
                false,
            );
        }
    }

    // Brief crisp horizontal band shift (150ms on active word change)
    let word_age = word_idx
        .and_then(|wi| line.words.get(wi))
        .map(|wd| position_ms.saturating_sub(wd.start_ms))
        .unwrap_or_else(|| position_ms.saturating_sub(line.start_ms));
    let burst_ms = if word_age < 150 {
        Some(word_age)
    } else {
        None
    };

    let text = line.plain_text();
    let wrap_w = (w * 0.84).floor().max(1.0);
    let layout = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    layout.set_width((wrap_w * pango::SCALE as f64).round() as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_text(&text);

    let (_tw, th) = layout.pixel_size();
    let box_h = th as f64;
    let x0 = (w - wrap_w) * 0.5;
    let y0 = (h - box_h) * 0.5;

    let Some(b_ms) = burst_ms else {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.5,
            w * 0.84,
            line,
            true,
            word_idx,
            position_ms,
            base_pt,
            1.0,
            cfg,
            false,
        );
        return;
    };

    let settle = ease_out_cubic((b_ms as f64 / 150.0).clamp(0.0, 1.0));
    let frame = b_ms / 50;
    let seed = (line_idx as u64)
        .wrapping_mul(131)
        .wrapping_add(word_idx.unwrap_or(0) as u64 * 37)
        .wrapping_add(frame * 97);

    let bands = 4usize;
    let mut cuts = [0.0f64; 5];
    let mut acc = 0.0;
    let weights: Vec<f64> = (0..bands)
        .map(|b| 0.65 + pseudo_hash(seed + 10 + b as u64) * 0.7)
        .collect();
    let total: f64 = weights.iter().sum();
    for (i, wgt) in weights.iter().enumerate() {
        acc += wgt / total;
        cuts[i + 1] = acc;
    }

    for b in 0..bands {
        let top_f = if b == 0 { -0.25 } else { cuts[b] };
        let bot_f = if b == bands - 1 { 1.25 } else { cuts[b + 1] };
        let clip_y = y0 + top_f * box_h;
        let clip_h = (bot_f - top_f) * box_h;

        let h_val = pseudo_hash(seed + 100 + b as u64);
        let shift = if h_val < 0.40 {
            0.0
        } else {
            let sign = if pseudo_hash(seed + 200 + b as u64) < 0.5 {
                -1.0
            } else {
                1.0
            };
            sign * (0.025 + 0.045 * h_val) * base_pt * (1.0 - settle)
        };

        let _ = cr.save();
        cr.rectangle(0.0, clip_y, w, clip_h);
        cr.clip();

        cr.set_source_rgba(0.0, 0.0, 0.0, 0.36);
        cr.move_to(x0 + shift, y0 + 1.5);
        fill_vector_layout(cr, &layout);

        set_rgb(cr, cfg.palette.text, 0.98);
        cr.move_to(x0 + shift, y0);
        fill_vector_layout(cr, &layout);
        let _ = cr.restore();
    }
}

const SPLIT_FLAP_CHARSET: &str = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789:.-/&!?";

fn clean_flap_char(ch: char) -> char {
    let up = ch.to_ascii_uppercase();
    if SPLIT_FLAP_CHARSET.contains(up) {
        up
    } else {
        ' '
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_split_flap(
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
    let prev_chars: Vec<char> = line_idx
        .checked_sub(1)
        .and_then(|i| track.lines.get(i))
        .map(|l| l.plain_text().chars().map(clean_flap_char).collect())
        .unwrap_or_default();

    // Header departure status strip
    let hdr_layout = create_styled_layout(cr, LyricFont::Mono, 13.0 * cfg.text_scale, pango::Weight::Semibold);
    hdr_layout.set_text(&format!(
        "BOARD {:02}/{:02}  ·  {}",
        line_idx + 1,
        track.lines.len(),
        track.title.to_uppercase()
    ));
    let (hw, _) = hdr_layout.pixel_size();
    set_rgb(cr, cfg.palette.secondary, 0.68);
    cr.move_to((w - hw as f64) * 0.5, h * 0.24);
    fill_vector_layout(cr, &hdr_layout);

    // Map each tile to its word index so sung/active highlighting matches music timing
    let mut full_tiles: Vec<(char, bool, bool)> = Vec::new();
    for (wi, wd) in line.words.iter().enumerate() {
        let is_active = word_idx == Some(wi);
        let is_sung = word_idx.is_some_and(|aw| wi < aw);
        for ch in wd.text.chars() {
            full_tiles.push((clean_flap_char(ch), is_active, is_sung));
        }
    }
    if full_tiles.is_empty() {
        return;
    }

    let tile_pt = (h * 0.056).clamp(14.0, 36.0) * cfg.text_scale;
    let tile_w = tile_pt * 0.78;
    let tile_h = tile_pt * 1.24;
    let gap = tile_pt * 0.11;
    let max_cols = (((w * 0.86) + gap) / (tile_w + gap)).floor().max(8.0) as usize;

    // Split into balanced rows on spaces where possible
    let mut rows: Vec<Vec<(usize, char, bool, bool)>> = Vec::new();
    let mut cur_start = 0usize;
    let indexed: Vec<(usize, char, bool, bool)> = full_tiles
        .into_iter()
        .enumerate()
        .map(|(i, (c, a, s))| (i, c, a, s))
        .collect();
    while cur_start < indexed.len() {
        let remaining = indexed.len() - cur_start;
        let mut take = remaining.min(max_cols);
        if remaining > max_cols {
            if let Some(sp) = indexed[cur_start..cur_start + take]
                .iter()
                .rposition(|(_, c, _, _)| *c == ' ')
            {
                if sp >= 4 {
                    take = sp + 1;
                }
            }
        }
        rows.push(indexed[cur_start..cur_start + take].to_vec());
        cur_start += take;
    }

    let row_gap = tile_h * 0.28;
    let total_h = rows.len() as f64 * tile_h + rows.len().saturating_sub(1) as f64 * row_gap;
    let start_y = (h - total_h) * 0.52;
    let line_age = position_ms.saturating_sub(line.start_ms) as f64;
    let charset_vec: Vec<char> = SPLIT_FLAP_CHARSET.chars().collect();
    let flip_ms = 56.0;
    let stagger_ms = 24.0;

    let glyph_layout = create_styled_layout(cr, LyricFont::Mono, tile_pt * 0.88, pango::Weight::Semibold);

    for (r_idx, row) in rows.iter().enumerate() {
        let row_w = row.len() as f64 * tile_w + row.len().saturating_sub(1) as f64 * gap;
        let rx0 = (w - row_w) * 0.5;
        let ty = start_y + r_idx as f64 * (tile_h + row_gap);

        for (c_idx, &(global_i, target_ch, is_active, is_sung)) in row.iter().enumerate() {
            let tx = rx0 + c_idx as f64 * (tile_w + gap);

            let prev_ch = prev_chars.get(global_i).copied().unwrap_or(' ');
            let prev_idx = charset_vec.iter().position(|&c| c == prev_ch).unwrap_or(0);
            let targ_idx = charset_vec.iter().position(|&c| c == target_ch).unwrap_or(0);
            let raw_dist = (targ_idx + charset_vec.len() - prev_idx) % charset_vec.len();
            let steps = raw_dist.min(6);
            let start_idx = (targ_idx + charset_vec.len() - steps) % charset_vec.len();

            let local_ms = (line_age - global_i as f64 * stagger_ms).max(0.0);
            let cur_step = ((local_ms / flip_ms).floor() as usize).min(steps);
            let phase = if cur_step >= steps {
                1.0
            } else {
                (local_ms - cur_step as f64 * flip_ms) / flip_ms
            };

            let from_ch = charset_vec[(start_idx + cur_step) % charset_vec.len()];
            let to_ch = if cur_step >= steps {
                target_ch
            } else {
                charset_vec[(start_idx + cur_step + 1) % charset_vec.len()]
            };

            let text_col = if is_active {
                cfg.palette.highlight
            } else if is_sung {
                cfg.palette.text
            } else {
                cfg.palette.secondary
            };
            let text_alpha = if is_active || is_sung { 0.98 } else { 0.64 };

            // Tile body
            rounded_rect(cr, tx, ty, tile_w, tile_h, tile_pt * 0.14);
            cr.set_source_rgba(0.085, 0.095, 0.125, 0.94);
            let _ = cr.fill_preserve();
            if is_active {
                set_rgb(cr, cfg.palette.highlight, 0.65);
            } else {
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.09);
            }
            cr.set_line_width(1.0);
            let _ = cr.stroke();

            let mid_y = ty + tile_h * 0.5;
            let draw_half_char = |ch: char, is_top: bool, scale_y: f64, shade: f64| {
                let mut buf = [0u8; 4];
                let s = ch.encode_utf8(&mut buf);
                glyph_layout.set_text(s);
                let (gw, gh) = glyph_layout.pixel_size();
                let _ = cr.save();
                if is_top {
                    cr.rectangle(tx, ty, tile_w, tile_h * 0.5);
                } else {
                    cr.rectangle(tx, mid_y, tile_w, tile_h * 0.5);
                }
                cr.clip();
                if (scale_y - 1.0).abs() > 0.001 {
                    cr.translate(0.0, mid_y);
                    cr.scale(1.0, scale_y.max(0.04));
                    cr.translate(0.0, -mid_y);
                }
                set_rgb(cr, text_col, text_alpha * shade);
                cr.move_to(tx + (tile_w - gw as f64) * 0.5, ty + (tile_h - gh as f64) * 0.5);
                fill_vector_layout(cr, &glyph_layout);
                let _ = cr.restore();
            };

            if cur_step >= steps {
                draw_half_char(target_ch, true, 1.0, 1.0);
                draw_half_char(target_ch, false, 1.0, 0.96);
            } else if phase < 0.5 {
                // Next letter sits behind top half; old letter folds down on top half
                draw_half_char(to_ch, true, 1.0, 1.0);
                draw_half_char(from_ch, false, 1.0, 0.96);
                let fold = (phase * 2.0 * PI * 0.5).cos().max(0.05);
                draw_half_char(from_ch, true, fold, 0.65 + 0.35 * fold);
            } else {
                // Next letter's top is revealed; next letter's bottom flap lands
                draw_half_char(to_ch, true, 1.0, 1.0);
                let shade = 1.0 - (1.0 - (phase - 0.5) * 2.0) * 0.45;
                draw_half_char(from_ch, false, 1.0, shade);
                let fold = ((phase - 0.5) * 2.0 * PI * 0.5).sin().max(0.05);
                draw_half_char(to_ch, false, fold, 0.8 + 0.2 * fold);
            }

            // Center mechanical hinge slit
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.72);
            cr.rectangle(tx, mid_y - 0.75, tile_w, 1.5);
            let _ = cr.fill();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_dynamic_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.072).clamp(18.0, 50.0) * cfg.text_scale;
    let line = &track.lines[line_idx];
    let age_secs = (position_ms.saturating_sub(line.start_ms) as f64 / 1000.0).clamp(0.0, 2.0);
    let anim_dur = 0.56;

    // Context preview line below
    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.5 + base_pt * 2.1,
            w * 0.84,
            next_line,
            false,
            None,
            position_ms,
            base_pt * 0.68,
            0.34,
            cfg,
            false,
        );
    }

    if age_secs >= anim_dur || line_idx == 0 {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.5,
            w * 0.84,
            line,
            true,
            word_idx,
            position_ms,
            base_pt,
            1.0,
            cfg,
            false,
        );
        return;
    }

    // Measure single-line fitted layout for prev_line and current_line character slots
    let prev_text = track.lines[line_idx - 1].plain_text();
    let curr_text = line.plain_text();

    let fit_pt = |txt: &str| -> f64 {
        let test = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
        test.set_text(txt);
        let (tw, _) = test.pixel_size();
        let max_w = w * 0.86;
        if tw as f64 > max_w && tw > 0 {
            (base_pt * (max_w / tw as f64)).max(16.0)
        } else {
            base_pt
        }
    };

    let pt_prev = fit_pt(&prev_text);
    let pt_curr = fit_pt(&curr_text);

    struct CharSlot {
        ch: char,
        x: f64,
        is_active: bool,
        is_sung: bool,
    }

    let measure_line_chars = |txt_line: &LyricLine, pt: f64, check_word: bool| -> Vec<CharSlot> {
        let lay = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
        let full = txt_line.plain_text();
        lay.set_text(&full);
        let (tw, _) = lay.pixel_size();
        let start_x = (w - tw as f64) * 0.5;
        let mut slots = Vec::new();
        let mut byte_pos = 0usize;
        for (wi, wd) in txt_line.words.iter().enumerate() {
            let is_active = check_word && word_idx == Some(wi);
            let is_sung = check_word && word_idx.is_some_and(|aw| wi < aw);
            for ch in wd.text.chars() {
                if !ch.is_whitespace() {
                    let pos_rect = lay.index_to_pos(byte_pos as i32);
                    let cx = start_x + (pos_rect.x() as f64 / pango::SCALE as f64);
                    slots.push(CharSlot {
                        ch,
                        x: cx,
                        is_active,
                        is_sung,
                    });
                }
                byte_pos += ch.len_utf8();
            }
        }
        slots
    };

    let prev_slots = measure_line_chars(&track.lines[line_idx - 1], pt_prev, false);
    let curr_slots = measure_line_chars(line, pt_curr, true);

    let mut used_prev = vec![false; prev_slots.len()];
    let cy = h * 0.5 - pt_curr * 0.65;
    let draw_layout = create_styled_layout(cr, cfg.font, pt_curr, cfg.font.weight());

    // 1. Entering & traveling characters (curr_slots)
    let enter_count = curr_slots.len().max(1);
    let mut enter_idx = 0usize;
    for slot in &curr_slots {
        let mut matched_prev_x = None;
        for (pi, ps) in prev_slots.iter().enumerate() {
            if !used_prev[pi] && ps.ch.eq_ignore_ascii_case(&slot.ch) {
                used_prev[pi] = true;
                matched_prev_x = Some(ps.x);
                break;
            }
        }

        let col = if slot.is_active {
            cfg.palette.highlight
        } else if slot.is_sung {
            cfg.palette.text
        } else {
            cfg.palette.secondary
        };

        let mut buf = [0u8; 4];
        let s = slot.ch.encode_utf8(&mut buf);
        draw_layout.set_text(s);

        if let Some(x0) = matched_prev_x {
            // Travel along shallow parabolic arc
            let p = ease_out_cubic((age_secs / 0.44).clamp(0.0, 1.0));
            let x = x0 + (slot.x - x0) * p;
            let dist = slot.x - x0;
            let arc = -dist.signum() * (pt_curr * 0.24).min(dist.abs() * 0.14);
            let y = cy + arc * 4.0 * p * (1.0 - p);

            set_rgb(cr, col, 0.98);
            cr.move_to(x, y);
            fill_vector_layout(cr, &draw_layout);
        } else {
            // Drop in from above + subtle landing squash-stretch
            let stagger = (enter_idx as f64 / enter_count as f64) * 0.24;
            enter_idx += 1;
            let local_t = ((age_secs - stagger) / 0.26).clamp(0.0, 1.0);
            if local_t <= 0.0 {
                continue;
            }
            let drop_p = ease_out_cubic(local_t);
            let y = cy - (1.0 - drop_p) * pt_curr * 0.72;
            let squash = if local_t > 0.85 {
                let b = (local_t - 0.85) / 0.15;
                -0.12 * (b * PI).sin()
            } else {
                0.0
            };

            let _ = cr.save();
            cr.translate(slot.x, y + pt_curr * 0.7);
            cr.scale(1.0 - squash * 0.5, 1.0 + squash);
            cr.translate(-slot.x, -(y + pt_curr * 0.7));
            set_rgb(cr, col, drop_p);
            cr.move_to(slot.x, y);
            fill_vector_layout(cr, &draw_layout);
            let _ = cr.restore();
        }
    }

    // 2. Unmatched previous characters fall off baseline under gravity + tilt
    let fall_layout = create_styled_layout(cr, cfg.font, pt_prev, cfg.font.weight());
    let fall_p = (age_secs / 0.42).clamp(0.0, 1.0);
    if fall_p < 1.0 {
        for (pi, ps) in prev_slots.iter().enumerate() {
            if used_prev[pi] {
                continue;
            }
            let side = if ps.x < w * 0.5 { -1.0 } else { 1.0 };
            let fall_x = ps.x + side * fall_p * pt_prev * 0.4;
            let fall_y = cy + fall_p * fall_p * pt_prev * 1.1;
            let tilt = side * fall_p * (0.12 + ((pi % 5) as f64) * 0.03);
            let alpha = (1.0 - fall_p).powi(2) * 0.65;

            let mut buf = [0u8; 4];
            let s = ps.ch.encode_utf8(&mut buf);
            fall_layout.set_text(s);

            let _ = cr.save();
            cr.translate(fall_x, fall_y);
            cr.rotate(tilt);
            set_rgb(cr, cfg.palette.secondary, alpha);
            cr.move_to(0.0, 0.0);
            fill_vector_layout(cr, &fall_layout);
            let _ = cr.restore();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_shimmer_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    _word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.078).clamp(18.0, 54.0) * cfg.text_scale;
    let line_gap = base_pt * 1.95;
    let line = &track.lines[line_idx];

    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            draw_kinetic_word_line(
                cr,
                w * 0.5,
                h * 0.5 + (offset as f64) * line_gap,
                w * 0.84,
                &track.lines[idx as usize],
                false,
                None,
                position_ms,
                base_pt * 0.70,
                0.32,
                cfg,
                false,
            );
        }
    }

    // Unified single-layout base + specular shimmer sweep (zero misaligned double-ghosting)
    let text = line.plain_text();
    let wrap_w = (w * 0.84).floor().max(1.0);
    let layout = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    layout.set_width((wrap_w * pango::SCALE as f64).round() as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_text(&text);
    let (tw, th) = layout.pixel_size();
    let x0 = (w - wrap_w) * 0.5;
    let y0 = (h - th as f64) * 0.5;

    cr.set_source_rgba(0.0, 0.0, 0.0, 0.40);
    cr.move_to(x0, y0 + 2.0);
    pangocairo::functions::show_layout(cr, &layout);

    set_rgb(cr, cfg.palette.secondary, 0.72);
    cr.move_to(x0, y0);
    pangocairo::functions::show_layout(cr, &layout);

    let sweep = ((position_ms % 2_000) as f64) / 2_000.0;
    let ink_x0 = (w - tw as f64) * 0.5;
    let band_cx = ink_x0 - tw as f64 * 0.25 + (tw as f64 * 1.5) * sweep;
    let band_w = (tw as f64 * 0.34).max(70.0);
    let grad = cairo::LinearGradient::new(band_cx - band_w, y0, band_cx + band_w, y0 + th as f64 * 0.35);
    grad.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.0);
    grad.add_color_stop_rgba(0.35, cfg.palette.highlight.r as f64 / 255.0, cfg.palette.highlight.g as f64 / 255.0, cfg.palette.highlight.b as f64 / 255.0, 0.72);
    grad.add_color_stop_rgba(0.5, 1.0, 1.0, 1.0, 0.98);
    grad.add_color_stop_rgba(0.65, cfg.palette.highlight.r as f64 / 255.0, cfg.palette.highlight.g as f64 / 255.0, cfg.palette.highlight.b as f64 / 255.0, 0.72);
    grad.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.0);

    let _ = cr.save();
    let _ = cr.set_source(&grad);
    cr.move_to(x0, y0);
    pangocairo::functions::show_layout(cr, &layout);
    let _ = cr.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_typewriter_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.072).clamp(18.0, 50.0) * cfg.text_scale;
    let line = &track.lines[line_idx];

    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.5 + base_pt * 2.05,
            w * 0.84,
            next_line,
            false,
            None,
            position_ms,
            base_pt * 0.66,
            0.30,
            cfg,
            false,
        );
    }

    let full = line.plain_text();
    let total_chars = full.chars().count().max(1);
    let visible_chars = if let Some(wi) = word_idx {
        let mut upto = 0usize;
        for wd in line.words.iter().take(wi) {
            upto += wd.text.chars().count();
        }
        if let Some(cur) = line.words.get(wi) {
            let dur = cur.end_ms.saturating_sub(cur.start_ms).max(120) as f64;
            let frac = ((position_ms.saturating_sub(cur.start_ms)) as f64 / dur).clamp(0.0, 1.0);
            let add = ((cur.text.chars().count() as f64) * (0.25 + 0.75 * frac)).ceil() as usize;
            (upto + add).min(total_chars)
        } else {
            total_chars
        }
    } else {
        let dur = line.end_ms.saturating_sub(line.start_ms).max(400) as f64;
        let p = ((position_ms.saturating_sub(line.start_ms)) as f64 / dur).clamp(0.0, 1.0);
        ((total_chars as f64) * p).ceil() as usize
    };

    let wrap_w = (w * 0.84).floor().max(1.0);
    let layout = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    layout.set_width((wrap_w * pango::SCALE as f64).round() as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_text(&full);
    let (_fw, fh) = layout.pixel_size();
    let x0 = (w - wrap_w) * 0.5;
    let y0 = (h - fh as f64) * 0.5;

    // Ghost full-line guide at low opacity so layout never jumps while typing
    set_rgb(cr, cfg.palette.secondary, 0.16);
    cr.move_to(x0, y0);
    pangocairo::functions::show_layout(cr, &layout);

    // Typed prefix highlight via Pango markup so multi-line centering never jumps while typing
    let typed_part: String = full.chars().take(visible_chars.max(1)).collect();
    let untyped_part: String = full.chars().skip(visible_chars.max(1)).collect();
    let markup = format!(
        "<span foreground=\"#{:02x}{:02x}{:02x}\">{}</span><span alpha=\"1\">{}</span>",
        cfg.palette.text.r,
        cfg.palette.text.g,
        cfg.palette.text.b,
        glib_escape(&typed_part),
        glib_escape(&untyped_part)
    );
    layout.set_markup(&markup);

    set_rgb(cr, cfg.palette.text, 1.0);
    cr.move_to(x0, y0);
    pangocairo::functions::show_layout(cr, &layout);

    // Glowing blinking Kokonut UI cursor at end of typed prefix
    let byte_end = typed_part.len().min(full.len()) as i32;
    let caret_pos = layout.index_to_pos(byte_end);
    let cx = x0 + caret_pos.x() as f64 / pango::SCALE as f64 + 3.0;
    let cy = y0 + caret_pos.y() as f64 / pango::SCALE as f64;
    let ch = (caret_pos.height() as f64 / pango::SCALE as f64).max(base_pt * 1.05);
    let blink = ((position_ms / 240) % 2) == 0 || visible_chars < total_chars;
    if blink {
        let cw = (base_pt * 0.08).clamp(2.5, 4.5);
        set_rgb(cr, cfg.palette.highlight, 0.95);
        cr.rectangle(cx, cy + ch * 0.08, cw, ch * 0.84);
        let _ = cr.fill();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_matrix_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    const MATRIX_GLYPHS: &[u8] = b"01#@$%&*+=<>/?";
    let base_pt = (h * 0.072).clamp(18.0, 50.0) * cfg.text_scale;
    let line_gap = base_pt * 1.95;
    let line = &track.lines[line_idx];

    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            draw_kinetic_word_line(
                cr,
                w * 0.5,
                h * 0.5 + (offset as f64) * line_gap,
                w * 0.84,
                &track.lines[idx as usize],
                false,
                None,
                position_ms,
                base_pt * 0.70,
                0.32,
                cfg,
                false,
            );
        }
    }

    let line_age = position_ms.saturating_sub(line.start_ms);
    let tick = position_ms / 62;
    let matrix_green = lerp_rgb(cfg.palette.highlight, RgbColor::new(74, 222, 128), 0.55);
    let mut markup = String::new();

    for (wi, wd) in line.words.iter().enumerate() {
        let is_past = word_idx.is_some_and(|aw| wi < aw);
        let is_cur = word_idx == Some(wi);

        if is_past {
            markup.push_str(&format!(
                "<span foreground=\"#{:02x}{:02x}{:02x}\">{}</span>",
                cfg.palette.text.r,
                cfg.palette.text.g,
                cfg.palette.text.b,
                glib_escape(&wd.text)
            ));
        } else if is_cur {
            let dur = wd.end_ms.saturating_sub(wd.start_ms).max(160) as f64;
            let frac = ((position_ms.saturating_sub(wd.start_ms)) as f64 / dur).clamp(0.0, 1.0);
            let n = wd.text.chars().count();
            let locked_n = ((n as f64) * (0.35 + 0.65 * frac)).round() as usize;
            let mut txt = String::new();
            for (ci, ch) in wd.text.chars().enumerate() {
                if ch.is_whitespace() || ci < locked_n {
                    txt.push(ch);
                } else {
                    let hval = pseudo_hash(
                        (line_idx as u64 * 97)
                            .wrapping_add(wi as u64 * 31)
                            .wrapping_add(ci as u64 * 17)
                            .wrapping_add(tick),
                    );
                    let glyph = MATRIX_GLYPHS
                        [(hval * MATRIX_GLYPHS.len() as f64) as usize % MATRIX_GLYPHS.len()]
                        as char;
                    txt.push(glyph);
                }
            }
            markup.push_str(&format!(
                "<span foreground=\"#{:02x}{:02x}{:02x}\">{}</span>",
                matrix_green.r,
                matrix_green.g,
                matrix_green.b,
                glib_escape(&txt)
            ));
        } else if line_age < 280 {
            let mut txt = String::new();
            for (ci, ch) in wd.text.chars().enumerate() {
                if ch.is_whitespace() {
                    txt.push(ch);
                } else {
                    let hval = pseudo_hash(
                        (wi as u64 * 53)
                            .wrapping_add(ci as u64 * 19)
                            .wrapping_add(tick),
                    );
                    let glyph = MATRIX_GLYPHS
                        [(hval * MATRIX_GLYPHS.len() as f64) as usize % MATRIX_GLYPHS.len()]
                        as char;
                    txt.push(glyph);
                }
            }
            markup.push_str(&format!(
                "<span foreground=\"#{:02x}{:02x}{:02x}\" alpha=\"46%\">{}</span>",
                cfg.palette.secondary.r,
                cfg.palette.secondary.g,
                cfg.palette.secondary.b,
                glib_escape(&txt)
            ));
        } else {
            markup.push_str(&format!(
                "<span foreground=\"#{:02x}{:02x}{:02x}\" alpha=\"46%\">{}</span>",
                cfg.palette.secondary.r,
                cfg.palette.secondary.g,
                cfg.palette.secondary.b,
                glib_escape(&wd.text)
            ));
        }
    }

    let wrap_w = (w * 0.84).floor().max(1.0);
    let layout = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    layout.set_width((wrap_w * pango::SCALE as f64).round() as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_markup(&markup);

    let (_tw, th) = layout.pixel_size();
    cr.move_to((w - wrap_w) * 0.5, (h - th as f64) * 0.5);
    pangocairo::functions::show_layout(cr, &layout);
}

#[allow(clippy::too_many_arguments)]
fn draw_sliced_text(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.076).clamp(18.0, 54.0) * cfg.text_scale;
    let line_gap = base_pt * 1.95;
    let line = &track.lines[line_idx];

    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            draw_kinetic_word_line(
                cr,
                w * 0.5,
                h * 0.5 + (offset as f64) * line_gap,
                w * 0.84,
                &track.lines[idx as usize],
                false,
                None,
                position_ms,
                base_pt * 0.70,
                0.32,
                cfg,
                false,
            );
        }
    }

    let line_age = position_ms.saturating_sub(line.start_ms) as f64;
    let p = ease_out_cubic((line_age / 180.0).clamp(0.0, 1.0));
    if p >= 0.995 {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.5,
            w * 0.84,
            line,
            true,
            word_idx,
            position_ms,
            base_pt,
            1.0,
            cfg,
            false,
        );
        return;
    }
    let shear = (1.0 - p) * (base_pt * 0.10);

    let full = line.plain_text();
    let wrap_w = (w * 0.84).floor().max(1.0);
    let layout = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    layout.set_width((wrap_w * pango::SCALE as f64).round() as i32);
    layout.set_alignment(pango::Alignment::Center);
    layout.set_text(&full);
    let (_tw, th) = layout.pixel_size();
    let x0 = (w - wrap_w) * 0.5;
    let y0 = (h - th as f64) * 0.5;
    let mid_y = h * 0.5;

    let _ = cr.save();
    cr.rectangle(0.0, 0.0, w, mid_y);
    cr.clip();
    set_rgb(cr, cfg.palette.text, 0.96);
    cr.move_to(x0 - shear, y0);
    fill_vector_layout(cr, &layout);
    let _ = cr.restore();

    let _ = cr.save();
    cr.rectangle(0.0, mid_y, w, h - mid_y);
    cr.clip();
    set_rgb(cr, lerp_rgb(cfg.palette.highlight, cfg.palette.text, p), 0.96);
    cr.move_to(x0 + shear, y0);
    fill_vector_layout(cr, &layout);
    let _ = cr.restore();
}

/// Immersive Liquid Morph: iridescent radial halo blooms behind each sung word with spring swell & ghost echo.
#[allow(clippy::too_many_arguments)]
fn draw_liquid_morph(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.080).clamp(18.0, 56.0) * cfg.text_scale;
    let line = &track.lines[line_idx];
    let active_h = measure_kinetic_line_height(cr, w * 0.84, line, base_pt, cfg.font);
    let pad = base_pt * 0.60;

    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            let side_h = measure_kinetic_line_height(cr, w * 0.84, &track.lines[idx as usize], base_pt * 0.68, cfg.font);
            let y = h * 0.50 + (offset as f64) * (active_h * 0.5 + side_h * 0.5 + pad);
            draw_kinetic_word_line(
                cr,
                w * 0.5,
                y,
                w * 0.84,
                &track.lines[idx as usize],
                false,
                None,
                position_ms,
                base_pt * 0.68,
                if offset < 0 { 0.24 } else { 0.34 },
                cfg,
                false,
            );
        }
    }

    // Wrap current line into balanced rows with radial halo on active word
    let tmp = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64, f64)>> = vec![Vec::new()];
    let mut rw = 0.0;
    let max_w = w * 0.84;
    for (wi, wd) in line.words.iter().enumerate() {
        tmp.set_text(&wd.text);
        let (ww, wh) = tmp.pixel_size();
        if !rows.last().unwrap().is_empty() && rw + ww as f64 > max_w && !wd.is_whitespace {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += ww as f64;
        rows.last_mut().unwrap().push((wi, wd, ww as f64, wh as f64));
    }

    let row_h = base_pt * 1.38;
    let start_y = h * 0.50 - (rows.len() as f64 * row_h) * 0.5;
    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cx = w * 0.5 - total_w * 0.5;
        let cy = start_y + (ri as f64 + 0.5) * row_h;

        for &(wi, wd, sw, _) in row {
            if wd.is_whitespace {
                cx += sw;
                continue;
            }
            let is_active = word_idx == Some(wi);
            let is_sung = word_idx.is_some_and(|aw| wi < aw);
            let age = position_ms.saturating_sub(wd.start_ms) as f64;
            let pop = if is_active { spring_bump((age / 280.0).clamp(0.0, 1.0)) } else { 0.0 };
            let enter = if is_active { ease_out_cubic((age / 190.0).clamp(0.0, 1.0)) } else { 1.0 };
            let scale = if is_active { 1.0 + 0.11 * pop } else { 1.0 };

            let lay = create_styled_layout(cr, cfg.font, base_pt * scale, cfg.font.weight());
            lay.set_text(&wd.text);
            let (lw, lh) = lay.pixel_size();
            let dx = cx + (sw - lw as f64) * 0.5;
            let dy = cy - lh as f64 * 0.5 - pop * base_pt * 0.10;

            if is_active {
                let halo_r = (lw as f64).max(base_pt * 1.2) * 0.80;
                let g = cairo::RadialGradient::new(dx + lw as f64 * 0.5, cy, 2.0, dx + lw as f64 * 0.5, cy, halo_r);
                let hi = cfg.palette.highlight;
                g.add_color_stop_rgba(0.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.16 * enter);
                g.add_color_stop_rgba(1.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.0);
                let _ = cr.set_source(&g);
                let _ = cr.paint();
            }

            cr.set_source_rgba(0.0, 0.0, 0.0, 0.44);
            cr.move_to(dx, dy + 2.2);
            fill_vector_layout(cr, &lay);

            let col = if is_active {
                lerp_rgb(cfg.palette.highlight, RgbColor::new(255, 255, 255), 0.55)
            } else if is_sung {
                cfg.palette.text
            } else {
                cfg.palette.secondary
            };
            let alpha = if is_active || is_sung { 1.0 } else { 0.46 };
            set_rgb(cr, col, alpha);
            cr.move_to(dx, dy);
            fill_vector_layout(cr, &lay);

            cx += sw;
        }
    }
}

/// Immersive Neon Pulse: glowing vector stroke rim + laser tracker bar sliding under the active word.
#[allow(clippy::too_many_arguments)]
fn draw_neon_pulse(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.076).clamp(18.0, 54.0) * cfg.text_scale;
    let line = &track.lines[line_idx];
    let pad = base_pt * 0.65;
    let active_h = measure_kinetic_line_height(cr, w * 0.84, line, base_pt, cfg.font);

    for offset in [-1isize, 1isize] {
        let idx = line_idx as isize + offset;
        if idx >= 0 && (idx as usize) < track.lines.len() {
            let side_h = measure_kinetic_line_height(cr, w * 0.84, &track.lines[idx as usize], base_pt * 0.66, cfg.font);
            let y = h * 0.50 + (offset as f64) * (active_h * 0.5 + side_h * 0.5 + pad);
            draw_kinetic_word_line(
                cr, w * 0.5, y, w * 0.84, &track.lines[idx as usize], false, None, position_ms, base_pt * 0.66, 0.26, cfg, false,
            );
        }
    }

    let tmp = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64, f64)>> = vec![Vec::new()];
    let mut rw = 0.0;
    let max_w = w * 0.84;
    for (wi, wd) in line.words.iter().enumerate() {
        tmp.set_text(&wd.text);
        let (ww, wh) = tmp.pixel_size();
        if !rows.last().unwrap().is_empty() && rw + ww as f64 > max_w && !wd.is_whitespace {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += ww as f64;
        rows.last_mut().unwrap().push((wi, wd, ww as f64, wh as f64));
    }

    let row_h = base_pt * 1.40;
    let start_y = h * 0.50 - (rows.len() as f64 * row_h) * 0.5;
    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cx = w * 0.5 - total_w * 0.5;
        let cy = start_y + (ri as f64 + 0.5) * row_h;

        for &(wi, wd, sw, _) in row {
            if wd.is_whitespace {
                cx += sw;
                continue;
            }
            let is_active = word_idx == Some(wi);
            let is_sung = word_idx.is_some_and(|aw| wi < aw);
            let lay = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
            lay.set_text(&wd.text);
            let (lw, lh) = lay.pixel_size();
            let dx = cx + (sw - lw as f64) * 0.5;
            let dy = cy - lh as f64 * 0.5;

            if is_active {
                let age = position_ms.saturating_sub(wd.start_ms) as f64;
                let dur = wd.end_ms.saturating_sub(wd.start_ms).max(120) as f64;
                let sweep = (age / dur).clamp(0.0, 1.0);
                let pulse = 1.0 - (age / 320.0).clamp(0.0, 1.0);

                // Crisp vector rim stroke + fill
                cr.new_sub_path();
                cr.move_to(dx, dy);
                pangocairo::functions::layout_path(cr, &lay);
                set_rgb(cr, cfg.palette.highlight, 0.40 + 0.30 * pulse);
                cr.set_line_width((base_pt * 0.04).clamp(1.2, 2.0));
                cr.set_line_join(cairo::LineJoin::Round);
                let _ = cr.stroke_preserve();
                cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
                let _ = cr.fill();

                // Baseline progress rule
                let bar_y = dy + lh as f64 + 4.0;
                let bar_w = (lw as f64) * (0.20 + 0.80 * ease_out_cubic(sweep));
                rounded_rect(cr, dx, bar_y, bar_w, 2.0, 1.0);
                set_rgb(cr, cfg.palette.highlight, 0.88);
                let _ = cr.fill();
            } else {
                cr.set_source_rgba(0.0, 0.0, 0.0, 0.42);
                cr.move_to(dx, dy + 2.0);
                fill_vector_layout(cr, &lay);
                set_rgb(
                    cr,
                    if is_sung { cfg.palette.text } else { cfg.palette.secondary },
                    if is_sung { 0.92 } else { 0.44 },
                );
                cr.move_to(dx, dy);
                fill_vector_layout(cr, &lay);
            }
            cx += sw;
        }
    }
}

/// Immersive 3D Depth Tunnel: upcoming lyric lines fly out of distant Z-depth into crisp center focus.
#[allow(clippy::too_many_arguments)]
fn draw_depth_tunnel(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.080).clamp(18.0, 56.0) * cfg.text_scale;
    let active_line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(active_line.start_ms) as f64;
    let enter = ease_out_cubic((age / 380.0).clamp(0.0, 1.0));

    for offset in [-1isize, 2, 1, 0] {
        let idx = line_idx as isize + offset;
        if idx < 0 || idx >= track.lines.len() as isize {
            continue;
        }
        let idx = idx as usize;
        let is_current = offset == 0;
        let depth = (offset as f64) + (1.0 - enter);
        let z_scale = if depth < 0.0 {
            1.0 + (-depth) * 0.24
        } else {
            (1.0 - depth * 0.19).clamp(0.45, 1.0)
        };
        let y = if depth < 0.0 {
            h * 0.50 + (-depth) * h * 0.22
        } else {
            h * 0.50 - depth * h * 0.165
        };
        let alpha = if depth < 0.0 {
            (1.0 + depth * 0.82).clamp(0.0, 0.55)
        } else if is_current {
            0.85 + 0.15 * enter
        } else {
            (0.60 - depth * 0.18).clamp(0.14, 0.65)
        };

        draw_kinetic_word_line(
            cr,
            w * 0.5,
            y,
            w * 0.86,
            &track.lines[idx],
            is_current,
            if is_current { word_idx } else { None },
            position_ms,
            base_pt * z_scale,
            alpha,
            cfg,
            false,
        );
    }
}

/// Immersive Stage Spotlight: a warm album-colored spotlight tracks the active word across chiaroscuro lyrics.
#[allow(clippy::too_many_arguments)]
fn draw_spotlight(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.078).clamp(18.0, 54.0) * cfg.text_scale;
    let line = &track.lines[line_idx];

    let tmp = create_styled_layout(cr, cfg.font, base_pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64, f64)>> = vec![Vec::new()];
    let mut rw = 0.0;
    let max_w = w * 0.84;
    for (wi, wd) in line.words.iter().enumerate() {
        tmp.set_text(&wd.text);
        let (ww, wh) = tmp.pixel_size();
        if !rows.last().unwrap().is_empty() && rw + ww as f64 > max_w && !wd.is_whitespace {
            rows.push(Vec::new());
            rw = 0.0;
        }
        rw += ww as f64;
        rows.last_mut().unwrap().push((wi, wd, ww as f64, wh as f64));
    }

    let row_h = base_pt * 1.38;
    let start_y = h * 0.50 - (rows.len() as f64 * row_h) * 0.5;
    let mut spot_pos = (w * 0.5, h * 0.5);

    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cx = w * 0.5 - total_w * 0.5;
        let cy = start_y + (ri as f64 + 0.5) * row_h;
        for &(wi, _wd, sw, _) in row {
            if word_idx == Some(wi) {
                spot_pos = (cx + sw * 0.5, cy);
            }
            cx += sw;
        }
    }

    // Soft directional spotlight falloff over active word coordinate
    let spot_r = (base_pt * 3.4).max(140.0);
    let spot = cairo::RadialGradient::new(spot_pos.0, spot_pos.1, 4.0, spot_pos.0, spot_pos.1, spot_r);
    let hi = cfg.palette.highlight;
    spot.add_color_stop_rgba(0.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.18);
    spot.add_color_stop_rgba(0.45, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.06);
    spot.add_color_stop_rgba(1.0, hi.r as f64 / 255.0, hi.g as f64 / 255.0, hi.b as f64 / 255.0, 0.0);
    let _ = cr.set_source(&spot);
    let _ = cr.paint();

    // Context next line softly at bottom
    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_kinetic_word_line(
            cr, w * 0.5, h * 0.50 + rows.len() as f64 * row_h * 0.5 + base_pt * 1.15,
            w * 0.80, next_line, false, None, position_ms, base_pt * 0.64, 0.24, cfg, false,
        );
    }

    // Draw words illuminated by proximity to spotlight
    for (ri, row) in rows.iter().enumerate() {
        let total_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cx = w * 0.5 - total_w * 0.5;
        let cy = start_y + (ri as f64 + 0.5) * row_h;

        for &(wi, wd, sw, _) in row {
            if wd.is_whitespace {
                cx += sw;
                continue;
            }
            let dist = (cx + sw * 0.5 - spot_pos.0).hypot(cy - spot_pos.1);
            let beam = (1.0 - dist / (spot_r * 0.85)).clamp(0.0, 1.0);
            let is_active = word_idx == Some(wi);
            let lay = create_styled_layout(cr, cfg.font, base_pt * if is_active { 1.06 } else { 1.0 }, cfg.font.weight());
            lay.set_text(&wd.text);
            let (lw, lh) = lay.pixel_size();
            let dx = cx + (sw - lw as f64) * 0.5;
            let dy = cy - lh as f64 * 0.5;

            cr.set_source_rgba(0.0, 0.0, 0.0, 0.45);
            cr.move_to(dx, dy + 2.0);
            fill_vector_layout(cr, &lay);

            let col = if is_active {
                lerp_rgb(cfg.palette.highlight, RgbColor::new(255, 255, 255), 0.65)
            } else {
                lerp_rgb(cfg.palette.secondary, cfg.palette.text, beam * 0.75)
            };
            let alpha = if is_active { 1.0 } else { 0.34 + 0.56 * beam };
            set_rgb(cr, col, alpha);
            cr.move_to(dx, dy);
            fill_vector_layout(cr, &lay);

            cx += sw;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_apple_scroll(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let base_pt = (h * 0.068).clamp(17.0, 50.0) * cfg.text_scale;
    let max_w = w * 0.80;
    let active_line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(active_line.start_ms) as f64;
    let glide = ease_out_cubic((age / 340.0).clamp(0.0, 1.0));
    let center_y = h * 0.50 + (1.0 - glide) * base_pt * 0.95;
    let gap = base_pt * 0.44;
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, base_pt, cfg.font);

    draw_kinetic_word_line(
        cr,
        w * 0.5,
        center_y,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        base_pt * (0.94 + 0.06 * glide),
        0.84 + 0.16 * glide,
        cfg,
        false,
    );

    let mut up_y = center_y - active_h * 0.5;
    for step in 1isize..=2 {
        let idx = line_idx as isize - step;
        if idx < 0 {
            break;
        }
        let line = &track.lines[idx as usize];
        let scale = if step == 1 { 0.80 } else { 0.68 };
        let alpha = if step == 1 { 0.34 } else { 0.16 };
        let lh = measure_kinetic_line_height(cr, max_w, line, base_pt * scale, cfg.font);
        up_y -= gap + lh * 0.5;
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            up_y,
            max_w,
            line,
            false,
            None,
            position_ms,
            base_pt * scale,
            alpha,
            cfg,
            false,
        );
        up_y -= lh * 0.5;
    }

    let mut down_y = center_y + active_h * 0.5;
    for step in 1isize..=2 {
        let idx = line_idx as isize + step;
        if idx >= track.lines.len() as isize {
            break;
        }
        let line = &track.lines[idx as usize];
        let scale = if step == 1 { 0.82 } else { 0.70 };
        let alpha = if step == 1 { 0.44 } else { 0.20 };
        let lh = measure_kinetic_line_height(cr, max_w, line, base_pt * scale, cfg.font);
        down_y += gap + lh * 0.5;
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            down_y,
            max_w,
            line,
            false,
            None,
            position_ms,
            base_pt * scale,
            alpha,
            cfg,
            false,
        );
        down_y += lh * 0.5;
    }
}

/// Shared left-aligned wrapped word renderer for editorial lyric styles.
#[allow(clippy::too_many_arguments)]
fn draw_left_word_line(
    cr: &cairo::Context,
    left_x: f64,
    top_y: f64,
    max_width: f64,
    line: &LyricLine,
    is_current: bool,
    active_word: Option<usize>,
    position_ms: u64,
    pt: f64,
    line_alpha: f64,
    cfg: &RenderConfig,
) -> f64 {
    let tmp = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64)>> = vec![Vec::new()];
    let mut row_w = 0.0;
    for (wi, word) in line.words.iter().enumerate() {
        tmp.set_text(&word.text);
        let (ww, _) = tmp.pixel_size();
        let ww = ww as f64;
        if !rows.last().unwrap().is_empty() && row_w + ww > max_width && !word.is_whitespace {
            rows.push(Vec::new());
            row_w = 0.0;
        }
        row_w += ww;
        rows.last_mut().unwrap().push((wi, word, ww));
    }

    let row_h = pt * 1.36;
    for (r_idx, row) in rows.iter().enumerate() {
        let mut x = left_x;
        let y = top_y + r_idx as f64 * row_h;
        for &(wi, word, slot_w) in row {
            if word.is_whitespace {
                x += slot_w;
                continue;
            }
            let is_active = is_current && active_word == Some(wi);
            let is_sung = is_current && active_word.is_some_and(|aw| wi < aw);
            let (col, alpha, dy) = if is_active {
                let age = position_ms.saturating_sub(word.start_ms) as f64;
                let pop = ease_out_cubic((age / 180.0).clamp(0.0, 1.0));
                (lerp_rgb(cfg.palette.highlight, cfg.palette.text, 0.14), line_alpha, (1.0 - pop) * 4.0)
            } else if is_sung {
                (sung_trail_color(cfg.palette, active_word, wi), line_alpha * 0.96, 0.0)
            } else if is_current {
                (cfg.palette.secondary, line_alpha * 0.64, 0.0)
            } else {
                (cfg.palette.secondary, line_alpha, 0.0)
            };
            let layout = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
            layout.set_text(&word.text);
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.42 * alpha);
            cr.move_to(x, y + dy + 2.0);
            pangocairo::functions::show_layout(cr, &layout);
            set_rgb(cr, col, alpha);
            cr.move_to(x, y + dy);
            pangocairo::functions::show_layout(cr, &layout);
            x += slot_w;
        }
    }
    rows.len() as f64 * row_h
}

#[allow(clippy::too_many_arguments)]
fn draw_editorial_split(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let left_x = w * 0.11;
    let max_w = w * 0.78;
    let pt = (h * 0.068).clamp(17.0, 48.0) * cfg.text_scale;
    let active_line = &track.lines[line_idx];
    let dur = active_line.end_ms.saturating_sub(active_line.start_ms).max(1) as f64;
    let line_prog = ((position_ms.saturating_sub(active_line.start_ms)) as f64 / dur).clamp(0.0, 1.0);

    let active_h = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);
    let top_y = (h - active_h) * 0.46;

    let secs = position_ms / 1000;
    let meta = create_styled_layout(cr, LyricFont::Mono, (pt * 0.30).clamp(10.0, 14.0), pango::Weight::Medium);
    meta.set_text(&format!(
        "{:02} / {:02}   {:02}:{:02}",
        line_idx + 1,
        track.lines.len().max(1),
        secs / 60,
        secs % 60
    ));
    let (_, meta_h) = meta.pixel_size();
    let rule_y = top_y - 16.0;
    set_rgb(cr, cfg.palette.secondary, 0.72);
    cr.move_to(left_x, rule_y - f64::from(meta_h) - 8.0);
    pangocairo::functions::show_layout(cr, &meta);

    set_rgb(cr, cfg.palette.secondary, 0.24);
    cr.rectangle(left_x, rule_y, max_w, 1.5);
    let _ = cr.fill();
    set_rgb(cr, cfg.palette.highlight, 0.90);
    cr.rectangle(left_x, rule_y, max_w * line_prog, 1.5);
    let _ = cr.fill();

    let drawn_h = draw_left_word_line(
        cr,
        left_x,
        top_y,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        0.98,
        cfg,
    );

    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_left_word_line(
            cr,
            left_x,
            top_y + drawn_h + pt * 0.36,
            max_w,
            next_line,
            false,
            None,
            position_ms,
            pt * 0.70,
            0.42,
            cfg,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_liner_notes(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let gutter_x = w * 0.10;
    let body_x = gutter_x + (w * 0.065).clamp(44.0, 68.0);
    let max_w = (w * 0.90 - body_x).max(160.0);
    let pt = (h * 0.066).clamp(17.0, 48.0) * cfg.text_scale;
    let active_line = &track.lines[line_idx];
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);
    let top_y = (h - active_h) * 0.46;

    let idx_layout = create_styled_layout(cr, LyricFont::Mono, (pt * 0.46).clamp(13.0, 22.0), pango::Weight::Medium);
    idx_layout.set_text(&format!("{:02}", line_idx + 1));
    set_rgb(cr, cfg.palette.highlight, 0.92);
    cr.move_to(gutter_x, top_y + pt * 0.14);
    pangocairo::functions::show_layout(cr, &idx_layout);

    set_rgb(cr, cfg.palette.secondary, 0.28);
    cr.rectangle(body_x - 16.0, top_y, 1.0, active_h.max(pt * 1.2));
    let _ = cr.fill();

    let drawn_h = draw_left_word_line(
        cr,
        body_x,
        top_y,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        0.98,
        cfg,
    );
    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_left_word_line(
            cr,
            body_x,
            top_y + drawn_h + pt * 0.34,
            max_w,
            next_line,
            false,
            None,
            position_ms,
            pt * 0.68,
            0.38,
            cfg,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_wave_rider(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = (h * 0.072).clamp(18.0, 52.0) * cfg.text_scale;
    let max_w = w * 0.84;
    let line = &track.lines[line_idx];
    let tmp = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64)>> = vec![Vec::new()];
    let mut row_w = 0.0;
    for (wi, word) in line.words.iter().enumerate() {
        tmp.set_text(&word.text);
        let (ww, _) = tmp.pixel_size();
        let ww = ww as f64;
        if !rows.last().unwrap().is_empty() && row_w + ww > max_w && !word.is_whitespace {
            rows.push(Vec::new());
            row_w = 0.0;
        }
        row_w += ww;
        rows.last_mut().unwrap().push((wi, word, ww));
    }

    let row_h = pt * 1.42;
    let start_y = h * 0.50 - rows.len() as f64 * row_h * 0.5;
    let phase = position_ms as f64 * 0.0042;
    let amp = pt * 0.14;

    for (r_idx, row) in rows.iter().enumerate() {
        let total_row_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cursor_x = w * 0.5 - total_row_w * 0.5;
        let row_y = start_y + (r_idx as f64 + 0.5) * row_h;

        for &(wi, word, slot_w) in row {
            if word.is_whitespace {
                cursor_x += slot_w;
                continue;
            }
            let is_active = word_idx == Some(wi);
            let is_sung = word_idx.is_some_and(|aw| wi < aw);
            let wave_y = (wi as f64 * 0.9 - phase).sin() * amp * if is_active { 1.35 } else { 0.75 };
            let scale = if is_active { 1.06 } else { 1.0 };
            let (col, alpha) = if is_active {
                (cfg.palette.highlight, 1.0)
            } else if is_sung {
                (sung_trail_color(cfg.palette, word_idx, wi), 0.94)
            } else {
                (cfg.palette.secondary, 0.64)
            };
            let layout = create_styled_layout(cr, cfg.font, pt * scale, cfg.font.weight());
            layout.set_text(&word.text);
            let (lw, lh) = layout.pixel_size();
            let draw_x = cursor_x + (slot_w - f64::from(lw)) * 0.5;
            let draw_y = row_y - f64::from(lh) * 0.5 + wave_y;
            cr.set_source_rgba(0.0, 0.0, 0.0, 0.45 * alpha);
            cr.move_to(draw_x, draw_y + 2.0);
            pangocairo::functions::show_layout(cr, &layout);
            set_rgb(cr, col, alpha);
            cr.move_to(draw_x, draw_y);
            pangocairo::functions::show_layout(cr, &layout);
            cursor_x += slot_w;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_cinema_fade(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = (h * 0.070).clamp(17.0, 50.0) * cfg.text_scale;
    let active_line = &track.lines[line_idx];
    let age = position_ms.saturating_sub(active_line.start_ms) as f64;
    let rem = active_line.end_ms.saturating_sub(position_ms) as f64;
    let fade_in = ease_out_cubic((age / 360.0).clamp(0.0, 1.0));
    let fade_out = (rem / 220.0).clamp(0.25, 1.0);
    let alpha = (fade_in * fade_out).clamp(0.0, 1.0);
    let cy = h * 0.50 + (1.0 - fade_in) * 7.0;
    let max_w = w * 0.80;
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);

    set_rgb(cr, cfg.palette.highlight, 0.55 * alpha);
    cr.rectangle(w * 0.5 - 24.0, cy - active_h * 0.5 - 18.0, 48.0, 1.5);
    let _ = cr.fill();

    draw_kinetic_word_line(
        cr,
        w * 0.5,
        cy,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        alpha,
        cfg,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_pulse_ribbon(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = (h * 0.072).clamp(18.0, 52.0) * cfg.text_scale;
    let max_w = w * 0.82;
    let active_line = &track.lines[line_idx];
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);

    draw_kinetic_word_line(
        cr,
        w * 0.5,
        h * 0.46,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        0.98,
        cfg,
        false,
    );

    let spoken: Vec<(usize, &LyricWord)> = active_line
        .words
        .iter()
        .enumerate()
        .filter(|(_, w)| !w.is_whitespace)
        .collect();
    if spoken.is_empty() {
        return;
    }

    let gap = 6.0;
    let bar_w = (w * 0.52).min(460.0);
    let seg_w = ((bar_w - gap * (spoken.len().saturating_sub(1) as f64)) / spoken.len() as f64).max(8.0);
    let total_w = seg_w * spoken.len() as f64 + gap * (spoken.len().saturating_sub(1) as f64);
    let start_x = w * 0.5 - total_w * 0.5;
    let bar_y = h * 0.46 + active_h * 0.5 + 20.0;

    for (slot_i, &(orig_i, word)) in spoken.iter().enumerate() {
        let sx = start_x + slot_i as f64 * (seg_w + gap);
        let is_active = word_idx == Some(orig_i);
        let is_sung = word_idx.is_some_and(|aw| orig_i < aw);

        set_rgb(cr, cfg.palette.secondary, 0.24);
        rounded_rect(cr, sx, bar_y, seg_w, 4.0, 2.0);
        let _ = cr.fill();

        if is_sung {
            set_rgb(cr, cfg.palette.text, 0.86);
            rounded_rect(cr, sx, bar_y, seg_w, 4.0, 2.0);
            let _ = cr.fill();
        } else if is_active {
            let dur = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
            let fill = ((position_ms.saturating_sub(word.start_ms)) as f64 / dur).clamp(0.12, 1.0);
            set_rgb(cr, cfg.palette.highlight, 0.96);
            rounded_rect(cr, sx, bar_y, seg_w * fill, 4.0, 2.0);
            let _ = cr.fill();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_vinyl_spin(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let active_line = &track.lines[line_idx];
    let wide = w >= h * 1.25;
    let r = if wide {
        (h * 0.28).clamp(52.0, 175.0)
    } else {
        (h * 0.19).clamp(44.0, 132.0)
    };
    let vx = if wide { w * 0.30 } else { w * 0.50 };
    let vy = if wide { h * 0.50 } else { h * 0.34 };
    let spin = position_ms as f64 * 0.0018;

    // Soft vinyl platter drop shadow
    cr.arc(vx, vy + r * 0.06, r * 1.03, 0.0, TAU);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.48);
    let _ = cr.fill();

    // Matte black vinyl body + anisotropic specular sweep
    let disc = cairo::RadialGradient::new(vx, vy, r * 0.25, vx, vy, r);
    disc.add_color_stop_rgb(0.0, 0.09, 0.095, 0.11);
    disc.add_color_stop_rgb(0.55, 0.045, 0.048, 0.058);
    disc.add_color_stop_rgb(1.0, 0.025, 0.028, 0.036);
    cr.arc(vx, vy, r, 0.0, TAU);
    let _ = cr.set_source(&disc);
    let _ = cr.fill();

    // Specular wedge highlight rotating subtly with groove depth
    let _ = cr.save();
    cr.translate(vx, vy);
    cr.rotate(spin * 0.22);
    for a0 in [-0.55_f64, PI - 0.55] {
        cr.move_to(0.0, 0.0);
        cr.arc(0.0, 0.0, r * 0.96, a0, a0 + 0.42);
        cr.close_path();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.045);
        let _ = cr.fill();
    }
    for frac in [0.46, 0.58, 0.70, 0.82, 0.92] {
        cr.new_sub_path();
        cr.arc(0.0, 0.0, r * frac, 0.0, TAU);
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.06);
        cr.set_line_width(0.8);
        let _ = cr.stroke();
    }

    // Center artwork / album-tinted rotating label
    let lbl_r = r * 0.36;
    cr.rotate(spin);
    let _ = cr.save();
    cr.arc(0.0, 0.0, lbl_r, 0.0, TAU);
    cr.clip();
    if let Some(art) = cfg.artwork.as_deref().and_then(artwork_to_cairo_surface) {
        let sc = (lbl_r * 2.0) / f64::from(art.width().min(art.height()).max(1));
        cr.scale(sc, sc);
        let _ = cr.set_source_surface(
            &art,
            -f64::from(art.width()) * 0.5,
            -f64::from(art.height()) * 0.5,
        );
        let _ = cr.paint();
    } else {
        let g = cairo::LinearGradient::new(-lbl_r, -lbl_r, lbl_r, lbl_r);
        let hi = cfg.palette.highlight;
        let sec = cfg.palette.secondary;
        g.add_color_stop_rgb(0.0, f64::from(hi.r) / 255.0, f64::from(hi.g) / 255.0, f64::from(hi.b) / 255.0);
        g.add_color_stop_rgb(1.0, f64::from(sec.r) / 255.0 * 0.45, f64::from(sec.g) / 255.0 * 0.45, f64::from(sec.b) / 255.0 * 0.45);
        let _ = cr.set_source(&g);
        let _ = cr.paint();
    }
    let _ = cr.restore();

    // Label rim & center chrome spindle
    cr.arc(0.0, 0.0, lbl_r, 0.0, TAU);
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.22);
    cr.set_line_width(1.2);
    let _ = cr.stroke();
    cr.arc(0.0, 0.0, (r * 0.055).max(3.5), 0.0, TAU);
    cr.set_source_rgb(0.84, 0.86, 0.90);
    let _ = cr.fill();
    let _ = cr.restore();

    // Brushed metallic tonearm anchored top-right of the platter
    let pivot_x = vx + r * 1.04;
    let pivot_y = vy - r * 0.78;
    cr.arc(pivot_x, pivot_y, (r * 0.09).max(5.0), 0.0, TAU);
    cr.set_source_rgba(0.72, 0.75, 0.82, 0.85);
    let _ = cr.fill();
    cr.set_source_rgba(0.82, 0.85, 0.91, 0.78);
    cr.set_line_width((r * 0.032).max(2.0));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.move_to(pivot_x, pivot_y);
    cr.line_to(vx + r * 0.56, vy + r * 0.14);
    cr.line_to(vx + r * 0.44, vy + r * 0.28);
    let _ = cr.stroke();

    // Synced lyrics + track metadata
    if wide {
        let tx = w * 0.50;
        let max_w = (w * 0.42).max(160.0);
        let pt = (h * 0.062).clamp(16.0, 42.0) * cfg.text_scale;
        let meta = create_styled_layout(cr, LyricFont::Mono, (pt * 0.34).clamp(10.0, 13.0), pango::Weight::Medium);
        let tag = if track.artist.is_empty() {
            track.title.clone()
        } else {
            format!("{} — {}", track.artist, track.title)
        };
        meta.set_text(&tag);
        meta.set_width((max_w * pango::SCALE as f64) as i32);
        meta.set_ellipsize(pango::EllipsizeMode::End);
        let ah = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);
        let top_y = (h - ah) * 0.48;
        set_rgb(cr, cfg.palette.secondary, 0.74);
        cr.move_to(tx, top_y - 26.0);
        pangocairo::functions::show_layout(cr, &meta);

        let drawn_h = draw_left_word_line(
            cr,
            tx,
            top_y,
            max_w,
            active_line,
            true,
            word_idx,
            position_ms,
            pt,
            0.98,
            cfg,
        );
        if let Some(next) = track.lines.get(line_idx + 1) {
            draw_left_word_line(
                cr,
                tx,
                top_y + drawn_h + pt * 0.35,
                max_w,
                next,
                false,
                None,
                position_ms,
                pt * 0.68,
                0.38,
                cfg,
            );
        }
    } else {
        let pt = (h * 0.064).clamp(15.0, 38.0) * cfg.text_scale;
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            h * 0.74,
            w * 0.86,
            active_line,
            true,
            word_idx,
            position_ms,
            pt,
            0.98,
            cfg,
            false,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_cassette_tape(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let active_line = &track.lines[line_idx];
    let dur = cfg
        .duration_ms
        .or_else(|| track.lines.last().map(|l| l.end_ms))
        .unwrap_or(180_000)
        .max(1) as f64;
    let progress = (position_ms as f64 / dur).clamp(0.05, 0.95);

    let cw = (w * 0.44).clamp(240.0, 460.0);
    let ch = (cw * 0.60).clamp(132.0, 260.0);
    let cx = (w - cw) * 0.5;
    let cy = (h * 0.40 - ch * 0.5).max(20.0);

    // Cassette shell shadow & translucent obsidian casing
    rounded_rect(cr, cx, cy + 8.0, cw, ch, 14.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.45);
    let _ = cr.fill();

    let shell = cairo::LinearGradient::new(cx, cy, cx, cy + ch);
    shell.add_color_stop_rgba(0.0, 0.13, 0.145, 0.185, 0.94);
    shell.add_color_stop_rgba(1.0, 0.075, 0.082, 0.11, 0.96);
    rounded_rect(cr, cx, cy, cw, ch, 14.0);
    let _ = cr.set_source(&shell);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.16);
    cr.set_line_width(1.1);
    let _ = cr.stroke();

    // Inner deck label strip
    let lx = cx + cw * 0.08;
    let ly = cy + ch * 0.11;
    let lw = cw * 0.84;
    let lh = ch * 0.62;
    rounded_rect(cr, lx, ly, lw, lh, 8.0);
    cr.set_source_rgba(0.06, 0.065, 0.085, 0.90);
    let _ = cr.fill_preserve();
    set_rgb(cr, cfg.palette.highlight, 0.36);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Top accent stripe & track counter readout
    rounded_rect(cr, lx, ly, lw, (lh * 0.22).max(16.0), 6.0);
    set_rgb(cr, cfg.palette.highlight, 0.88);
    let _ = cr.fill();

    let secs = position_ms / 1000;
    let label_pt = (ch * 0.072).clamp(9.0, 14.0);
    let title_l = create_styled_layout(cr, LyricFont::Sans, label_pt, pango::Weight::Semibold);
    title_l.set_text(&if track.artist.is_empty() {
        track.title.clone()
    } else {
        format!("{} · {}", track.artist, track.title)
    });
    title_l.set_width(((lw - 66.0).max(60.0) * pango::SCALE as f64) as i32);
    title_l.set_ellipsize(pango::EllipsizeMode::End);
    cr.set_source_rgba(0.05, 0.06, 0.09, 0.94);
    cr.move_to(lx + 10.0, ly + 4.0);
    pangocairo::functions::show_layout(cr, &title_l);

    let ctr = create_styled_layout(cr, LyricFont::Mono, label_pt * 0.92, pango::Weight::Bold);
    ctr.set_text(&format!("{:02}:{:02}", secs / 60, secs % 60));
    let (ctw, _) = ctr.pixel_size();
    cr.move_to(lx + lw - f64::from(ctw) - 10.0, ly + 4.5);
    pangocairo::functions::show_layout(cr, &ctr);

    // Center tape window + rotating reels
    let win_w = lw * 0.72;
    let win_h = lh * 0.44;
    let win_x = lx + (lw - win_w) * 0.5;
    let win_y = ly + lh * 0.42;
    rounded_rect(cr, win_x, win_y, win_w, win_h, win_h * 0.46);
    cr.set_source_rgba(0.035, 0.04, 0.055, 0.96);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
    let _ = cr.stroke();

    let rot = position_ms as f64 * 0.0028;
    for (idx, rx) in [win_x + win_h * 0.56, win_x + win_w - win_h * 0.56]
        .into_iter()
        .enumerate()
    {
        let ry = win_y + win_h * 0.5;
        let tape_r = (win_h * 0.42) * if idx == 0 { 1.0 - progress * 0.40 } else { 0.60 + progress * 0.40 };
        cr.arc(rx, ry, tape_r, 0.0, TAU);
        cr.set_source_rgba(0.16, 0.11, 0.09, 0.94);
        let _ = cr.fill();

        let hub_r = win_h * 0.25;
        cr.arc(rx, ry, hub_r, 0.0, TAU);
        cr.set_source_rgba(0.86, 0.88, 0.92, 0.92);
        let _ = cr.fill();

        for tooth in 0..6 {
            let a = rot + f64::from(tooth) * (TAU / 6.0);
            cr.move_to(rx + a.cos() * hub_r * 0.35, ry + a.sin() * hub_r * 0.35);
            cr.line_to(rx + a.cos() * hub_r * 0.85, ry + a.sin() * hub_r * 0.85);
            cr.set_source_rgba(0.12, 0.13, 0.16, 0.95);
            cr.set_line_width(1.6);
            let _ = cr.stroke();
        }
    }

    // Lyric line below cassette deck
    let pt = (h * 0.064).clamp(16.0, 44.0) * cfg.text_scale;
    draw_kinetic_word_line(
        cr,
        w * 0.5,
        (cy + ch + h * 0.11).min(h * 0.82),
        w * 0.84,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        0.98,
        cfg,
        false,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_polaroid_card(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let active_line = &track.lines[line_idx];
    let frame_w = (h * 0.54).clamp(170.0, 340.0);
    let pad = (frame_w * 0.075).max(10.0);
    let photo_s = frame_w - pad * 2.0;
    let mat_h = (frame_w * 0.34).max(52.0);
    let frame_h = pad + photo_s + mat_h;
    let tilt = -0.025 + 0.008 * ((line_idx % 2) as f64 * 2.0 - 1.0);

    let cx = w * 0.5;
    let cy = h * 0.5;

    let _ = cr.save();
    cr.translate(cx, cy);
    cr.rotate(tilt);

    // Shadow behind archival matte card
    rounded_rect(cr, -frame_w * 0.5 + 4.0, -frame_h * 0.5 + 10.0, frame_w, frame_h, 8.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.45);
    let _ = cr.fill();

    // Warm archival off-white matte body
    rounded_rect(cr, -frame_w * 0.5, -frame_h * 0.5, frame_w, frame_h, 8.0);
    cr.set_source_rgb(0.955, 0.945, 0.925);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.14);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Photo window
    let px = -photo_s * 0.5;
    let py = -frame_h * 0.5 + pad;
    let _ = cr.save();
    rounded_rect(cr, px, py, photo_s, photo_s, 3.0);
    cr.clip();
    if let Some(art) = cfg.artwork.as_deref().and_then(artwork_to_cairo_surface) {
        let sc = photo_s / f64::from(art.width().min(art.height()).max(1));
        cr.translate(px + photo_s * 0.5, py + photo_s * 0.5);
        cr.scale(sc, sc);
        let _ = cr.set_source_surface(
            &art,
            -f64::from(art.width()) * 0.5,
            -f64::from(art.height()) * 0.5,
        );
        let _ = cr.paint();
    } else {
        let grad = cairo::LinearGradient::new(px, py, px + photo_s, py + photo_s);
        let hi = cfg.palette.highlight;
        let sec = cfg.palette.secondary;
        grad.add_color_stop_rgb(0.0, f64::from(sec.r) / 255.0 * 0.40, f64::from(sec.g) / 255.0 * 0.40, f64::from(sec.b) / 255.0 * 0.45);
        grad.add_color_stop_rgb(1.0, f64::from(hi.r) / 255.0 * 0.78, f64::from(hi.g) / 255.0 * 0.78, f64::from(hi.b) / 255.0 * 0.78);
        let _ = cr.set_source(&grad);
        let _ = cr.paint();
        draw_verci_vector_icon(cr, "note", px + photo_s * 0.5, py + photo_s * 0.5, photo_s * 0.18, RgbColor::new(245, 246, 248), 0.72);
    }
    let _ = cr.restore();

    // Synced lyric line rendered on the lower Polaroid caption mat
    let cap_y = py + photo_s + 10.0;
    let cap_pt = (mat_h * 0.24).clamp(11.0, 19.0) * cfg.text_scale.min(1.25);
    let lay = create_styled_layout(cr, cfg.font, cap_pt, pango::Weight::Semibold);
    lay.set_width((photo_s * pango::SCALE as f64) as i32);
    lay.set_wrap(pango::WrapMode::WordChar);
    lay.set_alignment(pango::Alignment::Center);
    lay.set_ellipsize(pango::EllipsizeMode::End);
    set_native_card_markup(&lay, active_line, word_idx, position_ms, true);
    cr.move_to(px, cap_y);
    pangocairo::functions::show_layout(cr, &lay);

    let stamp = create_styled_layout(cr, LyricFont::Mono, (cap_pt * 0.58).max(8.5), pango::Weight::Normal);
    stamp.set_text(&if track.artist.is_empty() {
        track.title.clone()
    } else {
        format!("{} · {:02}", track.artist, line_idx + 1)
    });
    stamp.set_width((photo_s * pango::SCALE as f64) as i32);
    stamp.set_alignment(pango::Alignment::Center);
    stamp.set_ellipsize(pango::EllipsizeMode::End);
    cr.set_source_rgba(0.28, 0.30, 0.36, 0.72);
    cr.move_to(px, frame_h * 0.5 - 22.0);
    pangocairo::functions::show_layout(cr, &stamp);
    let _ = cr.restore();
}

#[allow(clippy::too_many_arguments)]
fn draw_spectrum_stage(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let active_line = &track.lines[line_idx];
    let pt = (h * 0.072).clamp(18.0, 52.0) * cfg.text_scale;
    let max_w = w * 0.84;
    let active_h = measure_kinetic_line_height(cr, max_w, active_line, pt, cfg.font);
    let text_y = h * 0.42;

    draw_kinetic_word_line(
        cr,
        w * 0.5,
        text_y,
        max_w,
        active_line,
        true,
        word_idx,
        position_ms,
        pt,
        0.98,
        cfg,
        false,
    );

    // Symmetrical live audio equalizer bars anchored underneath lyrics
    let bars = 36usize;
    let eq_w = (w * 0.58).clamp(220.0, 620.0);
    let gap = (eq_w * 0.012).clamp(2.5, 6.0);
    let bar_w = ((eq_w - gap * (bars.saturating_sub(1) as f64)) / bars as f64).max(3.0);
    let start_x = (w - (bar_w * bars as f64 + gap * (bars.saturating_sub(1) as f64))) * 0.5;
    let base_y = (text_y + active_h * 0.5 + h * 0.14).min(h * 0.84);
    let max_bar_h = (h * 0.16).clamp(28.0, 110.0);

    let t = position_ms as f64 * 0.008;
    let word_boost = word_idx
        .and_then(|wi| active_line.words.get(wi))
        .map_or(0.25, |wd| {
            let age = position_ms.saturating_sub(wd.start_ms) as f64;
            0.35 + 0.65 * (-age / 190.0).exp()
        });
    let energy = (cfg.audio_level * 0.72 + word_boost * 0.55).clamp(0.18, 1.35);

    for i in 0..bars {
        let center_dist = ((i as f64 + 0.5) / bars as f64 - 0.5).abs() * 2.0;
        let bell = (1.0 - center_dist * center_dist).max(0.12);
        let wave = 0.5
            + 0.5 * (t + i as f64 * 0.62).sin() * 0.65
            + 0.25 * (t * 1.9 - i as f64 * 1.1).cos();
        let bh = (max_bar_h * bell * wave * energy).clamp(5.0, max_bar_h);
        let bx = start_x + i as f64 * (bar_w + gap);
        let col = lerp_rgb(cfg.palette.secondary, cfg.palette.highlight, bell * 0.85);
        set_rgb(cr, col, 0.38 + 0.54 * bell);
        rounded_rect(cr, bx, base_y - bh * 0.5, bar_w, bh, bar_w * 0.5);
        let _ = cr.fill();
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_karaoke_sweep(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let pt = (h * 0.076).clamp(18.0, 56.0) * cfg.text_scale;
    let max_w = w * 0.84;
    let active_line = &track.lines[line_idx];
    let tmp = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
    let mut rows: Vec<Vec<(usize, &LyricWord, f64)>> = vec![Vec::new()];
    let mut row_w = 0.0;
    for (wi, word) in active_line.words.iter().enumerate() {
        tmp.set_text(&word.text);
        let (ww, _) = tmp.pixel_size();
        let ww = ww as f64;
        if !rows.last().unwrap().is_empty() && row_w + ww > max_w && !word.is_whitespace {
            rows.push(Vec::new());
            row_w = 0.0;
        }
        row_w += ww;
        rows.last_mut().unwrap().push((wi, word, ww));
    }

    let row_h = pt * 1.38;
    let total_h = rows.len() as f64 * row_h;
    let start_y = h * 0.50 - total_h * 0.5;

    for (r_idx, row) in rows.iter().enumerate() {
        let total_row_w: f64 = row.iter().map(|i| i.2).sum();
        let mut cursor_x = w * 0.5 - total_row_w * 0.5;
        let row_y = start_y + (r_idx as f64 + 0.5) * row_h;
        for &(wi, word, slot_w) in row {
            if word.is_whitespace {
                cursor_x += slot_w;
                continue;
            }
            let is_active = word_idx == Some(wi);
            let is_sung = word_idx.is_some_and(|aw| wi < aw);
            let lift = if is_active {
                let dur = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
                let p = ((position_ms.saturating_sub(word.start_ms)) as f64 / dur).clamp(0.0, 1.0);
                -spring_bump(p) * (pt * 0.09)
            } else {
                0.0
            };

            let layout = create_styled_layout(cr, cfg.font, pt, cfg.font.weight());
            layout.set_text(&word.text);
            let (lw, lh) = layout.pixel_size();
            let draw_x = cursor_x + (slot_w - f64::from(lw)) * 0.5;
            let draw_y = row_y - f64::from(lh) * 0.5 + lift;

            if is_sung {
                set_rgb(cr, cfg.palette.highlight, 0.96);
                cr.move_to(draw_x, draw_y);
                pangocairo::functions::show_layout(cr, &layout);
            } else if is_active {
                let dur = word.end_ms.saturating_sub(word.start_ms).max(1) as f64;
                let fill = ((position_ms.saturating_sub(word.start_ms)) as f64 / dur).clamp(0.05, 1.0);
                // Base muted word
                set_rgb(cr, cfg.palette.secondary, 0.42);
                cr.move_to(draw_x, draw_y);
                pangocairo::functions::show_layout(cr, &layout);
                // Left-to-right clipped syllable color sweep
                let _ = cr.save();
                cr.rectangle(draw_x - 2.0, draw_y - 4.0, f64::from(lw) * fill + 2.0, f64::from(lh) + 8.0);
                cr.clip();
                set_rgb(cr, cfg.palette.highlight, 1.0);
                cr.move_to(draw_x, draw_y);
                pangocairo::functions::show_layout(cr, &layout);
                let _ = cr.restore();
            } else {
                set_rgb(cr, cfg.palette.secondary, 0.42);
                cr.move_to(draw_x, draw_y);
                pangocairo::functions::show_layout(cr, &layout);
            }
            cursor_x += slot_w;
        }
    }

    if let Some(next_line) = track.lines.get(line_idx + 1) {
        draw_kinetic_word_line(
            cr,
            w * 0.5,
            start_y + total_h + pt * 0.65,
            max_w,
            next_line,
            false,
            None,
            position_ms,
            pt * 0.62,
            0.34,
            cfg,
            false,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_kinetic_poster(
    cr: &cairo::Context,
    w: f64,
    h: f64,
    track: &LyricTrack,
    line_idx: usize,
    word_idx: Option<usize>,
    position_ms: u64,
    cfg: &RenderConfig,
) {
    let active_line = &track.lines[line_idx];
    let spoken: Vec<(usize, &LyricWord)> = active_line
        .words
        .iter()
        .enumerate()
        .filter(|(_, wd)| !wd.is_whitespace && !wd.text.trim().is_empty())
        .collect();
    if spoken.is_empty() {
        return;
    }

    let aw_slot = word_idx
        .and_then(|wi| spoken.iter().position(|(orig, _)| *orig == wi))
        .unwrap_or(0);
    let win_start = aw_slot.saturating_sub(1);
    let win_end = (win_start + 3).min(spoken.len());
    let slice = &spoken[win_start..win_end];

    let base_pt = (h * 0.095).clamp(22.0, 74.0) * cfg.text_scale;
    let margin_x = w * 0.12;
    let poster_w = w * 0.76;
    let dur = active_line.end_ms.saturating_sub(active_line.start_ms).max(1) as f64;
    let line_prog = ((position_ms.saturating_sub(active_line.start_ms)) as f64 / dur).clamp(0.0, 1.0);

    // Subtle hairline editorial grid frame
    set_rgb(cr, cfg.palette.secondary, 0.22);
    cr.rectangle(margin_x, h * 0.19, poster_w, 1.0);
    cr.rectangle(margin_x, h * 0.81, poster_w, 1.0);
    let _ = cr.fill();
    set_rgb(cr, cfg.palette.highlight, 0.90);
    cr.rectangle(margin_x, h * 0.19, poster_w * line_prog, 2.0);
    let _ = cr.fill();

    let count_l = create_styled_layout(cr, LyricFont::Mono, (base_pt * 0.22).clamp(10.0, 14.0), pango::Weight::Medium);
    count_l.set_text(&format!("LINE {:02}/{:02}", line_idx + 1, track.lines.len().max(1)));
    set_rgb(cr, cfg.palette.secondary, 0.72);
    cr.move_to(margin_x, h * 0.19 - 22.0);
    pangocairo::functions::show_layout(cr, &count_l);

    let step_h = base_pt * 1.18;
    let start_y = h * 0.50 - ((slice.len().saturating_sub(1) as f64) * step_h) * 0.5;
    for (row_i, &(orig_idx, word)) in slice.iter().enumerate() {
        let is_active = word_idx == Some(orig_idx);
        let age = position_ms.saturating_sub(word.start_ms) as f64;
        let pop = if is_active {
            ease_out_cubic((age / 140.0).clamp(0.0, 1.0))
        } else {
            1.0
        };
        let scale = if is_active { 1.0 + 0.12 * pop } else { 0.82 };
        let alpha = if is_active { 0.98 } else if orig_idx < word_idx.unwrap_or(0) { 0.56 } else { 0.30 };
        let col = if is_active { cfg.palette.highlight } else { cfg.palette.text };
        let lay = create_styled_layout(
            cr,
            cfg.font,
            base_pt * scale,
            if is_active { pango::Weight::Bold } else { pango::Weight::Semibold },
        );
        lay.set_text(word.text.trim());
        let (lw, lh) = lay.pixel_size();
        let x = match row_i % 3 {
            0 => margin_x,
            1 => w * 0.5 - f64::from(lw) * 0.5,
            _ => (w - margin_x - f64::from(lw)).max(margin_x),
        };
        let y = start_y + row_i as f64 * step_h - f64::from(lh) * 0.5;
        set_rgb(cr, col, alpha);
        cr.move_to(x, y);
        pangocairo::functions::show_layout(cr, &lay);
    }
}

fn fill_vector_layout(cr: &cairo::Context, layout: &pango::Layout) {
    // Use PangoCairo's glyph cache directly so 60fps frames don't re-tessellate Bezier paths on CPU.
    pangocairo::functions::show_layout(cr, layout);
}

fn pseudo_hash(n: u64) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x & 0x00FF_FFFF) as f64 / 16_777_215.0
}

fn create_styled_layout(
    cr: &cairo::Context,
    font: LyricFont,
    pt: f64,
    weight: pango::Weight,
) -> pango::Layout {
    let layout = pangocairo::functions::create_layout(cr);
    let mut desc = pango::FontDescription::from_string(&format!("{} {:.1}", font.pango_family(), pt));
    desc.set_weight(weight);
    layout.set_font_description(Some(&desc));

    let attrs = pango::AttrList::new();
    attrs.insert(pango::AttrInt::new_letter_spacing(font.tracking_pango(pt)));
    layout.set_attributes(Some(&attrs));
    layout
}

fn ease_out_cubic(t: f64) -> f64 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Smooth overshoot pulse peaking at ~1.0 around `t = 0.35`, settling to `0.0` at `t = 1.0`.
fn spring_bump(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    (t * PI).sin() * (1.0 - t * 0.45)
}

fn lerp_rgb(a: RgbColor, b: RgbColor, t: f64) -> RgbColor {
    let t = t.clamp(0.0, 1.0);
    RgbColor::new(
        (a.r as f64 + (b.r as f64 - a.r as f64) * t).round() as u8,
        (a.g as f64 + (b.g as f64 - a.g as f64) * t).round() as u8,
        (a.b as f64 + (b.b as f64 - a.b as f64) * t).round() as u8,
    )
}

fn rounded_rect(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w * 0.5).min(h * 0.5);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -TAU * 0.25, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, TAU * 0.25);
    cr.arc(x + r, y + h - r, r, TAU * 0.25, TAU * 0.5);
    cr.arc(x + r, y + r, r, TAU * 0.5, TAU * 0.75);
    cr.close_path();
}

fn set_rgb(cr: &cairo::Context, c: RgbColor, alpha: f64) {
    cr.set_source_rgba(c.r as f64 / 255.0, c.g as f64 / 255.0, c.b as f64 / 255.0, alpha);
}

fn word_symbol(word: &LyricWord) -> Option<&'static str> {
    if word.is_whitespace {
        return None;
    }
    match_verci_icon(word.text.trim())
        .or_else(|| (word.icon_nerd.is_some() || word.icon_emoji.is_some()).then_some("spark"))
}

fn match_verci_icon(word: &str) -> Option<&'static str> {
    let w = word
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_ascii_lowercase();
    match w.as_str() {
        "wait" | "waiting" | "slow" | "pause" | "forever" => Some("hourglass"),
        "minute" | "minutes" | "time" | "hour" | "hours" | "clock" | "second" | "moment" => {
            Some("clock")
        }
        "fire" | "burn" | "burning" | "flame" | "hot" | "lit" | "heat" => Some("flame"),
        "moon" | "night" | "midnight" | "tonight" | "dark" | "shadow" => Some("moon"),
        "sun" | "day" | "morning" | "sunrise" | "sunset" | "golden" | "warm" => Some("sun"),
        "star" | "stars" | "shine" | "bright" | "light" | "lights" | "glow" | "spark" => {
            Some("spark")
        }
        "heart" | "love" | "loving" | "loved" | "baby" | "kiss" | "crush" | "beating" => {
            Some("heart")
        }
        "rain" | "raining" | "storm" => Some("rain"),
        "sky" | "cloud" | "clouds" | "dream" | "dreaming" | "dreams" => Some("cloud"),
        "wind" | "breeze" | "air" | "breathe" => Some("wind"),
        "snow" | "cold" | "ice" | "freeze" | "winter" => Some("snow"),
        "tears" | "cry" | "crying" | "water" | "ocean" | "waves" | "drip" => Some("drop"),
        "music" | "song" | "sing" | "singing" | "beat" | "melody" | "sound" => Some("note"),
        "money" | "cash" | "gold" | "rich" | "bandz" | "blues" | "spent" | "diamond" => {
            Some("diamond")
        }
        "neon" | "electric" | "lightning" | "flash" | "energy" | "charged" | "power" => {
            Some("bolt")
        }
        "car" | "drive" | "driving" | "road" | "whip" | "ride" | "truck" | "speed" => Some("car"),
        "eye" | "eyes" | "look" | "looking" | "see" | "watch" | "watching" => Some("eye"),
        "world" | "earth" | "planet" | "global" | "space" => Some("globe"),
        "phone" | "call" | "calling" | "text" | "message" | "ring" | "signals" => Some("phone"),
        "home" | "house" | "door" | "room" | "city" => Some("home"),
        _ => None,
    }
}

/// Crisp SF-Symbol / Material-Outlined vector line icons in the active ink/highlight color.
fn draw_verci_vector_icon(
    cr: &cairo::Context,
    kind: &str,
    cx: f64,
    cy: f64,
    r: f64,
    color: RgbColor,
    alpha: f64,
) {
    let _ = cr.save();
    cr.translate(cx, cy);
    set_rgb(cr, color, alpha);
    cr.set_line_width((r * 0.19).max(1.4));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);

    match kind {
        "hourglass" => {
            cr.move_to(-r * 0.62, -r * 0.85);
            cr.line_to(r * 0.62, -r * 0.85);
            cr.line_to(-r * 0.62, r * 0.85);
            cr.line_to(r * 0.62, r * 0.85);
            cr.close_path();
            let _ = cr.stroke();
        }
        "clock" => {
            cr.arc(0.0, 0.0, r * 0.86, 0.0, TAU);
            cr.move_to(0.0, -r * 0.48);
            cr.line_to(0.0, 0.0);
            cr.line_to(r * 0.36, r * 0.16);
            let _ = cr.stroke();
        }
        "sun" => {
            cr.arc(0.0, 0.0, r * 0.42, 0.0, TAU);
            let _ = cr.stroke();
            for i in 0..8 {
                let a = (i as f64) * (TAU / 8.0);
                cr.move_to(a.cos() * r * 0.66, a.sin() * r * 0.66);
                cr.line_to(a.cos() * r * 0.90, a.sin() * r * 0.90);
            }
            let _ = cr.stroke();
        }
        "moon" => {
            cr.arc(0.0, 0.0, r * 0.84, 0.45, TAU - 0.85);
            cr.arc_negative(r * 0.36, -r * 0.20, r * 0.66, TAU - 0.95, 0.62);
            cr.close_path();
            let _ = cr.stroke();
        }
        "heart" => {
            cr.move_to(0.0, r * 0.76);
            cr.curve_to(-r * 1.05, r * 0.10, -r * 0.92, -r * 0.84, 0.0, -r * 0.30);
            cr.curve_to(r * 0.92, -r * 0.84, r * 1.05, r * 0.10, 0.0, r * 0.76);
            cr.close_path();
            let _ = cr.stroke();
        }
        "flame" => {
            cr.move_to(0.0, -r * 0.92);
            cr.curve_to(r * 0.82, -r * 0.18, r * 0.78, r * 0.86, 0.0, r * 0.86);
            cr.curve_to(-r * 0.78, r * 0.86, -r * 0.82, -r * 0.08, -r * 0.22, -r * 0.42);
            cr.curve_to(-r * 0.18, -r * 0.68, -r * 0.06, -r * 0.82, 0.0, -r * 0.92);
            cr.close_path();
            let _ = cr.stroke();
        }
        "cloud" | "rain" => {
            let cy_off = if kind == "rain" { -r * 0.18 } else { r * 0.08 };
            cr.move_to(-r * 0.56, cy_off + r * 0.36);
            cr.arc(-r * 0.46, cy_off + r * 0.04, r * 0.34, TAU * 0.25, TAU * 0.82);
            cr.arc(-r * 0.04, cy_off - r * 0.18, r * 0.42, TAU * 0.58, TAU * 0.04);
            cr.arc(r * 0.46, cy_off + r * 0.06, r * 0.30, -TAU * 0.20, TAU * 0.25);
            cr.close_path();
            let _ = cr.stroke();
            if kind == "rain" {
                for dx in [-r * 0.36, 0.0, r * 0.36] {
                    cr.move_to(dx, cy_off + r * 0.56);
                    cr.line_to(dx - r * 0.14, cy_off + r * 0.88);
                }
                let _ = cr.stroke();
            }
        }
        "wind" => {
            cr.move_to(-r * 0.82, -r * 0.24);
            cr.line_to(r * 0.36, -r * 0.24);
            cr.arc(r * 0.36, -r * 0.48, r * 0.24, TAU * 0.25, -TAU * 0.22);
            cr.move_to(-r * 0.82, r * 0.26);
            cr.line_to(r * 0.54, r * 0.26);
            cr.arc(r * 0.54, r * 0.48, r * 0.22, -TAU * 0.25, TAU * 0.22);
            let _ = cr.stroke();
        }
        "snow" => {
            for i in 0..3 {
                let a = (i as f64) * (PI / 3.0);
                cr.move_to(a.cos() * r * 0.84, a.sin() * r * 0.84);
                cr.line_to(-a.cos() * r * 0.84, -a.sin() * r * 0.84);
            }
            let _ = cr.stroke();
        }
        "diamond" => {
            cr.move_to(0.0, -r * 0.88);
            cr.line_to(r * 0.78, 0.0);
            cr.line_to(0.0, r * 0.88);
            cr.line_to(-r * 0.78, 0.0);
            cr.close_path();
            let _ = cr.stroke();
        }
        "drop" => {
            cr.move_to(0.0, -r * 0.88);
            cr.curve_to(r * 0.82, r * 0.06, r * 0.70, r * 0.88, 0.0, r * 0.88);
            cr.curve_to(-r * 0.70, r * 0.88, -r * 0.82, r * 0.06, 0.0, -r * 0.88);
            cr.close_path();
            let _ = cr.stroke();
        }
        "bolt" => {
            cr.move_to(r * 0.16, -r * 0.90);
            cr.line_to(-r * 0.54, r * 0.06);
            cr.line_to(r * 0.02, r * 0.06);
            cr.line_to(-r * 0.16, r * 0.90);
            cr.line_to(r * 0.54, -r * 0.06);
            cr.line_to(-r * 0.02, -r * 0.06);
            cr.close_path();
            let _ = cr.stroke();
        }
        "note" => {
            cr.arc(-r * 0.30, r * 0.46, r * 0.32, 0.0, TAU);
            let _ = cr.stroke();
            cr.move_to(r * 0.02, r * 0.46);
            cr.line_to(r * 0.02, -r * 0.74);
            cr.line_to(r * 0.62, -r * 0.54);
            let _ = cr.stroke();
        }
        "eye" => {
            cr.move_to(-r * 0.90, 0.0);
            cr.curve_to(-r * 0.42, -r * 0.62, r * 0.42, -r * 0.62, r * 0.90, 0.0);
            cr.curve_to(r * 0.42, r * 0.62, -r * 0.42, r * 0.62, -r * 0.90, 0.0);
            cr.close_path();
            let _ = cr.stroke();
            cr.arc(0.0, 0.0, r * 0.28, 0.0, TAU);
            let _ = cr.stroke();
        }
        "globe" => {
            cr.arc(0.0, 0.0, r * 0.84, 0.0, TAU);
            cr.move_to(-r * 0.84, 0.0);
            cr.line_to(r * 0.84, 0.0);
            cr.move_to(0.0, -r * 0.84);
            cr.curve_to(r * 0.46, -r * 0.30, r * 0.46, r * 0.30, 0.0, r * 0.84);
            cr.move_to(0.0, -r * 0.84);
            cr.curve_to(-r * 0.46, -r * 0.30, -r * 0.46, r * 0.30, 0.0, r * 0.84);
            let _ = cr.stroke();
        }
        "phone" => {
            rounded_rect(cr, -r * 0.48, -r * 0.86, r * 0.96, r * 1.72, r * 0.22);
            let _ = cr.stroke();
            cr.move_to(-r * 0.18, -r * 0.62);
            cr.line_to(r * 0.18, -r * 0.62);
            let _ = cr.stroke();
        }
        "home" => {
            cr.move_to(-r * 0.82, -r * 0.04);
            cr.line_to(0.0, -r * 0.82);
            cr.line_to(r * 0.82, -r * 0.04);
            cr.move_to(-r * 0.58, r * 0.14);
            cr.line_to(-r * 0.58, r * 0.78);
            cr.line_to(r * 0.58, r * 0.78);
            cr.line_to(r * 0.58, r * 0.14);
            let _ = cr.stroke();
        }
        "car" => {
            cr.move_to(-r * 0.82, r * 0.28);
            cr.line_to(-r * 0.82, -r * 0.08);
            cr.line_to(-r * 0.48, -r * 0.52);
            cr.line_to(r * 0.48, -r * 0.52);
            cr.line_to(r * 0.82, -r * 0.08);
            cr.line_to(r * 0.82, r * 0.28);
            cr.close_path();
            let _ = cr.stroke();
            cr.arc(-r * 0.44, r * 0.48, r * 0.22, 0.0, TAU);
            let _ = cr.stroke();
            cr.arc(r * 0.44, r * 0.48, r * 0.22, 0.0, TAU);
            let _ = cr.stroke();
        }
        _ => {
            // Outlined 4-point SF sparkle
            for i in 0..4 {
                let a = (i as f64) * (TAU * 0.25);
                let inner_a = a + TAU * 0.125;
                if i == 0 {
                    cr.move_to(a.cos() * r * 0.90, a.sin() * r * 0.90);
                } else {
                    cr.line_to(a.cos() * r * 0.90, a.sin() * r * 0.90);
                }
                cr.line_to(inner_a.cos() * r * 0.30, inner_a.sin() * r * 0.30);
            }
            cr.close_path();
            let _ = cr.stroke();
        }
    }
    let _ = cr.restore();
}

fn glib_escape(s: &str) -> String {
    gtk4::glib::markup_escape_text(s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use verselyr_core::model::{LyricSource, TimingMode};

    fn sample_track() -> LyricTrack {
        let mk = |text: &str, start_ms: u64, end_ms: u64| LyricWord {
            text: text.to_string(),
            start_ms,
            end_ms,
            is_whitespace: text.trim().is_empty(),
            icon_nerd: None,
            icon_emoji: None,
        };
        LyricTrack {
            title: "Midnight Drive".into(),
            artist: "Nova Collective".into(),
            source: LyricSource::Demo,
            timing_mode: TimingMode::WordLevel,
            duration_gap_ms: 0,
            lines: vec![
                LyricLine {
                    start_ms: 0,
                    end_ms: 2_000,
                    words: vec![
                        mk("Neon ", 0, 500),
                        mk("lights ", 500, 1_100),
                        mk("across ", 1_100, 1_500),
                        mk("city", 1_500, 2_000),
                    ],
                },
                LyricLine {
                    start_ms: 2_000,
                    end_ms: 4_200,
                    words: vec![
                        mk("the ", 2_000, 2_500),
                        mk("city ", 2_500, 3_200),
                        mk("sky", 3_200, 4_200),
                    ],
                },
                LyricLine {
                    start_ms: 4_200,
                    end_ms: 6_500,
                    words: vec![
                        mk("Keep ", 4_200, 4_800),
                        mk("your ", 4_800, 5_300),
                        mk("battery ", 5_300, 5_900),
                        mk("charged", 5_900, 6_500),
                    ],
                },
            ],
        }
    }

    #[test]
    fn all_styles_render_centered_without_clipping_to_origin() {
        let track = sample_track();
        let cols = 4usize;
        let cell_w = 480i32;
        let cell_h = 270i32;
        let rows = LyricStyle::ALL.len().div_ceil(cols) as i32;

        let audit_path = std::env::var("VERSELYR_RENDER_AUDIT").ok();
        let sheet = if audit_path.is_some() {
            Some(cairo::ImageSurface::create(cairo::Format::ARgb32, cell_w * cols as i32, cell_h * rows).unwrap())
        } else {
            None
        };

        for (idx, style) in LyricStyle::ALL.into_iter().enumerate() {
            let mut surf = cairo::ImageSurface::create(cairo::Format::ARgb32, cell_w, cell_h).unwrap();
            {
                let cr = cairo::Context::new(&surf).unwrap();
                cr.set_source_rgb(0.06, 0.08, 0.14);
                let _ = cr.paint();

                let cfg = RenderConfig {
                    style,
                    font: LyricFont::Display,
                    text_scale: 1.0,
                    palette: LyricPalette {
                        text: RgbColor::new(239, 233, 222),
                        highlight: RgbColor::new(232, 139, 90),
                        secondary: RgbColor::new(170, 163, 152),
                    },
                    audio_level: 0.45,
                    artwork: None,
                    duration_ms: Some(6_500),
                    reduced_motion: false,
                };
                let pos = match style {
                    LyricStyle::NativeDesign | LyricStyle::MessagesThread => 4_900,
                    _ => 2_250,
                };
                draw_lyrics(&cr, cell_w as f64, cell_h as f64, Some(&track), pos, &cfg);
            }
            if let Ok(ref out_dir) = std::env::var("VERSELYR_EXPORT_SHOWCASE") {
                if matches!(
                    style,
                    LyricStyle::NativeDesign
                        | LyricStyle::MessagesThread
                        | LyricStyle::VinylSpin
                        | LyricStyle::CassetteTape
                        | LyricStyle::PolaroidCard
                        | LyricStyle::SpectrumStage
                        | LyricStyle::KaraokeSweep
                        | LyricStyle::KineticPoster
                        | LyricStyle::Visual
                        | LyricStyle::Codestyle
                        | LyricStyle::AppleScroll
                        | LyricStyle::Constellation
                ) {
                    let slug = style.name().to_lowercase().replace(' ', "-");
                    let path = std::path::Path::new(out_dir).join(format!("{slug}.png"));
                    let pos = match style {
                        LyricStyle::NativeDesign | LyricStyle::MessagesThread => 4_900,
                        _ => 2_250,
                    };
                    let cfg = RenderConfig {
                        style,
                        font: LyricFont::Display,
                        text_scale: 1.0,
                        palette: LyricPalette {
                            text: RgbColor::new(239, 233, 222),
                            highlight: RgbColor::new(232, 139, 90),
                            secondary: RgbColor::new(170, 163, 152),
                        },
                        audio_level: 0.68,
                        artwork: None,
                        duration_ms: Some(6_500),
                        reduced_motion: false,
                    };
                    let _ = export_lyric_card_png(&path, Some(&track), pos, &cfg);
                }
            }
            surf.flush();
            let stride = surf.stride() as usize;
            let mut center_lit = 0usize;
            {
                let data = surf.data().unwrap();
                for y in (cell_h as usize / 6)..(cell_h as usize * 5 / 6) {
                    for x in (cell_w as usize / 6)..(cell_w as usize * 5 / 6) {
                        let off = y * stride + x * 4;
                        let b = data[off];
                        let g = data[off + 1];
                        let r = data[off + 2];
                        if r > 90 || g > 90 || b > 90 {
                            center_lit += 1;
                        }
                    }
                }
            }
            assert!(
                center_lit > 20,
                "Style {:?} rendered too few center pixels ({center_lit}); possible layout collapse",
                style
            );

            if let Some(ref sh) = sheet {
                let cr = cairo::Context::new(sh).unwrap();
                let cx = (idx % cols) as f64 * cell_w as f64;
                let cy = (idx / cols) as f64 * cell_h as f64;
                let _ = cr.set_source_surface(&surf, cx, cy);
                let _ = cr.paint();
                let lbl = create_styled_layout(&cr, LyricFont::Sans, 12.0, pango::Weight::Bold);
                lbl.set_text(style.name());
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.85);
                cr.move_to(cx + 10.0, cy + 8.0);
                pangocairo::functions::show_layout(&cr, &lbl);
            }
        }

        if let (Some(path), Some(mut sh)) = (audit_path, sheet) {
            sh.flush();
            let sw = sh.width() as usize;
            let sh_h = sh.height() as usize;
            let stride = sh.stride() as usize;
            let mut rgb = Vec::with_capacity(sw * sh_h * 3);
            {
                let data = sh.data().unwrap();
                for y in 0..sh_h {
                    for x in 0..sw {
                        let o = y * stride + x * 4;
                        rgb.push(data[o + 2]);
                        rgb.push(data[o + 1]);
                        rgb.push(data[o]);
                    }
                }
            }
            use std::io::Write;
            let mut f = std::fs::File::create(path).unwrap();
            writeln!(f, "P6\n{sw} {sh_h}\n255").unwrap();
            f.write_all(&rgb).unwrap();
        }
    }
}
