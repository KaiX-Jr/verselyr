use std::cell::RefCell;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gtk4::cairo;
use gtk4::prelude::*;
use gtk4::{Box as GtkBox, DrawingArea, Expander, Orientation, Scale, Switch};
use verselyr_core::model::RgbColor;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

use serde::{Deserialize, Serialize};

use crate::crisp_label::CrispLabel;
use crate::engine::AppState;
use crate::renderer::artwork_to_cairo_surface;
use crate::styles::BackgroundPreset;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AmbientSettings {
    pub reactive: bool,
    pub two_colors: bool,
    pub motion_art: bool,
    pub show_lyrics: bool,
    pub thickness: f64,
    pub glow: f64,
}

impl Default for AmbientSettings {
    fn default() -> Self {
        Self {
            reactive: true,
            two_colors: true,
            motion_art: true,
            show_lyrics: true,
            thickness: 3.0,
            glow: 42.0,
        }
    }
}

pub struct AmbientView {
    pub artwork: DrawingArea,
    pub edge: DrawingArea,
    pub settings: Expander,
    pub update: Box<dyn Fn(bool, bool)>,
}

pub fn create_ambient_view(state: Arc<Mutex<AppState>>) -> AmbientView {
    let artwork = DrawingArea::new();
    let edge = DrawingArea::new();
    for area in [&artwork, &edge] {
        area.set_can_target(false);
        area.set_visible(false);
        area.set_hexpand(true);
        area.set_vexpand(true);
    }

    let mut cover = None;
    let mut cover_version = None;
    let mut loaded = Instant::now();
    let mut last_draw = Instant::now();
    let mut phase = 0.0_f64;
    {
        let state = Arc::clone(&state);
        let motion = RefCell::new(move |cr: &cairo::Context, w: f64, h: f64| {
            let (version, art, primary, secondary, playing) = {
                let guard = state.lock().unwrap();
                let art = guard
                    .artwork
                    .as_ref()
                    .filter(|_| guard.ambient.motion_art && !guard.using_preview());
                let palette = guard.effective_palette(guard.artwork.is_none() || guard.using_preview());
                (
                    art.map(|_| guard.artwork_version),
                    art.cloned(),
                    palette.highlight,
                    palette.secondary,
                    !guard.reduced_motion
                        && (guard.live_clock.is_playing() && !guard.using_preview()
                            || guard.ambient_level > 0.035),
                )
            };
            let now = Instant::now();
            if playing {
                phase += now.duration_since(last_draw).as_secs_f64().min(0.05);
            }
            last_draw = now;
            if version != cover_version {
                cover = art.as_deref().and_then(artwork_to_cairo_surface);
                cover_version = version;
                loaded = now;
            }

            let fallback = cairo::RadialGradient::new(
                w * 0.72,
                h * 0.40,
                0.0,
                w * 0.72,
                h * 0.40,
                w.max(h) * 0.78,
            );
            gradient_stop(&fallback, 0.0, primary, 0.42, 1.0);
            gradient_stop(&fallback, 0.54, secondary, 0.28, 1.0);
            fallback.add_color_stop_rgb(1.0, 0.03, 0.04, 0.08);
            let _ = cr.set_source(&fallback);
            let _ = cr.paint();
            if let Some(surface) = &cover {
                let zoom = 1.03 + 0.025 * (phase * 0.36).sin();
                let scale = (h / f64::from(surface.height()))
                    .max(w / f64::from(surface.width()))
                    * zoom;
                let dx = w * 0.012 * (phase * 0.31).sin();
                let dy = h * 0.012 * (phase * 0.24).sin();
                let pattern = cairo::SurfacePattern::create(surface);
                pattern.set_extend(cairo::Extend::Pad);
                pattern.set_filter(cairo::Filter::Bilinear);
                let _ = cr.save();
                cr.translate(
                    (w - f64::from(surface.width()) * scale) * 0.5 + dx,
                    (h - f64::from(surface.height()) * scale) * 0.5 + dy,
                );
                cr.scale(scale, scale);
                let _ = cr.set_source(&pattern);
                let _ =
                    cr.paint_with_alpha((now.duration_since(loaded).as_secs_f64() * 2.8).min(1.0));
                let _ = cr.restore();
                cr.set_source_rgba(0.015, 0.02, 0.04, 0.33);
                let _ = cr.paint();
            }
        });
        artwork
            .set_draw_func(move |_, cr, w, h| motion.borrow_mut()(cr, f64::from(w), f64::from(h)));
    }

    {
        let state = Arc::clone(&state);
        edge.set_draw_func(move |_, cr, w, h| {
            let (settings, level, primary, secondary) = {
                let guard = state.lock().unwrap();
                let palette = guard.effective_palette(guard.artwork.is_none() || guard.using_preview());
                (
                    guard.ambient,
                    f64::from(guard.ambient_level),
                    palette.highlight,
                    palette.secondary,
                )
            };
            let pulse = if settings.reactive { level } else { 0.44 };
            let w = f64::from(w);
            let h = f64::from(h);
            let thickness = settings.thickness * (0.84 + 0.72 * pulse);
            let spread = settings.glow * (0.68 + pulse * 0.60);
            let inner = if settings.two_colors {
                secondary
            } else {
                primary
            };
            // Stepped perimeter strokes (4 passes instead of 12) for fast software rasterization.
            for ring in (1..=4).rev() {
                let t = f64::from(ring) / 4.0;
                let alpha = (1.0 - t * 0.85).powi(2) * (0.11 + 0.20 * pulse);
                let gradient = cairo::LinearGradient::new(0.0, 0.0, w * 0.72, h);
                gradient_stop(&gradient, 0.0, inner, 1.0, alpha * 0.72);
                gradient_stop(&gradient, 0.56, inner, 1.0, alpha);
                gradient_stop(&gradient, 1.0, primary, 1.0, alpha);
                let _ = cr.set_source(&gradient);
                cr.set_line_width((thickness + spread * t) * 2.0);
                cr.rectangle(0.0, 0.0, w, h);
                let _ = cr.stroke();
            }
            let gradient = cairo::LinearGradient::new(0.0, 0.0, w * 0.72, h);
            let alpha = 0.48 + 0.49 * pulse;
            gradient_stop(&gradient, 0.0, inner, 1.0, alpha * 0.62);
            gradient_stop(&gradient, 0.58, inner, 1.0, alpha);
            gradient_stop(&gradient, 1.0, primary, 1.0, alpha);
            let _ = cr.set_source(&gradient);
            cr.set_line_width(thickness * 2.0);
            cr.rectangle(0.0, 0.0, w, h);
            let _ = cr.stroke();
        });
    }

    let settings = Expander::new(None);
    let exp_lbl = CrispLabel::new(Some("Ambient frame settings"));
    exp_lbl.set_xalign(0.0);
    settings.set_label_widget(Some(&exp_lbl));
    let panel = GtkBox::new(Orientation::Vertical, 8);
    panel.set_margin_top(8);
    for (name, field) in [
        (
            "Audio reactivity",
            (|s: &mut AmbientSettings| &mut s.reactive) as fn(&mut AmbientSettings) -> &mut bool,
        ),
        ("Two-color blend", |s: &mut AmbientSettings| {
            &mut s.two_colors
        }),
        ("Motion artwork", |s: &mut AmbientSettings| {
            &mut s.motion_art
        }),
        ("Show lyrics", |s: &mut AmbientSettings| {
            &mut s.show_lyrics
        }),
    ] {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let label = setting_label(name);
        let control = Switch::new();
        control.set_active(*field(&mut state.lock().unwrap().ambient));
        control.update_property(&[gtk4::accessible::Property::Label(name)]);
        let state = Arc::clone(&state);
        control.connect_active_notify(move |control| {
            *field(&mut state.lock().unwrap().ambient) = control.is_active();
        });
        row.append(&label);
        row.append(&control);
        panel.append(&row);
    }
    for (name, min, max, field) in [
        (
            "Frame width",
            1.0,
            10.0,
            (|s: &mut AmbientSettings| &mut s.thickness) as fn(&mut AmbientSettings) -> &mut f64,
        ),
        ("Glow spread", 2.0, 85.0, |s: &mut AmbientSettings| &mut s.glow),
    ] {
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let label = setting_label(name);
        let scale = Scale::with_range(Orientation::Horizontal, min, max, 1.0);
        scale.set_size_request(104, -1);
        scale.set_value(*field(&mut state.lock().unwrap().ambient));
        scale.update_property(&[gtk4::accessible::Property::Label(name)]);
        let state = Arc::clone(&state);
        scale.connect_value_changed(move |scale| {
            *field(&mut state.lock().unwrap().ambient) = scale.value();
        });
        row.append(&label);
        row.append(&scale);
        panel.append(&row);
    }
    let status = setting_label("");
    status.set_wrap(true);
    status.set_max_width_chars(34);
    status.add_css_class("muted");
    panel.append(&status);
    settings.set_child(Some(&panel));

    let update = {
        let artwork = artwork.clone();
        let edge = edge.clone();
        Box::new(move |show: bool, animate: bool| {
            if artwork.is_visible() != show {
                artwork.set_visible(show);
                edge.set_visible(show);
            }
            if animate {
                artwork.queue_draw();
                edge.queue_draw();
            }
            if show {
                let text = state.lock().unwrap().ambient_audio_status;
                if status.label() != text {
                    status.set_label(text);
                }
            }
        })
    };
    AmbientView {
        artwork,
        edge,
        settings,
        update,
    }
}

