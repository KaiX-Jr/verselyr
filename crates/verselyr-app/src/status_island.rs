use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gtk4::pango;
use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, DrawingArea, DropDown, GestureClick, Orientation, StringList};
use verselyr_core::model::{LyricPalette, PlaybackStatus, RgbColor};
use tokio::sync::mpsc;

use crate::crisp_label::{crisp_button, CrispLabel};
use crate::engine::{AppState, EngineCommand};
use crate::styles::LyricFont;

pub struct StatusIslandHandle {
    pub root: Button,
    pub panel: GtkBox,
    pub update: Box<dyn Fn()>,
}

pub fn create_status_island(
    state: Arc<Mutex<AppState>>,
    cmd_tx: mpsc::UnboundedSender<EngineCommand>,
    on_copy_line: Rc<dyn Fn()>,
    on_save_card: Rc<dyn Fn()>,
    on_import_lyrics: Rc<dyn Fn()>,
    on_exit_preview: Rc<dyn Fn()>,
) -> StatusIslandHandle {
    let pill = DrawingArea::new();
    pill.set_content_width(228);
    pill.set_content_height(36);
    pill.set_can_target(false);
    let root = Button::new();
    root.add_css_class("status-trigger");
    root.set_child(Some(&pill));
    root.set_tooltip_text(Some("Playback, timeline, sync offset & export"));
    root.update_property(&[gtk4::accessible::Property::Label("Playback & Sync")]);
    root.update_state(&[gtk4::accessible::State::Expanded(Some(false))]);

    let panel = GtkBox::new(Orientation::Vertical, 8);
    panel.add_css_class("floating-card");
    panel.set_size_request(320, -1);

    let hdr_lbl = CrispLabel::new(Some("Playback & Sync"));
    hdr_lbl.add_css_class("section-title");
    hdr_lbl.set_xalign(0.0);

    let chk_player = CrispLabel::new(Some("Player: searching…"));
    chk_player.set_xalign(0.0);
    let player_picker = DropDown::from_strings(&["Automatic"]);
    player_picker.set_tooltip_text(Some("Choose which media player Verselyr follows"));
    player_picker.update_property(&[gtk4::accessible::Property::Label("Media player")]);
    let updating_picker = Rc::new(Cell::new(false));
    let picker_ids = Rc::new(RefCell::new(vec![None::<String>]));
    {
        let tx = cmd_tx.clone();
        let updating = Rc::clone(&updating_picker);
        let ids = Rc::clone(&picker_ids);
        player_picker.connect_selected_notify(move |picker| {
            if !updating.get() {
                if let Some(id) = ids.borrow().get(picker.selected() as usize) {
                    let _ = tx.send(EngineCommand::SelectPlayer(id.clone()));
                }
            }
        });
    }
    let chk_lyrics = CrispLabel::new(Some("Lyrics: waiting"));
    chk_lyrics.add_css_class("muted");
    chk_lyrics.set_xalign(0.0);
    chk_lyrics.set_wrap(true);

    // Interactive scrubbable timeline bar + elapsed/duration label
    let timeline_progress = Rc::new(Cell::new((
        0.0_f64,
        0u64,
        1u64,
        LyricPalette::default().highlight,
    )));
    let timeline_bar = DrawingArea::new();
    timeline_bar.set_content_width(288);
    timeline_bar.set_content_height(20);
    timeline_bar.set_tooltip_text(Some("Click to seek"));
    {
        let prog_r = Rc::clone(&timeline_progress);
        timeline_bar.set_draw_func(move |_, cr, w, h| {
            let (frac, _, _, accent) = prog_r.get();
            let wf = f64::from(w);
            let hf = f64::from(h);
            let track_y = hf * 0.5 - 2.0;
            let track_w = (wf - 8.0).max(20.0);
            rounded_rect(cr, 4.0, track_y, track_w, 4.0, 2.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.14);
            let _ = cr.fill();

            let fill_w = (track_w * frac.clamp(0.0, 1.0)).max(4.0);
            rounded_rect(cr, 4.0, track_y, fill_w, 4.0, 2.0);
            cr.set_source_rgba(
                f64::from(accent.r) / 255.0,
                f64::from(accent.g) / 255.0,
                f64::from(accent.b) / 255.0,
                0.94,
            );
            let _ = cr.fill();

            let kx = (4.0 + track_w * frac.clamp(0.0, 1.0)).clamp(6.0, wf - 6.0);
            cr.arc(kx, hf * 0.5, 5.0, 0.0, TAU);
            cr.set_source_rgba(0.96, 0.97, 0.99, 0.96);
            let _ = cr.fill();
        });
    }
    {
        let bar = timeline_bar.clone();
        let prog_r = Rc::clone(&timeline_progress);
        let tx = cmd_tx.clone();
        let click = GestureClick::new();
        click.connect_pressed(move |_, _, x, _| {
            let wf = f64::from(bar.width().max(1));
            let frac = ((x - 4.0) / (wf - 8.0).max(1.0)).clamp(0.0, 1.0);
            let (_, _, dur_ms, _) = prog_r.get();
            let target = ((dur_ms as f64) * frac).round() as u64;
            let _ = tx.send(EngineCommand::SeekTo(target));
        });
        timeline_bar.add_controller(click);
    }

    let time_lbl = CrispLabel::new(Some("00:00 / 00:00"));
    time_lbl.add_css_class("muted");
    time_lbl.set_xalign(0.0);

    // Compact Liquid Glass transport buttons
    let transport_row = GtkBox::new(Orientation::Horizontal, 8);
    let prev_btn = transport_icon_button("media-skip-backward-symbolic", "Previous track (Ctrl+Left)");
    let play_btn = transport_icon_button("media-playback-start-symbolic", "Play / Pause (Space)");
    let next_btn = transport_icon_button("media-skip-forward-symbolic", "Next track (Ctrl+Right)");
    prev_btn.set_hexpand(true);
    play_btn.set_hexpand(true);
    next_btn.set_hexpand(true);
    {
        let tx = cmd_tx.clone();
        prev_btn.connect_clicked(move |_| {
            let _ = tx.send(EngineCommand::Previous);
        });
    }
    {
        let tx = cmd_tx.clone();
        play_btn.connect_clicked(move |_| {
            let _ = tx.send(EngineCommand::PlayPause);
        });
    }
    {
        let tx = cmd_tx.clone();
        next_btn.connect_clicked(move |_| {
            let _ = tx.send(EngineCommand::Next);
        });
    }
    transport_row.append(&prev_btn);
    transport_row.append(&play_btn);
    transport_row.append(&next_btn);

    let chk_nudge = CrispLabel::new(Some("Sync offset: +0.0s (remembered per song)"));
    chk_nudge.add_css_class("muted");
    chk_nudge.set_xalign(0.0);

    let nudge_row = GtkBox::new(Orientation::Horizontal, 4);
    for (lbl, cmd) in [
        ("-1s", EngineCommand::Nudge(-1_000)),
        ("-.25", EngineCommand::Nudge(-250)),
        ("0", EngineCommand::ResetNudge),
        ("+.25", EngineCommand::Nudge(250)),
        ("+1s", EngineCommand::Nudge(1_000)),
    ] {
        let btn = crisp_button(lbl);
        btn.add_css_class("pill-btn");
        btn.set_hexpand(true);
        let tx = cmd_tx.clone();
        btn.connect_clicked(move |_| {
            let _ = tx.send(cmd.clone());
        });
        nudge_row.append(&btn);
    }

    let action_row = GtkBox::new(Orientation::Horizontal, 8);
    let refresh_btn = crisp_button("Refresh");
    refresh_btn.add_css_class("pill-btn");
    refresh_btn.set_hexpand(true);
    refresh_btn.set_tooltip_text(Some("Refresh lyrics from providers (R)"));
    {
        let tx = cmd_tx.clone();
        refresh_btn.connect_clicked(move |_| {
            let _ = tx.send(EngineCommand::ForceRefresh);
        });
    }
    let online_btn = crisp_button("Use online lyrics");
    online_btn.add_css_class("pill-btn");
    online_btn.set_hexpand(true);
    online_btn.set_visible(false);
    online_btn.set_tooltip_text(Some("Remove the saved local lyrics for this song and search online"));
    online_btn.connect_clicked(move |_| {
        let _ = cmd_tx.send(EngineCommand::UseOnlineLyrics);
    });
    let copy_btn = crisp_button("Copy line");
    copy_btn.add_css_class("pill-btn");
    copy_btn.set_hexpand(true);
    copy_btn.set_tooltip_text(Some("Copy current lyric line (C)"));
    copy_btn.connect_clicked(move |_| on_copy_line());

    let save_btn = crisp_button("Save card");
    save_btn.add_css_class("pill-btn");
    save_btn.set_hexpand(true);
    save_btn.set_tooltip_text(Some("Export 1600x900 PNG card (P)"));
    save_btn.connect_clicked(move |_| on_save_card());

    action_row.append(&refresh_btn);
    action_row.append(&online_btn);
    action_row.append(&copy_btn);
    action_row.append(&save_btn);

    let file_row = GtkBox::new(Orientation::Horizontal, 8);
    let import_btn = crisp_button("Load .lrc…");
    import_btn.add_css_class("pill-btn");
    import_btn.connect_clicked(move |_| on_import_lyrics());
    let exit_preview = crisp_button("Use player lyrics");
    exit_preview.add_css_class("pill-btn");
    exit_preview.connect_clicked(move |_| on_exit_preview());
    file_row.append(&import_btn);
    file_row.append(&exit_preview);

    let toast_lbl = CrispLabel::new(Some(""));
    toast_lbl.add_css_class("muted");
    toast_lbl.set_xalign(0.0);
    toast_lbl.set_visible(false);

    let sep = GtkBox::new(Orientation::Horizontal, 0);
    sep.add_css_class("hairline-sep");
    sep.set_margin_top(2);
    sep.set_margin_bottom(2);

    let shortcuts = GtkBox::new(Orientation::Horizontal, 8);
    shortcuts.set_halign(gtk4::Align::Start);
    for (key, desc) in [("Space", "Play"), ("T", "Styles"), ("C", "Copy"), ("P", "PNG"), ("F", "Full")] {
        let pair = GtkBox::new(Orientation::Horizontal, 4);
        let cap_box = GtkBox::new(Orientation::Horizontal, 0);
        cap_box.add_css_class("keycap");
        let cap = CrispLabel::new(Some(key));
        cap_box.append(&cap);
        let lbl = CrispLabel::new(Some(desc));
        lbl.add_css_class("muted");
        pair.append(&cap_box);
        pair.append(&lbl);
        shortcuts.append(&pair);
    }

    panel.append(&hdr_lbl);
    panel.append(&chk_player);
    panel.append(&player_picker);
    panel.append(&chk_lyrics);
    panel.append(&timeline_bar);
    panel.append(&time_lbl);
    panel.append(&transport_row);
    panel.append(&chk_nudge);
    panel.append(&nudge_row);
    panel.append(&action_row);
    panel.append(&file_row);
    panel.append(&toast_lbl);
    panel.append(&sep);
    panel.append(&shortcuts);

    let start_instant = Instant::now();
    {
        let state = Arc::clone(&state);
        pill.set_draw_func(move |_, cr, w, h| {
            let now = Instant::now();
            let elapsed_s = now.duration_since(start_instant).as_secs_f64();

            let (label, detail, is_fetching, is_ready, accent, reduced_motion) = {
                let mut guard = state.lock().unwrap();
                let use_demo = guard.using_preview();
                let pos_ms = if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.raw_position_ms(now)
                };
                let dur_ms = guard.active_duration_ms(use_demo);
                let progress = (pos_ms as f64 / dur_ms as f64).clamp(0.0, 1.0);
                let pal = guard.effective_palette(use_demo);
                let has_live = guard.live_track.is_some();
                let fetching = !use_demo && guard.fetching_lyrics;

                let toast = guard
                    .toast_message
                    .as_ref()
                    .filter(|(_, ts)| now.duration_since(*ts) < Duration::from_millis(2600))
                    .map(|(m, _)| m.clone());

                let (lbl, det) = pill_caption(&guard, pos_ms, progress, toast.as_deref());

                (
                    lbl,
                    det,
                    fetching,
                    has_live || use_demo,
                    pal.highlight,
                    guard.reduced_motion,
                )
            };

            draw_island_pill(
                cr,
                w as f64,
                h as f64,
                if reduced_motion { 0.0 } else { elapsed_s },
                &label,
                &detail,
                is_fetching,
                is_ready,
                accent,
            );
        });
    }

    let pill_u = pill.clone();
    let timeline_u = timeline_bar.clone();
    let play_u = play_btn.clone();
    let last_pill_sig = RefCell::new((
        String::new(),
        String::new(),
        false,
        false,
        (0u8, 0u8, 0u8),
        0u64,
    ));
    let last_pop_sig = RefCell::new((
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
        false,
    ));
    let last_picker = RefCell::new(None);

    let updater = Box::new(move || {
        let now = Instant::now();
        let (pill_sig, player_txt, lyrics_txt, nudge_txt, time_txt, toast_txt, is_playing, prog, pos_ms, dur_ms, accent, can_control, preview, local_lyrics, picker) = {
            let mut guard = state.lock().unwrap();
            let use_demo = guard.using_preview();
            let pos_ms = if use_demo {
                guard.tick_preview(now)
            } else {
                guard.live_clock.raw_position_ms(now)
            };
            let dur_ms = guard.active_duration_ms(use_demo);
            let progress = (pos_ms as f64 / dur_ms as f64).clamp(0.0, 1.0);
            let pal = guard.effective_palette(use_demo);
            let toast = guard
                .toast_message
                .as_ref()
                .filter(|(_, ts)| now.duration_since(*ts) < Duration::from_millis(2600))
                .map(|(m, _)| m.clone());
            if toast.is_none() && guard.toast_message.is_some() {
                guard.toast_message = None;
            }
            let c = &guard.checklist;
            let fetching = !use_demo && guard.fetching_lyrics;
            let has_live = guard.live_track.is_some();
            let time_secs = pos_ms / 1000;
            let dur_secs = dur_ms / 1000;
            let full_time = format!(
                "{:02}:{:02} / {:02}:{:02}",
                time_secs / 60,
                time_secs % 60,
                dur_secs / 60,
                dur_secs % 60
            );
            let playing = if use_demo {
                guard.preview_clock.is_playing()
            } else {
                guard.playback_status == PlaybackStatus::Playing
            };

            let (lbl, det) = pill_caption(&guard, pos_ms, progress, toast.as_deref());

            let p_txt = if use_demo {
                "Preview playback".to_string()
            } else if c.player_open {
                format!("Player: {}", c.player_name.as_deref().unwrap_or("Player"))
            } else {
                "No active player".to_string()
            };
            let l_txt = if use_demo {
                format!("Previewing {}", guard.preview_track().title)
            } else {
                c.lyrics_status.clone()
            };
            let n_txt = format!("Sync offset: {:+.2}s (per-song saved)", c.nudge_ms as f64 / 1000.0);
            let spin_tick = if fetching && !guard.reduced_motion {
                (now.duration_since(start_instant).as_millis() / 80) as u64
            } else {
                0
            };

            (
                (
                    lbl,
                    det,
                    fetching,
                    has_live || use_demo,
                    (pal.highlight.r, pal.highlight.g, pal.highlight.b),
                    spin_tick,
                ),
                p_txt,
                l_txt,
                n_txt,
                full_time,
                toast.unwrap_or_default(),
                playing,
                progress,
                pos_ms,
                dur_ms,
                pal.highlight,
                use_demo || c.player_open,
                use_demo,
                !use_demo && guard.lyrics_imported,
                (guard.players.clone(), guard.preferred_player.clone()),
            )
        };

        let progress = (prog, pos_ms, dur_ms, accent);
        if timeline_progress.get() != progress {
            timeline_progress.set(progress);
            timeline_u.queue_draw();
        }
        transport_row.set_sensitive(can_control);
        timeline_u.set_sensitive(can_control);
        chk_nudge.set_visible(!preview && can_control);
        nudge_row.set_visible(!preview && can_control);
        refresh_btn.set_sensitive(!preview && can_control);
        refresh_btn.set_visible(!local_lyrics);
        online_btn.set_visible(local_lyrics);
        exit_preview.set_visible(preview);
        if last_picker.borrow().as_ref() != Some(&picker) {
            let (players, preferred) = &picker;
            let labels = StringList::new(&["Automatic"]);
            let mut ids = vec![None];
            for bus in players {
                labels.append(player_label(bus));
                ids.push(Some(bus.clone()));
            }
            if let Some(bus) = preferred.as_ref().filter(|bus| !players.contains(bus)) {
                labels.append(&format!("{} (unavailable)", player_label(bus)));
                ids.push(Some(bus.clone()));
            }
            let selected = ids.iter().position(|id| id == preferred).unwrap_or(0);
            updating_picker.set(true);
            picker_ids.replace(ids);
            player_picker.set_model(Some(&labels));
            player_picker.set_selected(selected as u32);
            updating_picker.set(false);
            last_picker.replace(Some(picker));
        }

        {
            let mut prev = last_pill_sig.borrow_mut();
            if *prev != pill_sig {
                *prev = pill_sig;
                pill_u.queue_draw();
            }
        }
        {
            let mut prev = last_pop_sig.borrow_mut();
            if prev.0 != player_txt {
                prev.0 = player_txt;
                chk_player.set_text(&prev.0);
            }
            if prev.1 != lyrics_txt {
                prev.1 = lyrics_txt;
                chk_lyrics.set_text(&prev.1);
            }
            if prev.2 != nudge_txt {
                prev.2 = nudge_txt;
                chk_nudge.set_text(&prev.2);
            }
            if prev.3 != time_txt {
                prev.3 = time_txt;
                time_lbl.set_text(&prev.3);
            }
            if prev.4 != toast_txt {
                prev.4 = toast_txt;
                toast_lbl.set_text(&prev.4);
                toast_lbl.set_visible(!prev.4.is_empty());
            }
            if prev.5 != is_playing {
                prev.5 = is_playing;
                play_u.set_icon_name(if is_playing {
                    "media-playback-pause-symbolic"
                } else {
                    "media-playback-start-symbolic"
                });
            }
        }
    });

    StatusIslandHandle {
        root,
        panel,
        update: updater,
    }
}

