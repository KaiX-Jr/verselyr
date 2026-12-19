use std::cell::RefCell;
use std::ffi::{c_char, c_void, CString};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use glow::HasContext;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::GLArea;
use verselyr_core::model::{LyricPalette, RgbColor};
use verselyr_core::palette::ArtworkData;

use crate::ambience::AudioBands;
use crate::picker::AppState;
use crate::styles::BackgroundPreset;

#[cfg(target_os = "linux")]
#[link(name = "EGL")]
extern "C" {
    fn eglGetProcAddress(procname: *const c_char) -> *const c_void;
}

#[cfg(target_os = "windows")]
fn load_windows_gl_proc(name: &str) -> *const c_void {
    use windows::core::PCSTR;
    use windows::Win32::Graphics::OpenGL::wglGetProcAddress;
    use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

    let Ok(cname) = CString::new(name) else {
        return std::ptr::null();
    };
    let pcstr = PCSTR(cname.as_ptr().cast());

    // SAFETY: Caller invokes this only while GTK's GLArea has made its OpenGL context current.
    unsafe {
        if let Some(p) = wglGetProcAddress(pcstr) {
            let addr = p as usize;
            // Per Microsoft docs, 1, 2, 3, and -1 are sentinel failure values from wglGetProcAddress.
            if addr != 0 && addr != 1 && addr != 2 && addr != 3 && addr != usize::MAX {
                return p as *const c_void;
            }
        }
        if let Ok(opengl32) = GetModuleHandleA(windows::core::s!("opengl32.dll")) {
            if let Some(p) = GetProcAddress(opengl32, pcstr) {
                return p as *const c_void;
            }
        }
        if let Ok(egl) = GetModuleHandleA(windows::core::s!("libEGL.dll")) {
            if let Some(egl_get_proc) = GetProcAddress(egl, windows::core::s!("eglGetProcAddress")) {
                let func: extern "system" fn(*const c_char) -> *const c_void =
                    std::mem::transmute(egl_get_proc);
                let p = func(cname.as_ptr());
                if !p.is_null() {
                    return p;
                }
            }
        }
        std::ptr::null()
    }
}

const QUAD_VERT: &str = r#"#version 330 core
in vec2 aPos;
out vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

const GAUSS_BLUR_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTex;
uniform vec2 uDir;

void main() {
  vec4 acc = texture(uTex, vUv) * 0.227027;
  vec2 o1 = uDir * 1.384615;
  vec2 o2 = uDir * 3.230769;
  acc += (texture(uTex, clamp(vUv + o1, 0.002, 0.998))
        + texture(uTex, clamp(vUv - o1, 0.002, 0.998))) * 0.316216;
  acc += (texture(uTex, clamp(vUv + o2, 0.002, 0.998))
        + texture(uTex, clamp(vUv - o2, 0.002, 0.998))) * 0.070270;
  o = acc;
}
"#;

const BLIT_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTex;
uniform float uSeed;

float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

void main() {
  vec3 col = texture(uTex, vUv).rgb;
  // Subtle film grain prevents 8-bit gradient banding on dark OLED panels
  float g = (hash12(gl_FragCoord.xy + vec2(uSeed * 19.0, uSeed * 37.0)) - 0.5) * 0.014;
  o = vec4(clamp(col + g, 0.0, 1.0), 1.0);
}
"#;

// Reel 1 (@needlemacb): Heavily blurred full-bleed album-art backdrop with rich radial bleed
const ALBUM_AURA_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  float t = uTime * 0.18 + uSeed * 2.1;

  vec2 drift = vec2(sin(t * 0.9), cos(t * 0.7)) * (0.045 + 0.025 * uBass);
  vec2 sampleUv = clamp((uv - 0.5) * (0.86 - 0.05 * uBeat) + 0.5 + drift, 0.01, 0.99);

  vec3 col;
  if (uHasAlbum > 0.5) {
    vec3 a = texture(uAlbum, sampleUv).rgb;
    vec3 b = texture(uAlbum, clamp(sampleUv + vec2(0.14 * sin(t), 0.14 * cos(t * 1.1)), 0.01, 0.99)).rgb;
    col = mix(a, b, 0.42);
    // Boost saturation and retain rich album pigment for backdrop contrast
    float luma = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(vec3(luma), col, 1.48);
    col = pow(max(col, 0.0), vec3(1.10)) * (0.56 + 0.16 * uBass + 0.10 * uWordEnergy);
  } else {
    vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
    float r1 = exp(-dot(p - vec2(sin(t) * 0.35, cos(t * 0.8) * 0.25), p - vec2(sin(t) * 0.35, cos(t * 0.8) * 0.25)) * 2.1);
    float r2 = exp(-dot(p + vec2(cos(t * 0.6) * 0.4, sin(t * 0.5) * 0.3), p + vec2(cos(t * 0.6) * 0.4, sin(t * 0.5) * 0.3)) * 1.8);
    col = vec3(0.025, 0.022, 0.035)
        + uHighlight * r1 * (0.48 + 0.22 * uBeat)
        + uSecondary * r2 * (0.45 + 0.18 * uBass);
  }

  // Soft stage vignette protecting center typography
  float dist = length((uv - 0.5) * vec2(1.05, 1.0));
  col *= 1.0 - 0.36 * smoothstep(0.32, 0.98, dist);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Reel 2 (@needledesktop): Deep midnight core with neon cobalt & hot magenta/album side lighting
