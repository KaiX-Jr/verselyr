use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    cairo, Align, Box as GtkBox, Button, ColorDialog, DrawingArea, FlowBox, GestureClick, Label,
    Orientation, Scale, ScrolledWindow, Switch,
};
use tokio::sync::mpsc;
use verselyr_core::model::{LyricPalette, PlaybackStatus, RgbColor};

use crate::lyrics_stage::draw_style_tile;
use crate::picker::{AppState, PickerCommand, PlayerBrand};
use crate::styles::{BackgroundPreset, LyricColorTheme, LyricFont, LyricStyle};
use crate::typography::{artwork_to_cairo_surface, rounded_rect};

pub struct PickerUiHandle {
    pub trigger: Button,
    pub panel: GtkBox,
    pub update: Box<dyn Fn()>,
}

pub fn create_picker_ui(
    state: Arc<Mutex<AppState>>,
    cmd_tx: mpsc::UnboundedSender<PickerCommand>,
    on_import_lrc: Rc<dyn Fn()>,
) -> PickerUiHandle {
    let pill_draw = DrawingArea::new();
    pill_draw.set_content_width(166);
    pill_draw.set_content_height(28);
    pill_draw.set_can_target(false);

    let trigger = Button::new();
    trigger.add_css_class("picker-trigger");
    trigger.set_child(Some(&pill_draw));
    trigger.set_tooltip_text(Some("Music picker, player diagnostics & sync offset"));
    trigger.update_property(&[gtk4::accessible::Property::Label("Music picker and diagnostics")]);

    {
        let st = Arc::clone(&state);
        pill_draw.set_draw_func(move |_, cr, w, h| {
            let wf = f64::from(w);
            let hf = f64::from(h);
            let (player_open, playing, fetching, count, brand_lbl, brand) = {
                let g = st.lock().unwrap();
                let open = g.checklist.player_open;
                let playing = g.playback_status == PlaybackStatus::Playing;
                let lbl = g
                    .active_bus_name
                    .as_deref()
                    .map(PlayerBrand::display_name)
                    .unwrap_or_else(|| {
                        if g.using_preview() {
                            "Demo".to_string()
                        } else {
                            "No player".to_string()
                        }
                    });
                let brand = g.active_bus_name.as_deref().map(PlayerBrand::from_bus);
                (open, playing, g.fetching_lyrics, g.players.len(), lbl, brand)
            };

            // Status dot (rose = fetching, brand color = playing, amber = paused, grey = off)
            let dot_col = if fetching {
                (0.98, 0.43, 0.56)
            } else if player_open && playing {
                match brand {
                    Some(PlayerBrand::Spotify) => (0.11, 0.73, 0.33),
                    Some(PlayerBrand::AppleMusic) => (0.98, 0.14, 0.24),
                    Some(PlayerBrand::Browser) => (0.23, 0.51, 0.96),
                    _ => (0.20, 0.84, 0.48),
                }
            } else if player_open {
                (0.96, 0.72, 0.24)
            } else {
                (0.45, 0.45, 0.50)
            };
            cr.set_source_rgba(dot_col.0, dot_col.1, dot_col.2, 0.95);
            cr.arc(10.0, hf * 0.5, 4.2, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();

            let layout = pangocairo::functions::create_layout(cr);
            let desc = gtk4::pango::FontDescription::from_string("Instrument Sans Medium 10");
            layout.set_font_description(Some(&desc));
            let text = if count > 1 {
                format!("{brand_lbl} ({count})")
            } else {
                brand_lbl
            };
            layout.set_width(((wf - 26.0) * f64::from(gtk4::pango::SCALE)) as i32);
            layout.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            layout.set_text(&text);
            let (_, th) = layout.pixel_size();
            cr.set_source_rgba(0.96, 0.96, 0.98, 0.94);
            cr.move_to(21.0, (hf - f64::from(th)) * 0.5);
            pangocairo::functions::show_layout(cr, &layout);
        });
    }

    let panel = GtkBox::new(Orientation::Vertical, 12);
    panel.add_css_class("verci-panel");
    panel.set_size_request(338, -1);

    let eyebrow = Label::new(Some("MUSIC PICKER"));
    eyebrow.add_css_class("verci-eyebrow");
    eyebrow.set_xalign(0.0);
    let title = Label::new(Some("Player & Diagnostics"));
    title.add_css_class("verci-heading");
    title.set_xalign(0.0);
    panel.append(&eyebrow);
    panel.append(&title);

    // Dynamic player picker list
    let players_box = GtkBox::new(Orientation::Vertical, 6);
    panel.append(&players_box);

    // Verci 2 4-step checklist
    let diag_card = GtkBox::new(Orientation::Vertical, 6);
    diag_card.add_css_class("diag-card");
    let chk_open = Label::new(None);
    let chk_meta = Label::new(None);
    let chk_track = Label::new(None);
    let chk_lyrics = Label::new(None);
    for l in [&chk_open, &chk_meta, &chk_track, &chk_lyrics] {
        l.set_xalign(0.0);
        l.set_wrap(true);
        l.add_css_class("verci-muted");
        diag_card.append(l);
    }
    panel.append(&diag_card);

    // Timing nudge controls (-1s, -100ms, reset readout, +100ms, +1s)
    let nudge_box = GtkBox::new(Orientation::Vertical, 6);
    let nudge_lbl = Label::new(Some("Timing offset: 0.0 s"));
    nudge_lbl.set_xalign(0.0);
    nudge_lbl.add_css_class("verci-muted");
    let nudge_row = GtkBox::new(Orientation::Horizontal, 6);
    for (lbl, cmd) in [
        ("-1s", PickerCommand::Nudge(-1_000)),
        ("-0.1s", PickerCommand::Nudge(-100)),
        ("0s", PickerCommand::ResetNudge),
        ("+0.1s", PickerCommand::Nudge(100)),
        ("+1s", PickerCommand::Nudge(1_000)),
    ] {
        let btn = Button::with_label(lbl);
        btn.add_css_class("verci-btn");
        btn.set_hexpand(true);
        let tx = cmd_tx.clone();
        btn.connect_clicked(move |_| {
            let _ = tx.send(cmd.clone());
        });
        nudge_row.append(&btn);
    }
    nudge_box.append(&nudge_lbl);
    nudge_box.append(&nudge_row);
    panel.append(&nudge_box);

    // Explicit lyrics toggle
    let uncens_row = GtkBox::new(Orientation::Horizontal, 10);
    let uncens_lbl = Label::new(Some("Uncensored lyrics"));
    uncens_lbl.set_xalign(0.0);
    uncens_lbl.set_hexpand(true);
    let uncens_sw = Switch::new();
    uncens_sw.set_active(state.lock().unwrap().prefer_uncensored);
    {
        let tx = cmd_tx.clone();
        uncens_sw.connect_state_set(move |_, active| {
            let _ = tx.send(PickerCommand::SetUncensored(active));
            glib::Propagation::Proceed
        });
    }
    uncens_row.append(&uncens_lbl);
    uncens_row.append(&uncens_sw);
    panel.append(&uncens_row);

    // Action row
    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let refresh_btn = Button::with_label("Refresh");
    refresh_btn.add_css_class("verci-btn");
    {
        let tx = cmd_tx.clone();
        refresh_btn.connect_clicked(move |_| {
            let _ = tx.send(PickerCommand::ForceRefresh);
        });
    }
    let import_btn = Button::with_label("Load .lrc…");
    import_btn.add_css_class("verci-btn");
    {
        let cb = Rc::clone(&on_import_lrc);
        import_btn.connect_clicked(move |_| cb());
    }
    let online_btn = Button::with_label("Use online");
    online_btn.add_css_class("verci-btn");
    online_btn.set_visible(false);
    {
        let tx = cmd_tx.clone();
        online_btn.connect_clicked(move |_| {
            let _ = tx.send(PickerCommand::UseOnlineLyrics);
        });
    }
    actions.append(&refresh_btn);
    actions.append(&import_btn);
    actions.append(&online_btn);
    panel.append(&actions);

    let prev_players: Rc<RefCell<(Vec<String>, Option<String>, Option<String>)>> =
        Rc::new(RefCell::new((Vec::new(), None, None)));
    let prev_pill: Rc<RefCell<(bool, bool, bool, usize, Option<String>, bool)>> =
        Rc::new(RefCell::new((false, false, false, 0, None, false)));
    let prev_diag: Rc<RefCell<(bool, Option<String>, bool, Option<String>, String, i64, bool)>> =
        Rc::new(RefCell::new((false, None, false, None, String::new(), 0, false)));

    let update = {
        let st = Arc::clone(&state);
        let tx = cmd_tx;
        let pill = pill_draw.downgrade();
        let p_box = players_box.clone();
        let prev_p = Rc::clone(&prev_players);
        let prev_pill = Rc::clone(&prev_pill);
        let prev_diag = Rc::clone(&prev_diag);
        let chk_open = chk_open.clone();
        let chk_meta = chk_meta.clone();
        let chk_track = chk_track.clone();
        let chk_lyrics = chk_lyrics.clone();
        let nudge_lbl = nudge_lbl.clone();
        let online_btn = online_btn.clone();

        Box::new(move || {
            let (players, pref, active_bus, chk, nudge_ms, imported, playing, fetching, use_demo) = {
                let g = st.lock().unwrap();
                (
                    g.players.clone(),
                    g.preferred_player.clone(),
                    g.active_bus_name.clone(),
                    g.checklist.clone(),
                    g.active_nudge_ms(),
                    g.lyrics_imported,
                    g.playback_status == PlaybackStatus::Playing,
                    g.fetching_lyrics,
                    g.using_preview(),
                )
            };

            let pill_sig = (
                chk.player_open,
                playing,
                fetching,
                players.len(),
                active_bus.clone(),
                use_demo,
            );
            if *prev_pill.borrow() != pill_sig {
                *prev_pill.borrow_mut() = pill_sig;
                if let Some(p) = pill.upgrade() {
                    p.queue_draw();
                }
            }

            let sig = (players.clone(), pref.clone(), active_bus.clone());
            if *prev_p.borrow() != sig {
                *prev_p.borrow_mut() = sig;
                while let Some(child) = p_box.first_child() {
                    p_box.remove(&child);
                }

                let auto_btn = Button::with_label("Automatic (Spotify priority)");
                auto_btn.add_css_class("option-row");
                if pref.is_none() {
                    auto_btn.add_css_class("is-selected");
                }
                let tx_a = tx.clone();
                auto_btn.connect_clicked(move |_| {
                    let _ = tx_a.send(PickerCommand::SelectPlayer(None));
                });
                p_box.append(&auto_btn);

                for bus in &players {
                    let is_active = active_bus.as_deref() == Some(bus.as_str());
                    let tag = if is_active { " · Live" } else { "" };
                    let badge = match PlayerBrand::from_bus(bus) {
                        PlayerBrand::Spotify => "●",
                        PlayerBrand::AppleMusic => "♫",
                        PlayerBrand::Browser => "◎",
                        PlayerBrand::MediaPlayer => "•",
                    };
                    let b = Button::with_label(&format!("{badge}  {}{tag}", PlayerBrand::display_name(bus)));
                    b.add_css_class("option-row");
                    if pref.as_deref() == Some(bus.as_str()) {
                        b.add_css_class("is-selected");
                    }
                    let bus_c = bus.clone();
                    let tx_b = tx.clone();
                    b.connect_clicked(move |_| {
                        let _ = tx_b.send(PickerCommand::SelectPlayer(Some(bus_c.clone())));
                    });
                    p_box.append(&b);
                }
            }

            let diag_sig = (
                chk.player_open,
                chk.player_name.clone(),
                chk.metadata_readable,
                chk.track_summary.clone(),
                chk.lyrics_status.clone(),
                nudge_ms,
                imported,
            );
            if *prev_diag.borrow() == diag_sig {
                return;
            }
            *prev_diag.borrow_mut() = diag_sig;

            let open_txt = if chk.player_open {
                format!("✓  {} is open", chk.player_name.as_deref().unwrap_or("Player"))
            } else {
                "○  Open Spotify, Apple Music, or browser player".to_string()
            };
            let meta_txt = if chk.metadata_readable {
                "✓  Reading live playback state".to_string()
            } else {
                "○  Waiting for track metadata".to_string()
            };
            let trk_txt = match &chk.track_summary {
                Some(s) => format!("✓  {s}"),
                None => "○  No song playing".to_string(),
            };
            let lyr_txt = format!(
                "{}  {}",
                if chk.lyrics_status.contains("word") || chk.lyrics_status.contains("line") || chk.lyrics_status.contains("Loaded") {
                    "✓"
                } else {
                    "•"
                },
                chk.lyrics_status
            );

            if chk_open.label() != open_txt {
                chk_open.set_label(&open_txt);
            }
            if chk_meta.label() != meta_txt {
                chk_meta.set_label(&meta_txt);
            }
            if chk_track.label() != trk_txt {
                chk_track.set_label(&trk_txt);
            }
            if chk_lyrics.label() != lyr_txt {
                chk_lyrics.set_label(&lyr_txt);
            }

            let n_txt = if nudge_ms == 0 {
                "Timing offset: 0.0 s (on beat)".to_string()
            } else {
                format!("Timing offset: {:+.1} s", nudge_ms as f64 / 1000.0)
            };
            if nudge_lbl.label() != n_txt {
                nudge_lbl.set_label(&n_txt);
            }
            online_btn.set_visible(imported);
        })
    };

    PickerUiHandle {
        trigger,
        panel,
        update,
    }
}

pub struct StyleDrawerHandle {
    pub drawer: GtkBox,
    pub caption: GtkBox,
    pub prev_btn: Button,
    pub next_btn: Button,
    pub sync_state: Rc<dyn Fn(LyricStyle, bool, bool)>,
}

pub fn create_style_drawer(
    state: Arc<Mutex<AppState>>,
    on_browse: impl Fn(LyricStyle) + 'static,
    on_finish: impl Fn(Option<LyricStyle>) -> (LyricStyle, bool) + 'static,
) -> StyleDrawerHandle {
    let caption = GtkBox::new(Orientation::Vertical, 6);
    caption.add_css_class("verci-panel");

    let family = Label::new(None);
    family.add_css_class("verci-eyebrow");
    family.set_xalign(0.0);
    let title = Label::new(None);
    title.add_css_class("verci-heading");
    title.set_xalign(0.0);
    let desc = Label::new(None);
    desc.add_css_class("verci-muted");
    desc.set_xalign(0.0);
    desc.set_wrap(true);
    caption.append(&family);
    caption.append(&title);
    caption.append(&desc);

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    actions.set_margin_top(4);
    let select_btn = Button::with_label("Select");
    select_btn.add_css_class("verci-btn");
    select_btn.add_css_class("is-primary");

    let pin_btn = Button::with_label("Pin");
    pin_btn.add_css_class("verci-btn");

    let cycle_btn = Button::with_label("Reel Auto-Cycle");
    cycle_btn.add_css_class("verci-btn");

    let pin_cycle_btn = Button::with_label("Pinned Pool");
    pin_cycle_btn.add_css_class("verci-btn");
    pin_cycle_btn.set_tooltip_text(Some("When Auto-Cycle is on, cycle only your pinned styles"));

    let back_btn = Button::with_label("Back to live");
    back_btn.add_css_class("verci-btn");

    actions.append(&select_btn);
    actions.append(&pin_btn);
    actions.append(&cycle_btn);
    actions.append(&pin_cycle_btn);
    actions.append(&back_btn);
    caption.append(&actions);

    let dots_box = GtkBox::new(Orientation::Horizontal, 4);
    dots_box.set_halign(Align::Center);
    dots_box.set_margin_top(4);
    caption.append(&dots_box);

    let drawer = GtkBox::new(Orientation::Vertical, 10);
    drawer.add_css_class("style-drawer");

    let hdr_row = GtkBox::new(Orientation::Horizontal, 12);
    let hdr_lbl = Label::new(Some("All styles"));
    hdr_lbl.add_css_class("verci-heading");
    hdr_lbl.set_hexpand(true);
    hdr_lbl.set_xalign(0.0);
    let hint_lbl = Label::new(Some("Pink outline = pinned · Auto-Cycle switches Needle templates (or Pinned Pool) per phrase"));
    hint_lbl.add_css_class("verci-dim");
    hdr_row.append(&hdr_lbl);
    hdr_row.append(&hint_lbl);
    drawer.append(&hdr_row);

    let scroller = ScrolledWindow::new();
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroller.set_min_content_height(140);
    scroller.set_max_content_height(265);

    let flow = FlowBox::new();
    flow.set_homogeneous(true);
    flow.set_selection_mode(gtk4::SelectionMode::None);
    flow.set_min_children_per_line(3);
    flow.set_max_children_per_line(5);
    flow.set_column_spacing(10);
    flow.set_row_spacing(10);
    scroller.set_child(Some(&flow));
    drawer.append(&scroller);

    let shown = Rc::new(Cell::new(state.lock().unwrap().style));
    let previewing = Rc::new(Cell::new(false));
    let cards: Rc<RefCell<Vec<(LyricStyle, Button)>>> = Rc::new(RefCell::new(Vec::new()));
    let dots: Rc<RefCell<Vec<(LyricStyle, Button)>>> = Rc::new(RefCell::new(Vec::new()));

    let font_init = state.lock().unwrap().font;
    for style in LyricStyle::ALL {
        let card = Button::new();
        card.add_css_class("style-tile");
        card.set_tooltip_text(Some(style.description()));

        let vbox = GtkBox::new(Orientation::Vertical, 6);
        let thumb = DrawingArea::new();
        thumb.set_content_width(136);
        thumb.set_content_height(76);
        thumb.set_draw_func(move |_, cr, w, h| {
            draw_style_tile(cr, f64::from(w), f64::from(h), style, font_init);
        });
        let name = Label::new(Some(style.name()));
        name.set_xalign(0.0);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        name.add_css_class("verci-muted");
        name.set_margin_start(4);
        name.set_margin_end(4);
        vbox.append(&thumb);
        vbox.append(&name);
        card.set_child(Some(&vbox));
        flow.insert(&card, -1);
        cards.borrow_mut().push((style, card));

        let dot = Button::new();
        dot.add_css_class("style-dot");
        dot.set_child(Some(&GtkBox::new(Orientation::Horizontal, 0)));
        dot.set_tooltip_text(Some(style.name()));
        dots_box.append(&dot);
        dots.borrow_mut().push((style, dot));
    }

    let prev_btn = Button::from_icon_name("go-previous-symbolic");
    prev_btn.add_css_class("style-nav-arrow");
    prev_btn.set_halign(Align::Start);
    prev_btn.set_valign(Align::Center);
    prev_btn.set_margin_start(18);

    let next_btn = Button::from_icon_name("go-next-symbolic");
    next_btn.add_css_class("style-nav-arrow");
    next_btn.set_halign(Align::End);
    next_btn.set_valign(Align::Center);
    next_btn.set_margin_end(18);

    let sync_ui: Rc<dyn Fn(LyricStyle, bool, bool)> = {
        let shown = Rc::clone(&shown);
        let previewing = Rc::clone(&previewing);
        let st = Arc::clone(&state);
        let cards = Rc::clone(&cards);
        let dots = Rc::clone(&dots);
        let family = family.clone();
        let title = title.clone();
        let desc = desc.clone();
        let select_btn = select_btn.clone();
        let pin_btn = pin_btn.clone();
        let cycle_btn = cycle_btn.clone();
        let pin_cycle_btn = pin_cycle_btn.clone();
        let back_btn = back_btn.clone();

        Rc::new(move |style: LyricStyle, is_preview: bool, auto_cycle: bool| {
            shown.set(style);
            previewing.set(is_preview);
            family.set_label(&style.family().to_uppercase());
            title.set_label(style.name());
            desc.set_label(style.description());

            let (pinned, pinned_list, pinned_only) = {
                let g = st.lock().unwrap();
                (g.is_pinned(style), g.pinned_styles.clone(), g.shuffle_pinned_only)
            };

            select_btn.set_label(if is_preview { "Select style" } else { "✓ Selected" });
            select_btn.set_sensitive(is_preview);
            pin_btn.set_label(if pinned { "Pinned ★" } else { "Pin ☆" });
            if pinned {
                pin_btn.add_css_class("is-accent");
            } else {
                pin_btn.remove_css_class("is-accent");
            }

            if auto_cycle {
                cycle_btn.add_css_class("is-accent");
                cycle_btn.set_label("Reel Cycle: ON");
            } else {
                cycle_btn.remove_css_class("is-accent");
                cycle_btn.set_label("Reel Auto-Cycle");
            }
            if pinned_only {
                pin_cycle_btn.add_css_class("is-accent");
                pin_cycle_btn.set_label("Cycle: Pinned");
            } else {
                pin_cycle_btn.remove_css_class("is-accent");
                pin_cycle_btn.set_label("Pinned Pool");
            }
            back_btn.set_visible(is_preview);

            for (s, btn) in cards.borrow().iter() {
                if *s == style {
                    btn.add_css_class("is-selected");
                } else {
                    btn.remove_css_class("is-selected");
                }
                if pinned_list.contains(s) {
                    btn.add_css_class("is-pinned");
                } else {
                    btn.remove_css_class("is-pinned");
                }
            }
            for (s, dot) in dots.borrow().iter() {
                if *s == style {
                    dot.add_css_class("is-selected");
                } else {
                    dot.remove_css_class("is-selected");
                }
            }
        })
    };

    let on_browse = Rc::new(on_browse);
    let on_finish = Rc::new(on_finish);

    for &(style, ref card) in cards.borrow().iter() {
        let cb = Rc::clone(&on_browse);
        let sync = Rc::clone(&sync_ui);
        let st = Arc::clone(&state);
        card.connect_clicked(move |_| {
            cb(style);
            let cycle = st.lock().unwrap().intra_song_switch;
            sync(style, true, cycle);
        });
    }
    for &(style, ref dot) in dots.borrow().iter() {
        let cb = Rc::clone(&on_browse);
        let sync = Rc::clone(&sync_ui);
        let st = Arc::clone(&state);
        dot.connect_clicked(move |_| {
            cb(style);
            let cycle = st.lock().unwrap().intra_song_switch;
            sync(style, true, cycle);
        });
    }

    {
        let shown = Rc::clone(&shown);
        let cb = Rc::clone(&on_browse);
        let sync = Rc::clone(&sync_ui);
        let st = Arc::clone(&state);
        prev_btn.connect_clicked(move |_| {
            let cur = shown.get();
            let pos = LyricStyle::ALL.iter().position(|s| *s == cur).unwrap_or(0);
            let next = LyricStyle::ALL[(pos + LyricStyle::ALL.len() - 1) % LyricStyle::ALL.len()];
            cb(next);
            let cycle = st.lock().unwrap().intra_song_switch;
            sync(next, true, cycle);
        });
    }
    {
        let shown = Rc::clone(&shown);
        let cb = Rc::clone(&on_browse);
        let sync = Rc::clone(&sync_ui);
        let st = Arc::clone(&state);
        next_btn.connect_clicked(move |_| {
            let cur = shown.get();
            let pos = LyricStyle::ALL.iter().position(|s| *s == cur).unwrap_or(0);
            let next = LyricStyle::ALL[(pos + 1) % LyricStyle::ALL.len()];
            cb(next);
            let cycle = st.lock().unwrap().intra_song_switch;
            sync(next, true, cycle);
        });
    }

    {
        let shown = Rc::clone(&shown);
        let fin = Rc::clone(&on_finish);
        let sync = Rc::clone(&sync_ui);
        select_btn.connect_clicked(move |_| {
            let (s, cycle) = fin(Some(shown.get()));
            sync(s, false, cycle);
        });
    }
    {
        let shown = Rc::clone(&shown);
        let previewing = Rc::clone(&previewing);
        let st = Arc::clone(&state);
        let sync = Rc::clone(&sync_ui);
        pin_btn.connect_clicked(move |_| {
            let s = shown.get();
            let cycle = {
                let mut g = st.lock().unwrap();
                g.toggle_pin(s);
                g.intra_song_switch
            };
            sync(s, previewing.get(), cycle);
        });
    }
    {
        let shown = Rc::clone(&shown);
        let previewing = Rc::clone(&previewing);
        let st = Arc::clone(&state);
        let sync = Rc::clone(&sync_ui);
        cycle_btn.connect_clicked(move |_| {
            let cycle = {
                let mut g = st.lock().unwrap();
                g.intra_song_switch = !g.intra_song_switch;
                g.save_preferences();
                g.intra_song_switch
            };
            sync(shown.get(), previewing.get(), cycle);
        });
    }
    {
        let shown = Rc::clone(&shown);
        let previewing = Rc::clone(&previewing);
        let st = Arc::clone(&state);
        let sync = Rc::clone(&sync_ui);
        pin_cycle_btn.connect_clicked(move |_| {
            let cycle = {
                let mut g = st.lock().unwrap();
                g.shuffle_pinned_only = !g.shuffle_pinned_only;
                if g.shuffle_pinned_only {
                    g.intra_song_switch = true;
                }
                g.save_preferences();
                g.intra_song_switch
            };
            sync(shown.get(), previewing.get(), cycle);
        });
    }
    {
        let fin = Rc::clone(&on_finish);
        let sync = Rc::clone(&sync_ui);
        back_btn.connect_clicked(move |_| {
            let (s, cycle) = fin(None);
            sync(s, false, cycle);
        });
    }

    StyleDrawerHandle {
        drawer,
        caption,
        prev_btn,
        next_btn,
        sync_state: sync_ui,
    }
}

pub struct StandbyWidgets {
    pub root: GtkBox,
    pub date_lbl: Label,
    pub clock_lbl: Label,
    pub art_area: DrawingArea,
    pub title_lbl: Label,
    pub artist_lbl: Label,
    pub scrubber: DrawingArea,
    pub play_btn: Button,
}

pub fn create_standby_stage(
    state: Arc<Mutex<AppState>>,
    cmd_tx: mpsc::UnboundedSender<PickerCommand>,
) -> StandbyWidgets {
    let root = GtkBox::new(Orientation::Vertical, 18);
    root.set_halign(Align::Center);
    root.set_valign(Align::Center);
    root.set_visible(false);

    let clock_box = GtkBox::new(Orientation::Vertical, 2);
    clock_box.set_halign(Align::Center);
    let date_lbl = Label::new(Some(""));
    date_lbl.add_css_class("standby-date");
    let clock_lbl = Label::new(Some(""));
    clock_lbl.add_css_class("standby-clock");
    clock_box.append(&date_lbl);
    clock_box.append(&clock_lbl);

    let art_area = DrawingArea::new();
    art_area.set_content_width(210);
    art_area.set_content_height(210);
    art_area.set_halign(Align::Center);
    {
        let st = Arc::clone(&state);
        let mut cached_ver = u64::MAX;
        let mut cached_surf: Option<cairo::ImageSurface> = None;
        let drawer = RefCell::new(move |cr: &cairo::Context, w: f64, h: f64| {
            let (ver, art, accent) = {
                let g = st.lock().unwrap();
                let use_demo = g.using_preview();
                let pal = g.effective_palette(use_demo);
                (
                    if use_demo { 0 } else { g.artwork_version },
                    g.artwork.as_ref().filter(|_| !use_demo).cloned(),
                    pal.highlight,
                )
            };
            if ver != cached_ver {
                cached_ver = ver;
                cached_surf = art.as_deref().and_then(artwork_to_cairo_surface);
            }

            rounded_rect(cr, 0.0, 0.0, w, h, 22.0);
            cr.clip();
            if let Some(ref surf) = cached_surf {
                let sc = (w / f64::from(surf.width().max(1))).max(h / f64::from(surf.height().max(1)));
                let _ = cr.save();
                cr.translate(
                    (w - f64::from(surf.width()) * sc) * 0.5,
                    (h - f64::from(surf.height()) * sc) * 0.5,
                );
                cr.scale(sc, sc);
                let _ = cr.set_source_surface(surf, 0.0, 0.0);
                let _ = cr.paint();
                let _ = cr.restore();
            } else {
                cr.set_source_rgb(20.0 / 255.0, 20.0 / 255.0, 25.0 / 255.0);
                let _ = cr.paint();
                cr.set_source_rgba(
                    f64::from(accent.r) / 255.0,
                    f64::from(accent.g) / 255.0,
                    f64::from(accent.b) / 255.0,
                    0.85,
                );
                cr.arc(w * 0.5, h * 0.5, 28.0, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
                cr.set_source_rgb(12.0 / 255.0, 12.0 / 255.0, 16.0 / 255.0);
                cr.arc(w * 0.5, h * 0.5, 7.5, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            }
            // Subtle inner glass hairline border
            rounded_rect(cr, 0.5, 0.5, w - 1.0, h - 1.0, 22.0);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16);
            cr.set_line_width(1.0);
            let _ = cr.stroke();
        });
        art_area.set_draw_func(move |_, cr, w, h| drawer.borrow_mut()(cr, f64::from(w), f64::from(h)));
    }

    let card = GtkBox::new(Orientation::Vertical, 10);
    card.add_css_class("standby-glass");
    card.set_halign(Align::Center);

    let top_row = GtkBox::new(Orientation::Horizontal, 14);
    let meta = GtkBox::new(Orientation::Vertical, 2);
    meta.set_hexpand(true);
    meta.set_valign(Align::Center);
    let title_lbl = Label::new(Some("Paused"));
    title_lbl.add_css_class("standby-title");
    title_lbl.set_xalign(0.0);
    title_lbl.set_max_width_chars(24);
    title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let artist_lbl = Label::new(Some(""));
    artist_lbl.add_css_class("standby-artist");
    artist_lbl.set_xalign(0.0);
    artist_lbl.set_max_width_chars(24);
    artist_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    meta.append(&title_lbl);
    meta.append(&artist_lbl);

    let controls = GtkBox::new(Orientation::Horizontal, 2);
    controls.set_valign(Align::Center);
    let prev_btn = Button::from_icon_name("media-skip-backward-symbolic");
    let play_btn = Button::from_icon_name("media-playback-start-symbolic");
    let next_btn = Button::from_icon_name("media-skip-forward-symbolic");
    for (btn, tip, make_cmd) in [
        (&prev_btn, "Previous", (|| PickerCommand::Previous) as fn() -> PickerCommand),
        (&play_btn, "Play / Pause", (|| PickerCommand::PlayPause) as fn() -> PickerCommand),
        (&next_btn, "Next", (|| PickerCommand::Next) as fn() -> PickerCommand),
    ] {
        btn.add_css_class("flat");
        btn.set_tooltip_text(Some(tip));
        let tx = cmd_tx.clone();
        btn.connect_clicked(move |_| {
            let _ = tx.send(make_cmd());
        });
        controls.append(btn);
    }
    top_row.append(&meta);
    top_row.append(&controls);

    // Thin scrubbable progress bar (Reel 1 control pill detail)
    let scrubber = DrawingArea::new();
    scrubber.set_content_height(14);
    scrubber.set_hexpand(true);
    {
        let st = Arc::clone(&state);
        scrubber.set_draw_func(move |_, cr, w, h| {
            let wf = f64::from(w);
            let hf = f64::from(h);
            let now = std::time::Instant::now();
            let (frac, accent) = {
                let mut g = st.lock().unwrap();
                let use_demo = g.using_preview();
                let dur = g.active_duration_ms(use_demo).max(1) as f64;
                let pos = if use_demo {
                    g.tick_preview(now)
                } else {
                    g.live_clock.raw_position_ms(now)
                } as f64;
                ((pos / dur).clamp(0.0, 1.0), g.effective_palette(use_demo).highlight)
            };
            let track_y = hf * 0.5 - 1.5;
            rounded_rect(cr, 0.0, track_y, wf, 3.0, 1.5);
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.16);
            let _ = cr.fill();
            let fill_w = (wf * frac).max(3.0);
            rounded_rect(cr, 0.0, track_y, fill_w, 3.0, 1.5);
            cr.set_source_rgba(
                f64::from(accent.r) / 255.0,
                f64::from(accent.g) / 255.0,
                f64::from(accent.b) / 255.0,
                0.92,
            );
            let _ = cr.fill();
        });
    }
    {
        let st = Arc::clone(&state);
        let tx = cmd_tx;
        let sc = scrubber.clone();
        let click = GestureClick::new();
        click.connect_pressed(move |_, _, x, _| {
            let wf = f64::from(sc.width().max(1));
            let frac = (x / wf).clamp(0.0, 1.0);
            let dur = {
                let g = st.lock().unwrap();
                g.active_duration_ms(g.using_preview())
            };
            if dur > 0 {
                let _ = tx.send(PickerCommand::SeekTo((dur as f64 * frac).round() as u64));
            }
        });
        scrubber.add_controller(click);
    }

    card.append(&top_row);
    card.append(&scrubber);

    root.append(&clock_box);
    root.append(&art_area);
    root.append(&card);

    StandbyWidgets {
        root,
        date_lbl,
        clock_lbl,
        art_area,
        title_lbl,
        artist_lbl,
        scrubber,
        play_btn,
    }
}

pub fn build_customization_panels(
    state: Arc<Mutex<AppState>>,
    window: &gtk4::ApplicationWindow,
) -> (GtkBox, GtkBox, GtkBox, GtkBox, Rc<dyn Fn()>, Button) {
    let init = {
        let g = state.lock().unwrap();
        (
            g.text_scale,
            g.font,
            g.background,
            g.color_theme,
            g.auto_sync_colors,
            g.custom_palette,
            g.standby_mode,
            g.anchored_clock,
            g.edge_aura,
            g.radial_streaks,
            g.minimal_hud,
            g.audio_reactive,
            g.keep_awake,
            g.reduced_motion,
            g.demo_mode,
            g.word_bloom,
        )
    };

    // 1. SIZE POPOVER
    let size_panel = GtkBox::new(Orientation::Vertical, 10);
    size_panel.add_css_class("verci-panel");
    size_panel.set_size_request(260, -1);
    let size_eyebrow = Label::new(Some("SIZE"));
    size_eyebrow.add_css_class("verci-eyebrow");
    size_eyebrow.set_xalign(0.0);
    let size_val_lbl = Label::new(Some(&format!("{}%", (init.0 * 100.0).round() as i32)));
    size_val_lbl.add_css_class("verci-heading");
    size_val_lbl.set_xalign(0.0);
    let size_scale = Scale::with_range(Orientation::Horizontal, 0.7, 1.8, 0.05);
    size_scale.set_value(init.0);
    let size_reset = Button::with_label("Reset size");
    size_reset.add_css_class("verci-btn");
    {
        let st = Arc::clone(&state);
        let lbl = size_val_lbl.clone();
        size_scale.connect_value_changed(move |sc| {
            let v = sc.value();
            lbl.set_label(&format!("{}%", (v * 100.0).round() as i32));
            let mut g = st.lock().unwrap();
            g.text_scale = v;
            g.save_preferences();
        });
    }
    {
        let sc = size_scale.clone();
        size_reset.connect_clicked(move |_| sc.set_value(1.0));
    }
    size_panel.append(&size_eyebrow);
    size_panel.append(&size_val_lbl);
    size_panel.append(&size_scale);
    size_panel.append(&size_reset);

    // 2. FONT POPOVER (Verci 7 typefaces)
    let font_panel = GtkBox::new(Orientation::Vertical, 8);
    font_panel.add_css_class("verci-panel");
    font_panel.set_size_request(260, -1);
    let font_eyebrow = Label::new(Some("TYPEFACE"));
    font_eyebrow.add_css_class("verci-eyebrow");
    font_eyebrow.set_xalign(0.0);
    font_panel.append(&font_eyebrow);
    let mut font_rows = Vec::new();
    for f in LyricFont::ALL {
        let btn = Button::new();
        btn.add_css_class("option-row");
        let row_box = GtkBox::new(Orientation::Vertical, 2);
        let l1 = Label::new(Some(f.label()));
        l1.set_xalign(0.0);
        let l2 = Label::new(Some(f.subtitle()));
        l2.add_css_class("verci-dim");
        l2.set_xalign(0.0);
        row_box.append(&l1);
        row_box.append(&l2);
        btn.set_child(Some(&row_box));
        if f == init.1 {
            btn.add_css_class("is-selected");
        }
        font_panel.append(&btn);
        font_rows.push((f, btn));
    }
    for (f, btn) in &font_rows {
        let f = *f;
        let st = Arc::clone(&state);
        let all_btns = font_rows.clone();
        btn.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.font = f;
                g.save_preferences();
            }
            for (rf, rb) in &all_btns {
                if *rf == f {
                    rb.add_css_class("is-selected");
                } else {
                    rb.remove_css_class("is-selected");
                }
            }
        });
    }

    // 3. SCREEN & STAGE POPOVER (Standby clock, Edge Aura, Radial streaks, Background, Minimal HUD, Awake, Demo)
    let screen_panel = GtkBox::new(Orientation::Vertical, 10);
    screen_panel.add_css_class("verci-panel");
    screen_panel.set_size_request(310, -1);
    let scr_eyebrow = Label::new(Some("SCREEN & AMBITION"));
    scr_eyebrow.add_css_class("verci-eyebrow");
    scr_eyebrow.set_xalign(0.0);
    screen_panel.append(&scr_eyebrow);

    let add_switch = |parent: &GtkBox, title: &str, active: bool, on_toggle: Box<dyn Fn(bool)>| -> Switch {
        let row = GtkBox::new(Orientation::Horizontal, 10);
        let lbl = Label::new(Some(title));
        lbl.set_xalign(0.0);
        lbl.set_hexpand(true);
        let sw = Switch::new();
        sw.set_active(active);
        sw.connect_state_set(move |_, v| {
            on_toggle(v);
            glib::Propagation::Proceed
        });
        row.append(&lbl);
        row.append(&sw);
        parent.append(&row);
        sw
    };

    let _sw_standby = add_switch(&screen_panel, "Standby lock-screen (Reel 1)", init.6, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.standby_mode = v;
            g.save_preferences();
        })
    });
    let _sw_clock = add_switch(&screen_panel, "Anchored serif clock", init.7, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.anchored_clock = v;
            g.save_preferences();
        })
    });
    let _sw_aura = add_switch(&screen_panel, "Screen-edge aura glow", init.8, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.edge_aura = v;
            g.save_preferences();
        })
    });
    let _sw_streaks = add_switch(&screen_panel, "Radial depth streaks", init.9, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.radial_streaks = v;
            g.save_preferences();
        })
    });
    let _sw_bloom = add_switch(&screen_panel, "Kinetic word bloom", init.15, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.word_bloom = v;
            g.save_preferences();
        })
    });
    let sw_minimal = add_switch(&screen_panel, "Minimal corner HUD", init.10, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.minimal_hud = v;
            g.save_preferences();
        })
    });
    let _sw_audio = add_switch(&screen_panel, "Audio-reactive ambience", init.11, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.audio_reactive = v;
            g.save_preferences();
        })
    });
    let _sw_awake = add_switch(&screen_panel, "Keep screen awake", init.12, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.keep_awake = v;
            g.save_preferences();
        })
    });
    let _sw_motion = add_switch(&screen_panel, "Reduce motion", init.13, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.reduced_motion = v;
            g.save_preferences();
        })
    });
    let sw_demo = add_switch(&screen_panel, "Demo preview track", init.14, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.demo_mode = v;
            g.save_preferences();
        })
    });

    let bg_hdr = Label::new(Some("BACKGROUND"));
    bg_hdr.add_css_class("verci-eyebrow");
    bg_hdr.set_xalign(0.0);
    bg_hdr.set_margin_top(4);
    screen_panel.append(&bg_hdr);
    let mut bg_rows = Vec::new();
    for bg in BackgroundPreset::ALL {
        let btn = Button::with_label(bg.label());
        btn.add_css_class("option-row");
        if bg == init.2 {
            btn.add_css_class("is-selected");
        }
        screen_panel.append(&btn);
        bg_rows.push((bg, btn));
    }
    for (bg, btn) in &bg_rows {
        let bg = *bg;
        let st = Arc::clone(&state);
        let all_b = bg_rows.clone();
        btn.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.background = bg;
                g.save_preferences();
            }
            for (rb, rbtn) in &all_b {
                if *rb == bg {
                    rbtn.add_css_class("is-selected");
                } else {
                    rbtn.remove_css_class("is-selected");
                }
            }
        });
    }

    let setup_check_btn = Button::with_label("Run setup check…");
    setup_check_btn.add_css_class("verci-btn");
    setup_check_btn.set_margin_top(6);
    screen_panel.append(&setup_check_btn);

    // 4. AESTHETICS POPOVER (Verci Match album cover + 3 color pickers + Reset)
    let aes_panel = GtkBox::new(Orientation::Vertical, 10);
    aes_panel.add_css_class("verci-panel");
    aes_panel.set_size_request(290, -1);
    let aes_eyebrow = Label::new(Some("AESTHETICS"));
    aes_eyebrow.add_css_class("verci-eyebrow");
    aes_eyebrow.set_xalign(0.0);
    aes_panel.append(&aes_eyebrow);

    let sync_sw = add_switch(&aes_panel, "Match the album cover", init.4, {
        let st = Arc::clone(&state);
        Box::new(move |v| {
            let mut g = st.lock().unwrap();
            g.auto_sync_colors = v;
            if v {
                g.color_theme = LyricColorTheme::AlbumMatch;
            }
            g.save_preferences();
        })
    });

    let mut theme_rows = Vec::new();
    for th in LyricColorTheme::PRESETS {
        let btn = Button::with_label(th.label());
        btn.add_css_class("option-row");
        if th == init.3 {
            btn.add_css_class("is-selected");
        }
        aes_panel.append(&btn);
        theme_rows.push((th, btn));
    }
    for (th, btn) in &theme_rows {
        let th = *th;
        let st = Arc::clone(&state);
        let all_t = theme_rows.clone();
        let sw = sync_sw.clone();
        btn.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.color_theme = th;
                g.auto_sync_colors = th == LyricColorTheme::AlbumMatch;
                g.save_preferences();
            }
            sw.set_active(th == LyricColorTheme::AlbumMatch);
            for (rt, rbtn) in &all_t {
                if *rt == th {
                    rbtn.add_css_class("is-selected");
                } else {
                    rbtn.remove_css_class("is-selected");
                }
            }
        });
    }

    let dlg = ColorDialog::new();
    let defaults = LyricPalette::default();
    let color_fields: [(&str, RgbColor, fn(&mut LyricPalette) -> &mut RgbColor); 3] = [
        ("Lyric text", init.5.text, |p| &mut p.text),
        ("Highlight", init.5.highlight, |p| &mut p.highlight),
        ("Secondary text", init.5.secondary, |p| &mut p.secondary),
    ];
    let mut color_dots = Vec::new();
    for (lbl_txt, col_init, setter) in color_fields {
        let row = GtkBox::new(Orientation::Horizontal, 10);
        let lbl = Label::new(Some(lbl_txt));
        lbl.set_xalign(0.0);
        lbl.set_hexpand(true);
        let swatch = DrawingArea::new();
        swatch.set_content_width(24);
        swatch.set_content_height(24);
        let col_cell = Rc::new(Cell::new(col_init));
        {
            let c = Rc::clone(&col_cell);
            swatch.set_draw_func(move |_, cr, w, h| {
                let col = c.get();
                cr.arc(f64::from(w) * 0.5, f64::from(h) * 0.5, 10.0, 0.0, std::f64::consts::TAU);
                cr.set_source_rgb(f64::from(col.r) / 255.0, f64::from(col.g) / 255.0, f64::from(col.b) / 255.0);
                let _ = cr.fill_preserve();
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.35);
                cr.set_line_width(1.2);
                let _ = cr.stroke();
            });
        }
        let pick_btn = Button::new();
        pick_btn.add_css_class("flat");
        pick_btn.set_child(Some(&swatch));
        {
            let st = Arc::clone(&state);
            let win = window.clone();
            let dlg = dlg.clone();
            let sw_sync = sync_sw.clone();
            let cc = Rc::clone(&col_cell);
            let sw_draw = swatch.clone();
            let all_t = theme_rows.clone();
            pick_btn.connect_clicked(move |_| {
                let cur = cc.get();
                let rgba = gtk4::gdk::RGBA::new(
                    f32::from(cur.r) / 255.0,
                    f32::from(cur.g) / 255.0,
                    f32::from(cur.b) / 255.0,
                    1.0,
                );
                let st2 = Arc::clone(&st);
                let sw_sync2 = sw_sync.clone();
                let cc2 = Rc::clone(&cc);
                let sw_draw2 = sw_draw.clone();
                let all_t2 = all_t.clone();
                dlg.choose_rgba(Some(&win), Some(&rgba), None::<&gtk4::gio::Cancellable>, move |res| {
                    if let Ok(chosen) = res {
                        let rgb = RgbColor::new(
                            (chosen.red() * 255.0).round() as u8,
                            (chosen.green() * 255.0).round() as u8,
                            (chosen.blue() * 255.0).round() as u8,
                        );
                        cc2.set(rgb);
                        sw_draw2.queue_draw();
                        sw_sync2.set_active(false);
                        for (_, b) in &all_t2 {
                            b.remove_css_class("is-selected");
                        }
                        let mut g = st2.lock().unwrap();
                        g.auto_sync_colors = false;
                        g.color_theme = LyricColorTheme::Custom;
                        *setter(&mut g.custom_palette) = rgb;
                        g.save_preferences();
                    }
                });
            });
        }
        row.append(&lbl);
        row.append(&pick_btn);
        aes_panel.append(&row);
        color_dots.push((col_cell, swatch));
    }

    let reset_colors = Button::with_label("Reset colors");
    reset_colors.add_css_class("verci-btn");
    {
        let st = Arc::clone(&state);
        let sw_sync = sync_sw.clone();
        let all_t = theme_rows.clone();
        let dots = color_dots.clone();
        reset_colors.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.auto_sync_colors = true;
                g.color_theme = LyricColorTheme::AlbumMatch;
                g.custom_palette = defaults;
                g.save_preferences();
            }
            sw_sync.set_active(true);
            for (rt, rb) in &all_t {
                if *rt == LyricColorTheme::AlbumMatch {
                    rb.add_css_class("is-selected");
                } else {
                    rb.remove_css_class("is-selected");
                }
            }
            let def_arr = [defaults.text, defaults.highlight, defaults.secondary];
            for ((cell, sw), c) in dots.iter().zip(def_arr.iter()) {
                cell.set(*c);
                sw.queue_draw();
            }
        });
    }
    aes_panel.append(&reset_colors);

    let sync_toggles: Rc<dyn Fn()> = {
        let st = Arc::clone(&state);
        Rc::new(move || {
            let (demo, minimal) = {
                let g = st.lock().unwrap();
                (g.demo_mode, g.minimal_hud)
            };
            if sw_demo.is_active() != demo {
                sw_demo.set_active(demo);
            }
            if sw_minimal.is_active() != minimal {
                sw_minimal.set_active(minimal);
            }
        })
    };

    (
        size_panel,
        font_panel,
        screen_panel,
        aes_panel,
        sync_toggles,
        setup_check_btn,
    )
}
