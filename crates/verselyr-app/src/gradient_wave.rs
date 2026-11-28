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

use crate::engine::AppState;
use crate::kokonut_bg::KokonutBgEngine;
use crate::styles::BackgroundPreset;

#[link(name = "EGL")]
extern "C" {
    fn eglGetProcAddress(procname: *const c_char) -> *const c_void;
}

const MAX_WAVE_LAYERS: usize = 3;

const VERTEX_SHADER: &str = r#"#version 330 core

in vec3 position;
in vec2 uv;
in vec2 uvNorm;

uniform mat4 projectionMatrix;
uniform mat4 modelViewMatrix;
uniform vec2 resolution;

uniform float u_time;
uniform vec2 u_global_noiseFreq;
uniform float u_global_noiseSpeed;

uniform float u_vert_incline;
uniform float u_vert_offsetTop;
uniform float u_vert_offsetBottom;
uniform vec2 u_vert_noiseFreq;
uniform float u_vert_noiseAmp;
uniform float u_vert_noiseSpeed;
uniform float u_vert_noiseFlow;
uniform float u_vert_noiseSeed;

uniform vec3 u_baseColor;
uniform vec4 u_active_colors;

uniform vec3 u_layer_color[3];
uniform vec2 u_layer_noiseFreq[3];
uniform float u_layer_noiseSpeed[3];
uniform float u_layer_noiseFlow[3];
uniform float u_layer_noiseSeed[3];
uniform float u_layer_noiseFloor[3];
uniform float u_layer_noiseCeil[3];

out vec3 v_color;

vec3 mod289(vec3 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec4 mod289(vec4 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec4 permute(vec4 x) { return mod289(((x * 34.0) + 1.0) * x); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }

float snoise(vec3 v) {
  const vec2 C = vec2(1.0 / 6.0, 1.0 / 3.0);
  const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
  vec3 i  = floor(v + dot(v, C.yyy));
  vec3 x0 = v - i + dot(i, C.xxx);
  vec3 g = step(x0.yzx, x0.xyz);
  vec3 l = 1.0 - g;
  vec3 i1 = min(g.xyz, l.zxy);
  vec3 i2 = max(g.xyz, l.zxy);
  vec3 x1 = x0 - i1 + C.xxx;
  vec3 x2 = x0 - i2 + C.yyy;
  vec3 x3 = x0 - D.yyy;
  i = mod289(i);
  vec4 p = permute(permute(permute(
    i.z + vec4(0.0, i1.z, i2.z, 1.0))
    + i.y + vec4(0.0, i1.y, i2.y, 1.0))
    + i.x + vec4(0.0, i1.x, i2.x, 1.0));
  float n_ = 0.142857142857;
  vec3 ns = n_ * D.wyz - D.xzx;
  vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
  vec4 x_ = floor(j * ns.z);
  vec4 y_ = floor(j - 7.0 * x_);
  vec4 x = x_ * ns.x + ns.yyyy;
  vec4 y = y_ * ns.x + ns.yyyy;
  vec4 h = 1.0 - abs(x) - abs(y);
  vec4 b0 = vec4(x.xy, y.xy);
  vec4 b1 = vec4(x.zw, y.zw);
  vec4 s0 = floor(b0) * 2.0 + 1.0;
  vec4 s1 = floor(b1) * 2.0 + 1.0;
  vec4 sh = -step(h, vec4(0.0));
  vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
  vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
  vec3 p0 = vec3(a0.xy, h.x);
  vec3 p1 = vec3(a0.zw, h.y);
  vec3 p2 = vec3(a1.xy, h.z);
  vec3 p3 = vec3(a1.zw, h.w);
  vec4 norm = taylorInvSqrt(vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3)));
  p0 *= norm.x; p1 *= norm.y; p2 *= norm.z; p3 *= norm.w;
  vec4 m = max(0.6 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
  m = m * m;
  return 42.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
}

vec3 blendNormal(vec3 base, vec3 blend, float opacity) {
  return (blend * opacity + base * (1.0 - opacity));
}

void main() {
  float t = u_time * u_global_noiseSpeed;
  vec2 noiseCoord = resolution * uvNorm * u_global_noiseFreq;
  float tilt = resolution.y / 2.0 * uvNorm.y;
  float incline = resolution.x * uvNorm.x / 2.0 * u_vert_incline;
  float offset = resolution.x / 2.0 * u_vert_incline * mix(u_vert_offsetBottom, u_vert_offsetTop, uv.y);

  float noise = snoise(vec3(
    noiseCoord.x * u_vert_noiseFreq.x + t * u_vert_noiseFlow,
    noiseCoord.y * u_vert_noiseFreq.y,
    t * u_vert_noiseSpeed + u_vert_noiseSeed
  )) * u_vert_noiseAmp;

  noise *= 1.0 - pow(abs(uvNorm.y), 2.0);
  noise = max(0.0, noise);

  vec3 pos = vec3(position.x, position.y + tilt + incline + noise - offset, position.z);

  v_color = u_baseColor;

  for (int i = 0; i < 3; i++) {
    if (u_active_colors[i + 1] > 0.5) {
      float raw = snoise(vec3(
        noiseCoord.x * u_layer_noiseFreq[i].x + t * u_layer_noiseFlow[i],
        noiseCoord.y * u_layer_noiseFreq[i].y,
        t * u_layer_noiseSpeed[i] + u_layer_noiseSeed[i]
      )) * 0.5 + 0.5;
      float layerNoise = smoothstep(u_layer_noiseFloor[i], u_layer_noiseCeil[i], raw);
      v_color = blendNormal(v_color, u_layer_color[i], pow(layerNoise, 4.0));
    }
  }

  gl_Position = projectionMatrix * modelViewMatrix * vec4(pos, 1.0);
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 330 core

in vec3 v_color;
uniform vec2 resolution;
uniform float u_shadow_power;
uniform float u_darken_top;

out vec4 fragColor;

float waveGrain(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

void main() {
  vec3 color = v_color;
  vec2 st = gl_FragCoord.xy / max(resolution.xy, vec2(1.0));
  if (u_darken_top > 0.5) {
    color.g -= pow(max(0.0, st.y + sin(-12.0) * st.x), u_shadow_power) * 0.4;
  }
  // Gentle bottom depth + tactile film grain without crushing colors to black
  float vig = smoothstep(0.0, 0.72, st.y);
  color *= mix(0.76, 1.0, vig);
  color += (waveGrain(gl_FragCoord.xy) - 0.5) * 0.045;
  fragColor = vec4(clamp(color, 0.0, 1.0), 1.0);
}
"#;

const LUMN_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec3 uText;
uniform vec2 uMouse;
uniform float uCursorPresence;

float lumnHash(vec2 p) {
  p = fract(p * vec2(234.34, 435.345));
  p += dot(p, p + 34.23);
  return fract(p.x * p.y);
}

float lumnNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(lumnHash(i), lumnHash(i + vec2(1.0, 0.0)), u.x),
    mix(lumnHash(i + vec2(0.0, 1.0)), lumnHash(i + vec2(1.0, 1.0)), u.x),
    u.y);
}

float lumnFbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int i = 0; i < 3; i++) {
    v += a * lumnNoise(p);
    p = p * 2.04 + vec2(13.7, 7.3);
    a *= 0.5;
  }
  return v;
}

