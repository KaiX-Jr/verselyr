use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::io::AsyncReadExt;
use tokio::process::Command;

use crate::picker::AppState;

/// Multi-band audio energy extracted from system playback loopback (`parec`).
#[derive(Debug, Clone, Copy, Default)]
pub struct AudioBands {
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub beat: f32,
    pub level: f32,
}

pub async fn monitor_audio(state: Arc<Mutex<AppState>>) {
    let mut check = tokio::time::interval(Duration::from_millis(200));
    loop {
        check.tick().await;
        {
            let mut guard = state.lock().unwrap();
            if !audio_enabled(&guard) {
                guard.audio = AudioBands::default();
                guard.audio_status = "Audio reactivity paused";
                continue;
            }
            guard.audio_status = "Connecting to system output monitor…";
        }
        if capture_loop(&state, &mut check).await {
            continue;
        }
        {
            let mut guard = state.lock().unwrap();
            guard.audio = AudioBands::default();
            guard.audio_status = "System monitor unavailable (PipeWire/Pulse parec)";
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        check.reset();
    }
}

fn audio_enabled(state: &AppState) -> bool {
    state.audio_active && state.audio_reactive && !state.reduced_motion
}

async fn capture_loop(state: &Mutex<AppState>, check: &mut tokio::time::Interval) -> bool {
    let Ok(mut child) = Command::new("parec")
        .args([
            "--device=@DEFAULT_MONITOR@",
            "--raw",
            "--format=s16le",
            "--rate=16000",
            "--channels=1",
            "--latency-msec=32",
            "--process-time-msec=16",
            "--client-name=Verselyr",
            "--stream-name=Ambience Monitor",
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

    let Some(mut out) = child.stdout.take() else {
        return false;
    };

    let mut analyzer = BandAnalyzer::default();
    let mut buf = [0u8; 640]; // 20ms @ 16kHz mono s16le
    let mut filled = 0usize;
    let mut last_read = Instant::now();

    let stopped_cleanly = loop {
        tokio::select! {
            res = out.read(&mut buf[filled..]) => {
                let Ok(n) = res else { break false; };
                if n == 0 {
                    break false;
                }
                filled += n;
                last_read = Instant::now();
                if filled == buf.len() {
                    let bands = analyzer.process(&buf);
                    let mut guard = state.lock().unwrap();
                    guard.audio = bands;
                    guard.audio_status = "Live system audio reactive";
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
    stopped_cleanly
}

#[derive(Default)]
struct BandAnalyzer {
    sub_lp: f32,
    bass_lp: f32,
    mid_lp: f32,
    prev_x: f32,
    bass_avg: f32,
    bands: AudioBands,
}

impl BandAnalyzer {
    fn process(&mut self, bytes: &[u8; 640]) -> AudioBands {
        let mut bass_sq = 0.0_f32;
        let mut mid_sq = 0.0_f32;
        let mut treb_sq = 0.0_f32;
        let mut total_sq = 0.0_f32;

        for chunk in bytes.chunks_exact(2) {
            let x = f32::from(i16::from_le_bytes([chunk[0], chunk[1]])) / 32768.0;
            // 1-pole splits at ~16kHz: sub (~25Hz), bass (~190Hz), mid (~2.2kHz)
            self.sub_lp += (x - self.sub_lp) * 0.010;
            self.bass_lp += (x - self.bass_lp) * 0.072;
            self.mid_lp += (x - self.mid_lp) * 0.520;

            let bass = self.bass_lp - self.sub_lp;
            let mid = self.mid_lp - self.bass_lp;
            let treb = (x - self.mid_lp) * 0.85 + (x - self.prev_x) * 0.25;
            self.prev_x = x;

            bass_sq += bass * bass;
            mid_sq += mid * mid;
            treb_sq += treb * treb;
            total_sq += x * x;
        }

        let bass_rms = (bass_sq / 320.0).sqrt();
        let mid_rms = (mid_sq / 320.0).sqrt();
        let treb_rms = (treb_sq / 320.0).sqrt();
        let rms = (total_sq / 320.0).sqrt();

        let onset = (bass_rms - self.bass_avg * 1.15).max(0.0);
        self.bass_avg += (bass_rms - self.bass_avg) * 0.045;

        let t_bass = (bass_rms * 3.6 + onset * 7.5).clamp(0.0, 1.0);
        let t_mid = (mid_rms * 3.4).clamp(0.0, 1.0);
        let t_treb = (treb_rms * 4.2).clamp(0.0, 1.0);
        let t_beat = (onset * 10.5).clamp(0.0, 1.0);
        let t_lvl = (onset * 8.5 + rms * 1.4).clamp(0.0, 1.0);

        self.bands.bass = t_bass.max(self.bands.bass * 0.80);
        self.bands.mid = t_mid.max(self.bands.mid * 0.78);
        self.bands.treble = t_treb.max(self.bands.treble * 0.74);
        self.bands.beat = t_beat.max(self.bands.beat * 0.76);
        self.bands.level = t_lvl.max(self.bands.level * 0.82);
        self.bands
    }
}