const NEON_STAGE_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uMid;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

void main() {
  vec2 uv = vUv;
  float t = uTime * 0.42 + uSeed * 1.3;
  float energy = clamp(uBass * 0.65 + uBeat * 0.55 + uWordEnergy * 0.45, 0.0, 1.5);

  vec3 leftCol = mix(vec3(0.10, 0.26, 0.95), uSecondary * 1.15, 0.42);
  vec3 rightCol = mix(vec3(0.86, 0.12, 0.54), uHighlight * 1.15, 0.48);

  float leftLobe = exp(-pow((uv.x - (0.04 + 0.04 * sin(t))) * 2.2, 2.0) - pow((uv.y - 0.52) * 1.5, 2.0));
  float rightLobe = exp(-pow((uv.x - (0.96 - 0.04 * cos(t * 0.9))) * 2.1, 2.0) - pow((uv.y - 0.46) * 1.5, 2.0));
  float centerMist = exp(-dot(uv - 0.5, uv - 0.5) * 4.5);

  vec3 base = vec3(0.022, 0.024, 0.042);
  if (uHasAlbum > 0.5) {
    vec3 albumGlow = texture(uAlbum, clamp(uv, 0.05, 0.95)).rgb;
    base += albumGlow * 0.16 * centerMist;
  }

  vec3 col = base
      + leftCol * leftLobe * (0.48 + 0.34 * energy)
      + rightCol * rightLobe * (0.52 + 0.38 * energy)
      + mix(leftCol, rightCol, 0.5) * centerMist * (0.08 + 0.12 * uMid);

  float vig = length((uv - 0.5) * vec2(1.15, 1.25));
  col *= 1.0 - 0.30 * smoothstep(0.45, 1.10, vig);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Smooth flowing silk waves
const SILK_DRIFT_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uMid;
uniform float uSeed;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec2 uMouse;
uniform float uCursorPresence;

float hash(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
             mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) {
    v += a * noise(p);
    p = p * 2.03 + vec2(1.7, 9.2);
    a *= 0.5;
  }
  return v;
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
  p += uMouse * 0.12 * uCursorPresence;
  float t = uTime * 0.22 + uSeed;

  float w1 = fbm(p * 1.8 + vec2(t * 0.4, -t * 0.25));
  float w2 = fbm(p * 2.4 + vec2(w1 * 1.8 - t * 0.2, t * 0.3));
  float silk = smoothstep(0.18, 0.88, w2);

  vec3 deep = vec3(0.015, 0.018, 0.028);
  vec3 c1 = mix(uSecondary * 0.72, vec3(0.08, 0.16, 0.34), 0.35);
  vec3 c2 = mix(uHighlight * 0.82, vec3(0.98, 0.43, 0.56), 0.25);

  vec3 col = mix(deep, c1, silk * (0.72 + 0.25 * uMid));
  col += c2 * pow(silk, 2.4) * (0.45 + 0.40 * uBass + 0.25 * uBeat);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Starfield + cosmic nebula
const STARFIELD_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

float hash21(vec2 p) {
  p = fract(p * vec2(234.34, 435.345));
  p += dot(p, p + 34.23);
  return fract(p.x * p.y);
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
  float t = uTime * 0.25 + uSeed;

  vec3 col = vec3(0.012, 0.014, 0.025);
  col += uSecondary * 0.28 * exp(-dot(p - vec2(0.25, -0.15), p - vec2(0.25, -0.15)) * 2.2);
  col += uHighlight * 0.24 * exp(-dot(p + vec2(0.28, -0.12), p + vec2(0.28, -0.12)) * 2.5);

  for (int layer = 0; layer < 3; layer++) {
    float fl = float(layer);
    float depth = fract(fl * 0.33 + t * 0.12);
    float scale = mix(18.0, 3.0, depth);
    vec2 gv = fract(p * scale) - 0.5;
    vec2 id = floor(p * scale);
    float rnd = hash21(id + fl * 17.3);
    if (rnd > 0.78) {
      float d = length(gv - (vec2(rnd, fract(rnd * 31.7)) - 0.5) * 0.65);
      float size = (0.018 + 0.018 * uBeat + 0.014 * uWordEnergy) * (1.0 - depth * 0.5);
      float star = smoothstep(size, 0.0, d) * smoothstep(0.0, 0.2, depth) * smoothstep(1.0, 0.75, depth);
      col += mix(vec3(1.0), uHighlight, 0.35) * star * 0.85;
    }
  }
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Interactive liquid metaballs
const METABALLS_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uSeed;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec2 uMouse;
uniform float uCursorPresence;

void main() {
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTime * 0.55 + uSeed;

  float field = 0.0;
  for (int i = 0; i < 6; i++) {
    float fi = float(i);
    vec2 c = vec2(
      sin(t * (0.45 + fi * 0.07) + fi * 1.9),
      cos(t * (0.38 + fi * 0.06) + fi * 2.4)
    ) * 0.42;
    field += (0.030 + 0.025 * uBass + 0.015 * uBeat) / (dot(p - c, p - c) + 0.014);
  }
  if (uCursorPresence > 0.01) {
    vec2 m = uMouse * vec2(aspect, 1.0) * 0.5;
    field += (0.032 * uCursorPresence) / (dot(p - m, p - m) + 0.018);
  }

  float mask = smoothstep(1.05, 1.55, field);
  vec3 bg = vec3(0.012, 0.013, 0.020);
  vec3 blob = mix(uSecondary * 0.85, uHighlight, clamp((field - 1.0) * 0.55, 0.0, 1.0));
  vec3 col = mix(bg, blob, mask * 0.86);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Pure OLED edge-horizon preset
const EDGE_HORIZON_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uWordEnergy;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 box = abs(uv * 2.0 - 1.0);
  float rim = pow(pow(box.x, 20.0) + pow(box.y, 20.0), 1.0 / 20.0);
  float edgeDist = clamp(1.0 - rim, 0.0, 1.0);

  float angle = atan(uv.y - 0.5, (uv.x - 0.5) * aspect);
  float wave = 0.5 + 0.5 * sin(angle * 2.0 - uTime * 1.45);
  float shimmer = 0.5 + 0.5 * cos(angle * 3.0 + uTime * 1.05);
  float energy = clamp(uBeat * 0.85 + uBass * 0.72 + uWordEnergy * 0.65, 0.0, 1.6);

  vec3 rimCol = mix(uSecondary, uHighlight, 0.20 + 0.80 * wave);
  float haloFalloff = mix(19.0, 8.5, clamp(energy * 0.72, 0.0, 1.0));
  float lineGlow = exp(-edgeDist * 88.0) * (0.65 + 0.70 * energy) * (0.62 + 0.38 * shimmer);
  float halo = exp(-edgeDist * haloFalloff) * (0.22 + 0.42 * energy) * (0.48 + 0.52 * wave);
  vec3 col = vec3(0.004, 0.004, 0.007) + rimCol * (lineGlow + halo);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// Reel 1 (@needlemacb): Album-art-matched viewport-perimeter Screen-Edge Aura overlay
const EDGE_AURA_OVERLAY_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uWordEnergy;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

vec3 saturate_vivid(vec3 c, float boost) {
  float luma = dot(c, vec3(0.299, 0.587, 0.114));
  vec3 sat = mix(vec3(luma), c, boost);
  sat = max(sat, 0.0);
  float peak = max(max(sat.r, sat.g), sat.b);
  if (peak > 0.02) {
    sat /= max(peak, 0.45);
  }
  return clamp(sat, 0.0, 1.0);
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 box = abs(uv * 2.0 - 1.0);
  float rim = pow(pow(box.x, 22.0) + pow(box.y, 22.0), 1.0 / 22.0);
  float edgeDist = clamp(1.0 - rim, 0.0, 1.0);

  float angle = atan(uv.y - 0.5, (uv.x - 0.5) * aspect);
  float sweepA = 0.5 + 0.5 * sin(angle * 2.0 - uTime * 1.35);
  float sweepB = 0.5 + 0.5 * cos(angle * 3.0 + uTime * 0.92);
  float pulse = 0.5 + 0.5 * sin(uTime * 2.4 + angle * 1.0);
  float energy = clamp(uBeat * 0.85 + uBass * 0.72 + uWordEnergy * 0.62, 0.0, 1.55);

  vec3 hiVivid = saturate_vivid(uHighlight, 1.70);
  vec3 secVivid = saturate_vivid(uSecondary, 1.60);
  vec3 rimColor = mix(secVivid, hiVivid, 0.20 + 0.75 * sweepA);
  if (uHasAlbum > 0.5) {
    vec2 drift = vec2(cos(uTime * 0.48), sin(uTime * 0.39)) * 0.11;
    vec2 artUv = clamp(mix(uv, vec2(0.5), 0.14) + drift, 0.02, 0.98);
    vec3 edgeArt = texture(uAlbum, artUv).rgb;
    vec3 vividArt = saturate_vivid(edgeArt, 2.05);
    rimColor = mix(vividArt, mix(hiVivid, secVivid, sweepB), 0.24 + 0.46 * sweepA);
  }

  float haloFalloff = mix(20.0, 9.0, clamp(energy * 0.70, 0.0, 1.0));
  float razorRim = exp(-edgeDist * 96.0) * (0.34 + 0.48 * energy) * (0.58 + 0.42 * sweepB);
  float softAura = exp(-edgeDist * haloFalloff) * (0.14 + 0.34 * energy) * (0.42 + 0.46 * sweepA + 0.12 * pulse);
  vec3 col = rimColor * (razorRim + softAura);
  o = vec4(clamp(col, 0.0, 0.92), 1.0);
}
"#;

// Reel 1 (@needlemacb): Subtle radiating speed-line / starfield depth streaks behind lyrics
const RADIAL_STREAKS_OVERLAY_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uWordEnergy;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

float hash11(float p) {
  p = fract(p * 0.1031);
  p *= p + 33.33;
  return fract(p * (p + p));
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
  float r = length(p);
  if (r < 0.08) {
    o = vec4(0.0);
    return;
  }

  float angle = atan(p.y, p.x);
  float spokeCount = 54.0;
  float sector = floor((angle + 3.14159265) / 6.2831853 * spokeCount);
  float fracA = abs(fract((angle + 3.14159265) / 6.2831853 * spokeCount) - 0.5) * 2.0;

  float rnd = hash11(sector + 7.13);
  float speed = 0.28 + 0.45 * rnd + 0.25 * uBass;
  float phase = fract(r * (2.6 + 1.4 * rnd) - uTime * speed + rnd * 9.0);
  float dash = smoothstep(0.0, 0.18, phase) * smoothstep(0.62, 0.22, phase);

  float lineThin = smoothstep(0.14, 0.0, fracA);
  float radialFade = smoothstep(0.10, 0.34, r) * smoothstep(1.05, 0.45, r);
  float intensity = dash * lineThin * radialFade * (0.12 + 0.20 * uBeat + 0.16 * uWordEnergy);

  vec3 col = mix(uSecondary, uHighlight, rnd) * intensity;
  o = vec4(clamp(col, 0.0, 0.75), 1.0);
}
"#;

// Active-word bloom & subtle chromatic halo centered on the lyric stage (Screen blended).
const WORD_BLOOM_OVERLAY_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uBass;
uniform float uWordEnergy;
uniform vec3 uHighlight;
uniform vec3 uSecondary;

void main() {
  float pulse = clamp(uWordEnergy * 0.78 + uBeat * 0.36 + uBass * 0.22, 0.0, 1.25);
  if (pulse <= 0.01) {
    o = vec4(0.0);
    return;
  }

  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 center = vec2(0.5, 0.51);
  vec2 p = (vUv - center) * vec2(aspect, 1.0);

  // Split chromatic fringe offsets horizontally with subtle drift
  float drift = 0.018 * (0.4 + 0.6 * pulse);
  float glowC = exp(-dot(p * vec2(0.65, 1.45), p * vec2(0.65, 1.45)) * 7.5);
  float glowL = exp(-dot((p - vec2(drift, 0.0)) * vec2(0.75, 1.65), (p - vec2(drift, 0.0)) * vec2(0.75, 1.65)) * 10.5);
  float glowR = exp(-dot((p + vec2(drift, 0.0)) * vec2(0.75, 1.65), (p + vec2(drift, 0.0)) * vec2(0.75, 1.65)) * 10.5);

  vec3 warm = uHighlight;
  vec3 cool = mix(uSecondary, vec3(0.32, 0.56, 1.0), 0.35);
  vec3 col = warm * (glowC * 0.14 + glowR * 0.07) + cool * (glowL * 0.08 + glowC * 0.04);
  col *= pulse * (0.75 + 0.25 * sin(uTime * 1.4));
  o = vec4(clamp(col, 0.0, 0.42), 1.0);
}
"#;

unsafe fn compile_shader(
    gl: &glow::Context,
    kind: u32,
    src: &str,
) -> Result<glow::Shader, String> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(shader, src);
    gl.compile_shader(shader);
    if !gl.get_shader_compile_status(shader) {
        let log = gl.get_shader_info_log(shader);
        gl.delete_shader(shader);
        return Err(log);
    }
    Ok(shader)
}

unsafe fn link_program(
    gl: &glow::Context,
    vert_src: &str,
    frag_src: &str,
) -> Result<glow::Program, String> {
    let vs = compile_shader(gl, glow::VERTEX_SHADER, vert_src)?;
    let fs = match compile_shader(gl, glow::FRAGMENT_SHADER, frag_src) {
        Ok(s) => s,
        Err(err) => {
            gl.delete_shader(vs);
            return Err(err);
        }
    };
    let prog = gl.create_program()?;
    gl.attach_shader(prog, vs);
    gl.attach_shader(prog, fs);
    gl.link_program(prog);
    gl.delete_shader(vs);
    gl.delete_shader(fs);
    if !gl.get_program_link_status(prog) {
        let log = gl.get_program_info_log(prog);
        gl.delete_program(prog);
        return Err(log);
    }
    Ok(prog)
}

unsafe fn create_fbo_tex(
    gl: &glow::Context,
    w: i32,
    h: i32,
) -> Result<(glow::Texture, glow::Framebuffer), String> {
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA8 as i32,
        w.max(1),
        h.max(1),
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(None),
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);

    let fbo = gl.create_framebuffer()?;
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(
        glow::FRAMEBUFFER,
        glow::COLOR_ATTACHMENT0,
        glow::TEXTURE_2D,
        Some(tex),
        0,
    );
    Ok((tex, fbo))
}

struct ShaderProg {
    prog: glow::Program,
    u_album: Option<glow::UniformLocation>,
    u_tex: Option<glow::UniformLocation>,
    u_dir: Option<glow::UniformLocation>,
    u_res: Option<glow::UniformLocation>,
    u_time: Option<glow::UniformLocation>,
    u_beat: Option<glow::UniformLocation>,
    u_bass: Option<glow::UniformLocation>,
    u_mid: Option<glow::UniformLocation>,
    u_word_energy: Option<glow::UniformLocation>,
    u_seed: Option<glow::UniformLocation>,
    u_has_album: Option<glow::UniformLocation>,
    u_cursor_presence: Option<glow::UniformLocation>,
    u_mouse: Option<glow::UniformLocation>,
    u_highlight: Option<glow::UniformLocation>,
    u_secondary: Option<glow::UniformLocation>,
}

impl ShaderProg {
    unsafe fn link(gl: &glow::Context, vert_src: &str, frag_src: &str) -> Result<Self, String> {
        let prog = link_program(gl, vert_src, frag_src)?;
        Ok(Self {
            prog,
            u_album: gl.get_uniform_location(prog, "uAlbum"),
            u_tex: gl.get_uniform_location(prog, "uTex"),
            u_dir: gl.get_uniform_location(prog, "uDir"),
            u_res: gl.get_uniform_location(prog, "uRes"),
            u_time: gl.get_uniform_location(prog, "uTime"),
            u_beat: gl.get_uniform_location(prog, "uBeat"),
            u_bass: gl.get_uniform_location(prog, "uBass"),
            u_mid: gl.get_uniform_location(prog, "uMid"),
            u_word_energy: gl.get_uniform_location(prog, "uWordEnergy"),
            u_seed: gl.get_uniform_location(prog, "uSeed"),
            u_has_album: gl.get_uniform_location(prog, "uHasAlbum"),
            u_cursor_presence: gl.get_uniform_location(prog, "uCursorPresence"),
            u_mouse: gl.get_uniform_location(prog, "uMouse"),
            u_highlight: gl.get_uniform_location(prog, "uHighlight"),
            u_secondary: gl.get_uniform_location(prog, "uSecondary"),
        })
    }
}

struct GlStage {
    gl: glow::Context,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    album_tex: glow::Texture,
    blur_tex_a: glow::Texture,
    blur_fbo_a: glow::Framebuffer,
    blur_tex_b: glow::Texture,
    blur_fbo_b: glow::Framebuffer,
    stage_tex: glow::Texture,
    stage_fbo: glow::Framebuffer,
    stage_w: i32,
    stage_h: i32,
    prog_album_aura: ShaderProg,
    prog_neon_stage: ShaderProg,
    prog_silk: ShaderProg,
    prog_starfield: ShaderProg,
    prog_metaballs: ShaderProg,
    prog_edge_horizon: ShaderProg,
    prog_blur: ShaderProg,
    prog_blit: ShaderProg,
    prog_edge_aura: ShaderProg,
    prog_radial_streaks: ShaderProg,
    prog_word_bloom: ShaderProg,
    has_album: bool,
    album_ver: u64,
    width: i32,
    height: i32,
    time_secs: f32,
    smooth_bands: AudioBands,
    smooth_word: f32,
    mouse_x: f32,
    mouse_y: f32,
    cursor_presence: f32,
    last_frame: Instant,
}

impl GlStage {
    fn new() -> Result<Self, String> {
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                #[cfg(target_os = "linux")]
                {
                    let Ok(cname) = CString::new(name) else {
                        return std::ptr::null();
                    };
                    eglGetProcAddress(cname.as_ptr())
                }
                #[cfg(target_os = "windows")]
                {
                    load_windows_gl_proc(name)
                }
                #[cfg(not(any(target_os = "linux", target_os = "windows")))]
                {
                    let _ = name;
                    std::ptr::null()
                }
            })
        };

        unsafe {
            let prog_album_aura = ShaderProg::link(&gl, QUAD_VERT, ALBUM_AURA_FRAG)?;
            let prog_neon_stage = ShaderProg::link(&gl, QUAD_VERT, NEON_STAGE_FRAG)?;
            let prog_silk = ShaderProg::link(&gl, QUAD_VERT, SILK_DRIFT_FRAG)?;
            let prog_starfield = ShaderProg::link(&gl, QUAD_VERT, STARFIELD_FRAG)?;
            let prog_metaballs = ShaderProg::link(&gl, QUAD_VERT, METABALLS_FRAG)?;
            let prog_edge_horizon = ShaderProg::link(&gl, QUAD_VERT, EDGE_HORIZON_FRAG)?;
            let prog_blur = ShaderProg::link(&gl, QUAD_VERT, GAUSS_BLUR_FRAG)?;
            let prog_blit = ShaderProg::link(&gl, QUAD_VERT, BLIT_FRAG)?;
            let prog_edge_aura = ShaderProg::link(&gl, QUAD_VERT, EDGE_AURA_OVERLAY_FRAG)?;
            let prog_radial_streaks = ShaderProg::link(&gl, QUAD_VERT, RADIAL_STREAKS_OVERLAY_FRAG)?;
            let prog_word_bloom = ShaderProg::link(&gl, QUAD_VERT, WORD_BLOOM_OVERLAY_FRAG)?;

            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            let quad: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            let bytes = std::slice::from_raw_parts(quad.as_ptr() as *const u8, std::mem::size_of_val(&quad));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);

            let album_tex = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(album_tex));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);

            let (blur_tex_a, blur_fbo_a) = create_fbo_tex(&gl, 256, 256)?;
            let (blur_tex_b, blur_fbo_b) = create_fbo_tex(&gl, 256, 256)?;
            let (stage_tex, stage_fbo) = create_fbo_tex(&gl, 480, 320)?;

            Ok(Self {
                gl,
                vao,
                vbo,
                album_tex,
                blur_tex_a,
                blur_fbo_a,
                blur_tex_b,
                blur_fbo_b,
                stage_tex,
                stage_fbo,
                stage_w: 480,
                stage_h: 320,
                prog_album_aura,
                prog_neon_stage,
                prog_silk,
                prog_starfield,
                prog_metaballs,
                prog_edge_horizon,
                prog_blur,
                prog_blit,
                prog_edge_aura,
                prog_radial_streaks,
                prog_word_bloom,
                has_album: false,
                album_ver: u64::MAX,
                width: 640,
                height: 480,
                time_secs: 0.0,
                smooth_bands: AudioBands::default(),
                smooth_word: 0.0,
                mouse_x: 0.0,
                mouse_y: 0.0,
                cursor_presence: 0.0,
                last_frame: Instant::now(),
            })
        }
    }

    fn resize(&mut self, w: i32, h: i32) {
        self.width = w.max(1);
        self.height = h.max(1);
        let sw = (self.width / 2).clamp(160, 1280);
        let sh = (self.height / 2).clamp(120, 720);
        if sw != self.stage_w || sh != self.stage_h {
            self.stage_w = sw;
            self.stage_h = sh;
            unsafe {
                self.gl.bind_texture(glow::TEXTURE_2D, Some(self.stage_tex));
                self.gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA8 as i32,
                    sw,
                    sh,
                    0,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(None),
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        &mut self,
        preset: BackgroundPreset,
        palette: LyricPalette,
        pointer_norm: [f32; 2],
        pointer_inside: bool,
        artwork: Option<&ArtworkData>,
        artwork_version: u64,
        bands: AudioBands,
        word_energy: f32,
        track_seed: f32,
        edge_aura: bool,
        radial_streaks: bool,
        word_bloom: bool,
        playing: bool,
        reduced_motion: bool,
    ) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;

        let overlay_active = (edge_aura && preset != BackgroundPreset::EdgeHorizon)
            || radial_streaks
            || word_bloom;
        if !reduced_motion && (preset != BackgroundPreset::PureVoid || overlay_active) {
            self.time_secs += dt * if playing { 1.0 } else { 0.35 };
        }

        let rate = 1.0 - (-10.0 * dt).exp();
        let fallback_beat = if playing && !reduced_motion {
            0.18 + 0.24 * (self.time_secs * 2.2).sin().abs() + 0.28 * word_energy
        } else {
            0.06
        };
        let target_beat = if bands.beat > 0.02 {
            (bands.beat * 1.15 + 0.20 * word_energy).clamp(0.0, 1.0)
        } else {
            fallback_beat.clamp(0.0, 1.0)
        };
        let fallback_bass = if playing && !reduced_motion {
            0.20 + 0.26 * (self.time_secs * 1.45).sin().abs() + 0.22 * word_energy
        } else {
            0.08
        };
        let target_bass = if bands.bass > 0.02 {
            bands.bass.max(fallback_bass * 0.45)
        } else {
            fallback_bass.clamp(0.0, 1.0)
        };
        self.smooth_bands.beat += (target_beat - self.smooth_bands.beat) * rate;
        self.smooth_bands.bass += (target_bass - self.smooth_bands.bass) * rate;
        self.smooth_bands.mid += (bands.mid - self.smooth_bands.mid) * rate;
        self.smooth_bands.treble += (bands.treble - self.smooth_bands.treble) * rate;
        self.smooth_word += (word_energy - self.smooth_word) * (1.0 - (-12.0 * dt).exp());

        let follow = 1.0 - (-10.0 * dt).exp();
        self.mouse_x += (pointer_norm[0] - self.mouse_x) * follow;
        self.mouse_y += (pointer_norm[1] - self.mouse_y) * follow;
        let target_p = if pointer_inside { 1.0 } else { 0.0 };
        self.cursor_presence += (target_p - self.cursor_presence) * follow;

        unsafe {
            let prev_id = self.gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING);
            let prev_fbo = if prev_id > 0 {
                std::num::NonZeroU32::new(prev_id as u32).map(glow::NativeFramebuffer)
            } else {
                None
            };

            if artwork_version != self.album_ver {
                self.album_ver = artwork_version;
                if let Some(art) = artwork {
                    self.gl.active_texture(glow::TEXTURE0);
                    self.gl.bind_texture(glow::TEXTURE_2D, Some(self.album_tex));
                    self.gl.tex_image_2d(
                        glow::TEXTURE_2D,
                        0,
                        glow::RGBA as i32,
                        art.width as i32,
                        art.height as i32,
                        0,
                        glow::RGBA,
                        glow::UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(Some(&art.rgba)),
                    );
                    self.blur_album_texture();
                    self.has_album = true;
                } else {
                    self.has_album = false;
                }
            }

            if preset == BackgroundPreset::PureVoid {
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, prev_fbo);
                self.gl.viewport(0, 0, self.width, self.height);
                self.gl.clear_color(0.0, 0.0, 0.0, 1.0);
                self.gl.clear(glow::COLOR_BUFFER_BIT);
            } else {
                let sp = match preset {
                    BackgroundPreset::AlbumAura => &self.prog_album_aura,
                    BackgroundPreset::NeonStage => &self.prog_neon_stage,
                    BackgroundPreset::SilkDrift => &self.prog_silk,
                    BackgroundPreset::Starfield => &self.prog_starfield,
                    BackgroundPreset::Metaballs => &self.prog_metaballs,
                    BackgroundPreset::EdgeHorizon => &self.prog_edge_horizon,
                    BackgroundPreset::PureVoid => unreachable!(),
                };

                self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.stage_fbo));
                self.gl.viewport(0, 0, self.stage_w, self.stage_h);
                self.gl.use_program(Some(sp.prog));
                self.bind_common_uniforms(sp, palette, track_seed, self.stage_w as f32, self.stage_h as f32);

                if self.has_album {
                    self.gl.active_texture(glow::TEXTURE0);
                    self.gl.bind_texture(glow::TEXTURE_2D, Some(self.blur_tex_b));
                    if let Some(loc) = sp.u_album.as_ref() {
                        self.gl.uniform_1_i32(Some(loc), 0);
                    }
                }

                self.gl.bind_vertex_array(Some(self.vao));
                self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);

                // Blit half-res stage cleanly to screen with micro-dither grain
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, prev_fbo);
                self.gl.viewport(0, 0, self.width, self.height);
                self.gl.use_program(Some(self.prog_blit.prog));
                self.gl.active_texture(glow::TEXTURE0);
                self.gl.bind_texture(glow::TEXTURE_2D, Some(self.stage_tex));
                if let Some(loc) = self.prog_blit.u_tex.as_ref() {
                    self.gl.uniform_1_i32(Some(loc), 0);
                }
                if let Some(loc) = self.prog_blit.u_seed.as_ref() {
                    self.gl.uniform_1_f32(Some(loc), track_seed);
                }
                self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }

            // Reel 1 Radial Speed-Line Streaks (screen blend preserves saturated color)
            if radial_streaks && !reduced_motion {
                self.draw_screen_overlay(&self.prog_radial_streaks, palette, track_seed, prev_fbo, false);
            }

            // Kinetic word-onset bloom / subtle spectral fringe (screen blend)
            if word_bloom && !reduced_motion {
                self.draw_screen_overlay(&self.prog_word_bloom, palette, track_seed, prev_fbo, false);
            }

            // Reel 1 Screen-Edge Aura perimeter glow (album-matched, screen-blended without white blowout)
            if edge_aura && preset != BackgroundPreset::EdgeHorizon {
                self.draw_screen_overlay(&self.prog_edge_aura, palette, track_seed, prev_fbo, true);
            }

            self.gl.bind_framebuffer(glow::FRAMEBUFFER, prev_fbo);
            self.gl.viewport(0, 0, self.width, self.height);
            self.gl.use_program(None);
            self.gl.bind_vertex_array(None);
            self.gl.active_texture(glow::TEXTURE0);
        }
    }

    unsafe fn draw_screen_overlay(
        &self,
        sp: &ShaderProg,
        palette: LyricPalette,
        track_seed: f32,
        target: Option<glow::Framebuffer>,
        bind_album: bool,
    ) {
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, target);
        self.gl.viewport(0, 0, self.width, self.height);
        self.gl.enable(glow::BLEND);
        self.gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_COLOR);
        self.gl.use_program(Some(sp.prog));
        self.bind_common_uniforms(sp, palette, track_seed, self.width as f32, self.height as f32);
        if bind_album && self.has_album {
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.blur_tex_b));
            if let Some(loc) = sp.u_album.as_ref() {
                self.gl.uniform_1_i32(Some(loc), 0);
            }
        }
        self.gl.bind_vertex_array(Some(self.vao));
        self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        self.gl.disable(glow::BLEND);
    }

    unsafe fn bind_common_uniforms(
        &self,
        sp: &ShaderProg,
        palette: LyricPalette,
        track_seed: f32,
        w: f32,
        h: f32,
    ) {
        let set_f = |loc: &Option<glow::UniformLocation>, v: f32| {
            if let Some(l) = loc.as_ref() {
                self.gl.uniform_1_f32(Some(l), v);
            }
        };
        if let Some(loc) = sp.u_res.as_ref() {
            self.gl.uniform_2_f32(Some(loc), w, h);
        }
        set_f(&sp.u_time, self.time_secs);
        set_f(&sp.u_beat, self.smooth_bands.beat);
        set_f(&sp.u_bass, self.smooth_bands.bass);
        set_f(&sp.u_mid, self.smooth_bands.mid);
        set_f(&sp.u_word_energy, self.smooth_word);
        set_f(&sp.u_seed, track_seed);
        set_f(&sp.u_has_album, if self.has_album { 1.0 } else { 0.0 });
        set_f(&sp.u_cursor_presence, self.cursor_presence);

        if let Some(loc) = sp.u_mouse.as_ref() {
            self.gl.uniform_2_f32(Some(loc), self.mouse_x, self.mouse_y);
        }
        if let Some(loc) = sp.u_highlight.as_ref() {
            self.gl.uniform_3_f32(
                Some(loc),
                f32::from(palette.highlight.r) / 255.0,
                f32::from(palette.highlight.g) / 255.0,
                f32::from(palette.highlight.b) / 255.0,
            );
        }
        if let Some(loc) = sp.u_secondary.as_ref() {
            self.gl.uniform_3_f32(
                Some(loc),
                f32::from(palette.secondary.r) / 255.0,
                f32::from(palette.secondary.g) / 255.0,
                f32::from(palette.secondary.b) / 255.0,
            );
        }
    }

    unsafe fn blur_album_texture(&self) {
        self.gl.use_program(Some(self.prog_blur.prog));
        self.gl.bind_vertex_array(Some(self.vao));
        self.gl.viewport(0, 0, 256, 256);

        let passes: [(&glow::Framebuffer, &glow::Texture, (f32, f32)); 4] = [
            (&self.blur_fbo_a, &self.album_tex, (2.2 / 256.0, 0.0)),
            (&self.blur_fbo_b, &self.blur_tex_a, (0.0, 2.2 / 256.0)),
            (&self.blur_fbo_a, &self.blur_tex_b, (4.0 / 256.0, 0.0)),
            (&self.blur_fbo_b, &self.blur_tex_a, (0.0, 4.0 / 256.0)),
        ];

        for (target, src, (dx, dy)) in passes {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(*target));
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(*src));
            if let Some(loc) = self.prog_blur.u_tex.as_ref() {
                self.gl.uniform_1_i32(Some(loc), 0);
            }
            if let Some(loc) = self.prog_blur.u_dir.as_ref() {
                self.gl.uniform_2_f32(Some(loc), dx, dy);
            }
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        }
    }

    fn destroy(self) {
        unsafe {
            for sp in [
                self.prog_album_aura,
                self.prog_neon_stage,
                self.prog_silk,
                self.prog_starfield,
                self.prog_metaballs,
                self.prog_edge_horizon,
                self.prog_blur,
                self.prog_blit,
                self.prog_edge_aura,
                self.prog_radial_streaks,
                self.prog_word_bloom,
            ] {
                self.gl.delete_program(sp.prog);
            }
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_buffer(self.vbo);
            self.gl.delete_texture(self.album_tex);
            self.gl.delete_texture(self.blur_tex_a);
            self.gl.delete_framebuffer(self.blur_fbo_a);
            self.gl.delete_texture(self.blur_tex_b);
            self.gl.delete_framebuffer(self.blur_fbo_b);
            self.gl.delete_texture(self.stage_tex);
            self.gl.delete_framebuffer(self.stage_fbo);
        }
    }
}