float lumnGrain(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

vec3 sampleVibrant(vec2 uv, float lod, vec3 tint) {
  vec3 c = textureLod(uAlbum, clamp(uv, 0.02, 0.98), lod).rgb;
  float luma = dot(c, vec3(0.299, 0.587, 0.114));
  c = mix(vec3(luma), c, 1.48);
  return max(c, tint * 0.16);
}

vec3 moodyAccent(vec3 col) {
  float luma = dot(col, vec3(0.299, 0.587, 0.114));
  vec3 sat = mix(vec3(luma), col, 1.28);
  return sat * mix(1.0, 0.58 / max(luma, 0.58), smoothstep(0.45, 0.90, luma));
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);

  // Unique per-song rotation & fluid velocity driven by track seed + beat + vocal onset
  float t = uTime * 0.22 + uSeed * 3.17;
  float energy = clamp(uBeat * 0.85 + uWordEnergy * 0.55, 0.0, 1.35);
  float rot = uSeed * 1.13 + sin(t * 0.27) * 0.35;
  float cr = cos(rot), sr = sin(rot);
  vec2 rp = mat2(cr, -sr, sr, cr) * p;

  if (uCursorPresence > 0.01) {
    vec2 mp = (0.5 * uMouse) * vec2(aspect, 1.0);
    vec2 md = p - mp;
    float mdist = length(md);
    float pull = uCursorPresence * (1.0 - smoothstep(0.0, 0.65, mdist));
    rp -= md * pull * 0.22;
  }

  // Localized Apple Music-style orbital UV twist around moving album centers
  vec2 twisted = vec2(uv.x, 1.0 - uv.y);
  for (int k = 0; k < 2; k++) {
    float fk = float(k);
    vec2 tc = vec2(
      0.5 + 0.28 * sin(t * (0.31 + fk * 0.17) + fk * 2.4 + uSeed),
      0.5 + 0.28 * cos(t * (0.29 + fk * 0.13) - fk * 1.9 + uSeed)
    );
    vec2 d = twisted - tc;
    float dist = length(d);
    float angle = (1.0 - smoothstep(0.0, 0.68, dist)) * (0.95 + 0.45 * energy) * (k == 0 ? 1.0 : -1.0);
    float ca = cos(angle), sa = sin(angle);
    twisted = tc + mat2(ca, -sa, sa, ca) * d;
  }

  vec2 warp = vec2(
    lumnFbm(rp * 1.45 + vec2(t * 0.32, uSeed)),
    lumnFbm(rp * 1.45 + vec2(4.2, -t * 0.28))
  ) - 0.5;
  vec2 flowUv = twisted + warp * (0.14 + energy * 0.10);

  vec3 secMoody = moodyAccent(uSecondary);
  vec3 hiMoody = moodyAccent(uHighlight);

  vec3 baseCol;
  if (uHasAlbum > 0.5) {
    vec3 blurA = sampleVibrant(flowUv, 1.2, secMoody);
    vec3 blurB = sampleVibrant(0.5 + (flowUv - 0.5) * 0.68, 2.0, hiMoody);
    baseCol = mix(blurA, blurB, 0.46);
    float baseLuma = dot(baseCol, vec3(0.299, 0.587, 0.114));
    float hiSuppress = mix(1.0, 0.44 / max(baseLuma, 0.44), smoothstep(0.36, 0.85, baseLuma));
    baseCol *= hiSuppress;

    // 4 dynamic orbital light orbs sampled straight from quadrants of the active album cover
    vec3 orbSum = vec3(0.0);
    vec2 quads[4];
    quads[0] = vec2(0.24, 0.26);
    quads[1] = vec2(0.76, 0.26);
    quads[2] = vec2(0.26, 0.76);
    quads[3] = vec2(0.74, 0.74);
    for (int i = 0; i < 4; i++) {
      float fi = float(i);
      vec2 orbPos = vec2(
        sin(t * (0.42 + fi * 0.09) + fi * 1.7 + uSeed),
        cos(t * (0.35 + fi * 0.11) + fi * 2.3 - uSeed * 0.5)
      ) * vec2(0.42 * aspect, 0.34);
      float d = length(p - orbPos);
      float glow = exp(-d * d * (3.2 - energy * 0.9)) * (0.22 + 0.24 * energy);
      vec3 qCol = sampleVibrant(quads[i], 6.2, hiMoody);
      float qLuma = dot(qCol, vec3(0.299, 0.587, 0.114));
      qCol *= mix(1.0, 0.52 / max(qLuma, 0.52), smoothstep(0.42, 0.88, qLuma));
      orbSum += qCol * glow;
    }
    baseCol = baseCol * (0.50 + 0.20 * uBeat) + orbSum * 0.55;
  } else {
    float g1 = smoothstep(1.25, 0.0, length(rp - vec2(sin(t) * 0.38, cos(t * 0.8) * 0.28)));
    float g2 = smoothstep(1.35, 0.0, length(rp + vec2(cos(t * 0.6) * 0.42, sin(t) * 0.25)));
    baseCol = secMoody * (0.28 + 0.44 * g1) + hiMoody * (0.16 + 0.40 * g2 * (1.0 + energy * 0.35));
  }

  // Smooth silk ribbons + crease-free squircle perimeter tint (no diagonal box seams)
  float ribbonA = smoothstep(0.32, 0.78, sin((rp.x * 2.2 + warp.x * 3.2) + t * 0.9) * 0.5 + 0.5);
  float ribbonB = smoothstep(0.35, 0.85, cos((rp.y * 2.6 - warp.y * 3.0) - t * 0.7) * 0.5 + 0.5);
  vec3 silkTint = mix(secMoody, hiMoody, ribbonA * 0.72 + ribbonB * 0.28);
  baseCol = mix(baseCol, silkTint * 0.96, (0.18 + 0.22 * energy) * ribbonA * ribbonB);

  vec2 box = abs(uv * 2.0 - 1.0);
  float rim = pow(pow(box.x, 4.0) + pow(box.y, 4.0), 0.25);
  float edgeGlow = pow(smoothstep(0.34, 1.08, rim), 1.85);
  float angle = atan(uv.y - 0.5, uv.x - 0.5) + t * 0.95;
  vec3 edgeCol = mix(secMoody, hiMoody, 0.5 + 0.5 * sin(angle * 2.0 + warp.x * 2.6));
  baseCol = mix(baseCol, edgeCol * 0.86, edgeGlow * (0.36 + 0.34 * energy));

  // Soft filmic highlight rolloff + readable stage vignette (prevents whiteout on bright covers)
  baseCol = baseCol / (1.0 + max(baseCol - 0.48, vec3(0.0)) * 1.45);
  float centerDist = length(uv - 0.5) * 1.414;
  float veil = mix(0.68, 0.86, smoothstep(0.0, 0.90, centerDist));
  baseCol *= veil;
  baseCol *= mix(1.0, 0.82, smoothstep(0.55, 1.18, rim));
  baseCol += (lumnGrain(gl_FragCoord.xy) - 0.5) * 0.036;

  o = vec4(clamp(baseCol, 0.0, 1.0), 1.0);
}
"#;

const PRISMATIC_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec3 uText;
uniform vec2 uMouse;
uniform float uCursorPresence;

float h21(vec2 p) {
  p = fract(p * vec2(127.1, 311.7));
  p += dot(p, p + 34.45);
  return fract(p.x * p.y);
}
float n2(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(h21(i), h21(i + vec2(1.0, 0.0)), u.x),
             mix(h21(i + vec2(0.0, 1.0)), h21(i + vec2(1.0, 1.0)), u.x), u.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 3; i++) {
    v += a * n2(p);
    p = mat2(0.8, 0.6, -0.6, 0.8) * p * 2.02 + vec2(11.3, 7.1);
    a *= 0.5;
  }
  return v;
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
  float t = uTime * 0.28 + uSeed * 2.1;
  float energy = clamp(uBeat * 0.9 + uWordEnergy * 0.6, 0.0, 1.5);

  if (uCursorPresence > 0.01) {
    vec2 mp = (0.5 * uMouse) * vec2(aspect, 1.0);
    p -= (p - mp) * uCursorPresence * exp(-length(p - mp) * 2.2) * 0.25;
  }

  vec2 q = vec2(fbm(p * 1.4 + vec2(t * 0.35, 0.0)), fbm(p * 1.4 + vec2(5.2, -t * 0.28)));
  float f = fbm(p * 1.5 + 2.0 * q - vec2(t * 0.16, -t * 0.12));

  vec3 artCol = uHasAlbum > 0.5
    ? textureLod(uAlbum, clamp(vec2(uv.x, 1.0 - uv.y) + (q - 0.5) * 0.20, 0.03, 0.97), 4.6).rgb
    : uSecondary;
  float ridge = smoothstep(0.35, 0.85, f);
  float shimmer = pow(clamp(dot(q, vec2(f, 1.0 - f)) * 1.35, 0.0, 1.0), 1.8) * (0.45 + 0.55 * energy);
  vec3 col = mix(artCol * 0.45, uSecondary * 0.95, ridge * 0.65);
  col = mix(col, uHighlight * 1.15, clamp(f * f * 0.95 + shimmer * 0.45, 0.0, 1.0));
  col += uText * shimmer * 0.22;

  float vig = mix(0.68, 0.96, smoothstep(0.0, 0.9, length(uv - 0.5) * 1.4));
  o = vec4(clamp(col * vig, 0.0, 1.0), 1.0);
}
"#;

const NEBULA_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec3 uText;
uniform vec2 uMouse;
uniform float uCursorPresence;

