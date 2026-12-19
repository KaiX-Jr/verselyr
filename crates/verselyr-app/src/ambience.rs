use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::picker::AppState;

/// Multi-band audio energy extracted from system playback loopback (`parec` on Linux, WASAPI on Windows).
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
            #[cfg(target_os = "windows")]
            {
                guard.audio_status = "System monitor unavailable (WASAPI loopback)";
            }
            #[cfg(not(target_os = "windows"))]
            {
                guard.audio_status = "System monitor unavailable (PipeWire/Pulse parec)";
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
        check.reset();
    }
}

fn audio_enabled(state: &AppState) -> bool {
    state.audio_active && state.audio_reactive && !state.reduced_motion
}

#[cfg(target_os = "linux")]
async fn capture_loop(state: &Mutex<AppState>, check: &mut tokio::time::Interval) -> bool {
    use std::process::Stdio;
    use std::time::Instant;
    use tokio::io::AsyncReadExt;
    use tokio::process::Command;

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
                    let mut mono = [0.0_f32; 320];
                    for (dst, chunk) in mono.iter_mut().zip(buf.chunks_exact(2)) {
                        *dst = f32::from(i16::from_le_bytes([chunk[0], chunk[1]])) / 32768.0;
                    }
                    let bands = analyzer.process_samples(&mono);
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

#[cfg(target_os = "windows")]
async fn capture_loop(state: &Arc<Mutex<AppState>>, _check: &mut tokio::time::Interval) -> bool {
    let st = Arc::clone(state);
    tokio::task::spawn_blocking(move || wasapi_capture_blocking(&st))
        .await
        .unwrap_or(false)
}

#[cfg(target_os = "windows")]
fn wasapi_capture_blocking(state: &Mutex<AppState>) -> bool {
    use std::ptr;
    use windows::Win32::Foundation::{S_FALSE, S_OK};
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: Paired with a successful `CoInitializeEx` on this worker thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    struct CoTaskMemGuard(*mut WAVEFORMATEX);
    impl Drop for CoTaskMemGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: Allocated by `IAudioClient::GetMixFormat`.
                unsafe { CoTaskMemFree(Some(self.0.cast())) };
            }
        }
    }

    // Subformat GUIDs for WAVEFORMATEXTENSIBLE.
    const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: windows::core::GUID =
        windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);
    const KSDATAFORMAT_SUBTYPE_PCM: windows::core::GUID =
        windows::core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
    const WAVE_FORMAT_PCM: u16 = 0x0001;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;

    #[derive(Clone, Copy)]
    enum SampleFormat {
        Float32,
        Pcm16,
    }

    // SAFETY: All COM objects are initialized, used, and dropped on this dedicated MTA thread.
    unsafe {
        let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _com = ComGuard(hr == S_OK || hr == S_FALSE);

        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return false;
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return false;
        };
        let Ok(audio_client): Result<IAudioClient, _> = device.Activate(CLSCTX_ALL, None) else {
            return false;
        };
        let Ok(mix_ptr) = audio_client.GetMixFormat() else {
            return false;
        };
        let _fmt_guard = CoTaskMemGuard(mix_ptr);
        if mix_ptr.is_null() {
            return false;
        }
        let fmt = &*mix_ptr;
        let sample_rate = fmt.nSamplesPerSec.max(1);
        let channels = fmt.nChannels.max(1) as usize;
        let bits = fmt.wBitsPerSample;

        let sample_fmt = if fmt.wFormatTag == WAVE_FORMAT_IEEE_FLOAT && bits == 32 {
            SampleFormat::Float32
        } else if fmt.wFormatTag == WAVE_FORMAT_PCM && bits == 16 {
            SampleFormat::Pcm16
        } else if fmt.wFormatTag == WAVE_FORMAT_EXTENSIBLE && fmt.cbSize >= 22 {
            let ext = &*(mix_ptr.cast::<WAVEFORMATEXTENSIBLE>());
            // SAFETY: SubFormat is aligned inside WAVEFORMATEXTENSIBLE.
            let sub = ptr::read_unaligned(ptr::addr_of!(ext.SubFormat));
            if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT && bits == 32 {
                SampleFormat::Float32
            } else if sub == KSDATAFORMAT_SUBTYPE_PCM && bits == 16 {
                SampleFormat::Pcm16
            } else {
                return false;
            }
        } else {
            return false;
        };

        let hns_buffer = 1_000_000; // 100ms ring buffer
        if audio_client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                hns_buffer,
                0,
                mix_ptr,
                None,
            )
            .is_err()
        {
            return false;
        }
        let Ok(capture): Result<IAudioCaptureClient, _> = audio_client.GetService() else {
            return false;
        };
        if audio_client.Start().is_err() {
            return false;
        }

        let mut analyzer = BandAnalyzer::default();
        let mut frame_buf = Vec::<f32>::with_capacity(320);
        let stride = (sample_rate as f32 / 16_000.0).max(1.0);
        let mut frac = 0.0_f32;
        let bytes_per_sample = (bits / 8) as usize;
        let frame_bytes = channels * bytes_per_sample;

        let stopped_cleanly = loop {
            if !audio_enabled(&state.lock().unwrap()) {
                break true;
            }

            let Ok(mut packet_len) = capture.GetNextPacketSize() else {
                break false;
            };
            if packet_len == 0 {
                std::thread::sleep(Duration::from_millis(12));
                continue;
            }

            while packet_len > 0 {
                let mut data_ptr = ptr::null_mut();
                let mut num_frames = 0u32;
                let mut flags = 0u32;
                if capture
                    .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                    .is_err()
                {
                    let _ = audio_client.Stop();
                    return false;
                }

                let is_silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || data_ptr.is_null();
                if is_silent {
                    for _ in 0..num_frames {
                        frac += 1.0;
                        if frac >= stride {
                            frac -= stride;
                            frame_buf.push(0.0);
                        }
                    }
                } else {
                    let total_bytes = num_frames as usize * frame_bytes;
                    let slice = std::slice::from_raw_parts(data_ptr, total_bytes);
                    for f in 0..num_frames as usize {
                        frac += 1.0;
                        if frac < stride {
                            continue;
                        }
                        frac -= stride;
                        let base = f * frame_bytes;
                        let mut sum = 0.0_f32;
                        for ch in 0..channels {
                            let off = base + ch * bytes_per_sample;
                            sum += match sample_fmt {
                                SampleFormat::Float32 => f32::from_le_bytes([
                                    slice[off],
                                    slice[off + 1],
                                    slice[off + 2],
                                    slice[off + 3],
                                ]),
                                SampleFormat::Pcm16 => {
                                    f32::from(i16::from_le_bytes([slice[off], slice[off + 1]]))
                                        / 32768.0
                                }
                            };
                        }
                        frame_buf.push((sum / channels as f32).clamp(-1.0, 1.0));
                    }
                }

                let _ = capture.ReleaseBuffer(num_frames);

                while frame_buf.len() >= 320 {
                    let bands = analyzer.process_samples(&frame_buf[..320]);
                    frame_buf.drain(..320);
                    let mut guard = state.lock().unwrap();
                    guard.audio = bands;
                    guard.audio_status = "Live system audio reactive (WASAPI)";
                }

                packet_len = match capture.GetNextPacketSize() {
                    Ok(n) => n,
                    Err(_) => {
                        let _ = audio_client.Stop();
                        return false;
                    }
                };
            }
        };

        let _ = audio_client.Stop();
        stopped_cleanly
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
async fn capture_loop(_state: &Mutex<AppState>, _check: &mut tokio::time::Interval) -> bool {
    false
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
    fn process_samples(&mut self, samples: &[f32]) -> AudioBands {
        if samples.is_empty() {
            return self.bands;
        }
        let mut bass_sq = 0.0_f32;
        let mut mid_sq = 0.0_f32;
        let mut treb_sq = 0.0_f32;
        let mut total_sq = 0.0_f32;

        for &x in samples {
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

        let n = samples.len() as f32;
        let bass_rms = (bass_sq / n).sqrt();
        let mid_rms = (mid_sq / n).sqrt();
        let treb_rms = (treb_sq / n).sqrt();
        let rms = (total_sq / n).sqrt();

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzer_reports_silence_as_zero_and_detects_bass_sine() {
        let mut a = BandAnalyzer::default();
        let silence = [0.0_f32; 320];
        let b0 = a.process_samples(&silence);
        assert_eq!(b0.level, 0.0);
        assert_eq!(b0.bass, 0.0);

        let mut sine = [0.0_f32; 320];
        for (i, s) in sine.iter_mut().enumerate() {
            *s = (i as f32 * 2.0 * std::f32::consts::PI * 90.0 / 16_000.0).sin() * 0.5;
        }
        let mut b = AudioBands::default();
        for _ in 0..4 {
            b = a.process_samples(&sine);
        }
        assert!(b.bass > 0.2, "expected bass energy for 90Hz sine, got {}", b.bass);
        assert!(b.bass > b.treble, "expected bass > treble for 90Hz sine");
    }
}
