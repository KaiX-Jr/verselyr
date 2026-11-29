use std::cell::Cell;
use std::rc::Rc;

use gtk4::cairo;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, DrawingArea, FlowBox, Orientation, ScrolledWindow,
};
use verselyr_core::model::{LyricPalette, LyricTrack, RgbColor};

use crate::crisp_label::{crisp_button, set_button_crisp_label, CrispLabel};
use crate::renderer::{draw_lyrics, RenderConfig};
use crate::styles::{LyricFont, LyricStyle};

pub struct StyleGallery {
    pub drawer: GtkBox,
    pub caption: GtkBox,
    pub previous: Button,
    pub next: Button,
    pub show_live: Rc<dyn Fn(LyricStyle, bool)>,
}

pub fn create_style_gallery(
    demo: LyricTrack,
    initial_style: LyricStyle,
    initial_shuffle: bool,
    browse: impl Fn(LyricStyle) + 'static,
    finish: impl Fn(Option<LyricStyle>) -> (LyricStyle, bool) + 'static,
    enable_shuffle: impl Fn() -> LyricStyle + 'static,
) -> StyleGallery {
    let caption = GtkBox::new(Orientation::Vertical, 8);
    caption.add_css_class("style-caption");
    let family = CrispLabel::new(None);
    let title = CrispLabel::new(None);
    let description = CrispLabel::new(None);
    for label in [&family, &title, &description] {
        label.set_xalign(0.0);
        label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        caption.append(label);
    }
    family.add_css_class("muted");
    title.add_css_class("style-title");
    description.add_css_class("style-description");

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let select = crisp_button("Use style");
    select.add_css_class("select-style");
    let shuffle_btn = crisp_button("Shuffle");
    shuffle_btn.add_css_class("pill-btn");
    let back = crisp_button("Back to live");
    back.add_css_class("pill-btn");
    actions.append(&select);
    actions.append(&shuffle_btn);
    actions.append(&back);
    caption.append(&actions);

    let page_dots = GtkBox::new(Orientation::Horizontal, 4);
    page_dots.set_halign(Align::Center);
    caption.append(&page_dots);

    let drawer = GtkBox::new(Orientation::Vertical, 12);
    drawer.add_css_class("drawer-bar");
    let heading = CrispLabel::new(Some("Styles"));
    heading.add_css_class("section-title");
    heading.set_xalign(0.0);
    drawer.append(&heading);

    let scroller = ScrolledWindow::new();
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroller.set_min_content_height(160);
    let flow = FlowBox::new();
    flow.set_homogeneous(true);
    flow.set_valign(Align::Start);
    flow.set_max_children_per_line(4);
    flow.set_min_children_per_line(2);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_selection_mode(gtk4::SelectionMode::None);
    scroller.set_child(Some(&flow));
    drawer.append(&scroller);

    let demo = Rc::new(demo);
    let mut cards = Vec::new();
    let mut dots = Vec::new();
    for (_idx, style) in LyricStyle::ALL.into_iter().enumerate() {
        let card = Button::new();
        card.add_css_class("style-card");
        card.set_tooltip_text(Some(style.description()));
        let tile = GtkBox::new(Orientation::Vertical, 0);
        let thumbnail = DrawingArea::new();
        thumbnail.set_content_width(144);
        thumbnail.set_content_height(96);
        let demo = Rc::clone(&demo);
        thumbnail.set_draw_func(move |_, cr, w, h| {
            draw_thumbnail(cr, w as f64, h as f64, style, &demo);
        });
        let name = CrispLabel::new(Some(style.name()));
        name.set_xalign(0.0);
        name.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        name.set_margin_top(8);
        name.set_margin_start(8);
        name.set_margin_end(8);
        name.set_margin_bottom(4);
        tile.append(&thumbnail);
        tile.append(&name);
        card.set_child(Some(&tile));
        flow.insert(&card, -1);
        cards.push(card);

        let dot = Button::new();
        let mark = GtkBox::new(Orientation::Horizontal, 0);
        mark.set_halign(Align::Center);
        mark.set_valign(Align::Center);
        dot.set_child(Some(&mark));
        dot.add_css_class("style-dot");
        dot.set_tooltip_text(Some(style.name()));
        dot.update_property(&[gtk4::accessible::Property::Label(&format!(
            "Preview {}",
            style.name()
        ))]);
        page_dots.append(&dot);
        dots.push(dot);
    }

    let previous = navigation_button("go-previous-symbolic", "Previous style", Align::Start);
    let next = navigation_button("go-next-symbolic", "Next style", Align::End);
    let shown = Rc::new(Cell::new(initial_style));
    let shuffle_on = Rc::new(Cell::new(initial_shuffle));
    let update = {
        let shown = Rc::clone(&shown);
        let shuffle_on = Rc::clone(&shuffle_on);
        let cards = cards.iter().map(Button::downgrade).collect::<Vec<_>>();
        let dots = dots.iter().map(Button::downgrade).collect::<Vec<_>>();
        let select = select.downgrade();
        let shuffle_b = shuffle_btn.downgrade();
        let back = back.downgrade();
        Rc::new(move |style: LyricStyle, preview: bool, shuffle: bool| {
            shown.set(style);
            shuffle_on.set(shuffle);
            family.set_label(style.family());
            title.set_label(style.name());
            description.set_label(style.description());
            if let Some(button) = select.upgrade() {
                if preview || shuffle {
                    set_button_crisp_label(&button, "Use style");
                    button.set_sensitive(true);
                } else {
                    set_button_crisp_label(&button, "Selected");
                    button.set_sensitive(false);
                }
            }
            if let Some(button) = shuffle_b.upgrade() {
                if shuffle {
                    set_button_crisp_label(&button, "Shuffling");
                    button.add_css_class("pill-btn-active");
                } else {
                    set_button_crisp_label(&button, "Shuffle");
                    button.remove_css_class("pill-btn-active");
                }
            }
            if let Some(button) = back.upgrade() {
                button.set_visible(preview);
            }
            for (idx, item) in LyricStyle::ALL.into_iter().enumerate() {
                for (weak, class) in [
                    (&cards[idx], "style-card-active"),
                    (&dots[idx], "style-dot-active"),
                ] {
                    if let Some(button) = weak.upgrade() {
                        if style == item {
                            button.add_css_class(class);
                        } else {
                            button.remove_css_class(class);
                        }
                    }
                }
            }
        })
    };
    let preview = {
        let update = Rc::clone(&update);
        let shuffle_on = Rc::clone(&shuffle_on);
        Rc::new(move |style| {
            browse(style);
            update(style, true, shuffle_on.get());
        })
    };
    for ((card, dot), style) in cards.into_iter().zip(dots).zip(LyricStyle::ALL) {
        let browse = Rc::clone(&preview);
        card.connect_clicked(move |_| browse(style));
        let browse = Rc::clone(&preview);
        dot.connect_clicked(move |_| browse(style));
    }
    for (button, delta) in [(&previous, -1), (&next, 1)] {
        let browse = Rc::clone(&preview);
        let shown = Rc::clone(&shown);
        button.connect_clicked(move |_| {
            let styles = LyricStyle::ALL;
            let current = styles
                .iter()
                .position(|style| *style == shown.get())
                .unwrap_or(0);
            let index = (current as isize + delta).rem_euclid(styles.len() as isize);
            browse(styles[index as usize]);
        });
    }
    let finish = Rc::new(finish);
    {
        let finish = Rc::clone(&finish);
        let update = Rc::clone(&update);
        select.connect_clicked(move |_| {
            let (style, shuffle) = finish(Some(shown.get()));
            update(style, false, shuffle);
        });
    }
    {
        let enable_shuffle = Rc::new(enable_shuffle);
        let update = Rc::clone(&update);
        shuffle_btn.connect_clicked(move |_| {
            let style = enable_shuffle();
            update(style, false, true);
        });
    }
    {
        let update = Rc::clone(&update);
        back.connect_clicked(move |_| {
            let (style, shuffle) = finish(None);
            update(style, false, shuffle);
        });
    }
    update(initial_style, false, initial_shuffle);
    StyleGallery {
        drawer,
        caption,
        previous,
        next,
        show_live: Rc::new(move |style, shuffle| update(style, false, shuffle)),
    }
}