float h2(vec2 p) {
  p = fract(p * vec2(234.34, 435.345));
  p += dot(p, p + 34.23);
  return fract(p.x * p.y);
}
float n2(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), u.x),
             mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), u.x), u.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 3; i++) {
    v += a * n2(p);
    p = p * 2.06 + vec2(9.1, 4.7);
    a *= 0.5;
  }
  return v;
}
float starLayer(vec2 uv, float scale, float speed, float t) {
  vec2 gv = fract(uv * scale + vec2(t * speed, -t * speed * 0.6)) - 0.5;
  vec2 id = floor(uv * scale + vec2(t * speed, -t * speed * 0.6));
  float rnd = h2(id);
  vec2 offs = vec2(rnd - 0.5, fract(rnd * 37.3) - 0.5) * 0.65;
  float d = length(gv - offs);
  float twinkle = 0.55 + 0.45 * sin(t * 3.5 + rnd * 28.0);
  float size = 0.018 + 0.025 * fract(rnd * 17.0);
  return smoothstep(size, 0.0, d) * twinkle;
}

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0);
  float t = uTime * 0.25 + uSeed;
  float energy = clamp(uBeat * 0.85 + uWordEnergy * 0.55, 0.0, 1.4);

  float cloudA = fbm(p * 1.5 + vec2(t * 0.16, -t * 0.11));
  float cloudB = fbm(p * 2.8 - vec2(t * 0.21, t * 0.14) + cloudA * 0.9);
  vec3 albumCol = uHasAlbum > 0.5
    ? textureLod(uAlbum, clamp(vec2(uv.x, 1.0 - uv.y) + vec2(cloudA - 0.5) * 0.18, 0.03, 0.97), 5.2).rgb
    : uSecondary;

  vec3 col = mix(vec3(0.02, 0.025, 0.05), albumCol * 0.55, smoothstep(0.25, 0.85, cloudA));
  col += uSecondary * pow(cloudB, 2.2) * (0.45 + 0.35 * energy);
  col += uHighlight * smoothstep(0.55, 0.95, cloudA * cloudB * 1.8) * (0.50 + 0.55 * energy);

  float stars = starLayer(p, 11.0, 0.08, t) * 0.95
              + starLayer(p + 3.1, 21.0, 0.15, t) * 0.65
              + starLayer(p - 1.7, 34.0, 0.24, t) * 0.40;
  col += mix(vec3(1.0), uHighlight, 0.35) * stars * (0.65 + 0.55 * energy);

  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const EDGE_GLOW_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec3 uText;
uniform vec2 uMouse;
uniform float uCursorPresence;

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 box = abs(uv * 2.0 - 1.0);
  // Crisp outer perimeter distance so the neon rim hugs the viewport edges tightly
  float rim = pow(pow(box.x, 22.0) + pow(box.y, 22.0), 1.0 / 22.0);
  float edgeDist = clamp(1.0 - rim, 0.0, 1.0);

  float t = uTime * 0.78 + uSeed * 1.9;
  float energy = clamp(uBeat * 0.90 + uWordEnergy * 0.70, 0.0, 1.55);
  float angle = atan((uv.y - 0.5), (uv.x - 0.5) * aspect);

  // Rotating luminous violet/lavender border aura against deep OLED black
  float arcA = 0.5 + 0.5 * sin(angle * 2.0 - t * 1.35);
  float arcB = 0.5 + 0.5 * cos(angle * 3.0 + t * 0.90);
  vec3 violet = vec3(0.74, 0.52, 1.00);
  vec3 baseHi = mix(violet, uHighlight, 0.38);
  vec3 rimCol = mix(vec3(0.38, 0.24, 0.68), baseHi, arcA * 0.78 + arcB * 0.22);

  float thinLine = exp(-edgeDist * 96.0) * (1.10 + 0.45 * energy);
  float softHalo = exp(-edgeDist * 20.0) * (0.42 + 0.36 * energy) * (0.55 + 0.45 * arcA);
  vec3 bg = vec3(0.005, 0.006, 0.010);
  vec3 col = bg + rimCol * (thinLine * 1.25 + softHalo);
  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const SONORA_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uAlbum;
uniform vec2 uRes;
uniform float uTime;
uniform float uBeat;
uniform float uWordEnergy;
uniform float uSeed;
uniform float uHasAlbum;
uniform vec3 uHighlight;
uniform vec3 uSecondary;
uniform vec3 uText;
uniform vec2 uMouse;
uniform float uCursorPresence;

void main() {
  vec2 uv = vUv;
  float aspect = uRes.x / max(uRes.y, 1.0);
  vec2 center = vec2(0.0);
  if (uCursorPresence > 0.01) {
    center = (0.5 * uMouse) * vec2(aspect, 1.0) * 0.35 * uCursorPresence;
  }
  vec2 p = (uv - 0.5) * vec2(aspect, 1.0) - center;
  float dist = length(p);
  float angle = atan(p.y, p.x);
  float t = uTime * 0.85 + uSeed;
  float energy = clamp(uBeat * 0.95 + uWordEnergy * 0.70, 0.0, 1.5);

  float rings = sin(dist * 18.0 - t * 3.2 - energy * 1.8) * 0.5 + 0.5;
  rings = pow(rings, 4.0) * exp(-dist * 1.35) * (0.42 + 0.65 * energy);
  float rays = 0.5 + 0.5 * sin(angle * 6.0 + t * 0.7 + dist * 2.5);
  float aura = exp(-dist * 1.9) * (0.35 + 0.45 * energy);

  vec3 artCol = uHasAlbum > 0.5
    ? textureLod(uAlbum, clamp(vec2(uv.x, 1.0 - uv.y), 0.04, 0.96), 5.6).rgb
    : uSecondary;
  vec3 col = mix(vec3(0.03, 0.035, 0.055), artCol * 0.42, clamp(aura * 1.2, 0.0, 1.0));
  col += mix(uSecondary, uHighlight, rays) * (rings * 0.85 + aura * 0.55);

  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const METABALLS_VERT: &str = r#"#version 330 core
in vec2 a_position;
void main() {
  gl_Position = vec4(a_position, 0.0, 1.0);
}
"#;

const METABALLS_FRAG: &str = r#"#version 330 core

uniform vec3 u_colors[8];
uniform vec4 u_scene;      // resolution.xy, time, colour count
uniform vec4 u_shape;      // scale, intensity, paramA, warp
uniform vec4 u_surface;    // detail, contrast, brightness, saturation
uniform vec4 u_finish;     // hue, vignette, blur, grain
uniform vec4 u_transform;  // seed, rotation, drift, OKLab toggle
uniform vec4 u_space;      // offset.xy, pointer.xy
uniform vec4 u_cursor;

out vec4 fragColor;

#define u_resolution u_scene.xy
#define u_time u_scene.z
#define u_colorCount u_scene.w
#define u_scale u_shape.x
#define u_intensity u_shape.y
#define u_paramA u_shape.z
#define u_warp u_shape.w
#define u_detail u_surface.x
#define u_contrast u_surface.y
#define u_brightness u_surface.z
#define u_saturation u_surface.w
#define u_hue u_finish.x
#define u_vignette u_finish.y
#define u_blur u_finish.z
#define u_grain u_finish.w
#define u_seed u_transform.x
#define u_rotate u_transform.y
#define u_drift u_transform.z
#define u_oklab u_transform.w
#define u_offset u_space.xy
#define u_mouse u_space.zw
#define u_cursorPresence u_cursor.x
#define u_cursorEffect u_cursor.y
#define u_cursorStrength u_cursor.z
#define u_cursorRadius u_cursor.w

float hash21(vec2 p) {
  p = fract(p * vec2(234.34, 435.345));
  p += dot(p, p + 34.23);
  return fract(p.x * p.y);
}

float grainHash(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(hash21(i), hash21(i + vec2(1.0, 0.0)), u.x),
    mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), u.x),
    u.y);
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int i = 0; i < 3; i++) {
    v += a * noise(p);
    p = p * 2.03 + vec2(17.0, 9.2);
    a *= 0.5;
  }
  return v;
}

vec3 srgbToLinear(vec3 c) {
  return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c));
}

