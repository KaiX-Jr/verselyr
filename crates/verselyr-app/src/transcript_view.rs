use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gtk4::glib;
use gtk4::pango;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, DrawingArea, EventControllerScroll, GestureClick, Overlay,
    ScrolledWindow,
};
use verselyr_core::model::{LyricPalette, LyricTrack, RgbColor};
use tokio::sync::mpsc;

use crate::crisp_label::CrispLabel;
use crate::engine::{AppState, EngineCommand};
use crate::styles::LyricFont;

#[derive(Clone)]
struct WordHit {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    start_ms: u64,
}

#[derive(Default)]
struct TranscriptVisualState {
    hits: Vec<WordHit>,
    lyrics_revision: u64,
    reduced_motion: bool,
    content_height: f64,
    mark_x: f64,
    mark_y: f64,
    mark_w: f64,
    mark_h: f64,
    mark_alpha: f64,
    last_line_idx: Option<usize>,
    following: bool,
    programmatic_scroll: bool,
}

pub struct SyncedTranscriptHandle {
    pub root: Overlay,
    pub queue_draw_and_follow: Box<dyn Fn()>,
}

pub fn create_synced_transcript(
    state: Arc<Mutex<AppState>>,
    cmd_tx: mpsc::UnboundedSender<EngineCommand>,
) -> SyncedTranscriptHandle {
    let overlay = Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);

    let scroller = ScrolledWindow::new();
    scroller.set_hexpand(true);
    scroller.set_vexpand(true);
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

    let vis = Rc::new(RefCell::new(TranscriptVisualState {
        following: true,
        ..Default::default()
    }));

    let canvas = DrawingArea::new();
    canvas.set_hexpand(true);
    canvas.set_vexpand(false);

    // Floating "Back to live" pill using symbolic icon instead of Unicode arrow
    let back_btn = Button::new();
    let back_row = GtkBox::new(gtk4::Orientation::Horizontal, 8);
    let back_icon = gtk4::Image::from_icon_name("go-up-symbolic");
    let back_lbl = CrispLabel::new(Some("Back to live"));
    back_row.append(&back_icon);
    back_row.append(&back_lbl);
    back_btn.set_child(Some(&back_row));
    back_btn.add_css_class("pill-btn");
    back_btn.set_halign(Align::Center);
    back_btn.set_valign(Align::End);
    back_btn.set_margin_bottom(16);
    back_btn.set_visible(false);

    {
        let vis_b = Rc::clone(&vis);
        back_btn.connect_clicked(move |btn| {
            vis_b.borrow_mut().following = true;
            btn.set_visible(false);
        });
    }

    // Detect manual wheel/trackpad scrolling to pause auto-follow
    {
        let scroll_ctl = EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
        let vis_s = Rc::clone(&vis);
        scroll_ctl.connect_scroll(move |_, _, _| {
            vis_s.borrow_mut().following = false;
            glib::Propagation::Proceed
        });
        scroller.add_controller(scroll_ctl);
    }

    // Also catch scrollbar drag / kinetic overshoot changes
    {
        let vadj = scroller.vadjustment();
        let vis_v = Rc::clone(&vis);
        vadj.connect_value_changed(move |_| {
            let mut v = vis_v.borrow_mut();
            if !v.programmatic_scroll {
                v.following = false;
            }
        });
    }

    // Click any word to seek right there
    {
        let click = GestureClick::new();
        let vis_c = Rc::clone(&vis);
        let tx = cmd_tx.clone();
        click.connect_pressed(move |_, _, x, y| {
            let hit = {
                let mut v = vis_c.borrow_mut();
                let found = v
                    .hits
                    .iter()
                    .find(|h| x >= h.x - 4.0 && x <= h.x + h.w + 4.0 && y >= h.y - 3.0 && y <= h.y + h.h + 3.0)
                    .map(|h| (h.start_ms, v.lyrics_revision));
                if found.is_some() {
                    v.following = true;
                }
                found
            };
            if let Some((cue_ms, lyrics_revision)) = hit {
                let _ = tx.send(EngineCommand::SeekToLyric { cue_ms, lyrics_revision });
            }
        });
        canvas.add_controller(click);
    }

    // Draw function: quiet charcoal sheet, timestamps, words, active pill, and top/bottom edge fade
    {
        let state = Arc::clone(&state);
        let vis_d = Rc::clone(&vis);
        let scroller_d = scroller.clone();
        canvas.set_draw_func(move |_area, cr, w, _h| {
            let (track_opt, pos_ms, palette, font, scale, revision, reduced_motion) = {
                let mut guard = state.lock().unwrap();
                let now = Instant::now();
                let use_demo = guard.using_preview();
                let pos = if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
                };
                let pal = guard.effective_palette(use_demo);
                let trk = if use_demo {
                    Some(guard.preview_track().clone())
                } else {
                    guard.live_track.clone()
                };
                (trk, pos, pal, guard.font, guard.text_scale, guard.lyrics_revision, guard.reduced_motion)
            };
            {
                let mut vis = vis_d.borrow_mut();
                vis.lyrics_revision = revision;
                vis.reduced_motion = reduced_motion;
            }

            let vadj = scroller_d.vadjustment();
            let scroll_top = vadj.value();
            let viewport_h = vadj.page_size().max(200.0);
            draw_transcript_canvas(
                cr,
                w as f64,
                scroll_top,
                viewport_h,
                track_opt.as_ref(),
                pos_ms,
                palette,
                font,
                scale,
                &vis_d,
            );
        });
    }

    scroller.set_child(Some(&canvas));

    // Centered quiet Ink sheet container (starts at y=0 so scrolled lyrics glide smoothly into top blur)
    let sheet = GtkBox::new(gtk4::Orientation::Vertical, 0);
    sheet.set_halign(Align::Center);
    sheet.set_hexpand(true);
    sheet.set_vexpand(true);
    sheet.set_margin_top(0);
    sheet.set_margin_bottom(16);
    sheet.set_margin_start(24);
    sheet.set_margin_end(24);
    sheet.append(&scroller);

    overlay.set_child(Some(&sheet));
    overlay.add_overlay(&back_btn);

    let scroller_u = scroller.clone();
    let canvas_u = canvas.clone();
    let back_u = back_btn.clone();
    let back_icon_u = back_icon.clone();
    let vis_u = Rc::clone(&vis);

    let updater = Box::new(move || {
        canvas_u.queue_draw();
        let v = vis_u.borrow();
        let req_h = (v.content_height.ceil() as i32).max(400);
        if canvas_u.content_height() != req_h {
            canvas_u.set_content_height(req_h);
        }
        let following = v.following;
        let mark_y = v.mark_y;
        let mark_h = v.mark_h;
        let mark_alpha = v.mark_alpha;
        let reduced_motion = v.reduced_motion;
        drop(v);

        let vadj = scroller_u.vadjustment();
        let page = vadj.page_size().max(200.0);
        let cur = vadj.value();

        if following && mark_alpha > 0.05 {
            // Keep the active lyric a third of the way down
            let target = (mark_y - page / 3.0).clamp(0.0, (vadj.upper() - page).max(0.0));
            let next = if reduced_motion { target } else { cur + (target - cur) * 0.16 };
            if (next - cur).abs() > 0.4 {
                vis_u.borrow_mut().programmatic_scroll = true;
                vadj.set_value(next);
                vis_u.borrow_mut().programmatic_scroll = false;
            }
            back_u.set_visible(false);
        } else if !following && mark_alpha > 0.05 {
            if mark_y + mark_h < cur {
                back_icon_u.set_icon_name(Some("go-up-symbolic"));
                back_u.set_visible(true);
            } else if mark_y > cur + page {
                back_icon_u.set_icon_name(Some("go-down-symbolic"));
                back_u.set_visible(true);
            } else {
                back_u.set_visible(false);
            }
        } else {
            back_u.set_visible(false);
        }
    });

    SyncedTranscriptHandle {
        root: overlay,
        queue_draw_and_follow: updater,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_transcript_canvas(
    cr: &gtk4::cairo::Context,
    w: f64,
    scroll_top: f64,
    viewport_h: f64,
    track: Option<&LyricTrack>,
    position_ms: u64,
    palette: LyricPalette,
    font: LyricFont,
    scale: f64,
    vis_rc: &Rc<RefCell<TranscriptVisualState>>,
) {
    let sheet_w = (w * 0.78).clamp(320.0, 760.0);
    let x0 = (w - sheet_w) * 0.5;
    let pad_x = 32.0;
    let content_x = x0 + pad_x;
    let content_w = sheet_w - pad_x * 2.0;

    let mut vis = vis_rc.borrow_mut();
    vis.hits.clear();
    let Some(track) = track else {
        vis.mark_alpha = 0.0;
        return;
    };

    // First compute positions and hits
    let pt = (18.0 * scale).clamp(15.0, 26.0);
    let time_layout = create_layout(cr, LyricFont::Mono, pt * 0.72, pango::Weight::Medium);
    let tnum_attrs = pango::AttrList::new();
    tnum_attrs.insert(pango::AttrFontFeatures::new("tnum=1"));
    time_layout.set_attributes(Some(&tnum_attrs));
    let word_layout = create_layout(cr, font, pt, pango::Weight::Medium);

    let mut y = 84.0;
    // Header inside sheet
    let title_layout = create_layout(cr, LyricFont::Sans, pt * 0.85, pango::Weight::Semibold);
    title_layout.set_text(&format!("{} — {}", track.artist, track.title));
    let (_, title_h) = title_layout.pixel_size();

    // Subtle frosted backdrop behind whole sheet height (filled after measuring)
    let start_y = y;
    y += title_h as f64 + 22.0;

    let active_pair = track.active_at(position_ms);
    let mut target_mark: Option<(f64, f64, f64, f64, usize)> = None;

    struct DrawLineMeta {
        time_str: String,
        ty: f64,
        is_current_line: bool,
    }
    let mut line_metas: Vec<DrawLineMeta> = Vec::with_capacity(track.lines.len());
    let mut word_draws: Vec<(WordHit, String, bool, bool)> = Vec::new();

    for (li, line) in track.lines.iter().enumerate() {
        if line.words.is_empty() {
            continue;
        }
        let secs = line.start_ms / 1000;
        let time_str = format!("{}:{:02}", secs / 60, secs % 60);
        let is_current_line = active_pair.is_some_and(|(al, _)| al == li);
        let line_passed = active_pair.is_some_and(|(al, _)| li < al);

        line_metas.push(DrawLineMeta {
            time_str,
            ty: y + pt * 0.16,
            is_current_line,
        });

        let mut wx = content_x + 56.0;
        let max_x = content_x + content_w;
        let row_h = pt * 1.65;

        for (wi, word) in line.words.iter().enumerate() {
            if word.is_whitespace {
                wx += pt * 0.30;
                continue;
            }
            let clean = word.text.trim();
            word_layout.set_text(clean);
            let (ww, wh) = word_layout.pixel_size();
            let ww = ww as f64;
            let wh = wh as f64;
            if wx > content_x + 56.0 && wx + ww > max_x {
                wx = content_x + 56.0;
                y += row_h;
            }

            let is_active = is_current_line && active_pair.and_then(|(_, w)| w) == Some(wi);
            let is_spoken = line_passed
                || (is_current_line
                    && active_pair
                        .and_then(|(_, w)| w)
                        .is_some_and(|aw| wi <= aw));

            let hit = WordHit {
                x: wx,
                y,
                w: ww,
                h: wh,
                start_ms: word.start_ms,
            };
            if is_active {
                target_mark = Some((hit.x - 5.0, hit.y - 2.0, hit.w + 10.0, hit.h + 4.0, li));
            }
            vis.hits.push(hit.clone());
            word_draws.push((hit, clean.to_string(), is_active, is_spoken));
            wx += ww + pt * 0.34;
        }
        y += row_h + 10.0;
    }

    let total_h = (y + 32.0 - start_y).max(240.0);
    vis.content_height = total_h + 32.0;

    // Ease the sliding active-word pill (glides horizontally on same line, jumps smoothly on new line)
    if let Some((tx, ty, tw, th, li)) = target_mark {
        let same_line = vis.last_line_idx == Some(li);
        vis.last_line_idx = Some(li);
        if vis.reduced_motion || !same_line || vis.mark_alpha < 0.05 {
            vis.mark_x = tx;
            vis.mark_y = ty;
            vis.mark_w = tw;
            vis.mark_h = th;
        } else {
            vis.mark_x += (tx - vis.mark_x) * 0.28;
            vis.mark_y += (ty - vis.mark_y) * 0.28;
            vis.mark_w += (tw - vis.mark_w) * 0.28;
            vis.mark_h += (th - vis.mark_h) * 0.28;
        }
        vis.mark_alpha = if vis.reduced_motion { 1.0 } else { (vis.mark_alpha + 0.18).min(1.0) };
    } else {
        vis.mark_alpha = if vis.reduced_motion { 0.0 } else { (vis.mark_alpha - 0.14).max(0.0) };
    }

    // Translucent Liquid Glass transcript surface with specular rim
    rounded_rect(cr, x0, start_y - 12.0, sheet_w, total_h, 16.0);
    cr.set_source_rgba(18.0 / 255.0, 20.0 / 255.0, 27.0 / 255.0, 0.72);
    let _ = cr.fill_preserve();
    cr.set_source_rgba(255.0 / 255.0, 255.0 / 255.0, 255.0 / 255.0, 0.13);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Header + hairline separator
    set_rgb(cr, palette.text, 0.92);
    cr.move_to(content_x, start_y + 4.0);
    pangocairo::functions::show_layout(cr, &title_layout);
    let sep_y = start_y + 4.0 + title_h as f64 + 10.0;
    cr.set_source_rgba(245.0 / 255.0, 246.0 / 255.0, 248.0 / 255.0, 0.08);
    cr.set_line_width(1.0);
    cr.move_to(content_x, sep_y);
    cr.line_to(content_x + content_w, sep_y);
    let _ = cr.stroke();

    // Sliding highlight pill under active word (with viewport edge fade)
    if vis.mark_alpha > 0.02 {
        let mark_fade = viewport_edge_fade(vis.mark_y + vis.mark_h * 0.5, scroll_top, viewport_h);
        if mark_fade > 0.02 {
            rounded_rect(cr, vis.mark_x, vis.mark_y, vis.mark_w, vis.mark_h, 8.0);
            set_rgb(cr, palette.highlight, 0.24 * vis.mark_alpha * mark_fade);
            let _ = cr.fill_preserve();
            set_rgb(cr, palette.highlight, 0.55 * vis.mark_alpha * mark_fade);
            cr.set_line_width(1.0);
            let _ = cr.stroke();
        }
    }

    // Line timestamps
    for lm in &line_metas {
        let fade = viewport_edge_fade(lm.ty, scroll_top, viewport_h);
        if fade <= 0.02 {
            continue;
        }
        time_layout.set_text(&lm.time_str);
        set_rgb(
            cr,
            if lm.is_current_line { palette.highlight } else { palette.secondary },
            (if lm.is_current_line { 0.92 } else { 0.44 }) * fade,
        );
        cr.move_to(content_x, lm.ty);
        pangocairo::functions::show_layout(cr, &time_layout);
    }

    // Words
    for (hit, text, is_active, is_spoken) in &word_draws {
        let fade = viewport_edge_fade(hit.y + hit.h * 0.5, scroll_top, viewport_h);
        if fade <= 0.02 {
            continue;
        }
        word_layout.set_text(text);
        let (col, alpha) = if *is_active {
            (palette.highlight, 1.0)
        } else if *is_spoken {
            (palette.text, 0.96)
        } else {
            (palette.secondary, 0.56)
        };
        set_rgb(cr, col, alpha * fade);
        cr.move_to(hit.x, hit.y);
        pangocairo::functions::show_layout(cr, &word_layout);
    }
}

fn viewport_edge_fade(y: f64, scroll_top: f64, viewport_h: f64) -> f64 {
    let rel = y - scroll_top;
    if rel <= -24.0 || rel >= viewport_h + 24.0 {
        return 0.0;
    }
    let smooth = |edge: f64, val: f64| -> f64 {
        let t = (val / edge).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let top_fade = if scroll_top <= 2.0 {
        1.0
    } else {
        smooth(20.0, rel + 20.0)
    };
    let bot_fade = smooth(44.0, viewport_h - rel);
    top_fade * bot_fade
}

fn create_layout(
    cr: &gtk4::cairo::Context,
    font: LyricFont,
    pt: f64,
    weight: pango::Weight,
) -> pango::Layout {
    let layout = pangocairo::functions::create_layout(cr);
    let mut desc = pango::FontDescription::from_string(&format!("{} {:.1}", font.pango_family(), pt));
    desc.set_weight(weight);
    layout.set_font_description(Some(&desc));
    layout
}

fn rounded_rect(cr: &gtk4::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w * 0.5).min(h * 0.5);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -TAU * 0.25, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, TAU * 0.25);
    cr.arc(x + r, y + h - r, r, TAU * 0.25, TAU * 0.5);
    cr.arc(x + r, y + r, r, TAU * 0.5, TAU * 0.75);
    cr.close_path();
}

fn set_rgb(cr: &gtk4::cairo::Context, c: RgbColor, alpha: f64) {
    cr.set_source_rgba(c.r as f64 / 255.0, c.g as f64 / 255.0, c.b as f64 / 255.0, alpha);
}