fn player_label(bus: &str) -> &str {
    bus.strip_prefix("org.mpris.MediaPlayer2.").unwrap_or(bus)
}

fn pill_caption(state: &AppState, position_ms: u64, progress: f64, toast: Option<&str>) -> (String, String) {
    let seconds = position_ms / 1000;
    let clock = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    if let Some(message) = toast {
        ("Verselyr".into(), message.into())
    } else if state.using_preview() {
        (if state.demo_mode { "Demo" } else { "Local LRC" }.into(), clock)
    } else if state.fetching_lyrics {
        ("Finding lyrics".into(), clock)
    } else if let Some(player) = &state.checklist.player_name {
        let detail = if state.live_track.is_some() {
            format!("{clock} · {:.0}%", progress * 100.0)
        } else {
            format!("{clock} · No lyrics")
        };
        (player.clone(), detail)
    } else {
        ("Idle".into(), "No player".into())
    }
}

fn transport_icon_button(icon: &str, tooltip: &str) -> Button {
    let btn = Button::from_icon_name(icon);
    btn.add_css_class("pill-btn");
    btn.set_tooltip_text(Some(tooltip));
    btn.update_property(&[gtk4::accessible::Property::Label(tooltip)]);
    btn
}

#[allow(clippy::too_many_arguments)]
fn draw_island_pill(
    cr: &gtk4::cairo::Context,
    w: f64,
    h: f64,
    elapsed_s: f64,
    label: &str,
    detail: &str,
    is_fetching: bool,
    is_ready: bool,
    accent: RgbColor,
) {
    let pill_h = (h - 4.0).max(28.0);
    let py = 2.0;

    // Apple Liquid Glass pill: translucent smoked glass base + specular top gloss + refractive rim
    rounded_rect(cr, 0.5, py + 0.5, w - 1.0, pill_h - 1.0, 10.0);
    cr.set_source_rgba(22.0 / 255.0, 25.0 / 255.0, 34.0 / 255.0, 0.44);
    let _ = cr.fill_preserve();

    let gloss = gtk4::cairo::LinearGradient::new(0.0, py, 0.0, py + pill_h);
    gloss.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.16);
    gloss.add_color_stop_rgba(0.42, 1.0, 1.0, 1.0, 0.03);
    gloss.add_color_stop_rgba(1.0, 0.05, 0.06, 0.09, 0.24);
    let _ = cr.set_source(&gloss);
    let _ = cr.fill_preserve();

    let rim = gtk4::cairo::LinearGradient::new(0.0, py, 0.0, py + pill_h);
    rim.add_color_stop_rgba(0.0, 1.0, 1.0, 1.0, 0.32);
    rim.add_color_stop_rgba(0.5, 1.0, 1.0, 1.0, 0.13);
    rim.add_color_stop_rgba(1.0, 1.0, 1.0, 1.0, 0.07);
    let _ = cr.set_source(&rim);
    cr.set_line_width(1.0);
    let _ = cr.stroke();

    // Signature live telemetry indicator
    let rx = 14.0;
    let ry = py + pill_h * 0.5;
    if is_fetching {
        let spin = elapsed_s * 5.0;
        cr.set_source_rgba(245.0 / 255.0, 246.0 / 255.0, 248.0 / 255.0, 0.16);
        cr.set_line_width(1.5);
        cr.new_sub_path();
        cr.arc(rx, ry, 4.5, 0.0, TAU);
        let _ = cr.stroke();
        cr.set_source_rgba(
            accent.r as f64 / 255.0,
            accent.g as f64 / 255.0,
            accent.b as f64 / 255.0,
            0.90,
        );
        cr.set_line_cap(gtk4::cairo::LineCap::Round);
        cr.new_sub_path();
        cr.arc(rx, ry, 4.5, spin, spin + TAU * 0.35);
        let _ = cr.stroke();
    } else if is_ready {
        cr.set_source_rgba(
            accent.r as f64 / 255.0,
            accent.g as f64 / 255.0,
            accent.b as f64 / 255.0,
            0.92,
        );
        cr.new_sub_path();
        cr.arc(rx, ry, 3.0, 0.0, TAU);
        let _ = cr.fill();
    } else {
        cr.set_source_rgba(118.0 / 255.0, 124.0 / 255.0, 140.0 / 255.0, 0.65);
        cr.new_sub_path();
        cr.arc(rx, ry, 3.0, 0.0, TAU);
        let _ = cr.fill();
    }

    // Label (sans) + tabular-numeric telemetry (mono)
    let layout = pangocairo::functions::create_layout(cr);
    let mut desc = pango::FontDescription::from_string(&format!("{} 10.0", LyricFont::Sans.pango_family()));
    desc.set_weight(pango::Weight::Medium);
    layout.set_font_description(Some(&desc));
    layout.set_text(label);
    let (lw, lh) = layout.pixel_size();
    let ty = ry - lh as f64 * 0.5;
    cr.set_source_rgba(245.0 / 255.0, 246.0 / 255.0, 248.0 / 255.0, 0.94);
    cr.move_to(24.0, ty);
    pangocairo::functions::show_layout(cr, &layout);

    let meta_layout = pangocairo::functions::create_layout(cr);
    let mut meta_desc = pango::FontDescription::from_string(&format!("{} 9.2", LyricFont::Mono.pango_family()));
    meta_desc.set_weight(pango::Weight::Normal);
    meta_layout.set_font_description(Some(&meta_desc));
    let attrs = pango::AttrList::new();
    attrs.insert(pango::AttrFontFeatures::new("tnum=1"));
    meta_layout.set_attributes(Some(&attrs));
    meta_layout.set_text(detail);
    let (dw, dh) = meta_layout.pixel_size();
    let max_dx = (w - dw as f64 - 12.0).max(24.0 + lw as f64 + 8.0);
    cr.set_source_rgba(118.0 / 255.0, 124.0 / 255.0, 140.0 / 255.0, 0.92);
    cr.move_to(max_dx, ry - dh as f64 * 0.5);
    pangocairo::functions::show_layout(cr, &meta_layout);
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
