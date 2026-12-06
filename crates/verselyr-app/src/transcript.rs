use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Button, FlowBox, Label, Orientation, Overlay, ScrolledWindow};
use tokio::sync::mpsc;

use crate::picker::{AppState, PickerCommand};

pub struct TranscriptHandle {
    pub root: Overlay,
    pub update: Box<dyn Fn()>,
}

pub fn create_transcript_view(
    state: Arc<Mutex<AppState>>,
    cmd_tx: mpsc::UnboundedSender<PickerCommand>,
) -> TranscriptHandle {
    let scroller = ScrolledWindow::new();
    scroller.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);
    scroller.set_hexpand(true);
    scroller.set_vexpand(true);

    let sheet = GtkBox::new(Orientation::Vertical, 10);
    sheet.add_css_class("transcript-sheet");
    sheet.set_halign(Align::Center);
    sheet.set_valign(Align::Start);
    sheet.set_margin_top(88);
    sheet.set_margin_bottom(84);
    sheet.set_margin_start(24);
    sheet.set_margin_end(24);
    sheet.set_size_request(360, -1);

    let header = Label::new(Some("Transcript"));
    header.add_css_class("verci-eyebrow");
    header.set_xalign(0.0);
    sheet.append(&header);

    let rows_box = GtkBox::new(Orientation::Vertical, 4);
    sheet.append(&rows_box);
    scroller.set_child(Some(&sheet));

    let back_to_now = Button::with_label("Jump to active line");
    back_to_now.add_css_class("verci-btn");
    back_to_now.add_css_class("is-primary");
    back_to_now.set_halign(Align::Center);
    back_to_now.set_valign(Align::End);
    back_to_now.set_margin_bottom(24);
    back_to_now.set_visible(false);

    let root = Overlay::new();
    root.set_child(Some(&scroller));
    root.add_overlay(&back_to_now);

    let auto_follow = Rc::new(Cell::new(true));
    let programmatic_scroll = Rc::new(Cell::new(false));
    let built_rev = Rc::new(Cell::new(u64::MAX));
    let built_demo = Rc::new(Cell::new(false));
    let row_widgets: Rc<RefCell<Vec<(Button, Vec<(Label, usize)>)>>> =
        Rc::new(RefCell::new(Vec::new()));
    let active_line_cache = Rc::new(Cell::new(None::<usize>));

    {
        let adj = scroller.vadjustment();
        let af = Rc::clone(&auto_follow);
        let prog = Rc::clone(&programmatic_scroll);
        let btn = back_to_now.downgrade();
        adj.connect_value_changed(move |_| {
            if !prog.get() {
                af.set(false);
                if let Some(b) = btn.upgrade() {
                    b.set_visible(true);
                }
            }
        });
    }

    {
        let af = Rc::clone(&auto_follow);
        let btn = back_to_now.clone();
        let active_c = Rc::clone(&active_line_cache);
        let rows_r = Rc::clone(&row_widgets);
        let sc = scroller.clone();
        let prog = Rc::clone(&programmatic_scroll);
        btn.connect_clicked(move |b| {
            af.set(true);
            b.set_visible(false);
            if let Some(li) = active_c.get() {
                scroll_to_row(&sc, &rows_r.borrow(), li, &prog);
            }
        });
    }

    let update = {
        let state = Arc::clone(&state);
        let tx = cmd_tx;
        let rows_box = rows_box.clone();
        let row_widgets = Rc::clone(&row_widgets);
        let built_rev = Rc::clone(&built_rev);
        let built_demo = Rc::clone(&built_demo);
        let active_line_cache = Rc::clone(&active_line_cache);
        let auto_follow = Rc::clone(&auto_follow);
        let scroller = scroller.clone();
        let back_to_now = back_to_now.clone();
        let prog = Rc::clone(&programmatic_scroll);

        Box::new(move || {
            let now = Instant::now();
            let (rev, use_demo, pos_ms, track_opt, scale) = {
                let mut g = state.lock().unwrap();
                let use_demo = g.using_preview();
                let pos = if use_demo {
                    g.tick_preview(now)
                } else {
                    g.live_clock.effective_position_ms(now)
                };
                let trk = if use_demo {
                    Some(g.preview_track().clone())
                } else {
                    g.live_track.clone()
                };
                (g.lyrics_revision, use_demo, pos, trk, g.text_scale)
            };

            if built_rev.get() != rev || built_demo.get() != use_demo {
                built_rev.set(rev);
                built_demo.set(use_demo);
                active_line_cache.set(None);
                while let Some(child) = rows_box.first_child() {
                    rows_box.remove(&child);
                }
                row_widgets.borrow_mut().clear();

                if let Some(ref trk) = track_opt {
                    let mut created = Vec::with_capacity(trk.lines.len());
                    for line in &trk.lines {
                        let row_btn = Button::new();
                        row_btn.add_css_class("transcript-row");
                        let flow = FlowBox::new();
                        flow.set_selection_mode(gtk4::SelectionMode::None);
                        flow.set_min_children_per_line(1);
                        flow.set_max_children_per_line(16);
                        flow.set_column_spacing(6);
                        flow.set_row_spacing(4);
                        flow.set_can_target(false);

                        let mut word_labels = Vec::new();
                        for (wi, w) in line.words.iter().enumerate() {
                            if w.is_whitespace || w.text.trim().is_empty() {
                                continue;
                            }
                            let lbl = Label::new(Some(w.text.trim()));
                            lbl.add_css_class("verci-muted");
                            let size_pt = (16.0 * scale).clamp(13.0, 26.0);
                            let attrs = gtk4::pango::AttrList::new();
                            attrs.insert(gtk4::pango::AttrSize::new(
                                (size_pt * f64::from(gtk4::pango::SCALE)) as i32,
                            ));
                            lbl.set_attributes(Some(&attrs));
                            flow.insert(&lbl, -1);
                            word_labels.push((lbl, wi));
                        }

                        row_btn.set_child(Some(&flow));
                        let cue_ms = line.start_ms;
                        let tx_c = tx.clone();
                        row_btn.connect_clicked(move |_| {
                            let _ = tx_c.send(PickerCommand::SeekToLyric {
                                cue_ms,
                                lyrics_revision: rev,
                            });
                        });
                        rows_box.append(&row_btn);
                        created.push((row_btn, word_labels));
                    }
                    *row_widgets.borrow_mut() = created;
                } else {
                    let empty = Label::new(Some("No lyrics available for this track"));
                    empty.add_css_class("verci-muted");
                    empty.set_margin_top(16);
                    rows_box.append(&empty);
                }
            }

            let active = track_opt.as_ref().and_then(|t| t.active_at(pos_ms));
            let active_li = active.map(|(li, _)| li);
            let active_wi = active.and_then(|(_, wi)| wi);
            let rows = row_widgets.borrow();

            for (li, (row_btn, word_lbls)) in rows.iter().enumerate() {
                let is_cur = active_li == Some(li);
                if row_btn.has_css_class("is-active") != is_cur {
                    if is_cur {
                        row_btn.add_css_class("is-active");
                    } else {
                        row_btn.remove_css_class("is-active");
                    }
                }
                for (lbl, wi) in word_lbls {
                    let is_w = is_cur && active_wi == Some(*wi);
                    if is_w {
                        lbl.remove_css_class("verci-muted");
                        lbl.add_css_class("verci-heading");
                    } else {
                        lbl.remove_css_class("verci-heading");
                        lbl.add_css_class("verci-muted");
                    }
                }
            }

            if active_li != active_line_cache.get() {
                active_line_cache.set(active_li);
                if auto_follow.get() {
                    if let Some(li) = active_li {
                        scroll_to_row(&scroller, &rows, li, &prog);
                    }
                    back_to_now.set_visible(false);
                }
            }
        })
    };

    TranscriptHandle {
        root,
        update,
    }
}

fn scroll_to_row(
    scroller: &ScrolledWindow,
    rows: &[(Button, Vec<(Label, usize)>)],
    idx: usize,
    guard: &Cell<bool>,
) {
    let Some((btn, _)) = rows.get(idx) else {
        return;
    };
    let adj = scroller.vadjustment();
    if let Some(bounds) = btn.compute_bounds(scroller) {
        let target = (adj.value() + f64::from(bounds.y()) - f64::from(scroller.height()) * 0.36)
            .clamp(0.0, (adj.upper() - adj.page_size()).max(0.0));
        guard.set(true);
        adj.set_value(target);
        guard.set(false);
    }
}