vec3 linearToSrgb(vec3 c) {
  return mix(c * 12.92, 1.055 * pow(max(c, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c));
}

vec3 linToOklab(vec3 c) {
  float l = 0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b;
  float m = 0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b;
  float s = 0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b;
  l = pow(max(l, 0.0), 1.0 / 3.0);
  m = pow(max(m, 0.0), 1.0 / 3.0);
  s = pow(max(s, 0.0), 1.0 / 3.0);
  return vec3(
    0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s);
}

vec3 oklabToLin(vec3 c) {
  float l = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
  float m = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
  float s = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
  l = l * l * l; m = m * m * m; s = s * s * s;
  return vec3(
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s);
}

vec3 mixColour(vec3 a, vec3 b, float t) {
  if (u_oklab > 0.5) {
    vec3 la = linToOklab(srgbToLinear(a));
    vec3 lb = linToOklab(srgbToLinear(b));
    return clamp(linearToSrgb(oklabToLin(mix(la, lb, t))), 0.0, 1.0);
  }
  return mix(a, b, t);
}

vec3 palette(float x) {
  float n = max(u_colorCount - 1.0, 1.0);
  float f = clamp(x, 0.0, 1.0) * n;
  vec3 col = u_colors[0];
  for (int i = 0; i < 7; i++) {
    if (float(i) < n)
      col = mixColour(col, u_colors[i + 1],
        smoothstep(0.0, 1.0, clamp(f - float(i), 0.0, 1.0)));
  }
  return col;
}

vec3 hueRotate(vec3 col, float a) {
  const mat3 toYIQ = mat3(0.299, 0.596, 0.211,
                          0.587, -0.274, -0.523,
                          0.114, -0.322, 0.312);
  const mat3 toRGB = mat3(1.0, 1.0, 1.0,
                          0.956, -0.272, -1.106,
                          0.621, -0.647, 1.703);
  vec3 yiq = toYIQ * col;
  float ca = cos(a), sa = sin(a);
  yiq = vec3(yiq.x, yiq.y * ca - yiq.z * sa, yiq.y * sa + yiq.z * ca);
  return toRGB * yiq;
}

vec3 shade(vec2 uv, vec2 p, float t) {
  float field = 0.0;
  for (int i = 0; i < 7; i++) {
    float fi = float(i);
    vec2 center = vec2(sin(t * (0.19 + fi * 0.037) + fi * 2.1 + u_seed),
                       cos(t * (0.16 + fi * 0.043) + fi * 1.4)) * 0.63;
    field += (0.025 + u_intensity * 0.065) / (dot(p - center, p - center) + 0.006);
  }
  float surface = smoothstep(mix(1.8, 0.45, u_paramA), mix(2.3, 0.8, u_paramA), field);
  return palette(clamp(surface + field * 0.05, 0.0, 1.0));
}

void main() {
  vec2 uv = gl_FragCoord.xy / u_resolution.xy;
  vec2 screenUv = uv;
  vec2 p = (gl_FragCoord.xy - 0.5 * u_resolution.xy)
    / min(u_resolution.x, u_resolution.y);
  float cursorMask = 0.0;

  if (u_cursorPresence > 0.001) {
    vec2 cursor = (0.5 * u_mouse * u_resolution.xy)
      / min(u_resolution.x, u_resolution.y);
    vec2 cursorDelta = p - cursor;
    if (u_cursorEffect < 0.5) {
      p += cursor * u_cursorPresence * u_cursorStrength * 0.55;
    } else {
      float cursorDistance = length(cursorDelta);
      vec2 cursorDirection = cursorDelta / max(cursorDistance, 0.0001);
      cursorMask = u_cursorPresence
        * (1.0 - smoothstep(0.0, u_cursorRadius, cursorDistance));
      if (u_cursorEffect < 1.5) {
        p -= cursorDirection * cursorMask * u_cursorStrength * 0.24;
      } else if (u_cursorEffect < 2.5) {
        float cursorAngle = cursorMask * u_cursorStrength * 2.2;
        float cc = cos(cursorAngle), cs = sin(cursorAngle);
        p = cursor + mat2(cc, -cs, cs, cc) * cursorDelta;
      } else if (u_cursorEffect < 3.5) {
        float ripple = sin(
          cursorDistance / max(u_cursorRadius, 0.001) * 18.0 - u_time * 5.0);
        p -= cursorDirection * ripple * cursorMask * u_cursorStrength * 0.07;
      }
    }
  }

  uv = p * min(u_resolution.x, u_resolution.y) / u_resolution.xy + 0.5;
  p *= u_scale;
  if (abs(u_rotate) > 0.0001) {
    float cr = cos(u_rotate), sr = sin(u_rotate);
    p = mat2(cr, -sr, sr, cr) * p;
  }
  p += u_offset;
  if (u_drift > 0.0001)
    p += u_drift * vec2(sin(u_time * 0.31), cos(u_time * 0.23));
  if (u_warp > 0.0) {
    p += u_warp * (vec2(
      fbm(p * u_detail + u_seed),
      fbm(p * u_detail + vec2(5.2, 1.3))) - 0.5);
  }
  vec3 col = shade(uv, p, u_time);
  if (abs(u_contrast - 1.0) > 0.0001)
    col = (col - 0.5) * u_contrast + 0.5;
  if (abs(u_saturation - 1.0) > 0.0001) {
    float luma = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(vec3(luma), col, u_saturation);
  }
  if (abs(u_hue) > 0.0001)
    col = hueRotate(col, u_hue);
  if (abs(u_brightness) > 0.0001)
    col += u_brightness;
  if (u_vignette > 0.0001) {
    float vd = length(screenUv - 0.5) * 1.41421356;
    col *= 1.0 - u_vignette * smoothstep(0.35, 1.0, vd);
  }
  if (u_cursorPresence > 0.001 && u_cursorEffect > 3.5)
    col += (vec3(0.18) + col * 0.12) * cursorMask * u_cursorStrength;
  if (u_grain > 0.0001)
    col += (grainHash(
      gl_FragCoord.xy + vec2(u_seed * 17.0, u_seed * 31.0)) - 0.5) * u_grain;
  fragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

const BLUR_SIZE: i32 = 256;

const GAUSS_BLUR_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTex;
uniform vec2 uDir;

void main() {
  vec3 c = texture(uTex, vUv).rgb * 0.227027;
  c += texture(uTex, clamp(vUv + uDir * 1.384615, 0.01, 0.99)).rgb * 0.316216;
  c += texture(uTex, clamp(vUv - uDir * 1.384615, 0.01, 0.99)).rgb * 0.316216;
  c += texture(uTex, clamp(vUv + uDir * 3.230769, 0.01, 0.99)).rgb * 0.070270;
  c += texture(uTex, clamp(vUv - uDir * 3.230769, 0.01, 0.99)).rgb * 0.070270;
  o = vec4(c, 1.0);
}
"#;

const BLIT_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTex;

void main() {
  o = texture(uTex, vUv);
}
"#;

struct GlState {
    gl: glow::Context,
    wave_program: glow::Program,
    wave_vao: glow::VertexArray,
    vbo_pos: glow::Buffer,
    vbo_uv: glow::Buffer,
    vbo_uv_norm: glow::Buffer,
    ebo: glow::Buffer,
    index_count: i32,
    meta_program: glow::Program,
    meta_vao: glow::VertexArray,
    meta_vbo: glow::Buffer,
    lumn_program: glow::Program,
    prismatic_program: glow::Program,
    nebula_program: glow::Program,
    sonora_program: glow::Program,
    edge_program: glow::Program,
    blur_program: glow::Program,
    blit_program: glow::Program,
    lumn_vao: glow::VertexArray,
    lumn_vbo: glow::Buffer,
    lumn_album_tex: glow::Texture,
    blur_tex_a: glow::Texture,
    blur_fbo_a: glow::Framebuffer,
    blur_tex_b: glow::Texture,
    blur_fbo_b: glow::Framebuffer,
    shader_tex: glow::Texture,
    shader_fbo: glow::Framebuffer,
    shader_w: i32,
    shader_h: i32,
    lumn_has_album: bool,
    lumn_art_ver: u64,
    lumn_beat_smooth: f32,
    lumn_word_smooth: f32,
    kokonut: KokonutBgEngine,
    width: i32,
    height: i32,
    time_ms: f32,
    meta_time_secs: f32,
    mouse_x: f32,
    mouse_y: f32,
    cursor_presence: f32,
    last_frame: Instant,
}

impl GlState {
    fn new() -> Result<Self, String> {
        let gl = unsafe {
            glow::Context::from_loader_function(|name| {
                let Ok(cname) = CString::new(name) else {
                    return std::ptr::null();
                };
                eglGetProcAddress(cname.as_ptr())
            })
        };

        unsafe {
            let wave_program = link_program(&gl, VERTEX_SHADER, FRAGMENT_SHADER)?;
            let meta_program = link_program(&gl, METABALLS_VERT, METABALLS_FRAG)?;
            let lumn_vert = r#"#version 330 core
in vec2 aPos;
out vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;
            let lumn_program = link_program(&gl, lumn_vert, LUMN_FRAG)?;
            let prismatic_program = link_program(&gl, lumn_vert, PRISMATIC_FRAG)?;
            let nebula_program = link_program(&gl, lumn_vert, NEBULA_FRAG)?;
            let sonora_program = link_program(&gl, lumn_vert, SONORA_FRAG)?;
            let edge_program = link_program(&gl, lumn_vert, EDGE_GLOW_FRAG)?;
            let blur_program = link_program(&gl, lumn_vert, GAUSS_BLUR_FRAG)?;
            let blit_program = link_program(&gl, lumn_vert, BLIT_FRAG)?;

            // GradientWave mesh buffers
            let wave_vao = gl.create_vertex_array()?;
            let vbo_pos = gl.create_buffer()?;
            let vbo_uv = gl.create_buffer()?;
            let vbo_uv_norm = gl.create_buffer()?;
            let ebo = gl.create_buffer()?;

            gl.bind_vertex_array(Some(wave_vao));
            if let Some(loc) = gl.get_attrib_location(wave_program, "position") {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo_pos));
                gl.enable_vertex_attrib_array(loc);
                gl.vertex_attrib_pointer_f32(loc, 3, glow::FLOAT, false, 0, 0);
            }
            if let Some(loc) = gl.get_attrib_location(wave_program, "uv") {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo_uv));
                gl.enable_vertex_attrib_array(loc);
                gl.vertex_attrib_pointer_f32(loc, 2, glow::FLOAT, false, 0, 0);
            }
            if let Some(loc) = gl.get_attrib_location(wave_program, "uvNorm") {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo_uv_norm));
                gl.enable_vertex_attrib_array(loc);
                gl.vertex_attrib_pointer_f32(loc, 2, glow::FLOAT, false, 0, 0);
            }
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ebo));
            gl.bind_vertex_array(None);

            // Metaballs fullscreen triangle
            let meta_vao = gl.create_vertex_array()?;
            let meta_vbo = gl.create_buffer()?;
            let tri: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
            gl.bind_vertex_array(Some(meta_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(meta_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_u8_slice(&tri), glow::STATIC_DRAW);
            if let Some(loc) = gl.get_attrib_location(meta_program, "a_position") {
                gl.enable_vertex_attrib_array(loc);
                gl.vertex_attrib_pointer_f32(loc, 2, glow::FLOAT, false, 0, 0);
            }
            gl.bind_vertex_array(None);

            let kokonut = KokonutBgEngine::new(&gl, |ctx, v, f| link_program(ctx, v, f))?;

            let lumn_vao = gl.create_vertex_array()?;
            let lumn_vbo = gl.create_buffer()?;
            let lumn_quad: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
            gl.bind_vertex_array(Some(lumn_vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(lumn_vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_u8_slice(&lumn_quad), glow::STATIC_DRAW);
            if let Some(loc) = gl.get_attrib_location(lumn_program, "aPos") {
                gl.enable_vertex_attrib_array(loc);
                gl.vertex_attrib_pointer_f32(loc, 2, glow::FLOAT, false, 0, 0);
            }
            gl.bind_vertex_array(None);

            let lumn_album_tex = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(lumn_album_tex));
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
            let fallback_px = [16u8, 22, 42, 255];
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                1,
                1,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&fallback_px)),
            );

            let (blur_tex_a, blur_fbo_a) = create_rgba_fbo(&gl, BLUR_SIZE, BLUR_SIZE)?;
            let (blur_tex_b, blur_fbo_b) = create_rgba_fbo(&gl, BLUR_SIZE, BLUR_SIZE)?;
            let (shader_tex, shader_fbo) = create_rgba_fbo(&gl, 320, 240)?;

            let mut state = Self {
                gl,
                wave_program,
                wave_vao,
                vbo_pos,
                vbo_uv,
                vbo_uv_norm,
                ebo,
                index_count: 0,
                meta_program,
                meta_vao,
                meta_vbo,
                lumn_program,
                prismatic_program,
                nebula_program,
                sonora_program,
                edge_program,
                blur_program,
                blit_program,
                lumn_vao,
                lumn_vbo,
                lumn_album_tex,
                blur_tex_a,
                blur_fbo_a,
                blur_tex_b,
                blur_fbo_b,
                shader_tex,
                shader_fbo,
                shader_w: 320,
                shader_h: 240,
                lumn_has_album: false,
                lumn_art_ver: u64::MAX,
                lumn_beat_smooth: 0.25,
                lumn_word_smooth: 0.0,
                kokonut,
                width: 640,
                height: 480,
                time_ms: 0.0,
                meta_time_secs: 0.0,
                mouse_x: 0.0,
                mouse_y: 0.0,
                cursor_presence: 0.0,
                last_frame: Instant::now(),
            };
            state.rebuild_mesh(640, 480);
            Ok(state)
        }
    }

    fn rebuild_mesh(&mut self, width: i32, height: i32) {
        self.width = width.max(1);
        self.height = height.max(1);
        let sw = (self.width / 2).max(1);
        let sh = (self.height / 2).max(1);
        if sw != self.shader_w || sh != self.shader_h {
            self.shader_w = sw;
            self.shader_h = sh;
            unsafe {
                self.gl.bind_texture(glow::TEXTURE_2D, Some(self.shader_tex));
                self.gl.tex_image_2d(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    sw,
                    sh,
                    0,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelUnpackData::Slice(None),
                );
            }
        }
        let w = self.width as f32;
        let h = self.height as f32;

        let x_segs = ((w * 0.02).ceil() as usize).clamp(16, 72);
        let y_segs = ((h * 0.05).ceil() as usize).clamp(16, 72);
        let vert_count = (x_segs + 1) * (y_segs + 1);

        let mut positions = Vec::with_capacity(vert_count * 3);
        let mut uvs = Vec::with_capacity(vert_count * 2);
        let mut uv_norms = Vec::with_capacity(vert_count * 2);
        let mut indices = Vec::with_capacity(x_segs * y_segs * 6);

        let offset_x = -w * 0.5;
        let offset_y = -h * 0.5;
        let seg_w = w / x_segs as f32;
        let seg_h = h / y_segs as f32;

        for y in 0..=y_segs {
            let py = offset_y + (y as f32) * seg_h;
            for x in 0..=x_segs {
                let px = offset_x + (x as f32) * seg_w;
                positions.push(px);
                positions.push(-py);
                positions.push(0.0);

                let u = x as f32 / x_segs as f32;
                let v = 1.0 - (y as f32 / y_segs as f32);
                uvs.push(u);
                uvs.push(v);

                uv_norms.push(u * 2.0 - 1.0);
                uv_norms.push(1.0 - (y as f32 / y_segs as f32) * 2.0);

                if x < x_segs && y < y_segs {
                    let i = (y * (x_segs + 1) + x) as u32;
                    let row = (x_segs + 1) as u32;
                    indices.push(i);
                    indices.push(i + row);
                    indices.push(i + 1);
                    indices.push(i + 1);
                    indices.push(i + row);
                    indices.push(i + 1 + row);
                }
            }
        }

        self.index_count = indices.len() as i32;

        unsafe {
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo_pos));
            self.gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                as_u8_slice(&positions),
                glow::STATIC_DRAW,
            );
            self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo_uv));
            self.gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                as_u8_slice(&uvs),
                glow::STATIC_DRAW,
            );
            self.gl
                .bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo_uv_norm));
            self.gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                as_u8_slice(&uv_norms),
                glow::STATIC_DRAW,
            );
            self.gl
                .bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(self.ebo));
            self.gl.buffer_data_u8_slice(
                glow::ELEMENT_ARRAY_BUFFER,
                as_u8_slice(&indices),
                glow::STATIC_DRAW,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render(
        &mut self,
        preset: BackgroundPreset,
        palette: LyricPalette,
        pointer_norm: [f32; 2],
        pointer_inside: bool,
        ripples: &[[f32; 3]],
        wipes: &[[f32; 4]],
        splats: &[[f32; 5]],
        artwork: Option<&ArtworkData>,
        artwork_version: u64,
        beat_level: f32,
        word_energy: f32,
        track_seed: f32,
    ) {
        let now = Instant::now();
        let dt_secs = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;

        if preset != BackgroundPreset::SolidDark {
            self.time_ms += dt_secs * 1000.0;
            self.meta_time_secs += dt_secs * 1.316;
        }
        let target_beat = if beat_level > 0.02 {
            beat_level
        } else {
            0.24 + 0.14 * (self.meta_time_secs * 2.1).sin().abs()
        };
        let beat_rate = 1.0 - (-10.0 * dt_secs).exp();
        self.lumn_beat_smooth += (target_beat - self.lumn_beat_smooth) * beat_rate;
        let word_rate = if word_energy > self.lumn_word_smooth { 20.0 } else { 5.5 };
        self.lumn_word_smooth += (word_energy - self.lumn_word_smooth) * (1.0 - (-word_rate * dt_secs).exp());

        let follow = 1.0 - (-12.0 * dt_secs).exp();
        self.mouse_x += (pointer_norm[0] - self.mouse_x) * follow;
        self.mouse_y += (pointer_norm[1] - self.mouse_y) * follow;
        let target_p = if pointer_inside { 1.0 } else { 0.0 };
        self.cursor_presence += (target_p - self.cursor_presence) * follow;

        let prev_fbo = unsafe {
            let id = self.gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING);
            if id > 0 {
                std::num::NonZeroU32::new(id as u32).map(glow::NativeFramebuffer)
            } else {
                None
            }
        };

        match preset {
            BackgroundPreset::AlbumSync => {
                self.render_album_shader(self.lumn_program, palette, artwork, artwork_version, track_seed, true, prev_fbo);
            }
            BackgroundPreset::PrismaticFlow => {
                self.render_album_shader(self.prismatic_program, palette, artwork, artwork_version, track_seed, true, prev_fbo);
            }
            BackgroundPreset::StarfieldNebula => {
                self.render_album_shader(self.nebula_program, palette, artwork, artwork_version, track_seed, false, prev_fbo);
            }
            BackgroundPreset::SonoraPulse => {
                self.render_album_shader(self.sonora_program, palette, artwork, artwork_version, track_seed, true, prev_fbo);
            }
            BackgroundPreset::EdgeGlow => {
                self.render_album_shader(self.edge_program, palette, artwork, artwork_version, track_seed, false, prev_fbo);
            }
            BackgroundPreset::RainGlass | BackgroundPreset::Ink | BackgroundPreset::Caustics => unsafe {
                self.kokonut.render(
                    &self.gl,
                    preset,
                    palette,
                    self.width,
                    self.height,
                    dt_secs,
                    ripples,
                    wipes,
                    splats,
                    artwork,
                    artwork_version,
                );
            },
            _ if preset.is_metaballs() => {
                self.render_metaballs(preset, palette, prev_fbo);
            }
            _ => {
                self.render_wave(wave_colors_for_preset(preset, palette));
            }
        }

        // Restore GTK4 GLArea framebuffer and default GL state cleanly
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, prev_fbo);
            self.gl.viewport(0, 0, self.width, self.height);
            self.gl.use_program(None);
            self.gl.bind_vertex_array(None);
            self.gl.active_texture(glow::TEXTURE0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_album_shader(
        &mut self,
        program: glow::Program,
        palette: LyricPalette,
        artwork: Option<&ArtworkData>,
        artwork_version: u64,
        track_seed: f32,
        half_res: bool,
        target_fbo: Option<glow::Framebuffer>,
    ) {
        unsafe {
            if artwork_version != self.lumn_art_ver {
                self.lumn_art_ver = artwork_version;
                if let Some(art) = artwork {
                    self.gl.active_texture(glow::TEXTURE0);
                    self.gl.bind_texture(glow::TEXTURE_2D, Some(self.lumn_album_tex));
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
                    self.gl.generate_mipmap(glow::TEXTURE_2D);

                    // 2-pass separable GPU Gaussian blur (twice) into blur_tex_b for silky Apple Music diffusion
                    self.gl.bind_vertex_array(Some(self.lumn_vao));
                    self.gl.use_program(Some(self.blur_program));
                    if let Some(loc) = self.gl.get_uniform_location(self.blur_program, "uTex") {
                        self.gl.uniform_1_i32(Some(&loc), 0);
                    }
                    let step = 3.2 / BLUR_SIZE as f32;
                    for pass in 0..4 {
                        let (src_tex, dst_fbo, dx, dy) = match pass {
                            0 => (self.lumn_album_tex, self.blur_fbo_a, step * 1.4, 0.0),
                            1 => (self.blur_tex_a, self.blur_fbo_b, 0.0, step * 1.4),
                            2 => (self.blur_tex_b, self.blur_fbo_a, step * 2.1, 0.0),
                            _ => (self.blur_tex_a, self.blur_fbo_b, 0.0, step * 2.1),
                        };
                        self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(dst_fbo));
                        self.gl.viewport(0, 0, BLUR_SIZE, BLUR_SIZE);
                        self.gl.active_texture(glow::TEXTURE0);
                        self.gl.bind_texture(glow::TEXTURE_2D, Some(src_tex));
                        set_vec2(&self.gl, self.blur_program, "uDir", dx, dy);
                        self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
                    }
                    self.gl.bind_vertex_array(None);
                    self.lumn_has_album = true;
                } else {
                    self.lumn_has_album = false;
                }
            }

            let (rw, rh) = if half_res {
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shader_fbo));
                (self.shader_w, self.shader_h)
            } else {
                self.gl.bind_framebuffer(glow::FRAMEBUFFER, target_fbo);
                (self.width, self.height)
            };

            self.gl.viewport(0, 0, rw, rh);
            self.gl.use_program(Some(program));
            self.gl.active_texture(glow::TEXTURE0);
            let album_src = if self.lumn_has_album {
                self.blur_tex_b
            } else {
                self.lumn_album_tex
            };
            self.gl.bind_texture(glow::TEXTURE_2D, Some(album_src));
            if let Some(loc) = self.gl.get_uniform_location(program, "uAlbum") {
                self.gl.uniform_1_i32(Some(&loc), 0);
            }
            set_vec2(&self.gl, program, "uRes", rw as f32, rh as f32);
            set_f32(&self.gl, program, "uTime", self.meta_time_secs);
            set_f32(&self.gl, program, "uBeat", self.lumn_beat_smooth);
            set_f32(&self.gl, program, "uWordEnergy", self.lumn_word_smooth);
            set_f32(&self.gl, program, "uSeed", track_seed);
            set_f32(
                &self.gl,
                program,
                "uHasAlbum",
                if self.lumn_has_album { 1.0 } else { 0.0 },
            );
            set_vec3(&self.gl, program, "uHighlight", norm_rgb(palette.highlight));
            set_vec3(&self.gl, program, "uSecondary", norm_rgb(palette.secondary));
            set_vec3(&self.gl, program, "uText", norm_rgb(palette.text));
            set_vec2(&self.gl, program, "uMouse", self.mouse_x, self.mouse_y);
            set_f32(&self.gl, program, "uCursorPresence", self.cursor_presence);

            self.gl.bind_vertex_array(Some(self.lumn_vao));
            self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);

            if half_res {
                self.blit_half_res_to(target_fbo);
            } else {
                self.gl.bind_vertex_array(None);
            }
        }
    }

    unsafe fn blit_half_res_to(&self, target_fbo: Option<glow::Framebuffer>) {
        self.gl.bind_framebuffer(glow::FRAMEBUFFER, target_fbo);
        self.gl.viewport(0, 0, self.width, self.height);
        self.gl.use_program(Some(self.blit_program));
        self.gl.active_texture(glow::TEXTURE0);
        self.gl.bind_texture(glow::TEXTURE_2D, Some(self.shader_tex));
        if let Some(loc) = self.gl.get_uniform_location(self.blit_program, "uTex") {
            self.gl.uniform_1_i32(Some(&loc), 0);
        }
        self.gl.bind_vertex_array(Some(self.lumn_vao));
        self.gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        self.gl.bind_vertex_array(None);
    }

    fn render_wave(&self, colors: [[f32; 3]; 4]) {
        let w = self.width as f32;
        let h = self.height as f32;
        let ortho: [f32; 16] = [
            2.0 / w,
            0.0,
            0.0,
            0.0,
            0.0,
            2.0 / h,
            0.0,
            0.0,
            0.0,
            0.0,
            -0.001,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
        ];
        let identity: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];

        unsafe {
            self.gl.viewport(0, 0, self.width, self.height);
            self.gl.clear_color(colors[0][0], colors[0][1], colors[0][2], 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
            self.gl.use_program(Some(self.wave_program));

            let p = self.wave_program;
            set_mat4(&self.gl, p, "projectionMatrix", &ortho);
            set_mat4(&self.gl, p, "modelViewMatrix", &identity);
            set_vec2(&self.gl, p, "resolution", w, h);
            set_f32(&self.gl, p, "u_time", self.time_ms);
            set_f32(&self.gl, p, "u_shadow_power", if self.width < 600 { 5.0 } else { 7.0 });
            set_f32(&self.gl, p, "u_darken_top", 1.0);
            set_vec4(&self.gl, p, "u_active_colors", [1.0, 1.0, 1.0, 1.0]);

            set_vec2(&self.gl, p, "u_global_noiseFreq", 0.00014, 0.00029);
            set_f32(&self.gl, p, "u_global_noiseSpeed", 0.000012);

            set_f32(&self.gl, p, "u_vert_incline", 0.35);
            set_f32(&self.gl, p, "u_vert_offsetTop", -0.5);
            set_f32(&self.gl, p, "u_vert_offsetBottom", -0.5);
            set_vec2(&self.gl, p, "u_vert_noiseFreq", 3.0, 4.0);
            set_f32(&self.gl, p, "u_vert_noiseAmp", 250.0);
            set_f32(&self.gl, p, "u_vert_noiseSpeed", 10.0);
            set_f32(&self.gl, p, "u_vert_noiseFlow", 5.0);
            set_f32(&self.gl, p, "u_vert_noiseSeed", 5.0);

            set_vec3(&self.gl, p, "u_baseColor", colors[0]);

            const LAYER_COLOR: [&str; MAX_WAVE_LAYERS] = ["u_layer_color[0]", "u_layer_color[1]", "u_layer_color[2]"];
            const LAYER_FREQ: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseFreq[0]", "u_layer_noiseFreq[1]", "u_layer_noiseFreq[2]"];
            const LAYER_SPEED: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseSpeed[0]", "u_layer_noiseSpeed[1]", "u_layer_noiseSpeed[2]"];
            const LAYER_FLOW: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseFlow[0]", "u_layer_noiseFlow[1]", "u_layer_noiseFlow[2]"];
            const LAYER_SEED: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseSeed[0]", "u_layer_noiseSeed[1]", "u_layer_noiseSeed[2]"];
            const LAYER_FLOOR: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseFloor[0]", "u_layer_noiseFloor[1]", "u_layer_noiseFloor[2]"];
            const LAYER_CEIL: [&str; MAX_WAVE_LAYERS] = ["u_layer_noiseCeil[0]", "u_layer_noiseCeil[1]", "u_layer_noiseCeil[2]"];

            for i in 0..MAX_WAVE_LAYERS {
                let idx = i + 1;
                let n = idx as f32;
                set_vec3(&self.gl, p, LAYER_COLOR[i], colors[idx]);
                set_vec2(&self.gl, p, LAYER_FREQ[i], 2.0 + n / 4.0, 3.0 + n / 4.0);
                set_f32(&self.gl, p, LAYER_SPEED[i], 11.0 + 0.3 * n);
                set_f32(&self.gl, p, LAYER_FLOW[i], 6.5 + 0.3 * n);
                set_f32(&self.gl, p, LAYER_SEED[i], 5.0 + 10.0 * n);
                set_f32(&self.gl, p, LAYER_FLOOR[i], 0.1);
                set_f32(&self.gl, p, LAYER_CEIL[i], 0.63 + 0.07 * n);
            }

            self.gl.bind_vertex_array(Some(self.wave_vao));
            self.gl
                .draw_elements(glow::TRIANGLES, self.index_count, glow::UNSIGNED_INT, 0);
            self.gl.bind_vertex_array(None);
        }
    }

    fn render_metaballs(
        &self,
        preset: BackgroundPreset,
        palette: LyricPalette,
        target_fbo: Option<glow::Framebuffer>,
    ) {
        let w = self.shader_w as f32;
        let h = self.shader_h as f32;

        let colors_8: [f32; 24] = match preset {
            BackgroundPreset::MetaballsAlbumSync => {
                let c0 = darken(palette.highlight, 0.92);
                let c1 = darken(palette.secondary, 0.72);
                let c2 = darken(palette.secondary, 0.12);
                let c3 = darken(palette.text, 0.96);
                [
                    c0[0], c0[1], c0[2], c1[0], c1[1], c1[2], c2[0], c2[1], c2[2], c3[0], c3[1],
                    c3[2], c3[0], c3[1], c3[2], c3[0], c3[1], c3[2], c3[0], c3[1], c3[2], c3[0],
                    c3[1], c3[2],
                ]
            }
            _ => {
                // Exact Paper Shaders Crimson/Amber/Obsidian/Cream palette from metaballs-background.tsx
                let c0 = [0.9843137, 0.572549, 0.2352941];
                let c1 = [0.8627451, 0.1490196, 0.1490196];
                let c2 = [0.0313725, 0.0313725, 0.0392157];
                let c3 = [0.9960784, 0.9529412, 0.7803922];
                [
                    c0[0], c0[1], c0[2], c1[0], c1[1], c1[2], c2[0], c2[1], c2[2], c3[0], c3[1],
                    c3[2], c3[0], c3[1], c3[2], c3[0], c3[1], c3[2], c3[0], c3[1], c3[2], c3[0],
                    c3[1], c3[2],
                ]
            }
        };

        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shader_fbo));
            self.gl.viewport(0, 0, self.shader_w, self.shader_h);
            self.gl.use_program(Some(self.meta_program));
            let p = self.meta_program;

            if let Some(loc) = self.gl.get_uniform_location(p, "u_colors") {
                self.gl.uniform_3_f32_slice(Some(&loc), &colors_8);
            }
            set_vec4(&self.gl, p, "u_scene", [w, h, self.meta_time_secs, 4.0]);
            set_vec4(&self.gl, p, "u_shape", [1.920, 0.860, 0.320, 0.084]);
            set_vec4(&self.gl, p, "u_surface", [2.624, 1.005, 0.0, 1.0]);
            set_vec4(&self.gl, p, "u_finish", [0.0, 0.0, 0.0, 0.095]);
            set_vec4(
                &self.gl,
                p,
                "u_transform",
                [
                    1.0,
                    1.9373,
                    0.0,
                    if preset == BackgroundPreset::MetaballsAlbumSync {
                        1.0
                    } else {
                        0.0
                    },
                ],
            );
            set_vec4(
                &self.gl,
                p,
                "u_space",
                [0.0, 0.0, self.mouse_x, self.mouse_y],
            );
            set_vec4(
                &self.gl,
                p,
                "u_cursor",
                [self.cursor_presence * 0.45, 2.0, 0.650, 0.460],
            );

            self.gl.bind_vertex_array(Some(self.meta_vao));
            self.gl.draw_arrays(glow::TRIANGLES, 0, 3);
            self.blit_half_res_to(target_fbo);
        }
    }

    fn destroy(&self) {
        unsafe {
            self.gl.delete_program(self.wave_program);
            self.gl.delete_vertex_array(self.wave_vao);
            self.gl.delete_buffer(self.vbo_pos);
            self.gl.delete_buffer(self.vbo_uv);
            self.gl.delete_buffer(self.vbo_uv_norm);
            self.gl.delete_buffer(self.ebo);
            self.gl.delete_program(self.meta_program);
            self.gl.delete_vertex_array(self.meta_vao);
            self.gl.delete_buffer(self.meta_vbo);
            self.gl.delete_program(self.lumn_program);
            self.gl.delete_program(self.prismatic_program);
            self.gl.delete_program(self.nebula_program);
            self.gl.delete_program(self.sonora_program);
            self.gl.delete_program(self.edge_program);
            self.gl.delete_program(self.blur_program);
            self.gl.delete_program(self.blit_program);
            self.gl.delete_vertex_array(self.lumn_vao);
            self.gl.delete_buffer(self.lumn_vbo);
            self.gl.delete_texture(self.lumn_album_tex);
            self.gl.delete_texture(self.blur_tex_a);
            self.gl.delete_framebuffer(self.blur_fbo_a);
            self.gl.delete_texture(self.blur_tex_b);
            self.gl.delete_framebuffer(self.blur_fbo_b);
            self.gl.delete_texture(self.shader_tex);
            self.gl.delete_framebuffer(self.shader_fbo);
            self.kokonut.destroy(&self.gl);
        }
    }
}

