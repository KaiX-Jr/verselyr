use std::cell::RefCell;
use std::f64::consts::TAU;

use gtk4::{cairo, pango};
use verselyr_core::model::{LyricWord, RgbColor};
use verselyr_core::palette::ArtworkData;

use crate::styles::LyricFont;

/// Cached Pango layout factory (`thread_local!` avoids re-parsing font-family strings every frame).
pub fn create_layout(
    cr: &cairo::Context,
    font: LyricFont,
    pt: f64,
    weight: pango::Weight,
    italic: bool,
) -> pango::Layout {
    thread_local! {
        static CACHE: RefCell<[Option<pango::FontDescription>; 7]> =
            const { RefCell::new([const { None }; 7]) };
    }

    let idx = match font {
        LyricFont::SfPro => 0,
        LyricFont::SfRounded => 1,
        LyricFont::NewYork => 2,
        LyricFont::HelveticaNeue => 3,
        LyricFont::AvenirNext => 4,
        LyricFont::Futura => 5,
        LyricFont::Didot => 6,
    };

    let mut desc = CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache[idx]
            .get_or_insert_with(|| pango::FontDescription::from_string(font.pango_family()))
            .clone()
    });
    desc.set_size((pt * f64::from(pango::SCALE)).round() as i32);
    desc.set_weight(weight);
    if italic {
        desc.set_style(pango::Style::Italic);
    }

    let layout = pangocairo::functions::create_layout(cr);
    layout.set_font_description(Some(&desc));
    let tracking = font.tracking_pango(pt);
    if tracking != 0 {
        let attrs = pango::AttrList::new();
        attrs.insert(pango::AttrInt::new_letter_spacing(tracking));
        layout.set_attributes(Some(&attrs));
    }
    layout
}

pub fn ease_out_cubic(t: f64) -> f64 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

pub fn spring_bump(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t == 0.0 || t == 1.0 {
        return 0.0;
    }
    let env = (-5.5 * t).exp();
    (t * std::f64::consts::PI * 2.2).sin().max(0.0) * env
}

pub fn set_rgb(cr: &cairo::Context, c: RgbColor, alpha: f64) {
    cr.set_source_rgba(
        f64::from(c.r) / 255.0,
        f64::from(c.g) / 255.0,
        f64::from(c.b) / 255.0,
        alpha,
    );
}

pub fn lerp_rgb(a: RgbColor, b: RgbColor, t: f64) -> RgbColor {
    let t = t.clamp(0.0, 1.0);
    let mix = |u: u8, v: u8| -> u8 { (f64::from(u) + (f64::from(v) - f64::from(u)) * t).round() as u8 };
    RgbColor::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}

pub fn set_stop(grad: &cairo::RadialGradient, offset: f64, c: RgbColor, alpha: f64) {
    grad.add_color_stop_rgba(
        offset,
        f64::from(c.r) / 255.0,
        f64::from(c.g) / 255.0,
        f64::from(c.b) / 255.0,
        alpha,
    );
}

pub fn rounded_rect(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -TAU * 0.25, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, TAU * 0.25);
    cr.arc(x + r, y + h - r, r, TAU * 0.25, TAU * 0.5);
    cr.arc(x + r, y + r, r, TAU * 0.5, TAU * 0.75);
    cr.close_path();
}

pub fn artwork_to_cairo_surface(art: &ArtworkData) -> Option<cairo::ImageSurface> {
    let mut surf = cairo::ImageSurface::create(
        cairo::Format::ARgb32,
        art.width as i32,
        art.height as i32,
    )
    .ok()?;
    let stride = surf.stride() as usize;
    {
        let mut data = surf.data().ok()?;
        for y in 0..art.height as usize {
            for x in 0..art.width as usize {
                let s = (y * art.width as usize + x) * 4;
                let d = y * stride + x * 4;
                let (r, g, b, a) = (art.rgba[s], art.rgba[s + 1], art.rgba[s + 2], art.rgba[s + 3]);
                let af = f32::from(a) / 255.0;
                data[d] = (f32::from(b) * af).round() as u8;
                data[d + 1] = (f32::from(g) * af).round() as u8;
                data[d + 2] = (f32::from(r) * af).round() as u8;
                data[d + 3] = a;
            }
        }
    }
    Some(surf)
}

pub fn word_visual_kind(word: &LyricWord) -> Option<&'static str> {
    let emoji = word.icon_emoji.as_deref()?;
    let kind = match emoji {
        "❤️" | "♥" | "💔" | "💖" => "heart",
        "✦" | "⭐" | "🌟" | "✨" => "star",
        "🔥" => "flame",
        "🌙" | "🌛" | "🌜" => "moon",
        "☀️" | "☀" | "🌅" => "sun",
        "⚡" => "bolt",
        "💧" | "🌧️" | "🌧" | "🌊" => "drop",
        "🎵" | "🎶" => "note",
        "⏳" | "🕒" | "⏰" => "clock",
        "👑" => "crown",
        "💎" => "diamond",
        _ => "spark",
    };
    Some(kind)
}

