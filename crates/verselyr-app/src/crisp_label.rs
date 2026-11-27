use std::cell::{Cell, RefCell};

use gtk4::glib;
use gtk4::graphene::Rect;
use gtk4::pango;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::{Button, Orientation, SizeRequestMode, Snapshot, StateFlags, ToggleButton, Widget};

mod imp {
    use super::*;

    pub struct CrispLabel {
        pub text: RefCell<String>,
        pub xalign: Cell<f32>,
        pub ellipsize: Cell<pango::EllipsizeMode>,
        pub wrap: Cell<bool>,
        pub max_width_chars: Cell<i32>,
    }

    impl Default for CrispLabel {
        fn default() -> Self {
            Self {
                text: RefCell::new(String::new()),
                xalign: Cell::new(0.5),
                ellipsize: Cell::new(pango::EllipsizeMode::None),
                wrap: Cell::new(false),
                max_width_chars: Cell::new(-1),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for CrispLabel {
        const NAME: &'static str = "VerselyrCrispLabel";
        type Type = super::CrispLabel;
        type ParentType = Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("label");
        }
    }

    impl ObjectImpl for CrispLabel {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_can_target(false);
        }
    }

    impl WidgetImpl for CrispLabel {
        fn request_mode(&self) -> SizeRequestMode {
            if self.wrap.get() {
                SizeRequestMode::HeightForWidth
            } else {
                SizeRequestMode::ConstantSize
            }
        }

        fn measure(&self, orientation: Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let obj = self.obj();
            let text = self.text.borrow();
            let layout = obj.create_pango_layout(Some(if text.is_empty() { " " } else { text.as_str() }));
            if self.wrap.get() {
                layout.set_wrap(pango::WrapMode::WordChar);
            }

            let max_chars = self.max_width_chars.get();
            let max_px = if max_chars > 0 {
                let ctx = obj.pango_context();
                let metrics = ctx.metrics(None, None);
                let char_w = (f64::from(metrics.approximate_char_width()) / f64::from(pango::SCALE)).max(6.5);
                (char_w * f64::from(max_chars)).ceil() as i32
            } else {
                -1
            };

            match orientation {
                Orientation::Horizontal => {
                    if text.is_empty() {
                        return (0, 0, -1, -1);
                    }
                    let (raw_w, _) = layout.pixel_size();
                    let nat = if max_px > 0 { raw_w.min(max_px) } else { raw_w };
                    let min = if self.ellipsize.get() != pango::EllipsizeMode::None || self.wrap.get() {
                        nat.min(18)
                    } else {
                        nat
                    };
                    (min, nat.max(min), -1, -1)
                }
                Orientation::Vertical => {
                    if text.is_empty() {
                        return (0, 0, -1, -1);
                    }
                    if self.wrap.get() {
                        let target_w = if for_size > 0 {
                            for_size
                        } else if max_px > 0 {
                            max_px
                        } else {
                            220
                        };
                        layout.set_width(target_w * pango::SCALE);
                    }
                    let (_, th) = layout.pixel_size();
                    let baseline = (f64::from(layout.baseline()) / f64::from(pango::SCALE)).round() as i32;
                    (th, th, baseline, baseline)
                }
                _ => (0, 0, -1, -1),
            }
        }

        fn state_flags_changed(&self, _prev: &StateFlags) {
            self.obj().queue_draw();
        }

        fn snapshot(&self, snapshot: &Snapshot) {
            let obj = self.obj();
            let text = self.text.borrow();
            if text.is_empty() {
                return;
            }
            let w = obj.width();
            let h = obj.height();
            if w <= 0 || h <= 0 {
                return;
            }

            let cr = snapshot.append_cairo(&Rect::new(0.0, 0.0, w as f32, h as f32));
            let layout = obj.create_pango_layout(Some(text.as_str()));
            let xalign = self.xalign.get();
            let ellipsize = self.ellipsize.get();
            let wrap = self.wrap.get();

            if wrap {
                layout.set_wrap(pango::WrapMode::WordChar);
                layout.set_width(w * pango::SCALE);
            } else if ellipsize != pango::EllipsizeMode::None {
                layout.set_ellipsize(ellipsize);
                layout.set_width(w * pango::SCALE);
            }

            let align = if xalign < 0.25 {
                pango::Alignment::Left
            } else if xalign > 0.75 {
                pango::Alignment::Right
            } else {
                pango::Alignment::Center
            };
            layout.set_alignment(align);

            let (lw, lh) = layout.pixel_size();
            let dx = if layout.width() < 0 {
                (f64::from(w - lw) * f64::from(xalign)).max(0.0)
            } else {
                0.0
            };
            let dy = (f64::from(h - lh) * 0.5).max(0.0);

            let c = obj.color();
            cr.set_source_rgba(f64::from(c.red()), f64::from(c.green()), f64::from(c.blue()), f64::from(c.alpha()));
            cr.move_to(dx, dy);
            pangocairo::functions::show_layout(&cr, &layout);
        }
    }
}

glib::wrapper! {
    pub struct CrispLabel(ObjectSubclass<imp::CrispLabel>)
        @extends Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl CrispLabel {
    pub fn new(text: Option<&str>) -> Self {
        let obj: Self = glib::Object::new();
        if let Some(s) = text {
            obj.set_text(s);
        }
        obj
    }

    pub fn set_text(&self, text: &str) {
        let mut cur = self.imp().text.borrow_mut();
        if *cur == text {
            return;
        }
        *cur = text.to_string();
        drop(cur);
        self.queue_resize();
        self.queue_draw();
    }

    pub fn set_label(&self, text: &str) {
        self.set_text(text);
    }

    pub fn label(&self) -> String {
        self.imp().text.borrow().clone()
    }

    pub fn set_xalign(&self, xalign: f32) {
        let xalign = xalign.clamp(0.0, 1.0);
        if (self.imp().xalign.get() - xalign).abs() > f32::EPSILON {
            self.imp().xalign.set(xalign);
            self.queue_draw();
        }
    }

    pub fn set_ellipsize(&self, mode: pango::EllipsizeMode) {
        if self.imp().ellipsize.get() != mode {
            self.imp().ellipsize.set(mode);
            self.queue_resize();
            self.queue_draw();
        }
    }

    pub fn set_wrap(&self, wrap: bool) {
        if self.imp().wrap.get() != wrap {
            self.imp().wrap.set(wrap);
            self.queue_resize();
            self.queue_draw();
        }
    }

    pub fn set_max_width_chars(&self, chars: i32) {
        if self.imp().max_width_chars.get() != chars {
            self.imp().max_width_chars.set(chars);
            self.queue_resize();
        }
    }
}

pub fn crisp_button(text: &str) -> Button {
    let btn = Button::new();
    btn.set_child(Some(&CrispLabel::new(Some(text))));
    btn.update_property(&[gtk4::accessible::Property::Label(text)]);
    btn
}

pub fn crisp_toggle_button(text: &str) -> ToggleButton {
    let btn = ToggleButton::new();
    btn.set_child(Some(&CrispLabel::new(Some(text))));
    btn.update_property(&[gtk4::accessible::Property::Label(text)]);
    btn.connect_active_notify(|b| {
        if let Some(c) = b.child() {
            c.queue_draw();
        }
    });
    btn
}

pub fn set_button_crisp_label(btn: &Button, text: &str) {
    if let Some(lbl) = btn.child().and_then(|w| w.downcast::<CrispLabel>().ok()) {
        lbl.set_text(text);
    }
    btn.update_property(&[gtk4::accessible::Property::Label(text)]);
}