unsafe fn create_rgba_fbo(
    gl: &glow::Context,
    w: i32,
    h: i32,
) -> Result<(glow::Texture, glow::Framebuffer), String> {
    let tex = gl.create_texture()?;
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA as i32,
        w,
        h,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(None),
    );
    let fbo = gl.create_framebuffer()?;
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(
        glow::FRAMEBUFFER,
        glow::COLOR_ATTACHMENT0,
        glow::TEXTURE_2D,
        Some(tex),
        0,
    );
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    Ok((tex, fbo))
}

unsafe fn link_program(
    gl: &glow::Context,
    vert_src: &str,
    frag_src: &str,
) -> Result<glow::Program, String> {
    let vert = gl
        .create_shader(glow::VERTEX_SHADER)
        .map_err(|e| format!("create vertex shader: {e}"))?;
    gl.shader_source(vert, vert_src);
    gl.compile_shader(vert);
    if !gl.get_shader_compile_status(vert) {
        let log = gl.get_shader_info_log(vert);
        gl.delete_shader(vert);
        return Err(format!("vertex shader compile: {log}"));
    }

    let frag = gl
        .create_shader(glow::FRAGMENT_SHADER)
        .map_err(|e| format!("create fragment shader: {e}"))?;
    gl.shader_source(frag, frag_src);
    gl.compile_shader(frag);
    if !gl.get_shader_compile_status(frag) {
        let log = gl.get_shader_info_log(frag);
        gl.delete_shader(vert);
        gl.delete_shader(frag);
        return Err(format!("fragment shader compile: {log}"));
    }

    let program = gl
        .create_program()
        .map_err(|e| format!("create program: {e}"))?;
    gl.attach_shader(program, vert);
    gl.attach_shader(program, frag);
    gl.link_program(program);
    gl.delete_shader(vert);
    gl.delete_shader(frag);
    if !gl.get_program_link_status(program) {
        let log = gl.get_program_info_log(program);
        gl.delete_program(program);
        return Err(format!("program link: {log}"));
    }
    Ok(program)
}

