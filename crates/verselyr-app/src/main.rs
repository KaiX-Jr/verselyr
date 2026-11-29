mod ambient;
mod crisp_label;
mod engine;
mod gradient_wave;
mod kokonut_bg;
mod preferences;
mod progressive_blur;
mod renderer;
mod status_island;
mod style_gallery;
mod styles;
mod transcript_view;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gtk4::gdk;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CenterBox, ColorDialog,
    ColorDialogButton, CssProvider, DrawingArea, EventControllerKey, EventControllerMotion, FileDialog,
    GestureClick, Image, Orientation, Overlay, PolicyType, Scale, ScrolledWindow, Stack,
    StackTransitionType, Switch, ToggleButton, Widget,
};
use verselyr_core::model::{LyricPalette, RgbColor};

use crate::ambient::create_ambient_view;
use crate::crisp_label::{crisp_button, crisp_toggle_button, CrispLabel};
use crate::engine::{spawn_engine, AppState, EngineCommand};
use crate::gradient_wave::create_gradient_wave_area;
use crate::progressive_blur::ProgressiveBlurBox;
use crate::renderer::{
    artwork_to_cairo_surface, draw_lyrics, export_lyric_card_png, RenderConfig,
};
use crate::status_island::create_status_island;
use crate::style_gallery::create_style_gallery;
use crate::styles::{BackgroundPreset, LyricColorTheme, LyricFont, LyricStyle};
use crate::transcript_view::create_synced_transcript;

const APP_ID: &str = "xyz.verselyr.App";