pub fn draw_vector_glyph(cr: &cairo::Context, kind: &str, cx: f64, cy: f64, size: f64, color: RgbColor, alpha: f64) {
    let r = size * 0.44;
    let _ = cr.save();
    cr.translate(cx, cy);
    set_rgb(cr, color, alpha);
    cr.set_line_width((size * 0.085).clamp(1.2, 2.6));
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);

    match kind {
        "heart" => {
            cr.move_to(0.0, r * 0.85);
            cr.curve_to(-r * 1.15, r * 0.10, -r * 0.95, -r * 0.90, 0.0, -r * 0.30);
            cr.curve_to(r * 0.95, -r * 0.90, r * 1.15, r * 0.10, 0.0, r * 0.85);
            cr.close_path();
            let _ = cr.fill();
        }
        "star" | "spark" => {
            for i in 0..4 {
                let a = (i as f64) * (TAU * 0.25);
                let inner = a + TAU * 0.125;
                if i == 0 {
                    cr.move_to(a.cos() * r, a.sin() * r);
                } else {
                    cr.line_to(a.cos() * r, a.sin() * r);
                }
                cr.line_to(inner.cos() * r * 0.32, inner.sin() * r * 0.32);
            }
            cr.close_path();
            let _ = cr.fill();
        }
        "moon" => {
            cr.arc(0.0, 0.0, r * 0.85, 0.4, TAU - 0.8);
            cr.arc_negative(r * 0.35, -r * 0.15, r * 0.65, TAU - 1.1, 0.6);
            cr.close_path();
            let _ = cr.fill();
        }
        "sun" => {
            cr.arc(0.0, 0.0, r * 0.46, 0.0, TAU);
            let _ = cr.fill();
            for i in 0..8 {
                let a = (i as f64) * (TAU / 8.0);
                cr.move_to(a.cos() * r * 0.65, a.sin() * r * 0.65);
                cr.line_to(a.cos() * r * 0.98, a.sin() * r * 0.98);
            }
            let _ = cr.stroke();
        }
        "bolt" => {
            cr.move_to(r * 0.15, -r * 0.95);
            cr.line_to(-r * 0.55, r * 0.05);
            cr.line_to(r * 0.05, r * 0.05);
            cr.line_to(-r * 0.20, r * 0.95);
            cr.line_to(r * 0.55, -r * 0.08);
            cr.line_to(-r * 0.05, -r * 0.08);
            cr.close_path();
            let _ = cr.fill();
        }
        "clock" => {
            cr.arc(0.0, 0.0, r * 0.85, 0.0, TAU);
            let _ = cr.stroke();
            cr.move_to(0.0, 0.0);
            cr.line_to(0.0, -r * 0.52);
            cr.move_to(0.0, 0.0);
            cr.line_to(r * 0.40, r * 0.15);
            let _ = cr.stroke();
        }
        "drop" => {
            cr.move_to(0.0, -r * 0.92);
            cr.curve_to(r * 0.78, r * 0.02, r * 0.72, r * 0.88, 0.0, r * 0.88);
            cr.curve_to(-r * 0.72, r * 0.88, -r * 0.78, r * 0.02, 0.0, -r * 0.92);
            cr.close_path();
            let _ = cr.fill();
        }
        "diamond" => {
            cr.move_to(0.0, -r * 0.90);
            cr.line_to(r * 0.72, 0.0);
            cr.line_to(0.0, r * 0.90);
            cr.line_to(-r * 0.72, 0.0);
            cr.close_path();
            let _ = cr.stroke();
        }
        "note" => {
            cr.arc(-r * 0.30, r * 0.50, r * 0.28, 0.0, TAU);
            let _ = cr.fill();
            cr.move_to(-r * 0.04, r * 0.50);
            cr.line_to(-r * 0.04, -r * 0.72);
            cr.line_to(r * 0.52, -r * 0.55);
            let _ = cr.stroke();
        }
        "crown" => {
            cr.move_to(-r * 0.82, r * 0.55);
            cr.line_to(-r * 0.75, -r * 0.45);
            cr.line_to(-r * 0.25, r * 0.05);
            cr.line_to(0.0, -r * 0.65);
            cr.line_to(r * 0.25, r * 0.05);
            cr.line_to(r * 0.75, -r * 0.45);
            cr.line_to(r * 0.82, r * 0.55);
            cr.close_path();
            let _ = cr.stroke();
        }
        _ => {
            // flame
            cr.move_to(0.0, -r * 0.92);
            cr.curve_to(r * 0.70, -r * 0.10, r * 0.68, r * 0.85, 0.0, r * 0.88);
            cr.curve_to(-r * 0.68, r * 0.85, -r * 0.70, -r * 0.10, 0.0, -r * 0.92);
            cr.close_path();
            let _ = cr.fill();
        }
    }
    let _ = cr.restore();
}