pub fn create_gradient_wave_area(state: Arc<Mutex<AppState>>) -> GLArea {
    let gl_area = GLArea::new();
    gl_area.set_hexpand(true);
    gl_area.set_vexpand(true);
    gl_area.set_auto_render(false);
    gl_area.set_allowed_apis(gtk4::gdk::GLAPI::GL);
    gl_area.set_required_version(3, 3);

    let gl_state: Rc<RefCell<Option<GlState>>> = Rc::new(RefCell::new(None));

    {
        let gl_state = Rc::clone(&gl_state);
        gl_area.connect_realize(move |area| {
            area.make_current();
            if let Some(error) = area.error() {
                tracing::debug!(target: "verselyr::render", %error, "OpenGL background is unavailable");
                return;
            }
            match GlState::new() {
                Ok(st) => *gl_state.borrow_mut() = Some(st),
                Err(err) => tracing::warn!("Shader background GL init skipped: {err}"),
            }
        });
    }

    {
        let gl_state = Rc::clone(&gl_state);
        gl_area.connect_resize(move |area, w, h| {
            area.make_current();
            if let Some(st) = gl_state.borrow_mut().as_mut() {
                st.rebuild_mesh(w, h);
                area.queue_render();
            }
        });
    }

    {
        let gl_state = Rc::clone(&gl_state);
        let state = Arc::clone(&state);
        gl_area.connect_render(move |_area, _ctx| {
            let (preset, palette, pointer_norm, pointer_inside, ripples, wipes, splats, art_ver, art_opt, beat, word_energy, seed) = {
                let mut guard = state.lock().unwrap();
                let now = Instant::now();
                let preview_style = guard.style_preview.is_some();
                let use_demo = preview_style || guard.using_preview();
                let palette = if !guard.high_contrast && guard.auto_sync_colors && use_demo && guard.background.is_dynamic_shader() {
                    LyricPalette {
                        highlight: RgbColor::new(123, 181, 250),
                        secondary: RgbColor::new(25, 54, 112),
                        ..guard.demo_palette
                    }
                } else {
                    guard.effective_palette(use_demo)
                };
                let pos = if let Some((_, started)) = guard.style_preview {
                    (now.duration_since(started).as_millis() as u64 + 500) % guard.demo_duration_ms.max(1)
                } else if use_demo {
                    guard.tick_preview(now)
                } else {
                    guard.live_clock.effective_position_ms(now)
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
                            (-age / 220.0).exp()
                        })
                        .unwrap_or(0.0);
                    (energy, seed)
                } else {
                    (0.0, 1.0)
                };
                let reduced_motion = guard.reduced_motion;
                let ripples = if reduced_motion { Vec::new() } else { std::mem::take(&mut guard.pending_ripples) };
                let wipes = if reduced_motion { Vec::new() } else { std::mem::take(&mut guard.pending_wipes) };
                let splats = if reduced_motion { Vec::new() } else { std::mem::take(&mut guard.pending_splats) };
                if reduced_motion {
                    guard.pending_ripples.clear();
                    guard.pending_wipes.clear();
                    guard.pending_splats.clear();
                }
                let art_ver = if use_demo { 0 } else { guard.artwork_version };
                let art_opt = if use_demo { None } else { guard.artwork.clone() };
                let beat = if reduced_motion { 0.0 } else { guard.ambient_level };
                let word_energy = if reduced_motion { 0.0 } else { word_energy };
                let preset = if reduced_motion && guard.background.is_dynamic_shader() {
                    if guard.auto_sync_colors {
                        BackgroundPreset::AlbumSync
                    } else {
                        BackgroundPreset::SolidDark
                    }
                } else {
                    guard.background
                };
                (
                    preset,
                    palette,
                    guard.pointer_norm,
                    guard.pointer_inside,
                    ripples,
                    wipes,
                    splats,
                    art_ver,
                    art_opt,
                    beat,
                    word_energy,
                    seed,
                )
            };
            if let Some(st) = gl_state.borrow_mut().as_mut() {
                tracing::trace!(target: "verselyr::render", "Background frame");
                st.render(
                    preset,
                    palette,
                    pointer_norm,
                    pointer_inside,
                    &ripples,
                    &wipes,
                    &splats,
                    art_opt.as_deref(),
                    art_ver,
                    beat,
                    word_energy,
                    seed,
                );
            }
            glib::Propagation::Stop
        });
    }

    {
        let gl_state = Rc::clone(&gl_state);
        gl_area.connect_unrealize(move |area| {
            area.make_current();
            if let Some(st) = gl_state.borrow_mut().take() {
                st.destroy();
            }
        });
    }

    gl_area
}