fn navigation_button(icon: &str, label: &str, side: Align) -> Button {
    let button = Button::from_icon_name(icon);
    button.add_css_class("preview-arrow");
    button.set_tooltip_text(Some(label));
    button.update_property(&[gtk4::accessible::Property::Label(label)]);
    button.set_halign(side);
    button.set_valign(Align::Center);
    button.set_margin_start(16);
    button.set_margin_end(16);
    button
}

fn draw_thumbnail(
    cr: &cairo::Context,
    width: f64,
    height: f64,
    style: LyricStyle,
    demo: &LyricTrack,
) {
    // Nested radius: outer card 12px minus 4px padding = 8px
    let radius = 8.0_f64.min(width * 0.5).min(height);
    cr.new_sub_path();
    cr.arc(radius, radius, radius, std::f64::consts::PI, std::f64::consts::PI * 1.5);
    cr.arc(width - radius, radius, radius, -std::f64::consts::FRAC_PI_2, 0.0);
    cr.arc(width - radius, height - radius, radius, 0.0, std::f64::consts::FRAC_PI_2);
    cr.arc(radius, height - radius, radius, std::f64::consts::FRAC_PI_2, std::f64::consts::PI);
    cr.close_path();
    cr.clip();

    // Neutral charcoal surface with subtle top-to-bottom tone shift
    let surface = cairo::LinearGradient::new(0.0, 0.0, 0.0, height);
    surface.add_color_stop_rgb(0.0, 26.0 / 255.0, 28.0 / 255.0, 35.0 / 255.0);
    surface.add_color_stop_rgb(1.0, 16.0 / 255.0, 18.0 / 255.0, 23.0 / 255.0);
    let _ = cr.set_source(&surface);
    let _ = cr.paint();

    let _ = cr.save();
    let render_height = 240.0;
    let scale = height / render_height;
    if scale > 0.0 {
        cr.scale(scale, scale);
        let position = match style {
            LyricStyle::MessagesThread => 18_200,
            LyricStyle::NativeDesign => 11_400,
            LyricStyle::Codestyle | LyricStyle::CodestyleVisual => 12_390,
            LyricStyle::FisheyeVisual | LyricStyle::Visual => 12_300,
            LyricStyle::Ship | LyricStyle::Fisheye => 3_280,
            _ => 7_490,
        };
        let cfg = RenderConfig {
            style,
            font: LyricFont::Display,
            text_scale: 0.84,
            palette: LyricPalette {
                text: RgbColor::new(239, 233, 222),
                highlight: RgbColor::new(232, 139, 90),
                secondary: RgbColor::new(170, 163, 152),
            },
            audio_level: 0.45,
            artwork: None,
            duration_ms: Some(demo.lines.last().map_or(24_000, |l| l.end_ms)),
            reduced_motion: false,
        };
        draw_lyrics(cr, width / scale, render_height, Some(demo), position, &cfg);
    }
    let _ = cr.restore();
}