fn setting_label(name: &str) -> CrispLabel {
    let label = CrispLabel::new(Some(name));
    label.set_hexpand(true);
    label.set_xalign(0.0);
    label
}

fn gradient_stop(
    gradient: &cairo::Gradient,
    offset: f64,
    color: RgbColor,
    brightness: f64,
    alpha: f64,
) {
    let channel = |v| f64::from(v) * brightness / 255.0;
    gradient.add_color_stop_rgba(
        offset,
        channel(color.r),
        channel(color.g),
        channel(color.b),
        alpha,
    );
}

pub async fn monitor_audio(state: Arc<Mutex<AppState>>) {
    let mut check = tokio::time::interval(Duration::from_millis(160));
    loop {
        check.tick().await;
        {
            let mut guard = state.lock().unwrap();
            if !audio_enabled(&guard) {
                guard.ambient_level = 0.0;
                guard.ambient_audio_status = "Audio reactivity is off";
                continue;
            }
            guard.ambient_audio_status = "Connecting to system output monitor…";
        }
        if capture_output(&state, &mut check).await {
            continue;
        }
        {
            let mut guard = state.lock().unwrap();
            guard.ambient_level = 0.0;
            guard.ambient_audio_status = "System output monitor unavailable (check parec / PipeWire-Pulse)";
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        check.reset();
    }
}

fn audio_enabled(state: &AppState) -> bool {
    state.ambient_active
        && (state.style == crate::styles::LyricStyle::SpectrumStage
            || matches!(
                state.background,
                BackgroundPreset::AmbientLight
                    | BackgroundPreset::AlbumSync
                    | BackgroundPreset::MetaballsAlbumSync
                    | BackgroundPreset::PrismaticFlow
                    | BackgroundPreset::StarfieldNebula
                    | BackgroundPreset::SonoraPulse
                    | BackgroundPreset::EdgeGlow
            ))
        && state.ambient.reactive
}

async fn capture_output(state: &Mutex<AppState>, check: &mut tokio::time::Interval) -> bool {
    // @DEFAULT_MONITOR@ is a playback sink monitor. Never fall back to the default input source.
    let Ok(mut child) = Command::new("parec")
        .args([
            "--device=@DEFAULT_MONITOR@",
            "--raw",
            "--format=s16le",
            "--rate=16000",
            "--channels=1",
            "--latency-msec=40",
            "--process-time-msec=20",
            "--client-name=Verselyr",
            "--stream-name=Ambient Light",
            "--property=node.dont-fallback=true",
            "--property=node.dont-reconnect=true",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    else {
        return false;
    };
    let Some(mut output) = child.stdout.take() else {
        return false;
    };
    let mut detector = BeatEnvelope::default();
    let mut audio = [0; 640]; // 20 ms of mono 16 kHz s16le.
    let mut filled = 0;
    let mut last_read = Instant::now();
    let disabled = loop {
        tokio::select! {
            result = output.read(&mut audio[filled..]) => {
                let Ok(count) = result else { break false };
                if count == 0 {
                    break false;
                }
                filled += count;
                last_read = Instant::now();
                if filled == audio.len() {
                    let mut guard = state.lock().unwrap();
                    guard.ambient_level = detector.advance(&audio);
                    guard.ambient_audio_status = "Listening to system playback only.";
                    filled = 0;
                }
            }
            _ = check.tick() => {
                if !audio_enabled(&state.lock().unwrap()) {
                    break true;
                }
                if last_read.elapsed() > Duration::from_secs(3) {
                    break false;
                }
            }
        }
    };
    let _ = child.kill().await;
    disabled
}

#[derive(Default)]
struct BeatEnvelope {
    low: f32,
    sub: f32,
    average: f32,
    level: f32,
}

impl BeatEnvelope {
    fn advance(&mut self, samples: &[u8; 640]) -> f32 {
        let mut bass_energy = 0.0;
        let mut signal_energy = 0.0;
        for sample in samples.chunks_exact(2) {
            let x = f32::from(i16::from_le_bytes([sample[0], sample[1]])) / 32768.0;
            self.low += (x - self.low) * 0.061;
            self.sub += (x - self.sub) * 0.008;
            bass_energy += (self.low - self.sub).powi(2);
            signal_energy += x * x;
        }
        let bass = (bass_energy / 320.0).sqrt();
        let rms = (signal_energy / 320.0).sqrt();
        let onset = (bass - self.average * 1.14).max(0.0);
        self.average += (bass - self.average) * 0.042;
        let target = (onset * 9.5 + rms * 1.25).clamp(0.0, 1.0);
        self.level = target.max(self.level * 0.82);
        self.level
    }
}
