use std::cell::Cell;

use gtk4::glib;
use gtk4::graphene::{Point, Rect};
use gtk4::gsk::{ColorStop, MaskMode};
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::{gdk, BinLayout, Snapshot, Widget};

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ProgressiveBlurBox {
        pub enabled: Cell<bool>,
        pub blur_height: Cell<f64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ProgressiveBlurBox {
        const NAME: &'static str = "VerselyrProgressiveBlurBox";
        type Type = super::ProgressiveBlurBox;
        type ParentType = Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<BinLayout>();
        }
    }

    impl ObjectImpl for ProgressiveBlurBox {
        fn constructed(&self) {
            self.parent_constructed();
            self.enabled.set(true);
            self.blur_height.set(132.0);
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for ProgressiveBlurBox {
        fn snapshot(&self, snapshot: &Snapshot) {
            let obj = self.obj();
            let Some(child) = obj.first_child() else {
                return;
            };

            let w = obj.width() as f32;
            let h = obj.height() as f32;
            let blur_h = self.blur_height.get() as f32;

            if !self.enabled.get() || w <= 2.0 || h <= blur_h + 24.0 || blur_h <= 8.0 {
                obj.snapshot_child(&child, snapshot);
                return;
            }

            // Record child once per frame into a reusable GPU render node.
            let child_snap = Snapshot::new();
            obj.snapshot_child(&child, &child_snap);
            let Some(node) = child_snap.to_node() else {
                return;
            };

            let top_h = blur_h.min(h * 0.34);
            let zero = Point::new(0.0, 0.0);

            // 1) Crisp main stage fading out seamlessly as content rises into the top blur zone.
            let sharp_end = Point::new(0.0, top_h);
            snapshot.push_mask(MaskMode::Alpha);
            snapshot.append_linear_gradient(
                &Rect::new(0.0, 0.0, w, top_h),
                &zero,
                &sharp_end,
                &[
                    ColorStop::new(0.0, gdk::RGBA::new(1.0, 1.0, 1.0, 0.0)),
                    ColorStop::new(0.38, gdk::RGBA::new(1.0, 1.0, 1.0, 0.0)),
                    ColorStop::new(0.72, gdk::RGBA::new(1.0, 1.0, 1.0, 0.45)),
                    ColorStop::new(1.0, gdk::RGBA::new(1.0, 1.0, 1.0, 1.0)),
                ],
            );
            snapshot.append_color(
                &gdk::RGBA::new(1.0, 1.0, 1.0, 1.0),
                &Rect::new(0.0, top_h, w, (h - top_h).max(0.0)),
            );
            snapshot.pop();
            snapshot.append_node(&node);
            snapshot.pop();

            // 2) Two clean progressive GPU blur bands toward the top Liquid Glass bar.
            let bands: [(f64, f32, [(f32, f32); 4]); 2] = [
                (
                    5.0,
                    top_h * 1.05,
                    [(0.0, 0.0), (0.36, 0.48), (0.70, 0.88), (1.0, 0.0)],
                ),
                (
                    15.0,
                    top_h * 0.72,
                    [(0.0, 0.28), (0.34, 0.74), (0.68, 0.40), (1.0, 0.0)],
                ),
            ];

            for (radius, band_h, stops) in bands {
                let clip_bounds = Rect::new(0.0, 0.0, w, (band_h + 28.0).min(h));
                let grad_rect = Rect::new(0.0, 0.0, w, band_h);
                let band_end = Point::new(0.0, band_h);
                let color_stops: Vec<ColorStop> = stops
                    .iter()
                    .map(|&(pos, alpha)| ColorStop::new(pos, gdk::RGBA::new(1.0, 1.0, 1.0, alpha)))
                    .collect();

                snapshot.push_clip(&clip_bounds);
                snapshot.push_mask(MaskMode::Alpha);
                snapshot.append_linear_gradient(&grad_rect, &zero, &band_end, &color_stops);
                snapshot.pop();
                snapshot.push_blur(radius);
                snapshot.append_node(&node);
                snapshot.pop();
                snapshot.pop();
                snapshot.pop();
            }
        }
    }
}

glib::wrapper! {
    pub struct ProgressiveBlurBox(ObjectSubclass<imp::ProgressiveBlurBox>)
        @extends Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl ProgressiveBlurBox {
    pub fn new(child: &impl IsA<Widget>, blur_height: f64) -> Self {
        let obj: Self = glib::Object::new();
        obj.set_hexpand(true);
        obj.set_vexpand(true);
        obj.imp().blur_height.set(blur_height.max(0.0));
        child.set_parent(&obj);
        obj
    }

    pub fn set_enabled(&self, enabled: bool) {
        if self.imp().enabled.get() != enabled {
            self.imp().enabled.set(enabled);
            self.queue_draw();
        }
    }
}