const APP_CSS: &str = r#"
window.verselyr-main {
    background-color: #0e1014;
    color: #f5f6f8;
    font-family: "Inter", "Adwaita Sans", sans-serif;
}
window.verselyr-main .titlebar {
    background: #14161c;
    color: #f5f6f8;
}
window.verselyr-main .titlebar button {
    color: #f5f6f8;
}
window.verselyr-main button:focus-visible,
window.verselyr-main switch:focus-visible {
    outline: 2px solid rgba(245, 246, 248, 0.45);
    outline-offset: 2px;
}
.window-shade {
    background-image: linear-gradient(to bottom, rgba(9, 10, 13, 0.18),
        rgba(9, 10, 13, 0.04) 28%, rgba(9, 10, 13, 0.64) 64%, #0e1014 88%);
}
.theater-shade {
    background-image: none;
}
.top-glass-veil {
    background-image: linear-gradient(
        to bottom,
        rgba(12, 14, 20, 0.56) 0%,
        rgba(12, 14, 20, 0.26) 46%,
        rgba(12, 14, 20, 0.06) 80%,
        rgba(12, 14, 20, 0.0) 100%
    );
    opacity: 1;
    transition: opacity 280ms cubic-bezier(0.22, 1, 0.36, 1);
}
.top-glass-veil.veil-idle {
    opacity: 0.42;
}
.topbar {
    padding: 16px 24px 8px;
    opacity: 1;
    transition: opacity 280ms cubic-bezier(0.22, 1, 0.36, 1);
}
.topbar.topbar-idle {
    opacity: 0;
}
.reduce-motion .topbar, .reduce-motion .top-glass-veil,
.reduce-motion .toolbar-capsule > button, .reduce-motion .toolbar-capsule > togglebutton {
    transition: none;
}
.track-badge {
    background-color: rgba(24, 27, 36, 0.40);
    background-image: linear-gradient(
        180deg,
        rgba(255, 255, 255, 0.16) 0%,
        rgba(255, 255, 255, 0.04) 44%,
        rgba(12, 14, 20, 0.24) 100%
    );
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-top-color: rgba(255, 255, 255, 0.28);
    border-bottom-color: rgba(255, 255, 255, 0.07);
    border-radius: 10px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.20), 0 8px 24px rgba(0, 0, 0, 0.26);
    padding: 4px 12px 4px 4px;
    min-height: 28px;
}
.track-title {
    font-size: 13px;
    font-weight: 500;
    color: #f5f6f8;
}
.track-artist {
    font-size: 12px;
    font-weight: 400;
    color: #8c93a4;
}
.toolbar-capsule {
    background-color: rgba(24, 27, 36, 0.40);
    background-image: linear-gradient(
        180deg,
        rgba(255, 255, 255, 0.16) 0%,
        rgba(255, 255, 255, 0.04) 44%,
        rgba(12, 14, 20, 0.24) 100%
    );
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-top-color: rgba(255, 255, 255, 0.28);
    border-bottom-color: rgba(255, 255, 255, 0.07);
    border-radius: 11px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.20), 0 8px 24px rgba(0, 0, 0, 0.26);
    padding: 4px;
}
.toolbar-capsule > togglebutton, .toolbar-capsule > button {
    background: transparent;
    color: #b8becc;
    border: none;
    box-shadow: none;
    border-radius: 7px;
    min-height: 28px;
    min-width: 28px;
    padding: 4px 12px;
    font-size: 13px;
    font-weight: 500;
    transition: background-color 160ms ease, color 160ms ease;
}
.toolbar-capsule > togglebutton:hover, .toolbar-capsule > button:hover,
.toolbar-capsule > togglebutton:checked, .toolbar-capsule > button.pill-btn-active {
    background: rgba(255, 255, 255, 0.14);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.22);
    color: #f5f6f8;
}
.toolbar-capsule > button.icon-control {
    padding: 4px 8px;
}
.status-trigger, .status-trigger:hover, .status-trigger:active {
    background: transparent;
    border: none;
    box-shadow: none;
    padding: 0;
}
.floating-card {
    background-color: rgba(22, 24, 32, 0.80);
    background-image: linear-gradient(
        180deg,
        rgba(255, 255, 255, 0.11) 0%,
        rgba(255, 255, 255, 0.03) 26%,
        rgba(12, 14, 20, 0.24) 100%
    );
    color: #f5f6f8;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-top-color: rgba(255, 255, 255, 0.26);
    border-radius: 14px;
    padding: 14px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 16px 36px rgba(0, 0, 0, 0.44);
}
.high-contrast .floating-card {
    background: #14161c;
}
.high-contrast .muted {
    color: #a3a8b6;
}
.floating-card.choice-card {
    padding: 8px;
}
.floating-card .choice-button {
    background: transparent;
    color: #b8becc;
    border: none;
    box-shadow: none;
    border-radius: 8px;
    padding: 8px 12px;
    font-size: 13px;
    font-weight: 400;
}
.floating-card .choice-button:hover, .floating-card .choice-button:checked {
    background: rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
    color: #f5f6f8;
}
.ink-strip {
    background: rgba(14, 16, 22, 0.60);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 8px;
    padding: 2px;
}
.ink-strip > togglebutton {
    background: transparent;
    color: #9ba2b2;
    border: none;
    box-shadow: none;
    border-radius: 6px;
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
}
.ink-strip > togglebutton:hover, .ink-strip > togglebutton:checked {
    background: rgba(255, 255, 255, 0.12);
    color: #f5f6f8;
}
.choice-button image { opacity: 0; }
.choice-button:checked image { opacity: 1; }
.pill-btn {
    background: #1c1f27;
    color: #f5f6f8;
    border-radius: 8px;
    padding: 6px 16px;
    border: 1px solid rgba(245, 246, 248, 0.08);
    font-size: 13px;
    font-weight: 500;
    box-shadow: none;
}
.pill-btn:hover {
    background: #242832;
}
.pill-btn-active {
    background: #242832;
    border: 1px solid rgba(245, 246, 248, 0.30);
    color: #f5f6f8;
}
.hairline-sep {
    min-height: 1px;
    background-color: rgba(245, 246, 248, 0.08);
}
.keycap {
    background-color: #0e1014;
    border: 1px solid rgba(245, 246, 248, 0.14);
    border-radius: 4px;
    padding: 2px 6px;
    font-family: "JetBrainsMono Nerd Font", "JetBrains Mono", monospace;
    font-size: 11px;
    font-weight: 500;
    color: #a3a8b6;
}
.style-caption { padding: 4px 32px 12px; }
.style-title {
    font-family: "Inter", "Adwaita Sans", sans-serif;
    font-weight: 500;
    font-size: 28px;
    letter-spacing: -0.02em;
    color: #f5f6f8;
}
.style-description { color: #a3a8b6; font-size: 14px; font-weight: 400; }
.select-style {
    background: #f5f6f8;
    color: #090a0d;
    border: 1px solid #f5f6f8;
    border-radius: 8px;
    padding: 6px 16px;
    font-size: 13px;
    font-weight: 500;
}
.select-style:hover { background: #e3e6ed; color: #090a0d; }
.select-style:disabled {
    background: #1c1f27;
    border-color: rgba(245, 246, 248, 0.08);
    color: #767c8c;
}
.preview-arrow, .style-dot {
    background: transparent;
    border: none;
    box-shadow: none;
    color: #a3a8b6;
}
.preview-arrow { min-width: 36px; min-height: 36px; border-radius: 8px; }
.preview-arrow image { -gtk-icon-size: 20px; }
.preview-arrow:hover { background: #1c1f27; color: #f5f6f8; }
.style-dot { min-width: 12px; min-height: 16px; padding: 0; }
.style-dot > box { min-width: 4px; min-height: 4px; border-radius: 2px; background-color: rgba(245, 246, 248, 0.24); }
.style-dot:hover > box, .style-dot-active > box { background-color: #f5f6f8; }
.drawer-bar {
    background-color: #090a0d;
    border-top: 1px solid rgba(245, 246, 248, 0.08);
    padding: 16px 24px 20px;
}
.style-card {
    background: #14161c;
    color: #a3a8b6;
    border-radius: 12px;
    border: 1px solid rgba(245, 246, 248, 0.08);
    box-shadow: none;
    padding: 4px;
}
.style-card label { font-weight: 500; font-size: 13px; }
.style-card:hover { border-color: rgba(245, 246, 248, 0.28); color: #f5f6f8; }
.style-card-active, .style-card-active:hover {
    background: #1c1f27;
    border-color: rgba(245, 246, 248, 0.42);
    color: #f5f6f8;
}
.muted {
    color: #767c8c;
    font-size: 12px;
    font-weight: 400;
}
.section-title {
    font-size: 16px;
    font-weight: 500;
    color: #f5f6f8;
}
"#;

fn main() -> glib::ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &Application) {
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
    let cmd_tx = spawn_engine(Arc::clone(&state));
    let (
        init_win_size,
        init_scale,
        init_font,
        init_bg,
        init_color_theme,
        init_uncensored,
        init_demo,
        init_keep_awake,
        init_reduced_motion,
        init_high_contrast,
        init_custom_pal,
    ) = {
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
            g.text_scale,
            g.font,
            g.background,
            g.color_theme,
            g.prefer_uncensored,
            g.demo_mode,
            g.keep_awake,
            g.reduced_motion,
            g.high_contrast,
            g.custom_palette,
        )
    };

    let main_win = ApplicationWindow::builder()
        .application(app)
        .title(concat!("Verselyr v", env!("CARGO_PKG_VERSION")))
        .default_width(init_win_size.0)
        .default_height(init_win_size.1)
        .build();
    main_win.add_css_class("verselyr-main");

    let window_stack = Overlay::new();
    let wave_area = create_gradient_wave_area(Arc::clone(&state));
    let wave_offload = gtk4::GraphicsOffload::new(Some(&wave_area));
    wave_offload.set_hexpand(true);
    wave_offload.set_vexpand(true);
    window_stack.set_child(Some(&wave_offload));
    let ambient = create_ambient_view(Arc::clone(&state));
    window_stack.add_overlay(&ambient.artwork);
    let shade = GtkBox::new(Orientation::Vertical, 0);
    shade.add_css_class("window-shade");
    shade.add_css_class("theater-shade");
    shade.set_visible(false);
    shade.set_can_target(false);
    window_stack.add_overlay(&shade);

    let ui_root = Overlay::new();
    ui_root.set_hexpand(true);
    ui_root.set_vexpand(true);

    let top_glass_veil = GtkBox::new(Orientation::Vertical, 0);
    top_glass_veil.add_css_class("top-glass-veil");
    top_glass_veil.set_hexpand(true);
    top_glass_veil.set_valign(Align::Start);
    top_glass_veil.set_size_request(-1, 116);
    top_glass_veil.set_can_target(false);

    let topbar = GtkBox::new(Orientation::Vertical, 8);
    topbar.add_css_class("topbar");
    topbar.set_valign(Align::Start);
    let topbar_row = CenterBox::new();
    topbar.append(&topbar_row);

    // Top-left content-first track badge (album cover thumb + song · artist)
    let track_badge = GtkBox::new(Orientation::Horizontal, 8);
    track_badge.add_css_class("track-badge");
    track_badge.set_valign(Align::Center);
    let cover_thumb = DrawingArea::new();
    cover_thumb.set_content_width(28);
    cover_thumb.set_content_height(28);
    {
        let state = Arc::clone(&state);
        let mut cached_ver = u64::MAX;
        let mut cached_surface: Option<gtk4::cairo::ImageSurface> = None;
        let thumb_drawer = RefCell::new(move |cr: &gtk4::cairo::Context, w: f64, h: f64| {
            let (ver, art_opt, accent) = {
                let guard = state.lock().unwrap();
                let use_demo = guard.using_preview();
                let pal = guard.effective_palette(use_demo);
                (
                    if use_demo { 0 } else { guard.artwork_version },
                    guard.artwork.as_ref().filter(|_| !use_demo).cloned(),
                    pal.highlight,
                )
            };
            if ver != cached_ver {
                cached_ver = ver;
                cached_surface = art_opt.as_deref().and_then(artwork_to_cairo_surface);
            }
            let r = 4.0_f64;
            let tau = std::f64::consts::TAU;
            cr.new_sub_path();
            cr.arc(w - r, r, r, -tau * 0.25, 0.0);
            cr.arc(w - r, h - r, r, 0.0, tau * 0.25);
            cr.arc(r, h - r, r, tau * 0.25, tau * 0.5);
            cr.arc(r, r, r, tau * 0.5, tau * 0.75);
            cr.close_path();
            cr.clip();
            if let Some(ref surf) = cached_surface {
                let sx = w / f64::from(surf.width().max(1));
                let sy = h / f64::from(surf.height().max(1));
                let sc = sx.max(sy);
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
                cr.set_source_rgb(28.0 / 255.0, 31.0 / 255.0, 39.0 / 255.0);
                let _ = cr.paint();
                cr.set_source_rgba(
                    accent.r as f64 / 255.0,
                    accent.g as f64 / 255.0,
                    accent.b as f64 / 255.0,
                    0.85,
                );
                cr.arc(w * 0.5, h * 0.5, 4.0, 0.0, tau);
                let _ = cr.fill();
            }
        });
        cover_thumb.set_draw_func(move |_, cr, w, h| thumb_drawer.borrow_mut()(cr, f64::from(w), f64::from(h)));
    }
    let track_title_lbl = CrispLabel::new(Some("Demo track"));
    track_title_lbl.add_css_class("track-title");
    track_title_lbl.set_xalign(0.0);
    track_title_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    track_title_lbl.set_max_width_chars(24);
    let track_artist_lbl = CrispLabel::new(Some(""));
    track_artist_lbl.add_css_class("track-artist");
    track_artist_lbl.set_xalign(0.0);
    track_artist_lbl.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    track_artist_lbl.set_max_width_chars(18);
    track_badge.append(&cover_thumb);
    track_badge.append(&track_title_lbl);
    track_badge.append(&track_artist_lbl);
    topbar_row.set_start_widget(Some(&track_badge));

    let settings = GtkBox::new(Orientation::Horizontal, 4);
    settings.set_valign(Align::Center);
    settings.set_halign(Align::Center);
    settings.add_css_class("toolbar-capsule");
    topbar_row.set_center_widget(Some(&settings));
    let utilities = GtkBox::new(Orientation::Horizontal, 8);
    let utility_buttons = GtkBox::new(Orientation::Horizontal, 4);
    utility_buttons.set_valign(Align::Center);
    utility_buttons.add_css_class("toolbar-capsule");
    utilities.append(&utility_buttons);
    topbar_row.set_end_widget(Some(&utilities));

    // Size overlay panel
    let size_box = GtkBox::new(Orientation::Vertical, 8);
    let size_lbl = CrispLabel::new(Some(&format!("Scale: {}%", (init_scale * 100.0).round() as i32)));
    size_lbl.set_xalign(0.0);
    let size_scale = Scale::with_range(Orientation::Horizontal, 0.7, 1.8, 0.05);
    size_scale.set_value(init_scale);
    size_scale.set_size_request(210, -1);
    {
        let state = Arc::clone(&state);
        let lbl = size_lbl.clone();
        size_scale.connect_value_changed(move |s| {
            let v = s.value();
            lbl.set_text(&format!("Scale: {}%", (v * 100.0).round() as i32));
            let mut g = state.lock().unwrap();
            g.text_scale = v;
            g.save_preferences();
        });
    }
    let size_reset = crisp_button("Reset");
    size_reset.add_css_class("pill-btn");
    {
        let scale = size_scale.clone();
        size_reset.connect_clicked(move |_| scale.set_value(1.0));
    }
    size_box.append(&size_lbl);
    size_box.append(&size_scale);
    size_box.append(&size_reset);
    let size_btn = toggle_tab("Size");
    settings.append(&size_btn);
    let size_card = wrap_floating_card(&size_box, false, Align::Center, 0);

    let font_btn = toggle_tab("Font");
    settings.append(&font_btn);
    let (font_card, font_close_cb_slot) = {
        let state = Arc::clone(&state);
        choice_card(
            LyricFont::ALL.map(|font| (font.label(), font)),
            init_font,
            move |font| {
                let mut g = state.lock().unwrap();
                g.font = font;
                g.save_preferences();
            },
        )
    };

    let bg_btn = toggle_tab("Background");
    settings.append(&bg_btn);
    let (bg_card, bg_close_cb_slot) = {
        let state = Arc::clone(&state);
        choice_card(
            BackgroundPreset::ALL.map(|bg| (bg.label(), bg)),
            init_bg,
            move |bg| {
                let mut g = state.lock().unwrap();
                g.background = bg;
                g.save_preferences();
            },
        )
    };

    // Aesthetics overlay panel
    let aes_box = GtkBox::new(Orientation::Vertical, 12);

    let ink_lbl = CrispLabel::new(Some("Lyric ink"));
    ink_lbl.add_css_class("muted");
    ink_lbl.set_xalign(0.0);
    let ink_strip = GtkBox::new(Orientation::Horizontal, 2);
    ink_strip.add_css_class("ink-strip");
    ink_strip.set_homogeneous(true);
    let updating_ink = Rc::new(Cell::new(false));
    let mut ink_buttons: Vec<(LyricColorTheme, ToggleButton)> = Vec::new();
    for preset in LyricColorTheme::PRESETS {
        let btn = crisp_toggle_button(preset.label());
        btn.set_active(preset == init_color_theme);
        ink_strip.append(&btn);
        ink_buttons.push((preset, btn));
    }
    let sync_ink_buttons: Rc<dyn Fn(LyricColorTheme)> = {
        let buttons = ink_buttons.clone();
        let upd = Rc::clone(&updating_ink);
        Rc::new(move |target| {
            upd.set(true);
            for (preset, btn) in &buttons {
                btn.set_active(*preset == target);
            }
            upd.set(false);
        })
    };
    for (preset, btn) in &ink_buttons {
        let preset = *preset;
        let state = Arc::clone(&state);
        let upd = Rc::clone(&updating_ink);
        let sync_btns = Rc::clone(&sync_ink_buttons);
        btn.connect_toggled(move |b| {
            if upd.get() {
                return;
            }
            if b.is_active() {
                {
                    let mut guard = state.lock().unwrap();
                    guard.color_theme = preset;
                    guard.auto_sync_colors = preset == LyricColorTheme::AlbumTint;
                    guard.save_preferences();
                }
                sync_btns(preset);
            } else {
                // Keep at least one option selected when clicking the active preset tab.
                let cur = state.lock().unwrap().color_theme;
                if cur == preset {
                    upd.set(true);
                    b.set_active(true);
                    upd.set(false);
                }
            }
        });
    }
    aes_box.append(&ink_lbl);
    aes_box.append(&ink_strip);

    let uncensor_row = GtkBox::new(Orientation::Horizontal, 12);
    let uncensor_lbl = CrispLabel::new(Some("Explicit lyrics"));
    uncensor_lbl.set_hexpand(true);
    uncensor_lbl.set_xalign(0.0);
    let uncensor_sw = Switch::new();
    uncensor_sw.set_active(init_uncensored);
    {
        let tx = cmd_tx.clone();
        let state = Arc::clone(&state);
        uncensor_sw.connect_state_set(move |_, active| {
            {
                let mut g = state.lock().unwrap();
                g.prefer_uncensored = active;
                g.save_preferences();
            }
            let _ = tx.send(EngineCommand::SetUncensored(active));
            glib::Propagation::Proceed
        });
    }
    uncensor_row.append(&uncensor_lbl);
    uncensor_row.append(&uncensor_sw);
    aes_box.append(&uncensor_row);

    let demo_row = GtkBox::new(Orientation::Horizontal, 12);
    let demo_lbl = CrispLabel::new(Some("Demo track"));
    demo_lbl.set_hexpand(true);
    demo_lbl.set_xalign(0.0);
    let demo_sw = Switch::new();
    demo_sw.set_active(init_demo);
    {
        let state = Arc::clone(&state);
        demo_sw.connect_state_set(move |_, active| {
            let mut g = state.lock().unwrap();
            if g.demo_mode != active {
                g.set_demo_mode(active);
                g.save_preferences();
            }
            glib::Propagation::Proceed
        });
    }
    demo_row.append(&demo_lbl);
    demo_row.append(&demo_sw);
    aes_box.append(&demo_row);

    let try_demo: Rc<dyn Fn()> = {
        let state = Arc::clone(&state);
        Rc::new(move || {
            let mut guard = state.lock().unwrap();
            guard.set_demo_mode(true);
            guard.save_preferences();
        })
    };
    let use_player: Rc<dyn Fn()> = {
        let state = Arc::clone(&state);
        Rc::new(move || {
            let mut guard = state.lock().unwrap();
            guard.set_demo_mode(false);
            guard.save_preferences();
        })
    };
    let import_lyrics: Rc<dyn Fn()> = {
        let window = main_win.downgrade();
        let state = Arc::clone(&state);
        let tx = cmd_tx.clone();
        Rc::new(move || {
            let Some(window) = window.upgrade() else { return };
            let revision = {
                let guard = state.lock().unwrap();
                guard.active_bus_name.as_ref().map(|_| guard.track_revision)
            };
            let dialog = FileDialog::builder().title("Open timed lyrics").accept_label("Load lyrics").build();
            let filter = gtk4::FileFilter::new();
            filter.set_name(Some("LRC lyrics"));
            filter.add_suffix("lrc");
            dialog.set_default_filter(Some(&filter));
            let filters = gtk4::gio::ListStore::new::<gtk4::FileFilter>();
            filters.append(&filter);
            dialog.set_filters(Some(&filters));
            let tx = tx.clone();
            let state = Arc::clone(&state);
            dialog.open(Some(&window), gtk4::gio::Cancellable::NONE, move |result| {
                if let Ok(file) = result {
                    if let Some(path) = file.path() {
                        let _ = tx.send(EngineCommand::ImportLyrics { path, track_revision: revision });
                    } else {
                        state.lock().unwrap().set_toast("Choose a local LRC file");
                    }
                }
            });
        })
    };

    let awake_row = GtkBox::new(Orientation::Horizontal, 12);
    let awake_lbl = CrispLabel::new(Some("Keep screen awake"));
    awake_lbl.set_hexpand(true);
    awake_lbl.set_xalign(0.0);
    let awake_sw = Switch::new();
    awake_sw.set_active(init_keep_awake);
    {
        let state = Arc::clone(&state);
        awake_sw.connect_state_set(move |_, active| {
            let mut g = state.lock().unwrap();
            g.keep_awake = active;
            g.save_preferences();
            glib::Propagation::Proceed
        });
    }
    awake_row.append(&awake_lbl);
    awake_row.append(&awake_sw);
    aes_box.append(&awake_row);

    let reduced_row = GtkBox::new(Orientation::Horizontal, 12);
    let reduced_lbl = CrispLabel::new(Some("Reduce motion"));
    reduced_lbl.set_hexpand(true);
    reduced_lbl.set_xalign(0.0);
    let reduced_sw = Switch::new();
    reduced_sw.update_property(&[gtk4::accessible::Property::Label("Reduce motion")]);
    reduced_sw.set_active(init_reduced_motion);
    {
        let state = Arc::clone(&state);
        reduced_sw.connect_state_set(move |_, active| {
            let mut g = state.lock().unwrap();
            g.reduced_motion = active;
            g.save_preferences();
            glib::Propagation::Proceed
        });
    }
    reduced_row.append(&reduced_lbl);
    reduced_row.append(&reduced_sw);
    aes_box.append(&reduced_row);

    let contrast_row = GtkBox::new(Orientation::Horizontal, 12);
    let contrast_lbl = CrispLabel::new(Some("High contrast"));
    contrast_lbl.set_hexpand(true);
    contrast_lbl.set_xalign(0.0);
    let contrast_sw = Switch::new();
    contrast_sw.update_property(&[gtk4::accessible::Property::Label("High contrast")]);
    contrast_sw.set_active(init_high_contrast);
    {
        let state = Arc::clone(&state);
        contrast_sw.connect_state_set(move |_, active| {
            let mut g = state.lock().unwrap();
            g.high_contrast = active;
            g.save_preferences();
            glib::Propagation::Proceed
        });
    }
    contrast_row.append(&contrast_lbl);
    contrast_row.append(&contrast_sw);
    aes_box.append(&contrast_row);

    let color_dlg = ColorDialog::new();
    let defaults = LyricPalette::default();

    let mut color_buttons = Vec::new();
    let color_fields: [(&str, RgbColor, fn(&mut LyricPalette) -> &mut RgbColor); 3] = [
        ("Lyric text", init_custom_pal.text, |palette| &mut palette.text),
        ("Highlight", init_custom_pal.highlight, |palette| {
            &mut palette.highlight
        }),
        ("Secondary text", init_custom_pal.secondary, |palette| {
            &mut palette.secondary
        }),
    ];
    for (label, initial_val, field) in color_fields {
        let row = GtkBox::new(Orientation::Horizontal, 12);
        let label = CrispLabel::new(Some(label));
        label.set_hexpand(true);
        label.set_xalign(0.0);
        let button = ColorDialogButton::new(Some(color_dlg.clone()));
        button.set_rgba(&rgb_to_rgba(initial_val));
        let state = Arc::clone(&state);
        let sync_btns = Rc::clone(&sync_ink_buttons);
        let syncing = Rc::new(Cell::new(false));
        button.connect_rgba_notify(move |button| {
            if syncing.get() {
                return;
            }
            {
                let mut guard = state.lock().unwrap();
                *field(&mut guard.custom_palette) = rgba_to_rgb(&button.rgba());
                guard.auto_sync_colors = false;
                guard.color_theme = LyricColorTheme::Custom;
                guard.save_preferences();
            }
            sync_btns(LyricColorTheme::Custom);
        });
        row.append(&label);
        row.append(&button);
        aes_box.append(&row);
        color_buttons.push(button);
    }

    let reset_colors_btn = crisp_button("Reset colors");
    reset_colors_btn.add_css_class("pill-btn");
    {
        let state = Arc::clone(&state);
        let sync_btns = Rc::clone(&sync_ink_buttons);
        let reset_pairs = [
            (color_buttons[0].clone(), defaults.text),
            (color_buttons[1].clone(), defaults.highlight),
            (color_buttons[2].clone(), defaults.secondary),
        ];
        reset_colors_btn.connect_clicked(move |_| {
            for (button, default) in &reset_pairs {
                button.set_rgba(&rgb_to_rgba(*default));
            }
            {
                let mut guard = state.lock().unwrap();
                guard.custom_palette = LyricPalette::default();
                guard.auto_sync_colors = true;
                guard.color_theme = LyricColorTheme::AlbumTint;
                guard.save_preferences();
            }
            sync_btns(LyricColorTheme::AlbumTint);
        });
    }
    aes_box.append(&reset_colors_btn);
    aes_box.append(&ambient.settings);

    let aes_scroll = ScrolledWindow::new();
    aes_scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    aes_scroll.set_propagate_natural_width(true);
    aes_scroll.set_propagate_natural_height(true);
    aes_scroll.set_max_content_height(420);
    aes_scroll.set_child(Some(&aes_box));
    let aes_btn = toggle_tab("Aesthetics");
    settings.append(&aes_btn);
    let aes_card = wrap_floating_card(&aes_scroll, false, Align::Center, 0);

    let transcript_btn = icon_button("view-list-symbolic", "Transcript (L)");
    utility_buttons.append(&transcript_btn);
    let theater_btn = icon_button("view-grid-symbolic", "Styles (T)");
    utility_buttons.append(&theater_btn);
    let fs_btn = icon_button("view-fullscreen-symbolic", "Fullscreen (F11)");
    {
        let win = main_win.downgrade();
        fs_btn.connect_clicked(move |_| {
            if let Some(win) = win.upgrade() {
                if win.is_fullscreen() {
                    win.unfullscreen();
                } else {
                    win.fullscreen();
                }
            }
        });
    }
    utility_buttons.append(&fs_btn);

    // Share/Export callbacks (Copy active line + Save 1600x900 PNG card)
    let on_copy_line: Rc<dyn Fn()> = {
        let state = Arc::clone(&state);
        Rc::new(move || {
            let now = Instant::now();
            let copied = {
                let mut guard = state.lock().unwrap();
                let use_demo = guard.using_preview();
                let pos = if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
                };
                let trk = if use_demo {
                    Some(guard.preview_track())
                } else {
                    guard.live_track.as_ref()
                };
                let msg = trk.and_then(|t| {
                    t.active_at(pos).map(|(li, _)| {
                        let line = t.lines[li].plain_text();
                        if t.artist.is_empty() {
                            format!("\"{}\" — {}", line.trim(), t.title)
                        } else {
                            format!("\"{}\" — {}, {}", line.trim(), t.artist, t.title)
                        }
                    })
                });
                if msg.is_some() {
                    guard.set_toast("Copied lyric line");
                } else {
                    guard.set_toast("No active line yet");
                }
                msg
            };
            if let (Some(text), Some(display)) = (copied, gdk::Display::default()) {
                display.clipboard().set_text(&text);
            }
        })
    };

    let on_save_card: Rc<dyn Fn()> = {
        let state = Arc::clone(&state);
        Rc::new(move || {
            let now = Instant::now();
            let (cfg, trk_opt, pos, slug) = {
                let mut guard = state.lock().unwrap();
                let use_demo = guard.using_preview();
                let pos = if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
                };
                let trk = if use_demo {
                    Some(guard.preview_track().clone())
                } else {
                    guard.live_track.clone()
                };
                let dur = guard.active_duration_ms(use_demo);
                let cfg = RenderConfig {
                    style: guard.style_preview.map_or(guard.style, |(s, _)| s),
                    font: guard.font,
                    text_scale: guard.text_scale,
                    palette: guard.effective_palette(use_demo),
                    audio_level: f64::from(guard.ambient_level),
                    artwork: if use_demo { None } else { guard.artwork.clone() },
                    duration_ms: Some(dur),
                    reduced_motion: false,
                };
                let raw_name = trk
                    .as_ref()
                    .map(|t| t.title.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "verselyr".to_string());
                let clean: String = raw_name
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect();
                let sec = pos / 1000;
                (cfg, trk, pos, format!("Verselyr-{}-{:02}m{:02}s.png", clean.trim_matches('-'), sec / 60, sec % 60))
            };
            if trk_opt.is_none() {
                state.lock().unwrap().set_toast("No lyrics to export");
                return;
            }
            let base = gtk4::glib::user_special_dir(gtk4::glib::UserDirectory::Pictures)
                .unwrap_or_else(gtk4::glib::home_dir);
            let out_path = base.join("Verselyr").join(slug);
            let res = export_lyric_card_png(&out_path, trk_opt.as_ref(), pos, &cfg);
            let mut guard = state.lock().unwrap();
            match res {
                Ok(()) => guard.set_toast("Saved PNG card"),
                Err(_) => guard.set_toast("Card save failed"),
            }
        })
    };

    // Kokonut UI Status Island in top right
    let island = create_status_island(
        Arc::clone(&state),
        cmd_tx.clone(),
        Rc::clone(&on_copy_line),
        Rc::clone(&on_save_card),
        Rc::clone(&import_lyrics),
        use_player,
    );
    utilities.append(&island.root);

    // Center Stage Stack wrapped in GPU ProgressiveBlurBox so lyrics rising to the top blur smoothly
    let stage_stack = Stack::new();
    stage_stack.set_size_request(-1, 240);
    stage_stack.set_hexpand(true);
    stage_stack.set_vexpand(true);
    stage_stack.set_transition_type(StackTransitionType::Crossfade);
    stage_stack.set_transition_duration(220);

    let stage_area = DrawingArea::new();
    stage_area.set_hexpand(true);
    stage_area.set_vexpand(true);
    {
        let state = Arc::clone(&state);
        stage_area.set_draw_func(move |_area, cr, w, h| {
            tracing::trace!(target: "verselyr::render", "Lyric frame");
            let mut guard = state.lock().unwrap();
            let now = Instant::now();
            let preview = guard.style_preview;
            let use_demo = preview.is_some() || guard.using_preview();
            let pos = if let Some((style, started)) = preview {
                let start_ms = if style == LyricStyle::MessagesThread {
                    15_600
                } else {
                    500
                };
                if guard.reduced_motion {
                    start_ms
                } else {
                    (now.duration_since(started).as_millis() as u64 + start_ms)
                        % guard.demo_duration_ms.max(1)
                }
            } else if use_demo {
                guard.tick_preview(now)
            } else {
                guard.live_clock.effective_position_ms(now)
            };
            let dur = if preview.is_some() { guard.demo_duration_ms } else { guard.active_duration_ms(use_demo) };
            let cfg = RenderConfig {
                style: preview.map_or(guard.style, |(style, _)| style),
                font: guard.font,
                text_scale: guard.text_scale,
                palette: guard.effective_palette(use_demo),
                audio_level: f64::from(guard.ambient_level),
                artwork: if use_demo { None } else { guard.artwork.clone() },
                duration_ms: Some(dur),
                reduced_motion: guard.reduced_motion,
            };
            let track_ref = if preview.is_some() {
                Some(&guard.demo_track)
            } else if use_demo {
                Some(guard.preview_track())
            } else {
                guard.live_track.as_ref()
            };
            draw_lyrics(cr, w as f64, h as f64, track_ref, pos, &cfg);
        });
    }

    let transcript = create_synced_transcript(Arc::clone(&state), cmd_tx.clone());
    stage_stack.add_named(&stage_area, Some("lyrics"));
    stage_stack.add_named(&transcript.root, Some("transcript"));
    stage_stack.set_visible_child_name("lyrics");
    let blur_box = ProgressiveBlurBox::new(&stage_stack, 132.0);
    let stage = Overlay::new();
    stage.set_vexpand(true);
    stage.set_child(Some(&blur_box));
    let empty_stage = GtkBox::new(Orientation::Vertical, 12);
    empty_stage.add_css_class("floating-card");
    empty_stage.set_halign(Align::Center);
    empty_stage.set_valign(Align::Center);
    let empty_heading = gtk4::Label::new(Some("No player connected"));
    empty_heading.add_css_class("section-title");
    let empty_detail = gtk4::Label::new(Some("Start a song in Spotify, your browser, or another MPRIS player."));
    empty_detail.add_css_class("muted");
    empty_detail.set_wrap(true);
    empty_detail.set_max_width_chars(43);
    empty_detail.set_justify(gtk4::Justification::Center);
    let empty_actions = GtkBox::new(Orientation::Horizontal, 8);
    empty_actions.set_halign(Align::Center);
    for (label, action) in [("Try demo", try_demo), ("Load .lrc…", import_lyrics)] {
        let button = crisp_button(label);
        button.add_css_class("pill-btn");
        button.connect_clicked(move |_| action());
        empty_actions.append(&button);
    }
    empty_stage.append(&empty_heading);
    empty_stage.append(&empty_detail);
    empty_stage.append(&empty_actions);
    empty_stage.set_visible(!init_demo);
    stage.add_overlay(&empty_stage);
    stage.add_overlay(&top_glass_veil);
    ui_root.set_child(Some(&stage));

    // Interactive pointer gestures on stage for Rain Glass fog wipe, Ink fluid stir/drop, Caustics ripples, Metaballs swirl
    {
        let last_ptr: Rc<RefCell<Option<(f64, f64, Instant)>>> = Rc::new(RefCell::new(None));
        let click_ctl = GestureClick::new();
        {
            let st = Arc::clone(&state);
            let sa = stage_area.clone();
            let lp = Rc::clone(&last_ptr);
            let win_dc = main_win.downgrade();
            click_ctl.connect_pressed(move |_, n_press, x, y| {
                if n_press == 2 {
                    if let Some(w) = win_dc.upgrade() {
                        if w.is_fullscreen() {
                            w.unfullscreen();
                            return;
                        }
                    }
                }
                let w = sa.width().max(1) as f32;
                let h = sa.height().max(1) as f32;
                let x01 = (x as f32 / w).clamp(0.0, 1.0);
                let y01 = (y as f32 / h).clamp(0.0, 1.0);
                *lp.borrow_mut() = Some((x, y, Instant::now()));
                let mut guard = st.lock().unwrap();
                if !guard.effective_background().accepts_pointer() {
                    return;
                }
                guard.pointer_down = true;
                match guard.background {
                    BackgroundPreset::Caustics => guard.pending_ripples.push([x01, y01, 1.4]),
                    BackgroundPreset::RainGlass => guard.pending_wipes.push([x01, y01, x01, y01]),
                    BackgroundPreset::Ink => guard.pending_splats.push([x01, 1.0 - y01, 0.0, 0.0, 1.0]),
                    _ => {}
                }
            });
        }
        {
            let st = Arc::clone(&state);
            click_ctl.connect_released(move |_, _, _, _| {
                st.lock().unwrap().pointer_down = false;
            });
        }
        stage_area.add_controller(click_ctl);

        let motion = EventControllerMotion::new();
        {
            let st_move = Arc::clone(&state);
            let sa_move = stage_area.clone();
            let lp = Rc::clone(&last_ptr);
            motion.connect_motion(move |_, x, y| {
                let w = sa_move.width().max(1) as f32;
                let h = sa_move.height().max(1) as f32;
                let x01 = (x as f32 / w).clamp(0.0, 1.0);
                let y01 = (y as f32 / h).clamp(0.0, 1.0);
                let nx = x01 * 2.0 - 1.0;
                let ny = -(y01 * 2.0 - 1.0);
                let now = Instant::now();

                let mut prev = lp.borrow_mut();
                let mut guard = st_move.lock().unwrap();
                guard.pointer_norm = [nx, ny];
                guard.pointer_inside = true;
                if !guard.effective_background().accepts_pointer() {
                    *prev = None;
                    return;
                }

                if let Some((lx, ly, lt)) = *prev {
                    let dx = (x - lx) as f32;
                    let dy = (y - ly) as f32;
                    let dist = dx.hypot(dy);
                    let dt_ms = now.duration_since(lt).as_secs_f32() * 1000.0;
                    if guard.background == BackgroundPreset::RainGlass && guard.pointer_down {
                        guard.pending_wipes.push([
                            (lx as f32 / w).clamp(0.0, 1.0),
                            (ly as f32 / h).clamp(0.0, 1.0),
                            x01,
                            y01,
                        ]);
                    }
                    if dist > 2.0 && dt_ms > 0.5 {
                        let speed = dist / dt_ms;
                        if guard.background == BackgroundPreset::Caustics && speed > 0.30 {
                            guard
                                .pending_ripples
                                .push([x01, y01, (speed * 0.25).min(0.45)]);
                        }
                        if guard.background == BackgroundPreset::Ink {
                            guard.pending_splats.push([
                                x01,
                                1.0 - y01,
                                (dx / w) * 5200.0,
                                (-dy / h) * 5200.0,
                                0.0,
                            ]);
                        }
                    }
                }
                *prev = Some((x, y, now));
            });
        }
        {
            let st_leave = Arc::clone(&state);
            let lp = Rc::clone(&last_ptr);
            motion.connect_leave(move |_| {
                *lp.borrow_mut() = None;
                let mut guard = st_leave.lock().unwrap();
                guard.pointer_inside = false;
                guard.pointer_down = false;
            });
        }
        stage_area.add_controller(motion);
    }

    let (init_style, init_shuffle, demo) = {
        let guard = state.lock().unwrap();
        (guard.style, guard.style_shuffle, guard.demo_track.clone())
    };
    let last_lyric_style = Rc::new(Cell::new(init_style));
    let finish_preview = {
        let state = Arc::clone(&state);
        let stack = stage_stack.clone();
        let transcript_btn = transcript_btn.downgrade();
        let last_style = Rc::clone(&last_lyric_style);
        Rc::new(move |selection: Option<LyricStyle>, lock_style: bool| {
            let (style, shuffle) = {
                let mut guard = state.lock().unwrap();
                guard.style_preview = None;
                if let Some(style) = selection {
                    guard.style = style;
                    if lock_style {
                        guard.style_shuffle = false;
                    }
                    guard.save_preferences();
                }
                guard.transcript_open = guard.style == LyricStyle::SyncedTranscript;
                (guard.style, guard.style_shuffle)
            };
            let transcript = style == LyricStyle::SyncedTranscript;
            if !transcript {
                last_style.set(style);
            }
            stack.set_visible_child_name(if transcript { "transcript" } else { "lyrics" });
            if let Some(button) = transcript_btn.upgrade() {
                if transcript {
                    button.add_css_class("pill-btn-active");
                } else {
                    button.remove_css_class("pill-btn-active");
                }
            }
            (style, shuffle)
        })
    };

    let gallery = create_style_gallery(
        demo,
        init_style,
        init_shuffle,
        {
            let state = Arc::clone(&state);
            let stack = stage_stack.clone();
            let transcript_btn = transcript_btn.downgrade();
            move |style| {
                state.lock().unwrap().style_preview = Some((style, Instant::now()));
                stack.set_visible_child_name("lyrics");
                if let Some(button) = transcript_btn.upgrade() {
                    button.remove_css_class("pill-btn-active");
                }
            }
        },
        {
            let finish = Rc::clone(&finish_preview);
            move |style| finish(style, true)
        },
        {
            let state = Arc::clone(&state);
            let stack = stage_stack.clone();
            let transcript_btn = transcript_btn.downgrade();
            let last_style = Rc::clone(&last_lyric_style);
            move || {
                let style = {
                    let mut guard = state.lock().unwrap();
                    guard.style_preview = None;
                    guard.style_shuffle = true;
                    guard.transcript_open = false;
                    let next = guard.advance_shuffled_style(Instant::now());
                    guard.save_preferences();
                    next
                };
                last_style.set(style);
                stack.set_visible_child_name("lyrics");
                if let Some(button) = transcript_btn.upgrade() {
                    button.remove_css_class("pill-btn-active");
                }
                style
            }
        },
    );
    stage.add_overlay(&gallery.previous);
    stage.add_overlay(&gallery.next);

    // In-window floating dropdown panels (same wl_surface as main window to avoid Wayland popup glyph corruption)
    let menu_backdrop = GtkBox::new(Orientation::Vertical, 0);
    menu_backdrop.set_hexpand(true);
    menu_backdrop.set_vexpand(true);
    menu_backdrop.set_visible(false);
    stage.add_overlay(&menu_backdrop);

    let island_card = ScrolledWindow::new();
    island_card.set_policy(PolicyType::Never, PolicyType::Automatic);
    island_card.set_overlay_scrolling(false);
    island_card.set_propagate_natural_width(true);
    island_card.set_propagate_natural_height(true);
    island_card.set_child(Some(&island.panel));
    island_card.set_halign(Align::End);
    island_card.set_valign(Align::Start);
    island_card.set_margin_top(64);
    island_card.set_margin_end(24);
    island_card.set_visible(false);

    let menu_slots: Vec<(Option<ToggleButton>, Widget)> = vec![
        (Some(size_btn.clone()), size_card.clone().upcast()),
        (Some(font_btn.clone()), font_card.clone().upcast()),
        (Some(bg_btn.clone()), bg_card.clone().upcast()),
        (Some(aes_btn.clone()), aes_card.clone().upcast()),
        (None, island_card.clone().upcast()),
    ];
    let menu_scrollers = [
        font_card.first_child().and_downcast::<ScrolledWindow>(),
        bg_card.first_child().and_downcast::<ScrolledWindow>(),
        Some(aes_scroll),
        Some(island_card),
    ];
    for (_, card) in &menu_slots {
        let absorb = GestureClick::new();
        card.add_controller(absorb);
        stage.add_overlay(card);
    }

    let active_menu: Rc<Cell<Option<usize>>> = Rc::new(Cell::new(None));
    let syncing_menu: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let set_open_menu: Rc<dyn Fn(Option<usize>)> = {
        let active_menu = Rc::clone(&active_menu);
        let syncing = Rc::clone(&syncing_menu);
        let backdrop = menu_backdrop.clone();
        let slots = menu_slots.clone();
        let island_trigger = island.root.clone();
        let win = main_win.downgrade();
        Rc::new(move |target| {
            let previous = active_menu.get();
            syncing.set(true);
            active_menu.set(target);
            backdrop.set_visible(target.is_some());
            for (idx, (btn_opt, card)) in slots.iter().enumerate() {
                let is_open = target == Some(idx);
                card.set_visible(is_open);
                if let Some(btn) = btn_opt {
                    btn.set_active(is_open);
                }
            }
            island_trigger.update_state(&[gtk4::accessible::State::Expanded(Some(target == Some(4)))]);
            syncing.set(false);
            if let Some(index) = target {
                slots[index].1.child_focus(gtk4::DirectionType::TabForward);
            } else if let Some(index) = previous {
                if win.upgrade().is_some_and(|window| !window.is_fullscreen()) {
                    if let Some(button) = &slots[index].0 {
                        button.grab_focus();
                    } else {
                        island_trigger.grab_focus();
                    }
                }
            }
        })
    };

    for (idx, (btn_opt, _)) in menu_slots.iter().enumerate() {
        if let Some(btn) = btn_opt {
            let set_open = Rc::clone(&set_open_menu);
            let syncing = Rc::clone(&syncing_menu);
            btn.connect_toggled(move |b| {
                if syncing.get() {
                    return;
                }
                set_open(if b.is_active() { Some(idx) } else { None });
            });
        }
    }
    {
        let set_open = Rc::clone(&set_open_menu);
        let active = Rc::clone(&active_menu);
        island.root.connect_clicked(move |_| {
            set_open(if active.get() == Some(4) { None } else { Some(4) });
        });
    }
    {
        let set_open = Rc::clone(&set_open_menu);
        let dismiss = GestureClick::new();
        dismiss.connect_pressed(move |_, _, _, _| set_open(None));
        menu_backdrop.add_controller(dismiss);
    }
    {
        let set_open = Rc::clone(&set_open_menu);
        *font_close_cb_slot.borrow_mut() = Some(Box::new(move || set_open(None)));
    }
    {
        let set_open = Rc::clone(&set_open_menu);
        *bg_close_cb_slot.borrow_mut() = Some(Box::new(move || set_open(None)));
    }

    ui_root.add_overlay(&topbar);
    let gallery_dock = GtkBox::new(Orientation::Vertical, 0);
    gallery_dock.set_valign(Align::End);
    gallery_dock.append(&gallery.caption);
    gallery_dock.append(&gallery.drawer);
    ui_root.add_overlay(&gallery_dock);

    // Start in clean pure-lyrics mode over the dynamic album background;
    // press S to toggle style shuffle, T or click Styles to browse styles, F/F11 for pure fullscreen lyrics.
    let styles_open = Rc::new(Cell::new(false));
    let sync_chrome_visibility = {
        let topbar = topbar.clone();
        let drawer = gallery.drawer.clone();
        let caption = gallery.caption.clone();
        let prev = gallery.previous.clone();
        let next = gallery.next.clone();
        let shade = shade.clone();
        let t_btn = theater_btn.clone();
        let styles_open = Rc::clone(&styles_open);
        let set_open_fs = Rc::clone(&set_open_menu);
        let blur_fs = blur_box.clone();
        let veil_fs = top_glass_veil.clone();
        Rc::new(move |is_fullscreen: bool| {
            let show_styles = styles_open.get();
            blur_fs.set_enabled(!is_fullscreen && !show_styles);
            veil_fs.set_visible(!is_fullscreen);
            if is_fullscreen {
                set_open_fs(None);
                topbar.set_visible(false);
                drawer.set_visible(false);
                caption.set_visible(false);
                prev.set_visible(false);
                next.set_visible(false);
                shade.set_visible(false);
                shade.add_css_class("theater-shade");
            } else {
                topbar.set_visible(true);
                drawer.set_visible(show_styles);
                caption.set_visible(show_styles);
                prev.set_visible(show_styles);
                next.set_visible(show_styles);
                shade.set_visible(show_styles);
                if show_styles {
                    shade.remove_css_class("theater-shade");
                    t_btn.add_css_class("pill-btn-active");
                    t_btn.set_tooltip_text(Some("Hide styles (T)"));
                } else {
                    shade.add_css_class("theater-shade");
                    t_btn.remove_css_class("pill-btn-active");
                    t_btn.set_tooltip_text(Some("Styles (T)"));
                }
            }
        })
    };
    sync_chrome_visibility(false);

    {
        let fs_btn_c = fs_btn.clone();
        let sync_chrome = Rc::clone(&sync_chrome_visibility);
        main_win.connect_fullscreened_notify(move |window| {
            let is_fs = window.is_fullscreen();
            sync_chrome(is_fs);
            if is_fs {
                fs_btn_c.set_icon_name("view-restore-symbolic");
                fs_btn_c.set_tooltip_text(Some("Exit fullscreen (F11 / Esc)"));
            } else {
                fs_btn_c.set_icon_name("view-fullscreen-symbolic");
                fs_btn_c.set_tooltip_text(Some("Fullscreen (F11)"));
            }
        });
    }

    {
        let finish = Rc::clone(&finish_preview);
        let state = Arc::clone(&state);
        let last_style = Rc::clone(&last_lyric_style);
        let show_live = Rc::clone(&gallery.show_live);
        transcript_btn.connect_clicked(move |_| {
            let is_open = {
                let guard = state.lock().unwrap();
                guard.transcript_open && guard.style_preview.is_none()
            };
            let next = if is_open {
                last_style.get()
            } else {
                LyricStyle::SyncedTranscript
            };
            let (style, shuffle) = finish(Some(next), false);
            show_live(style, shuffle);
        });
    }

    {
        let finish = Rc::clone(&finish_preview);
        let styles_open = Rc::clone(&styles_open);
        let sync_chrome = Rc::clone(&sync_chrome_visibility);
        let show_live = Rc::clone(&gallery.show_live);
        let win = main_win.downgrade();
        theater_btn.connect_clicked(move |_| {
            let next = !styles_open.get();
            styles_open.set(next);
            if !next {
                let (style, shuffle) = finish(None, false);
                show_live(style, shuffle);
            }
            let is_fs = win.upgrade().is_some_and(|w| w.is_fullscreen());
            sync_chrome(is_fs);
        });
    }

    // Idle auto-hide chrome tracker (fades topbar cleanly like Apple Music macOS when pointer is still)
    let last_activity = Rc::new(Cell::new(Instant::now()));
    {
        let act = Rc::clone(&last_activity);
        let win_motion = EventControllerMotion::new();
        win_motion.set_propagation_phase(gtk4::PropagationPhase::Capture);
        win_motion.connect_motion(move |_, _, _| {
            act.set(Instant::now());
        });
        main_win.add_controller(win_motion);
    }
    {
        let act = Rc::clone(&last_activity);
        let win_click = GestureClick::new();
        win_click.set_propagation_phase(gtk4::PropagationPhase::Capture);
        win_click.connect_pressed(move |_, _, _, _| {
            act.set(Instant::now());
        });
        main_win.add_controller(win_click);
    }

    // Keyboard shortcuts (Space Play/Pause, Ctrl+Left/Right Track, F/F11 Fullscreen, S Shuffle, T Styles, L Transcript, C Copy, P Save PNG, R Refresh, [/]/0 Nudge)
    {
        let key_ctl = EventControllerKey::new();
        let tx = cmd_tx.clone();
        let st_k = Arc::clone(&state);
        let show_live_k = Rc::clone(&gallery.show_live);
        let last_k = Rc::clone(&last_lyric_style);
        let t_btn = theater_btn.clone();
        let f_btn = fs_btn.clone();
        let l_btn = transcript_btn.clone();
        let win_k = main_win.downgrade();
        let act_k = Rc::clone(&last_activity);
        let active_menu_k = Rc::clone(&active_menu);
        let set_open_k = Rc::clone(&set_open_menu);
        let copy_k = Rc::clone(&on_copy_line);
        let save_k = Rc::clone(&on_save_card);
        key_ctl.connect_key_pressed(move |_, key, _, mods| {
            act_k.set(Instant::now());
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            match key {
            gdk::Key::Left if ctrl => {
                let _ = tx.send(EngineCommand::Previous);
                glib::Propagation::Stop
            }
            gdk::Key::Right if ctrl => {
                let _ = tx.send(EngineCommand::Next);
                glib::Propagation::Stop
            }
            gdk::Key::space => {
                let _ = tx.send(EngineCommand::PlayPause);
                glib::Propagation::Stop
            }
            gdk::Key::Escape => {
                if active_menu_k.get().is_some() {
                    set_open_k(None);
                    return glib::Propagation::Stop;
                }
                if let Some(win) = win_k.upgrade() {
                    if win.is_fullscreen() {
                        win.unfullscreen();
                        return glib::Propagation::Stop;
                    }
                }
                glib::Propagation::Proceed
            }
            gdk::Key::f | gdk::Key::F | gdk::Key::F11 => {
                f_btn.emit_clicked();
                glib::Propagation::Stop
            }
            gdk::Key::s | gdk::Key::S => {
                let (style, shuffle, previewing) = {
                    let mut guard = st_k.lock().unwrap();
                    guard.style_shuffle = !guard.style_shuffle;
                    if guard.style_shuffle && !guard.transcript_open && guard.style_preview.is_none() {
                        guard.advance_shuffled_style(Instant::now());
                    }
                    guard.save_preferences();
                    (guard.style, guard.style_shuffle, guard.style_preview.is_some())
                };
                if style != LyricStyle::SyncedTranscript {
                    last_k.set(style);
                }
                if !previewing {
                    show_live_k(style, shuffle);
                }
                glib::Propagation::Stop
            }
            gdk::Key::t | gdk::Key::T => {
                t_btn.emit_clicked();
                glib::Propagation::Stop
            }
            gdk::Key::l | gdk::Key::L => {
                l_btn.emit_clicked();
                glib::Propagation::Stop
            }
            gdk::Key::c | gdk::Key::C => {
                copy_k();
                glib::Propagation::Stop
            }
            gdk::Key::p | gdk::Key::P => {
                save_k();
                glib::Propagation::Stop
            }
            gdk::Key::r | gdk::Key::R => {
                let _ = tx.send(EngineCommand::ForceRefresh);
                glib::Propagation::Stop
            }
            gdk::Key::_0 => {
                let _ = tx.send(EngineCommand::ResetNudge);
                glib::Propagation::Stop
            }
            gdk::Key::bracketleft => {
                let _ = tx.send(EngineCommand::Nudge(-1_000));
                glib::Propagation::Stop
            }
            gdk::Key::bracketright => {
                let _ = tx.send(EngineCommand::Nudge(1_000));
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
            }
        });
        main_win.add_controller(key_ctl);
    }

    window_stack.add_overlay(&ui_root);
    window_stack.set_measure_overlay(&ui_root, true);
    window_stack.add_overlay(&ambient.edge);
    main_win.set_child(Some(&window_stack));

    // Display-synced frame clock animation, idle-chrome fade, and screen-awake inhibitor
    let inhibit_cookie: Rc<Cell<Option<u32>>> = Rc::new(Cell::new(None));
    {
        let st_close = Arc::clone(&state);
        let app_close = app.clone();
        let cookie_close = Rc::clone(&inhibit_cookie);
        main_win.connect_close_request(move |win| {
            {
                let mut g = st_close.lock().unwrap();
                g.ambient_active = false;
                if !win.is_fullscreen() {
                    let w = win.width();
                    let h = win.height();
                    if w > 300 && h > 200 {
                        g.window_size = (w, h);
                    }
                }
                g.save_preferences();
            }
            if let Some(c) = cookie_close.take() {
                app_close.uninhibit(c);
            }
            glib::Propagation::Proceed
        });
    }
    {
        let app_tick = app.clone();
        let cookie_tick = Rc::clone(&inhibit_cookie);
        let state = Arc::clone(&state);
        let wave = wave_area.clone();
        let stage = stage_area.clone();
        let stack = stage_stack.clone();
        let topbar_idle = topbar.clone();
        let content = ui_root.clone();
        let veil_idle = top_glass_veil.clone();
        let active_menu_tick = Rc::clone(&active_menu);
        let styles_open_tick = Rc::clone(&styles_open);
        let act_tick = Rc::clone(&last_activity);
        let topbar_is_hidden = Rc::new(Cell::new(false));
        let update_transcript = transcript.queue_draw_and_follow;
        let update_island = island.update;
        let update_ambient = ambient.update;
        let show_live_loop = Rc::clone(&gallery.show_live);
        let last_loop_style = Rc::clone(&last_lyric_style);
        let synced_gallery_state = Rc::new(Cell::new((init_style, init_shuffle)));
        let last_thumb_ver: Rc<Cell<Option<(u64, u64)>>> = Rc::new(Cell::new(None));
        let last_lyric_frame = Cell::new(None);
        let last_background_frame = Cell::new(None);
        let wave_active_until = Cell::new(Instant::now());
        let compact_topbar = Cell::new(false);
        let menu_height = Cell::new(0);

        main_win.add_tick_callback(move |window, _clock| {
            let visible = window.is_mapped() && !window.is_suspended();
            let now = Instant::now();
            let compact = window.width() > 0 && window.width() < 900;
            let menu_top = if compact { 124 } else { 64 };
            if compact_topbar.replace(compact) != compact {
                let focus = gtk4::prelude::GtkWindowExt::focus(window)
                    .filter(|widget| widget.is_ancestor(&settings));
                if compact {
                    topbar_row.set_center_widget(None::<&Widget>);
                    topbar_idle.append(&settings);
                } else {
                    topbar_idle.remove(&settings);
                    topbar_row.set_center_widget(Some(&settings));
                }
                for (_, card) in &menu_slots {
                    card.set_margin_top(menu_top);
                }
                if let Some(widget) = focus {
                    widget.grab_focus();
                }
            }
            let max_menu_height = (content.height() - menu_top - 16).clamp(160, 420);
            if menu_height.replace(max_menu_height) != max_menu_height {
                for scroller in menu_scrollers.iter().flatten() {
                    scroller.set_max_content_height(max_menu_height);
                }
            }
            let (
                show_transcript,
                show_ambient,
                show_lyrics,
                live_style,
                live_shuffle,
                previewing,
                badge_title,
                badge_artist,
                badge_ver,
                playing,
                keep_awake,
                demo_mode,
                empty_message,
                lyric_frame,
                background_frame,
                animate_background,
                pointer_activity,
                has_lyric_animation,
                reduced_motion,
                high_contrast,
            ) = {
                let mut guard = state.lock().unwrap();
                let background = guard.effective_background();
                let ambient = background == BackgroundPreset::AmbientLight;
                let audio_reactive = guard.style == LyricStyle::SpectrumStage
                    || matches!(
                         background,
                        BackgroundPreset::AmbientLight
                            | BackgroundPreset::AlbumSync
                            | BackgroundPreset::PrismaticFlow
                            | BackgroundPreset::StarfieldNebula
                            | BackgroundPreset::SonoraPulse
                            | BackgroundPreset::EdgeGlow
                            | BackgroundPreset::MetaballsAlbumSync
                    );
                let transcript = guard.transcript_open && guard.style_preview.is_none();
                let use_demo = guard.using_preview();
                let playing = if use_demo {
                    guard.tick_preview(now);
                    guard.preview_clock.is_playing()
                } else {
                    guard.live_clock.is_playing()
                };
                guard.ambient_active = visible && audio_reactive && playing && !use_demo && !guard.reduced_motion;
                let previewing = guard.style_preview.is_some();
                if playing
                    && guard.style_shuffle
                    && !guard.reduced_motion
                    && !previewing
                    && !transcript
                    && now.duration_since(guard.style_shuffle_at) >= Duration::from_secs(5)
                {
                    guard.advance_shuffled_style(now);
                }
                let empty_message = if use_demo || previewing || guard.live_track.is_some() {
                    None
                } else if guard.fetching_lyrics {
                    Some(("Finding lyrics", "You can keep using your player while Verselyr looks.".into()))
                } else if guard.active_bus_name.is_some() {
                    Some(("No lyrics available", guard.checklist.lyrics_status.clone()))
                } else if guard.preferred_player.is_some() {
                    Some(("Waiting for selected player", "Start a track there or select Automatic in Playback & Sync.".into()))
                } else {
                    Some(("No player connected", "Start a song in Spotify, your browser, or another MPRIS player.".into()))
                };
                let saved_art = if use_demo || previewing { 0 } else { guard.artwork_version };
                let palette = guard.effective_palette(use_demo || previewing);
                let position = if use_demo {
                    guard.preview_clock.effective_position_ms(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
                };
                let cue = if guard.reduced_motion && !transcript && !previewing {
                    let track = if use_demo { Some(guard.preview_track()) } else { guard.live_track.as_ref() };
                    track.and_then(|track| track.active_at(position))
                } else {
                    None
                };
                let style = guard.style_preview.map_or(guard.style, |(style, _)| style);
                let lyric_frame = (
                    guard.lyrics_revision, saved_art, if guard.reduced_motion && !transcript { 0 } else { position },
                    style, guard.font, guard.text_scale, palette, transcript, previewing, guard.reduced_motion, cue,
                );
                let background_frame = (
                    background, saved_art, palette, guard.auto_sync_colors,
                    use_demo || previewing, guard.ambient,
                );
                let pointer_activity = background.accepts_pointer()
                    && (!guard.pending_ripples.is_empty() || !guard.pending_wipes.is_empty()
                        || !guard.pending_splats.is_empty() || (background.is_metaballs() && guard.pointer_inside));
                let (b_title, b_artist, b_ver) = if use_demo {
                    let track = guard.preview_track();
                    (
                        track.title.clone(),
                        track.artist.clone(),
                        0u64,
                    )
                } else {
                    (
                        if guard.active_title.is_empty() {
                            "Waiting for track".to_string()
                        } else {
                            guard.active_title.clone()
                        },
                        guard.active_artist.clone(),
                        guard.artwork_version,
                    )
                };
                (
                    transcript,
                    ambient,
                    empty_message.is_none() && (!ambient
                        || guard.ambient.show_lyrics
                        || previewing
                        || transcript),
                    guard.style,
                    guard.style_shuffle,
                    previewing,
                    b_title,
                    b_artist,
                    b_ver,
                    playing,
                    guard.keep_awake,
                    guard.demo_mode,
                    empty_message,
                    lyric_frame,
                    background_frame,
                    (playing || previewing) && background != BackgroundPreset::SolidDark,
                    pointer_activity,
                    (playing || previewing) && (!guard.reduced_motion || transcript),
                    guard.reduced_motion,
                    guard.high_contrast,
                )
            };
            if window.has_css_class("reduce-motion") != reduced_motion {
                if reduced_motion {
                    window.add_css_class("reduce-motion");
                } else {
                    window.remove_css_class("reduce-motion");
                }
                stack.set_transition_duration(if reduced_motion { 0 } else { 220 });
            }
            if window.has_css_class("high-contrast") != high_contrast {
                if high_contrast {
                    window.add_css_class("high-contrast");
                } else {
                    window.remove_css_class("high-contrast");
                }
            }

            let should_inhibit = visible && keep_awake && playing;
            if should_inhibit && cookie_tick.get().is_none() {
                let c = app_tick.inhibit(
                    Some(window),
                    gtk4::ApplicationInhibitFlags::IDLE,
                    Some("Playing synchronized lyrics"),
                );
                if c != 0 {
                    cookie_tick.set(Some(c));
                }
            } else if !should_inhibit {
                if let Some(c) = cookie_tick.take() {
                    app_tick.uninhibit(c);
                }
            }

            let popover_open = active_menu_tick.get().is_some();
            if popover_open || styles_open_tick.get() || !playing {
                act_tick.set(now);
            }
            let idle_hide = visible
                && !window.is_fullscreen()
                && !popover_open
                && !styles_open_tick.get()
                && !gtk4::prelude::GtkWindowExt::focus(window)
                    .is_some_and(|widget| widget.has_visible_focus() && widget.is_ancestor(&topbar_idle))
                && playing
                && now.duration_since(act_tick.get()) >= Duration::from_secs(3);
            if idle_hide != topbar_is_hidden.get() {
                topbar_is_hidden.set(idle_hide);
                if idle_hide {
                    topbar_idle.add_css_class("topbar-idle");
                    veil_idle.add_css_class("veil-idle");
                } else {
                    topbar_idle.remove_css_class("topbar-idle");
                    veil_idle.remove_css_class("veil-idle");
                }
            }
            if track_title_lbl.label() != badge_title {
                track_title_lbl.set_label(&badge_title);
            }
            if track_artist_lbl.label() != badge_artist {
                track_artist_lbl.set_label(&badge_artist);
                track_artist_lbl.set_visible(!badge_artist.is_empty());
            }
            let thumb_key = (badge_ver, u64::from(badge_artist.is_empty()));
            if last_thumb_ver.get() != Some(thumb_key) {
                last_thumb_ver.set(Some(thumb_key));
                cover_thumb.queue_draw();
            }
            if !previewing && synced_gallery_state.get() != (live_style, live_shuffle) {
                synced_gallery_state.set((live_style, live_shuffle));
                if live_style != LyricStyle::SyncedTranscript {
                    last_loop_style.set(live_style);
                }
                show_live_loop(live_style, live_shuffle);
            }
            let background_changed = last_background_frame.replace(Some(background_frame)) != Some(background_frame);
            update_ambient(show_ambient, show_ambient && visible && (playing || background_changed));
            if !visible {
                last_lyric_frame.set(None);
                last_background_frame.set(None);
                return glib::ControlFlow::Continue;
            }
            if demo_sw.is_active() != demo_mode {
                demo_sw.set_active(demo_mode);
            }
            if let Some((heading, detail)) = &empty_message {
                if empty_heading.label() != *heading {
                    empty_heading.set_label(heading);
                }
                if empty_detail.label() != detail.as_str() {
                    empty_detail.set_label(detail);
                }
            }
            if empty_stage.is_visible() != empty_message.is_some() {
                empty_stage.set_visible(empty_message.is_some());
            }
            if pointer_activity {
                wave_active_until.set(now + Duration::from_secs(2));
            }
            if !show_ambient && wave.error().is_none()
                && (background_changed || animate_background
                    || (background_frame.0.accepts_pointer() && now < wave_active_until.get()))
            {
                wave.queue_render();
            } else if wave.error().is_some() && wave.opacity() != 0.0 {
                wave.set_opacity(0.0);
            }
            if stack.is_visible() != show_lyrics {
                stack.set_visible(show_lyrics);
            }
            let lyrics_changed = last_lyric_frame.replace(Some(lyric_frame)) != Some(lyric_frame);
            if show_lyrics && (lyrics_changed || has_lyric_animation) {
                if show_transcript {
                    update_transcript();
                } else {
                    stage.queue_draw();
                }
            }
            update_island();

            glib::ControlFlow::Continue
        });
    }

    main_win.present();
}

fn toggle_tab(label: &str) -> ToggleButton {
    crisp_toggle_button(label)
}

fn wrap_floating_card(
    content: &impl IsA<gtk4::Widget>,
    compact_choice: bool,
    halign: Align,
    margin_end: i32,
) -> GtkBox {
    let card = GtkBox::new(Orientation::Vertical, 0);
    card.add_css_class("floating-card");
    if compact_choice {
        card.add_css_class("choice-card");
    }
    card.set_halign(halign);
    card.set_valign(Align::Start);
    card.set_margin_top(64);
    card.set_margin_end(margin_end);
    card.set_visible(false);
    card.append(content);
    card
}

type CloseSlot = Rc<RefCell<Option<Box<dyn Fn()>>>>;

fn choice_card<T: Copy + PartialEq + 'static>(
    choices: impl IntoIterator<Item = (&'static str, T)>,
    selected: T,
    on_select: impl Fn(T) + 'static,
) -> (GtkBox, CloseSlot) {
    let list = GtkBox::new(Orientation::Vertical, 2);
    list.set_size_request(210, -1);
    let close_slot: CloseSlot = Rc::new(RefCell::new(None));
    let on_select = Rc::new(on_select);
    let mut first: Option<ToggleButton> = None;
    for (label, choice) in choices {
        let option = ToggleButton::new();
        option.add_css_class("choice-button");
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let text = CrispLabel::new(Some(label));
        text.set_xalign(0.0);
        text.set_hexpand(true);
        row.append(&text);
        row.append(&Image::from_icon_name("object-select-symbolic"));
        option.set_child(Some(&row));
        option.update_property(&[gtk4::accessible::Property::Label(label)]);
        if let Some(button) = &first {
            option.set_group(Some(button));
        } else {
            first = Some(option.clone());
        }
        if choice == selected {
            option.set_active(true);
        }
        let on_select = Rc::clone(&on_select);
        let close_c = Rc::clone(&close_slot);
        option.connect_clicked(move |option| {
            option.set_active(true);
            on_select(choice);
            if let Some(ref close) = *close_c.borrow() {
                close();
            }
        });
        list.append(&option);
    }

    let scroller = ScrolledWindow::new();
    scroller.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroller.set_propagate_natural_width(true);
    scroller.set_propagate_natural_height(true);
    scroller.set_max_content_height(360);
    scroller.set_child(Some(&list));
    (wrap_floating_card(&scroller, true, Align::Center, 0), close_slot)
}

fn icon_button(icon: &str, label: &str) -> Button {
    let button = Button::from_icon_name(icon);
    button.add_css_class("icon-control");
    button.set_tooltip_text(Some(label));
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button
}

fn rgb_to_rgba(c: RgbColor) -> gdk::RGBA {
    gdk::RGBA::new(
        c.r as f32 / 255.0,
        c.g as f32 / 255.0,
        c.b as f32 / 255.0,
        1.0,
    )
}

fn rgba_to_rgb(c: &gdk::RGBA) -> RgbColor {
    RgbColor::new(
        (c.red().clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.green().clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.blue().clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}
