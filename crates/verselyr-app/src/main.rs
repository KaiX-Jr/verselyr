#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ambience;
mod backgrounds;
mod chrome;
mod instrumental;
mod lyrics_stage;
mod picker;
mod preferences;
mod setup;
mod styles;
mod styles_extended;
mod theme;
mod transcript;
mod typography;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gtk4::gdk;
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CenterBox, CssProvider,
    DrawingArea, EventControllerKey, EventControllerMotion, FileDialog, FileFilter, GestureClick,
    Label, Orientation, Overlay, Stack, StackTransitionType, ToggleButton,
};

use crate::backgrounds::create_background_area;
use crate::chrome::{
    build_customization_panels, create_picker_ui, create_standby_stage, create_style_drawer,
};
use crate::lyrics_stage::{draw_lyrics, RenderConfig};
use crate::picker::{spawn_picker_engine, AppState, PickerCommand};
use crate::setup::create_setup_overlay;
use crate::styles::{BackgroundPreset, LyricStyle};
use crate::theme::APP_CSS;
use crate::transcript::create_transcript_view;
use crate::typography::{artwork_to_cairo_surface, rounded_rect};

const APP_ID: &str = "xyz.verselyr.App";
const APP_VERSION_TITLE: &str = "Verselyr v0.2.5-alpha";
const HUD_IDLE_DELAY: Duration = Duration::from_millis(3500);
const HUD_FADE_MS: u64 = 280;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "verselyr=info,warn".into()),
        )
        .init();

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    if let Some(settings) = gtk4::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }
    let provider = CssProvider::new();
    provider.load_from_string(APP_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let state = Arc::new(Mutex::new(AppState::new()));
    let cmd_tx = spawn_picker_engine(Arc::clone(&state));

    let (init_win_size, init_style, init_demo, init_minimal, init_cycle, init_setup_done) = {
        let mut g = state.lock().unwrap();
        if !g.reduced_motion
            && gtk4::Settings::default()
                .map(|s| !s.is_gtk_enable_animations())
                .unwrap_or(false)
        {
            g.reduced_motion = true;
        }
        (
            g.window_size,
            g.style,
            g.demo_mode,
            g.minimal_hud,
            g.intra_song_switch,
            g.setup_completed,
        )
    };

    let main_win = ApplicationWindow::builder()
        .application(app)
        .title(APP_VERSION_TITLE)
        .default_width(init_win_size.0)
        .default_height(init_win_size.1)
        .build();
    main_win.add_css_class("verselyr-root");

    // Persist window size cleanly
    {
        let st = Arc::clone(&state);
        main_win.connect_default_width_notify(move |w| {
            let (ww, wh) = (w.default_width(), w.default_height());
            if ww >= 680 && wh >= 440 {
                let mut g = st.lock().unwrap();
                g.window_size = (ww, wh);
                g.save_preferences();
            }
        });
        let st = Arc::clone(&state);
        main_win.connect_default_height_notify(move |w| {
            let (ww, wh) = (w.default_width(), w.default_height());
            if ww >= 680 && wh >= 440 {
                let mut g = st.lock().unwrap();
                g.window_size = (ww, wh);
                g.save_preferences();
            }
        });
    }

    let bg_area = create_background_area(Arc::clone(&state));
    let stage_overlay = Overlay::new();
    stage_overlay.set_hexpand(true);
    stage_overlay.set_vexpand(true);
    stage_overlay.set_child(Some(&bg_area));

    // Lyric render area + interactive transcript stack
    let stage_stack = Stack::new();
    stage_stack.set_hexpand(true);
    stage_stack.set_vexpand(true);
    stage_stack.set_transition_type(StackTransitionType::Crossfade);
    stage_stack.set_transition_duration(220);

    let lyric_area = DrawingArea::new();
    lyric_area.set_hexpand(true);
    lyric_area.set_vexpand(true);
    {
        let st = Arc::clone(&state);
        lyric_area.set_draw_func(move |_, cr, w, h| {
            tracing::trace!(target: "verselyr::render", "Lyric frame");
            let mut g = st.lock().unwrap();
            let now = Instant::now();
            let preview = g.style_preview;
            let use_demo = preview.is_some() || g.using_preview();
            let pos = if let Some((_, started)) = preview {
                if g.reduced_motion {
                    500
                } else {
                    (now.duration_since(started).as_millis() as u64 + 500)
                        % g.demo_duration_ms.max(1)
                }
            } else if use_demo {
                g.tick_preview(now)
            } else {
                g.live_clock.effective_position_ms(now)
            };

            let track_cloned = if preview.is_some() {
                Some(g.demo_track.clone())
            } else if use_demo {
                Some(g.preview_track().clone())
            } else {
                g.live_track.clone()
            };
            let is_playing = if use_demo {
                g.preview_clock.is_playing() || preview.is_some()
            } else {
                g.live_clock.is_playing()
            };
            let (track_title, track_artist) = if use_demo {
                let pt = g.preview_track();
                (pt.title.clone(), pt.artist.clone())
            } else {
                (g.active_title.clone(), g.active_artist.clone())
            };
            let resolved_style = g.resolved_render_style(pos, track_cloned.as_deref());
            let cfg = RenderConfig {
                style: resolved_style,
                font: g.font,
                text_scale: g.text_scale,
                palette: g.effective_palette(use_demo),
                audio_level: f64::from(g.audio.level),
                bass_level: f64::from(g.audio.bass),
                mid_level: f64::from(g.audio.mid),
                treble_level: f64::from(g.audio.treble),
                beat_level: f64::from(g.audio.beat),
                reduced_motion: g.reduced_motion,
                playing: is_playing,
                fetching: !use_demo && g.fetching_lyrics,
                track_title,
                track_artist,
            };
            drop(g);
            draw_lyrics(cr, f64::from(w), f64::from(h), track_cloned.as_deref(), pos, &cfg);
        });
    }

    let transcript = create_transcript_view(Arc::clone(&state), cmd_tx.clone());
    stage_stack.add_named(&lyric_area, Some("lyrics"));
    stage_stack.add_named(&transcript.root, Some("transcript"));
    stage_stack.set_visible_child_name("lyrics");
    stage_overlay.add_overlay(&stage_stack);

    // Reel 1 Anchored Top-Center Lock-Screen Clock (stays visible during playback)
    let anchored_clock_box = GtkBox::new(Orientation::Vertical, 0);
    anchored_clock_box.set_halign(Align::Center);
    anchored_clock_box.set_valign(Align::Start);
    anchored_clock_box.set_margin_top(24);
    anchored_clock_box.set_can_target(false);
    anchored_clock_box.set_visible(false);
    let anchored_date_lbl = Label::new(Some(""));
    anchored_date_lbl.add_css_class("standby-date");
    let anchored_time_lbl = Label::new(Some(""));
    anchored_time_lbl.add_css_class("standby-clock-compact");
    anchored_clock_box.append(&anchored_date_lbl);
    anchored_clock_box.append(&anchored_time_lbl);
    stage_overlay.add_overlay(&anchored_clock_box);

    // Reel 1 Standby / Lock-Screen Stage (when paused)
    let standby = create_standby_stage(Arc::clone(&state), cmd_tx.clone());
    stage_overlay.add_overlay(&standby.root);

    // .lrc import action
    let import_lrc: Rc<dyn Fn()> = {
        let st = Arc::clone(&state);
        let tx = cmd_tx.clone();
        let win = main_win.clone();
        Rc::new(move || {
            let rev = {
                let g = st.lock().unwrap();
                (!g.using_preview() && g.active_bus_name.is_some()).then_some(g.track_revision)
            };
            let filter = FileFilter::new();
            filter.set_name(Some("Synced lyrics (*.lrc)"));
            filter.add_pattern("*.lrc");
            let filters = gio::ListStore::new::<FileFilter>();
            filters.append(&filter);
            let dlg = FileDialog::builder()
                .title("Import .lrc lyrics")
                .filters(&filters)
                .default_filter(&filter)
                .build();
            let tx_c = tx.clone();
            let st_c = Arc::clone(&st);
            dlg.open(Some(&win), None::<&gio::Cancellable>, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        let _ = tx_c.send(PickerCommand::ImportLyrics {
                            path,
                            track_revision: rev,
                        });
                    } else {
                        st_c.lock().unwrap().set_toast("Choose a local .lrc file");
                    }
                }
            });
        })
    };

    // Empty / No-Player Card
    let empty_card = GtkBox::new(Orientation::Vertical, 12);
    empty_card.add_css_class("verci-panel");
    empty_card.set_halign(Align::Center);
    empty_card.set_valign(Align::Center);
    empty_card.set_visible(!init_demo);
    let empty_eyebrow = Label::new(Some("VERSELYR"));
    empty_eyebrow.add_css_class("verci-eyebrow");
    let empty_title = Label::new(Some("No active media player"));
    empty_title.add_css_class("verci-heading");
    let empty_desc = Label::new(Some("Start Spotify, Apple Music, or a browser track to sync lyrics live."));
    empty_desc.add_css_class("verci-muted");
    empty_desc.set_wrap(true);
    empty_desc.set_max_width_chars(38);
    empty_desc.set_justify(gtk4::Justification::Center);
    let empty_btns = GtkBox::new(Orientation::Horizontal, 8);
    empty_btns.set_halign(Align::Center);
    let demo_cta = Button::with_label("Try Demo");
    demo_cta.add_css_class("verci-btn");
    demo_cta.add_css_class("is-primary");
    {
        let st = Arc::clone(&state);
        demo_cta.connect_clicked(move |_| {
            let mut g = st.lock().unwrap();
            g.demo_mode = true;
            g.save_preferences();
        });
    }
    let lrc_cta = Button::with_label("Load .lrc…");
    lrc_cta.add_css_class("verci-btn");
    {
        let cb = Rc::clone(&import_lrc);
        lrc_cta.connect_clicked(move |_| cb());
    }
    empty_btns.append(&demo_cta);
    empty_btns.append(&lrc_cta);
    empty_card.append(&empty_eyebrow);
    empty_card.append(&empty_title);
    empty_card.append(&empty_desc);
    empty_card.append(&empty_btns);
    stage_overlay.add_overlay(&empty_card);

    // Subtle top veil
    let top_veil = GtkBox::new(Orientation::Vertical, 0);
    top_veil.add_css_class("topbar-veil");
    top_veil.set_valign(Align::Start);
    top_veil.set_hexpand(true);
    top_veil.set_size_request(-1, 96);
    top_veil.set_can_target(false);
    stage_overlay.add_overlay(&top_veil);

    // Corner Album-Art Badge (used both in top-left & Minimal Needle HUD)
    let corner_badge = GtkBox::new(Orientation::Horizontal, 8);
    corner_badge.add_css_class("corner-badge");
    corner_badge.set_halign(Align::Start);
    corner_badge.set_valign(Align::Start);
    corner_badge.set_margin_top(16);
    corner_badge.set_margin_start(18);
    let corner_thumb = DrawingArea::new();
    corner_thumb.set_content_width(24);
    corner_thumb.set_content_height(24);
    {
        let st = Arc::clone(&state);
        let mut cached_ver = u64::MAX;
        let mut cached_surf: Option<gtk4::cairo::ImageSurface> = None;
        let drawer = RefCell::new(move |cr: &gtk4::cairo::Context, w: f64, h: f64| {
            let (ver, art, accent) = {
                let g = st.lock().unwrap();
                let use_demo = g.using_preview();
                (
                    if use_demo { 0 } else { g.artwork_version },
                    g.artwork.as_ref().filter(|_| !use_demo).cloned(),
                    g.effective_palette(use_demo).highlight,
                )
            };
            if ver != cached_ver {
                cached_ver = ver;
                cached_surf = art.as_deref().and_then(artwork_to_cairo_surface);
            }
            rounded_rect(cr, 0.0, 0.0, w, h, 99.0);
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
                cr.set_source_rgb(0.11, 0.11, 0.14);
                let _ = cr.paint();
                cr.set_source_rgba(
                    f64::from(accent.r) / 255.0,
                    f64::from(accent.g) / 255.0,
                    f64::from(accent.b) / 255.0,
                    0.9,
                );
                cr.arc(w * 0.5, h * 0.5, 4.0, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            }
        });
        corner_thumb.set_draw_func(move |_, cr, w, h| drawer.borrow_mut()(cr, f64::from(w), f64::from(h)));
    }
    let corner_title = Label::new(Some("Verselyr"));
    corner_title.add_css_class("corner-title");
    corner_title.set_max_width_chars(20);
    corner_title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let corner_artist = Label::new(Some(""));
    corner_artist.add_css_class("corner-artist");
    corner_artist.set_max_width_chars(14);
    corner_artist.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    corner_badge.append(&corner_thumb);
    corner_badge.append(&corner_title);
    corner_badge.append(&corner_artist);

    // Top Verci Floating Bar
    let topbar_shell = GtkBox::new(Orientation::Vertical, 0);
    topbar_shell.add_css_class("topbar-shell");
    topbar_shell.set_valign(Align::Start);
    let topbar_row = CenterBox::new();
    topbar_shell.append(&topbar_row);

    let center_pill = GtkBox::new(Orientation::Horizontal, 2);
    center_pill.add_css_class("verci-pill");
    let size_btn = Button::with_label("Size");
    let font_btn = Button::with_label("Font");
    let screen_btn = Button::with_label("Screen");
    let aes_btn = Button::with_label("Aesthetics");
    for b in [&size_btn, &font_btn, &screen_btn, &aes_btn] {
        center_pill.append(b);
    }
    topbar_row.set_center_widget(Some(&center_pill));

    let picker_ui = create_picker_ui(Arc::clone(&state), cmd_tx.clone(), Rc::clone(&import_lrc));
    let right_cluster = GtkBox::new(Orientation::Horizontal, 8);
    right_cluster.append(&picker_ui.trigger);

    let utility_pill = GtkBox::new(Orientation::Horizontal, 2);
    utility_pill.add_css_class("verci-pill");
    let styles_btn = ToggleButton::with_label("Styles");
    let transcript_btn = ToggleButton::with_label("Transcript");
    let minimal_btn = Button::from_icon_name("view-pin-symbolic");
    minimal_btn.add_css_class("icon-pill");
    minimal_btn.set_tooltip_text(Some("Minimal Needle HUD (M)"));
    let fs_btn = Button::from_icon_name("view-fullscreen-symbolic");
    fs_btn.add_css_class("icon-pill");
    fs_btn.set_tooltip_text(Some("Fullscreen (F11)"));

    utility_pill.append(&styles_btn);
    utility_pill.append(&transcript_btn);
    utility_pill.append(&minimal_btn);
    utility_pill.append(&fs_btn);
    right_cluster.append(&utility_pill);
    topbar_row.set_end_widget(Some(&right_cluster));

    // Bottom-right circular settings trigger (Reel 1 Minimal HUD)
    let corner_gear = Button::from_icon_name("emblem-system-symbolic");
    corner_gear.add_css_class("corner-gear");
    corner_gear.set_halign(Align::End);
    corner_gear.set_valign(Align::End);
    corner_gear.set_margin_end(18);
    corner_gear.set_margin_bottom(18);
    corner_gear.set_tooltip_text(Some("Show full Verci controls (M)"));
    corner_gear.set_visible(init_minimal);

    // Customization Overlay Popovers (Size, Font, Screen, Aesthetics, Picker)
    let (size_panel, font_panel, screen_panel, aes_panel, sync_toggles, setup_check_btn) =
        build_customization_panels(Arc::clone(&state), &main_win);

    let menu_backdrop = GtkBox::new(Orientation::Vertical, 0);
    menu_backdrop.set_hexpand(true);
    menu_backdrop.set_vexpand(true);
    menu_backdrop.set_visible(false);

    let menu_slots: Vec<(&str, GtkBox, Align)> = vec![
        ("size", size_panel, Align::Center),
        ("font", font_panel, Align::Center),
        ("screen", screen_panel, Align::Center),
        ("aesthetics", aes_panel, Align::Center),
        ("picker", picker_ui.panel.clone(), Align::End),
    ];

    let active_menu: Rc<Cell<Option<&'static str>>> = Rc::new(Cell::new(None));
    let mut wrapped_cards = Vec::new();
    for (name, content, halign) in &menu_slots {
        let sc = gtk4::ScrolledWindow::new();
        sc.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
        sc.set_propagate_natural_height(true);
        sc.set_propagate_natural_width(true);
        sc.set_max_content_height(460);
        sc.set_child(Some(content));

        let card = GtkBox::new(Orientation::Vertical, 0);
        card.set_halign(*halign);
        card.set_valign(Align::Start);
        card.set_margin_top(68);
        if *halign == Align::End {
            card.set_margin_end(22);
        }
        card.set_visible(false);
        card.append(&sc);
        wrapped_cards.push((*name, card));
    }

    let close_menus: Rc<dyn Fn()> = {
        let active = Rc::clone(&active_menu);
        let backdrop = menu_backdrop.clone();
        let cards = wrapped_cards.clone();
        let btns = [size_btn.clone(), font_btn.clone(), screen_btn.clone(), aes_btn.clone()];
        let p_trig = picker_ui.trigger.clone();
        Rc::new(move || {
            active.set(None);
            backdrop.set_visible(false);
            for (_, c) in &cards {
                c.set_visible(false);
            }
            for b in &btns {
                b.remove_css_class("is-active");
            }
            p_trig.remove_css_class("is-open");
        })
    };

    let open_menu: Rc<dyn Fn(&'static str)> = {
        let active = Rc::clone(&active_menu);
        let backdrop = menu_backdrop.clone();
        let cards = wrapped_cards.clone();
        let btns: [(&'static str, Button); 4] = [
            ("size", size_btn.clone()),
            ("font", font_btn.clone()),
            ("screen", screen_btn.clone()),
            ("aesthetics", aes_btn.clone()),
        ];
        let p_trig = picker_ui.trigger.clone();
        let close = Rc::clone(&close_menus);
        Rc::new(move |target: &'static str| {
            if active.get() == Some(target) {
                close();
                return;
            }
            active.set(Some(target));
            backdrop.set_visible(true);
            for (name, card) in &cards {
                card.set_visible(*name == target);
            }
            for (name, btn) in &btns {
                if *name == target {
                    btn.add_css_class("is-active");
                } else {
                    btn.remove_css_class("is-active");
                }
            }
            if target == "picker" {
                p_trig.add_css_class("is-open");
            } else {
                p_trig.remove_css_class("is-open");
            }
        })
    };

    {
        let click = GestureClick::new();
        let close = Rc::clone(&close_menus);
        click.connect_pressed(move |_, _, _, _| close());
        menu_backdrop.add_controller(click);
    }

    for (name, btn) in [
        ("size", &size_btn),
        ("font", &font_btn),
        ("screen", &screen_btn),
        ("aesthetics", &aes_btn),
    ] {
        let om = Rc::clone(&open_menu);
        btn.connect_clicked(move |_| om(name));
    }
    {
        let om = Rc::clone(&open_menu);
        picker_ui.trigger.connect_clicked(move |_| om("picker"));
    }

    // All Styles Gallery Drawer + Caption
    let drawer_open = Rc::new(Cell::new(false));
    let last_non_transcript = Rc::new(Cell::new(if init_style == LyricStyle::SyncedTranscript {
        LyricStyle::DepthFocus
    } else {
        init_style
    }));

    let drawer_ui = create_style_drawer(
        Arc::clone(&state),
        {
            let st = Arc::clone(&state);
            move |style| {
                st.lock().unwrap().style_preview = Some((style, Instant::now()));
            }
        },
        {
            let st = Arc::clone(&state);
            let lnt = Rc::clone(&last_non_transcript);
            move |chosen: Option<LyricStyle>| -> (LyricStyle, bool) {
                let mut g = st.lock().unwrap();
                g.style_preview = None;
                if let Some(s) = chosen {
                    g.style = s;
                    g.transcript_open = s == LyricStyle::SyncedTranscript;
                    if s != LyricStyle::SyncedTranscript {
                        lnt.set(s);
                    }
                    g.save_preferences();
                }
                (g.style, g.intra_song_switch)
            }
        },
    );
    (drawer_ui.sync_state)(init_style, false, init_cycle);

    drawer_ui.caption.set_halign(Align::Center);
    drawer_ui.caption.set_valign(Align::End);
    drawer_ui.caption.set_margin_bottom(24);
    drawer_ui.caption.set_visible(false);
    drawer_ui.prev_btn.set_visible(false);
    drawer_ui.next_btn.set_visible(false);

    let drawer_revealer = gtk4::Revealer::new();
    drawer_revealer.set_transition_type(gtk4::RevealerTransitionType::SlideUp);
    drawer_revealer.set_transition_duration(220);
    drawer_revealer.set_child(Some(&drawer_ui.drawer));

    let set_drawer_visible: Rc<dyn Fn(bool)> = {
        let open = Rc::clone(&drawer_open);
        let rev = drawer_revealer.clone();
        let cap = drawer_ui.caption.clone();
        let prev = drawer_ui.prev_btn.clone();
        let next = drawer_ui.next_btn.clone();
        let sb = styles_btn.clone();
        let st = Arc::clone(&state);
        let sync = Rc::clone(&drawer_ui.sync_state);
        Rc::new(move |show: bool| {
            open.set(show);
            rev.set_reveal_child(show);
            cap.set_visible(show);
            prev.set_visible(show);
            next.set_visible(show);
            sb.set_active(show);
            if !show {
                let mut g = st.lock().unwrap();
                g.style_preview = None;
                let (s, cy) = (g.style, g.intra_song_switch);
                drop(g);
                sync(s, false, cy);
            }
        })
    };

    {
        let sd = Rc::clone(&set_drawer_visible);
        let open = Rc::clone(&drawer_open);
        styles_btn.connect_clicked(move |_| {
            sd(!open.get());
        });
    }

    // Minimal HUD toggle + Fullscreen + Transcript wiring
    let apply_minimal_ui: Rc<dyn Fn(bool)> = {
        let topbar = topbar_shell.clone();
        let veil = top_veil.clone();
        let gear = corner_gear.clone();
        let close = Rc::clone(&close_menus);
        let sd = Rc::clone(&set_drawer_visible);
        Rc::new(move |minimal: bool| {
            topbar.set_visible(!minimal);
            veil.set_visible(!minimal);
            gear.set_visible(minimal);
            if minimal {
                close();
                sd(false);
            }
        })
    };
    apply_minimal_ui(init_minimal);

    {
        let st = Arc::clone(&state);
        let apply = Rc::clone(&apply_minimal_ui);
        let sync = Rc::clone(&sync_toggles);
        minimal_btn.connect_clicked(move |_| {
            let next = {
                let mut g = st.lock().unwrap();
                g.minimal_hud = !g.minimal_hud;
                g.save_preferences();
                g.minimal_hud
            };
            apply(next);
            sync();
        });
    }
    {
        let st = Arc::clone(&state);
        let apply = Rc::clone(&apply_minimal_ui);
        let sync = Rc::clone(&sync_toggles);
        corner_gear.connect_clicked(move |_| {
            {
                let mut g = st.lock().unwrap();
                g.minimal_hud = false;
                g.save_preferences();
            }
            apply(false);
            sync();
        });
    }
    {
        let win = main_win.clone();
        fs_btn.connect_clicked(move |_| {
            if win.is_fullscreen() {
                win.unfullscreen();
            } else {
                win.fullscreen();
            }
        });
    }
    {
        let fs_c = fs_btn.clone();
        main_win.connect_fullscreened_notify(move |w| {
            if w.is_fullscreen() {
                fs_c.set_icon_name("view-restore-symbolic");
            } else {
                fs_c.set_icon_name("view-fullscreen-symbolic");
            }
        });
    }
    {
        let st = Arc::clone(&state);
        let lnt = Rc::clone(&last_non_transcript);
        let sync = Rc::clone(&drawer_ui.sync_state);
        transcript_btn.connect_clicked(move |btn| {
            let mut g = st.lock().unwrap();
            let open = !g.transcript_open;
            g.transcript_open = open;
            if open {
                if g.style != LyricStyle::SyncedTranscript {
                    lnt.set(g.style);
                }
                g.style = LyricStyle::SyncedTranscript;
            } else {
                g.style = lnt.get();
            }
            g.style_preview = None;
            g.save_preferences();
            let (s, cy) = (g.style, g.intra_song_switch);
            drop(g);
            btn.set_active(open);
            sync(s, false, cy);
        });
    }

    // Toast Notification Pill
    let toast_lbl = Label::new(None);
    toast_lbl.add_css_class("toast-pill");
    toast_lbl.set_halign(Align::Center);
    toast_lbl.set_valign(Align::End);
    toast_lbl.set_margin_bottom(26);
    toast_lbl.set_visible(false);
    toast_lbl.set_can_target(false);

    // First-time dependency check & onboarding overlay
    let last_activity = Rc::new(Cell::new(Instant::now()));
    let setup = create_setup_overlay(Arc::clone(&state), &bg_area, {
        let st = Arc::clone(&state);
        let sync_t = Rc::clone(&sync_toggles);
        let sync_d = Rc::clone(&drawer_ui.sync_state);
        let act = Rc::clone(&last_activity);
        move || {
            let (s, tr, cy) = {
                let g = st.lock().unwrap();
                (g.style, g.transcript_open, g.intra_song_switch)
            };
            sync_t();
            sync_d(s, tr, cy);
            act.set(Instant::now());
        }
    });
    setup.root.set_visible(!init_setup_done);
    {
        let refresh_r = Rc::clone(&setup.refresh);
        let root_r = setup.root.clone();
        bg_area.connect_realize(move |_| {
            let rf = Rc::clone(&refresh_r);
            let rt = root_r.clone();
            glib::idle_add_local_once(move || {
                if rt.is_visible() {
                    rf();
                }
            });
        });
    }
    {
        let close = Rc::clone(&close_menus);
        let sd = Rc::clone(&set_drawer_visible);
        let refresh_s = Rc::clone(&setup.refresh);
        let root_s = setup.root.clone();
        setup_check_btn.connect_clicked(move |_| {
            close();
            sd(false);
            refresh_s();
            root_s.set_visible(true);
        });
    }

    // Assemble root overlays
    stage_overlay.add_overlay(&corner_badge);
    stage_overlay.add_overlay(&topbar_shell);
    stage_overlay.add_overlay(&drawer_ui.caption);
    stage_overlay.add_overlay(&drawer_ui.prev_btn);
    stage_overlay.add_overlay(&drawer_ui.next_btn);
    stage_overlay.add_overlay(&corner_gear);
    stage_overlay.add_overlay(&toast_lbl);
    stage_overlay.add_overlay(&menu_backdrop);
    for (_, card) in &wrapped_cards {
        stage_overlay.add_overlay(card);
    }
    stage_overlay.add_overlay(&setup.root);

    let root_vbox = GtkBox::new(Orientation::Vertical, 0);
    root_vbox.append(&stage_overlay);
    root_vbox.append(&drawer_revealer);
    main_win.set_child(Some(&root_vbox));

    // Pointer motion for Metaballs / SilkDrift + auto-show HUD only on genuine movement
    {
        let last_ptr_xy: Rc<Cell<Option<(f64, f64)>>> = Rc::new(Cell::new(None));
        let motion = EventControllerMotion::new();
        motion.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let st = Arc::clone(&state);
        let act = Rc::clone(&last_activity);
        let sa = bg_area.clone();
        let lxy = Rc::clone(&last_ptr_xy);
        motion.connect_motion(move |_, x, y| {
            let moved_enough = lxy
                .get()
                .is_none_or(|(px, py)| (x - px).hypot(y - py) > 3.0);
            if moved_enough {
                lxy.set(Some((x, y)));
                act.set(Instant::now());
            }
            let w = f64::from(sa.width().max(1));
            let h = f64::from(sa.height().max(1));
            let mut g = st.lock().unwrap();
            g.pointer_norm = [((x / w) * 2.0 - 1.0) as f32, (1.0 - (y / h) * 2.0) as f32];
            g.pointer_inside = true;
        });
        let st_l = Arc::clone(&state);
        motion.connect_leave(move |_| {
            st_l.lock().unwrap().pointer_inside = false;
        });
        main_win.add_controller(motion);

        let click_wake = GestureClick::new();
        click_wake.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let act_c = Rc::clone(&last_activity);
        click_wake.connect_pressed(move |_, _, _, _| {
            act_c.set(Instant::now());
        });
        main_win.add_controller(click_wake);
    }

    // Double-click exits fullscreen
    {
        let click = GestureClick::new();
        let win = main_win.clone();
        click.connect_pressed(move |_, n_press, _, _| {
            if n_press == 2 && win.is_fullscreen() {
                win.unfullscreen();
            }
        });
        lyric_area.add_controller(click);
    }

    // Keyboard shortcuts
    {
        let key_ctl = EventControllerKey::new();
        let tx = cmd_tx.clone();
        let win = main_win.clone();
        let st = Arc::clone(&state);
        let apply_min = Rc::clone(&apply_minimal_ui);
        let sync_t = Rc::clone(&sync_toggles);
        let close = Rc::clone(&close_menus);
        let sd = Rc::clone(&set_drawer_visible);
        let d_open = Rc::clone(&drawer_open);
        let active_k = Rc::clone(&active_menu);
        let t_btn = transcript_btn.clone();
        let setup_k = setup.root.clone();
        let act_k = Rc::clone(&last_activity);

        key_ctl.connect_key_pressed(move |_, key, _, _| {
            if setup_k.is_visible() {
                return glib::Propagation::Proceed;
            }
            act_k.set(Instant::now());
            match key {
                gdk::Key::space => {
                    let _ = tx.send(PickerCommand::PlayPause);
                    glib::Propagation::Stop
                }
                gdk::Key::f | gdk::Key::F | gdk::Key::F11 => {
                    if win.is_fullscreen() {
                        win.unfullscreen();
                    } else {
                        win.fullscreen();
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::m | gdk::Key::M => {
                    let next = {
                        let mut g = st.lock().unwrap();
                        g.minimal_hud = !g.minimal_hud;
                        g.save_preferences();
                        g.minimal_hud
                    };
                    apply_min(next);
                    sync_t();
                    glib::Propagation::Stop
                }
                gdk::Key::s | gdk::Key::S => {
                    sd(!d_open.get());
                    glib::Propagation::Stop
                }
                gdk::Key::t | gdk::Key::T => {
                    t_btn.emit_clicked();
                    glib::Propagation::Stop
                }
                gdk::Key::d | gdk::Key::D => {
                    let mut g = st.lock().unwrap();
                    g.demo_mode = !g.demo_mode;
                    g.save_preferences();
                    drop(g);
                    sync_t();
                    glib::Propagation::Stop
                }
                gdk::Key::bracketleft => {
                    let _ = tx.send(PickerCommand::Nudge(-500));
                    glib::Propagation::Stop
                }
                gdk::Key::bracketright => {
                    let _ = tx.send(PickerCommand::Nudge(500));
                    glib::Propagation::Stop
                }
                gdk::Key::Escape => {
                    if active_k.get().is_some() {
                        close();
                        return glib::Propagation::Stop;
                    }
                    if d_open.get() {
                        sd(false);
                        return glib::Propagation::Stop;
                    }
                    if win.is_fullscreen() {
                        win.unfullscreen();
                        return glib::Propagation::Stop;
                    }
                    glib::Propagation::Proceed
                }
                _ => glib::Propagation::Proceed,
            }
        });
        main_win.add_controller(key_ctl);
    }

    // 60Hz VSync render & UI sync loop
    {
        let st = Arc::clone(&state);
        let app_c = app.clone();
        let inhibit_cookie: Rc<Cell<Option<u32>>> = Rc::new(Cell::new(None));
        let last_clock_check: Cell<Option<Instant>> = Cell::new(None);
        let last_thumb_ver: Cell<Option<u64>> = Cell::new(None);
        let last_standby_art_ver: Cell<Option<u64>> = Cell::new(None);
        let last_bg_sig = Cell::new(None);
        let last_lyric_sig = Cell::new(None);
        let last_anim_draw: Cell<Option<Instant>> = Cell::new(None);
        let update_picker = picker_ui.update;
        let update_transcript = transcript.update;
        let last_act = Rc::clone(&last_activity);
        let active_m = Rc::clone(&active_menu);
        let d_open = Rc::clone(&drawer_open);
        let hud_idle = Cell::new(false);
        let idle_since: Cell<Option<Instant>> = Cell::new(None);
        let hud_collapsed = Cell::new(false);
        let setup_root_t = setup.root.clone();
        let was_setup_open = Cell::new(!init_setup_done);
        let apply_min_t = Rc::clone(&apply_minimal_ui);

        main_win.add_tick_callback(move |window, _| {
            let now = Instant::now();
            let visible = window.is_visible();
            let setup_open = setup_root_t.is_visible();

            let (
                use_demo,
                previewing,
                playing,
                show_transcript,
                show_standby,
                show_anchored_clock,
                show_empty,
                minimal_hud,
                keep_awake,
                reduced_motion,
                bg,
                badge_title,
                badge_artist,
                art_ver,
                toast,
                bg_sig,
                lyric_sig,
                has_bg_anim,
                has_lyric_anim,
                pointer_active,
            ) = {
                let mut g = st.lock().unwrap();
                let previewing = g.style_preview.is_some();
                let use_demo = previewing || g.using_preview();
                let playing = if use_demo {
                    g.tick_preview(now);
                    g.preview_clock.is_playing() || previewing
                } else {
                    g.live_clock.is_playing()
                };
                let show_transcript = g.transcript_open && !previewing;
                let has_track = use_demo || previewing || g.live_track.is_some();
                g.audio_active = visible && playing && !use_demo && !g.reduced_motion && g.audio_reactive;

                let empty_msg = if has_track || (g.active_bus_name.is_some() && (playing || g.fetching_lyrics)) {
                    None
                } else if g.active_bus_name.is_some() {
                    Some(("No lyrics found", g.checklist.lyrics_status.clone()))
                } else {
                    Some((
                        "No active media player",
                        "Start Spotify, Apple Music, or a browser track to sync lyrics live.".to_string(),
                    ))
                };

                let show_standby = g.standby_mode
                    && !playing
                    && !previewing
                    && !show_transcript
                    && empty_msg.is_none();
                let show_anchored_clock = g.anchored_clock
                    && !show_standby
                    && !show_transcript
                    && has_track;

                let pos = if use_demo {
                    g.preview_clock.effective_position_ms(now)
                } else {
                    g.live_clock.effective_position_ms(now)
                };
                let art_v = if use_demo { 0 } else { g.artwork_version };
                let pal = g.effective_palette(use_demo);
                let title = if use_demo {
                    g.preview_track().title.clone()
                } else if g.active_title.is_empty() {
                    "Verselyr".to_string()
                } else {
                    g.active_title.clone()
                };
                let artist = if use_demo {
                    g.preview_track().artist.clone()
                } else {
                    g.active_artist.clone()
                };
                let toast = g
                    .toast_message
                    .as_ref()
                    .filter(|(_, ts)| now.duration_since(*ts) < Duration::from_millis(2600))
                    .map(|(m, _)| m.clone());
                if toast.is_none() {
                    g.toast_message = None;
                }
                let bg_sig = (
                    g.background,
                    art_v,
                    pal,
                    g.edge_aura,
                    g.radial_streaks,
                    g.word_bloom,
                    g.auto_sync_colors,
                );
                let lyric_sig = (
                    g.track_revision,
                    g.lyrics_revision,
                    art_v,
                    if g.reduced_motion && !show_transcript { 0 } else { pos },
                    g.style,
                    g.intra_song_switch,
                    g.font,
                    g.text_scale,
                    pal,
                    show_transcript,
                    (previewing, playing, !use_demo && g.fetching_lyrics),
                );
                let has_overlay_anim = (g.edge_aura && g.background != BackgroundPreset::EdgeHorizon)
                    || g.radial_streaks
                    || g.word_bloom;
                let has_bg_anim = (playing || previewing)
                    && !g.reduced_motion
                    && (g.background.is_animated() || has_overlay_anim);
                let has_lyric_anim = (playing || previewing) && (!g.reduced_motion || show_transcript);
                let ptr = g.background.accepts_pointer() && g.pointer_inside;

                (
                    use_demo,
                    previewing,
                    playing,
                    show_transcript,
                    show_standby,
                    show_anchored_clock,
                    empty_msg,
                    g.minimal_hud,
                    g.keep_awake,
                    g.reduced_motion,
                    g.background,
                    title,
                    artist,
                    art_v,
                    toast,
                    bg_sig,
                    lyric_sig,
                    has_bg_anim,
                    has_lyric_anim,
                    ptr,
                )
            };

            // Accessibility class
            if window.has_css_class("reduce-motion") != reduced_motion {
                if reduced_motion {
                    window.add_css_class("reduce-motion");
                } else {
                    window.remove_css_class("reduce-motion");
                }
                stage_stack.set_transition_duration(if reduced_motion { 0 } else { 220 });
            }

            // Screen awake guard while playing
            let want_inhibit = visible && keep_awake && playing;
            if want_inhibit && inhibit_cookie.get().is_none() {
                let c = app_c.inhibit(Some(window), gtk4::ApplicationInhibitFlags::IDLE, Some("Playing lyrics"));
                if c != 0 {
                    inhibit_cookie.set(Some(c));
                }
            } else if !want_inhibit {
                if let Some(c) = inhibit_cookie.take() {
                    app_c.uninhibit(c);
                }
            }

            // Auto-hide ALL HUD chrome (topbar, veil, corner badge, corner gear) after 3.5s of idle
            let popover_open = active_m.get().is_some();
            if popover_open || d_open.get() || setup_open {
                last_act.set(now);
            }
            let idle_hide = visible
                && !setup_open
                && !popover_open
                && !d_open.get()
                && now.duration_since(last_act.get()) >= HUD_IDLE_DELAY;
            if idle_hide != hud_idle.get() {
                hud_idle.set(idle_hide);
                if idle_hide {
                    idle_since.set(Some(now));
                    topbar_shell.add_css_class("is-idle");
                    top_veil.add_css_class("is-idle");
                    corner_badge.add_css_class("is-idle");
                    corner_gear.add_css_class("is-idle");
                } else {
                    idle_since.set(None);
                    hud_collapsed.set(false);
                    corner_badge.set_visible(true);
                    apply_min_t(minimal_hud);
                    topbar_shell.remove_css_class("is-idle");
                    top_veil.remove_css_class("is-idle");
                    corner_badge.remove_css_class("is-idle");
                    corner_gear.remove_css_class("is-idle");
                }
                topbar_shell.set_can_target(!idle_hide);
                corner_badge.set_can_target(!idle_hide);
                corner_gear.set_can_target(!idle_hide);
                if window.is_fullscreen() {
                    window.set_cursor_from_name(if idle_hide { Some("none") } else { None });
                } else {
                    window.set_cursor_from_name(None);
                }
            }
            if idle_hide
                && !hud_collapsed.get()
                && idle_since
                    .get()
                    .is_some_and(|t| reduced_motion || now.duration_since(t) >= Duration::from_millis(HUD_FADE_MS))
            {
                hud_collapsed.set(true);
                topbar_shell.set_visible(false);
                top_veil.set_visible(false);
                corner_badge.set_visible(false);
                corner_gear.set_visible(false);
            }

            // Corner badge sync
            if corner_title.label() != badge_title {
                corner_title.set_label(&badge_title);
            }
            if corner_artist.label() != badge_artist {
                corner_artist.set_label(&badge_artist);
                corner_artist.set_visible(!badge_artist.is_empty());
            }
            if last_thumb_ver.replace(Some(art_ver)) != Some(art_ver) {
                corner_thumb.queue_draw();
            }

            // Toast
            if let Some(msg) = toast {
                if toast_lbl.label() != msg {
                    toast_lbl.set_label(&msg);
                }
                toast_lbl.set_visible(true);
            } else if toast_lbl.is_visible() {
                toast_lbl.set_visible(false);
            }

            // Keep ambient HUD & stage overlays hidden cleanly while first-run setup is open
            if was_setup_open.replace(setup_open) != setup_open && !setup_open {
                last_act.set(now);
                idle_since.set(None);
                hud_collapsed.set(false);
                corner_badge.set_visible(true);
                apply_min_t(minimal_hud);
            }
            if setup_open {
                topbar_shell.set_visible(false);
                top_veil.set_visible(false);
                corner_badge.set_visible(false);
                corner_gear.set_visible(false);
                empty_card.set_visible(false);
                anchored_clock_box.set_visible(false);
                standby.root.set_visible(false);
                if stage_stack.is_visible() {
                    stage_stack.set_visible(false);
                }
            } else {
                // Empty stage
                if let Some((hdr, dsc)) = &show_empty {
                    if empty_title.label() != *hdr {
                        empty_title.set_label(hdr);
                    }
                    if empty_desc.label() != dsc.as_str() {
                        empty_desc.set_label(dsc);
                    }
                    empty_card.set_visible(true);
                } else if empty_card.is_visible() {
                    empty_card.set_visible(false);
                }

                // Clock formatting (throttled to 500ms)
                let show_clock_now = show_anchored_clock && (minimal_hud || idle_hide);
                if show_standby || show_clock_now {
                    let due = last_clock_check
                        .get()
                        .is_none_or(|p| now.duration_since(p) >= Duration::from_millis(500));
                    if due {
                        last_clock_check.set(Some(now));
                        if let Ok(dt) = glib::DateTime::now_local() {
                            if let Ok(d_str) = dt.format("%a %-d %b") {
                                if standby.date_lbl.label() != d_str.as_str() {
                                    standby.date_lbl.set_label(&d_str);
                                }
                                if anchored_date_lbl.label() != d_str.as_str() {
                                    anchored_date_lbl.set_label(&d_str);
                                }
                            }
                            if let Ok(t_str) = dt.format("%H:%M") {
                                if standby.clock_lbl.label() != t_str.as_str() {
                                    standby.clock_lbl.set_label(&t_str);
                                }
                                if anchored_time_lbl.label() != t_str.as_str() {
                                    anchored_time_lbl.set_label(&t_str);
                                }
                            }
                        }
                    }
                }

                anchored_clock_box.set_visible(show_clock_now && visible);
                standby.root.set_visible(show_standby && visible);
                let anim_due_standby = last_anim_draw
                    .get()
                    .is_none_or(|p| now.duration_since(p) >= Duration::from_millis(16));

                if show_standby && visible {
                    if standby.title_lbl.label() != badge_title {
                        standby.title_lbl.set_label(&badge_title);
                    }
                    if standby.artist_lbl.label() != badge_artist {
                        standby.artist_lbl.set_label(&badge_artist);
                        standby.artist_lbl.set_visible(!badge_artist.is_empty());
                    }
                    standby.play_btn.set_icon_name(if playing {
                        "media-playback-pause-symbolic"
                    } else {
                        "media-playback-start-symbolic"
                    });
                    if last_standby_art_ver.replace(Some(art_ver)) != Some(art_ver) {
                        standby.art_area.queue_draw();
                        standby.scrubber.queue_draw();
                    } else if playing && anim_due_standby {
                        standby.scrubber.queue_draw();
                    }
                }

                let show_stage_lyrics = show_empty.is_none() && !show_standby;
                if stage_stack.is_visible() != show_stage_lyrics {
                    stage_stack.set_visible(show_stage_lyrics);
                }
            }
            let anim_due = last_anim_draw
                .get()
                .is_none_or(|p| now.duration_since(p) >= Duration::from_millis(16));
            let show_stage_lyrics = !setup_open && show_empty.is_none() && !show_standby;
            let target_child = if show_transcript { "transcript" } else { "lyrics" };
            if stage_stack.visible_child_name().as_deref() != Some(target_child) {
                stage_stack.set_visible_child_name(target_child);
            }
            let tr_active = show_transcript;
            if transcript_btn.is_active() != tr_active {
                transcript_btn.set_active(tr_active);
            }

            if !visible {
                return glib::ControlFlow::Continue;
            }

            let bg_changed = last_bg_sig.replace(Some(bg_sig)) != Some(bg_sig);
            let want_bg = bg_area.error().is_none()
                && (bg_changed || (anim_due && (has_bg_anim || (pointer_active && bg != BackgroundPreset::PureVoid))));
            if want_bg {
                bg_area.queue_render();
            }

            let lyric_changed = last_lyric_sig.replace(Some(lyric_sig)) != Some(lyric_sig);
            let want_lyric = show_stage_lyrics && (lyric_changed || (has_lyric_anim && anim_due));
            if want_lyric {
                if show_transcript {
                    update_transcript();
                } else {
                    lyric_area.queue_draw();
                }
            }

            if anim_due && (has_bg_anim || has_lyric_anim) {
                last_anim_draw.set(Some(now));
            }

            update_picker();
            let _ = (use_demo, previewing);

            glib::ControlFlow::Continue
        });
    }

    main_win.present();
}