pub fn wave_colors_for_preset(preset: BackgroundPreset, palette: LyricPalette) -> [[f32; 3]; 4] {
    match preset {
        BackgroundPreset::AlbumSync
        | BackgroundPreset::PrismaticFlow
        | BackgroundPreset::StarfieldNebula
        | BackgroundPreset::SonoraPulse
        | BackgroundPreset::MetaballsAlbumSync => [
            darken(palette.secondary, 0.16),
            darken(palette.highlight, 0.34),
            darken(palette.secondary, 0.28),
            darken(palette.highlight, 0.56),
        ],
        BackgroundPreset::MidnightRose
        | BackgroundPreset::Metaballs
        | BackgroundPreset::RainGlass
        | BackgroundPreset::Ink
        | BackgroundPreset::Caustics => [
            norm_hex(0x090B14),
            norm_hex(0x2B124C),
            norm_hex(0x6D2E46),
            norm_hex(0xB8336A),
        ],
        BackgroundPreset::CyanWave => [
            norm_hex(0x061A2B),
            norm_hex(0x0EA5E9),
            norm_hex(0x38BDF8),
            norm_hex(0x1E3A8A),
        ],
        BackgroundPreset::Aurora => [
            norm_hex(0x04151F),
            norm_hex(0x0D4F6B),
            norm_hex(0x048A81),
            norm_hex(0x1B4332),
        ],
        BackgroundPreset::EdgeGlow => [
            norm_hex(0x030306),
            norm_hex(0x2E1C54),
            darken(palette.highlight, 0.55),
            norm_hex(0x05050A),
        ],
        BackgroundPreset::SolidDark | BackgroundPreset::AmbientLight => [
            norm_hex(0x0B0C10),
            norm_hex(0x0B0C10),
            norm_hex(0x0B0C10),
            norm_hex(0x0B0C10),
        ],
    }
}