pub fn create_background_area(state: Arc<Mutex<AppState>>) -> GLArea {
    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);
    gl_area.set_auto_render(false);
    gl_area.set_allowed_apis(gtk4::gdk::GLAPI::GL);
    gl_area.set_required_version(3, 3);

    let gl_stage: Rc<RefCell<Option<GlStage>>> = Rc::new(RefCell::new(None));

    {
        let gl_stage = Rc::clone(&gl_stage);
        gl_area.connect_realize(move |area| {
            area.make_current();
            if let Some(error) = area.error() {
                tracing::debug!(target: "verselyr::render", %error, "OpenGL unavailable");
                return;
            }
            match GlStage::new() {
                Ok(stage) => *gl_stage.borrow_mut() = Some(stage),
                Err(err) => tracing::warn!("Background GL init failed: {err}"),
            }
        });
    }

    {
        let gl_stage = Rc::clone(&gl_stage);
        gl_area.connect_resize(move |area, w, h| {
            area.make_current();
            if let Some(stage) = gl_stage.borrow_mut().as_mut() {
                stage.resize(w, h);
                area.queue_render();
            }
        });
    }

    {
        let gl_stage = Rc::clone(&gl_stage);
        let state = Arc::clone(&state);
        gl_area.connect_render(move |_area, _ctx| {
            let (
                preset,
                palette,
                pointer_norm,
                pointer_inside,
                art_ver,
                art_opt,
                bands,
                word_energy,
                seed,
                edge_aura,
                radial_streaks,
                word_bloom,
                playing,
                reduced_motion,
            ) = {
                let mut guard = state.lock().unwrap();
                let now = Instant::now();
                let preview_style = guard.style_preview.is_some();
                let use_demo = preview_style || guard.using_preview();
                let preset = guard.background;
                let palette = if guard.auto_sync_colors && use_demo {
                    LyricPalette {
                        highlight: RgbColor::new(251, 110, 144),
                        secondary: RgbColor::new(66, 84, 168),
                        ..guard.demo_palette
                    }
                } else {
                    guard.effective_palette(use_demo)
                };
                let pos = if let Some((_, started)) = guard.style_preview {
                    (now.duration_since(started).as_millis() as u64 + 500)
                        % guard.demo_duration_ms.max(1)
                } else if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
                };
                let playing = if use_demo {
                    guard.preview_clock.is_playing() || preview_style
                } else {
                    guard.live_clock.is_playing()
                };
                let track_ref = if preview_style {
                    Some(&guard.demo_track)
                } else if use_demo {
                    Some(guard.preview_track())
                } else {
                    guard.live_track.as_ref()
                };
                let (word_energy, seed) = if let Some(trk) = track_ref {
                    let mut h: u32 = 2166136261;
                    for b in trk.title.bytes().chain(trk.artist.bytes()) {
                        h = (h ^ u32::from(b)).wrapping_mul(16777619);
                    }
                    let seed = (h % 1000) as f32 / 100.0;
                    let energy = trk
                        .active_at(pos)
                        .and_then(|(li, wi)| wi.and_then(|w| trk.lines[li].words.get(w)))
                        .map(|wd| {
                            let age = pos.saturating_sub(wd.start_ms) as f32;
                            (-age / 200.0).exp()
                        })
                        .unwrap_or(0.0);
                    (energy, seed)
                } else {
                    (0.0, 1.0)
                };
                (
                    preset,
                    palette,
                    guard.pointer_norm,
                    guard.pointer_inside,
                    if use_demo { 0 } else { guard.artwork_version },
                    if use_demo { None } else { guard.artwork.clone() },
                    guard.audio,
                    word_energy,
                    seed,
                    guard.edge_aura,
                    guard.radial_streaks,
                    guard.word_bloom,
                    playing,
                    guard.reduced_motion,
                )
            };

            if let Some(stage) = gl_stage.borrow_mut().as_mut() {
                tracing::trace!(target: "verselyr::render", "Background frame");
                stage.render(
                    preset,
                    palette,
                    pointer_norm,
                    pointer_inside,
                    art_opt.as_deref(),
                    art_ver,
                    bands,
                    word_energy,
                    seed,
                    edge_aura,
                    radial_streaks,
                    word_bloom,
                    playing,
                    reduced_motion,
                );
            }
            glib::Propagation::Stop
        });
    }

    {
        let gl_stage = Rc::clone(&gl_stage);
        gl_area.connect_unrealize(move |area| {
            area.make_current();
            if let Some(stage) = gl_stage.borrow_mut().take() {
                stage.destroy();
            }
        });
    }

    gl_area
}