fn norm_hex(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
    ]
}

fn norm_rgb(c: RgbColor) -> [f32; 3] {
    [
        c.r as f32 / 255.0,
        c.g as f32 / 255.0,
        c.b as f32 / 255.0,
    ]
}

fn darken(c: RgbColor, factor: f32) -> [f32; 3] {
    [
        (c.r as f32 / 255.0) * factor,
        (c.g as f32 / 255.0) * factor,
        (c.b as f32 / 255.0) * factor,
    ]
}

fn as_u8_slice<T>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice))
    }
}

unsafe fn set_f32(gl: &glow::Context, p: glow::Program, name: &str, v: f32) {
    if let Some(loc) = gl.get_uniform_location(p, name) {
        gl.uniform_1_f32(Some(&loc), v);
    }
}

unsafe fn set_vec2(gl: &glow::Context, p: glow::Program, name: &str, x: f32, y: f32) {
    if let Some(loc) = gl.get_uniform_location(p, name) {
        gl.uniform_2_f32(Some(&loc), x, y);
    }
}

unsafe fn set_vec3(gl: &glow::Context, p: glow::Program, name: &str, v: [f32; 3]) {
    if let Some(loc) = gl.get_uniform_location(p, name) {
        gl.uniform_3_f32(Some(&loc), v[0], v[1], v[2]);
    }
}

unsafe fn set_vec4(gl: &glow::Context, p: glow::Program, name: &str, v: [f32; 4]) {
    if let Some(loc) = gl.get_uniform_location(p, name) {
        gl.uniform_4_f32(Some(&loc), v[0], v[1], v[2], v[3]);
    }
}

unsafe fn set_mat4(gl: &glow::Context, p: glow::Program, name: &str, v: &[f32; 16]) {
    if let Some(loc) = gl.get_uniform_location(p, name) {
        gl.uniform_matrix_4_f32_slice(Some(&loc), false, v);
    }
}
