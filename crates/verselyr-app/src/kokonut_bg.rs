use std::f32::consts::TAU;

use glow::HasContext;
use verselyr_core::model::LyricPalette;
use verselyr_core::palette::ArtworkData;

use crate::styles::BackgroundPreset;

// ---------------------------------------------------------------------------
// 1. Kokonut UI Caustics Background (pool floor Voronoi light + water ripples)
// ---------------------------------------------------------------------------

const CAUSTICS_RIPPLES: usize = 12;

const QUAD_VERT: &str = r#"#version 330 core
in vec2 aPos;
out vec2 vUv;
void main() {
  vUv = aPos * 0.5 + 0.5;
  gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

const CAUSTICS_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform vec2 uRes;
uniform float uTime;
uniform vec4 uRipples[12];
uniform vec3 uWater;
uniform vec3 uLight;

const float TAU_C = 6.28318530718;

vec2 hash(vec2 p) {
  p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)));
  return fract(sin(p) * 43758.5453);
}

float caustic(vec2 p, float t) {
  vec2 q = p;
  p += 0.34 * vec2(sin(p.y * 1.3 + t * 0.9), cos(p.x * 1.1 - t * 0.7));
  p += 0.12 * vec2(sin(p.y * 3.1 - t), cos(p.x * 2.7 + t * 1.2));
  vec2 n = floor(p);
  vec2 f = fract(p);
  float f1 = 8.0;
  float f2 = 8.0;
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 g = vec2(float(i), float(j));
      vec2 o_pt = 0.5 + 0.42 * sin(t + TAU_C * hash(n + g));
      vec2 r = g + o_pt - f;
      float d = dot(r, r);
      if (d < f1) {
        f2 = f1;
        f1 = d;
      } else if (d < f2) {
        f2 = d;
      }
    }
  }
  float edge = sqrt(f2) - sqrt(f1);
  float line = pow(1.0 - smoothstep(0.0, 0.14, edge), 2.0);
  float halo = 1.0 - smoothstep(0.0, 0.32, edge);
  float glint = 0.6 + 0.4 * sin(q.x * 0.55 + t * 0.6) * cos(q.y * 0.45 - t * 0.5);
  return (line * 0.85 + halo * 0.18) * glint;
}

void main() {
  vec2 px = vec2(vUv.x, 1.0 - vUv.y) * uRes;
  vec2 bend = vec2(0.0);
  float focus = 0.0;
  for (int k = 0; k < 12; k++) {
    vec4 r = uRipples[k];
    float age = uTime - r.z;
    if (r.w <= 0.0 || age < 0.0 || age > 4.0) {
      continue;
    }
    vec2 d = px - r.xy;
    float dist = length(d);
    float x = dist - age * 240.0;
    float env = r.w * exp(-age * 0.8) * exp(-x * x / 2600.0) / (1.0 + dist * 0.002);
    bend += (d / max(dist, 1.0)) * sin(x * 0.085) * env * 26.0;
    focus += cos(x * 0.085) * env;
  }
  vec2 uv = (px + bend) / 150.0;
  float t = uTime * 0.5;
  float c = caustic(uv, t);
  c = max(c, caustic(uv * 1.9 + 7.3, t * 0.8 + 3.0) * 0.22);
  c = clamp(c * (1.0 + focus * 1.2) + focus * 0.4, 0.0, 1.0);
  vec3 col = mix(uWater, uLight, c * 0.88);
  o = vec4(col, 1.0);
}
"#;

// ---------------------------------------------------------------------------
// 2. Kokonut UI Rain Glass Background (droplets as refractive lenses + fog)
// ---------------------------------------------------------------------------

const RAIN_MAX_DROPS: usize = 105;
const RAIN_RUN_AT: f32 = 7.2;
const RAIN_FOG_BACK: f32 = 9.0;
const RAIN_WIPE_RADIUS: f32 = 28.0;
const WATER_W: i32 = 360;
const WATER_H: i32 = 220;
const CLEAR_W: i32 = 220;
const CLEAR_H: i32 = 140;

const RAIN_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uScene;
uniform sampler2D uWater;
uniform sampler2D uClear;
uniform vec4 uCover;
uniform vec2 uRes;
uniform vec3 uFog;
uniform float uFogAmount;

vec2 hash(vec2 p) {
  p = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)));
  return fract(sin(p) * 43758.5453);
}

float mist(vec2 px, out vec2 normal) {
  vec2 cell = floor(px / 7.0);
  if (hash(cell + 7.7).x > 0.55) {
    normal = vec2(0.0);
    return 0.0;
  }
  vec2 h = hash(cell);
  vec2 center = (cell + 0.2 + 0.6 * h) * 7.0;
  float r = 0.6 + 1.7 * pow(hash(cell + 3.1).x, 3.0);
  vec2 d = (px - center) / r;
  normal = d;
  return sqrt(max(0.0, 1.0 - dot(d, d)));
}

vec3 scene(vec2 uv, float lod) {
  vec2 mapped = vec2(uv.x, 1.0 - uv.y) * uCover.xy + uCover.zw;
  return textureLod(uScene, clamp(mapped, 0.002, 0.998), lod).rgb;
}

float shine(vec2 n, float thick) {
  vec3 l = normalize(vec3(-0.45, 0.55, 0.7));
  return pow(max(dot(normalize(vec3(n.x, -n.y, thick + 0.15)), l), 0.0), 36.0);
}

void main() {
  vec2 uv = vUv;
  vec4 w = texture(uWater, uv);
  vec2 n = w.rg * 2.0 - 1.0;
  float thick = w.b;
  float clear = texture(uClear, uv).r;

  vec3 soft = mix(scene(uv, 4.2), uFog, uFogAmount);
  vec3 glass = mix(soft, scene(uv, 0.5), clear);

  vec2 aspect = vec2(uRes.y / max(uRes.x, 1.0), 1.0);
  vec2 bent = uv + vec2(-n.x, n.y) * aspect * 0.075 * (0.5 + thick);
  vec3 drop = mix(scene(bent, 0.25), soft, 0.14);
  drop *= mix(0.82, 1.08, smoothstep(0.0, 0.6, thick));
  drop += shine(n, thick) * 0.58;
  float a = smoothstep(0.02, 0.18, thick);
  vec3 col = mix(glass, drop, a);

  vec2 mn;
  float m = mist(vec2(uv.x, 1.0 - uv.y) * uRes, mn) * (1.0 - clear);
  vec3 bead = mix(glass, scene(uv - mn * 0.004, 1.0), 0.5);
  bead = bead * mix(0.92, 1.06, m) + shine(mn, m) * 0.35;
  col = mix(col, bead, smoothstep(0.05, 0.4, m) * (1.0 - a) * 0.72);

  o = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

// ---------------------------------------------------------------------------
// 3. Kokonut UI Ink Background (2D Stable Fluids Navier-Stokes solver)
// ---------------------------------------------------------------------------

const INK_VERT: &str = r#"#version 330 core
in vec2 aPos;
out vec2 vUv;
out vec2 vL;
out vec2 vR;
out vec2 vT;
out vec2 vB;
uniform vec2 texel;
void main() {
  vUv = aPos * 0.5 + 0.5;
  vL = vUv - vec2(texel.x, 0.0);
  vR = vUv + vec2(texel.x, 0.0);
  vT = vUv + vec2(0.0, texel.y);
  vB = vUv - vec2(0.0, texel.y);
  gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

const INK_SPLAT_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTarget;
uniform float aspect;
uniform vec3 color;
uniform vec2 point;
uniform float radius;
void main() {
  vec2 p = vUv - point;
  p.x *= aspect;
  vec3 s = exp(-dot(p, p) / max(radius, 0.0001)) * color;
  o = vec4(texture(uTarget, vUv).xyz + s, 1.0);
}
"#;

const INK_ADVECT_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uVelocity;
uniform sampler2D uSource;
uniform vec2 simTexel;
uniform float dt;
uniform float fade;
void main() {
  vec2 coord = vUv - dt * texture(uVelocity, vUv).xy * simTexel;
  o = texture(uSource, coord) / (1.0 + fade * dt);
}
"#;

const INK_DIV_FRAG: &str = r#"#version 330 core
in vec2 vUv; in vec2 vL; in vec2 vR; in vec2 vT; in vec2 vB;
out vec4 o;
uniform sampler2D uVelocity;
void main() {
  float l = texture(uVelocity, vL).x;
  float r = texture(uVelocity, vR).x;
  float t = texture(uVelocity, vT).y;
  float b = texture(uVelocity, vB).y;
  vec2 c = texture(uVelocity, vUv).xy;
  if (vL.x < 0.0) { l = -c.x; }
  if (vR.x > 1.0) { r = -c.x; }
  if (vT.y > 1.0) { t = -c.y; }
  if (vB.y < 0.0) { b = -c.y; }
  o = vec4(0.5 * (r - l + t - b), 0.0, 0.0, 1.0);
}
"#;

const INK_CURL_FRAG: &str = r#"#version 330 core
in vec2 vUv; in vec2 vL; in vec2 vR; in vec2 vT; in vec2 vB;
out vec4 o;
uniform sampler2D uVelocity;
void main() {
  float l = texture(uVelocity, vL).y;
  float r = texture(uVelocity, vR).y;
  float t = texture(uVelocity, vT).x;
  float b = texture(uVelocity, vB).x;
  o = vec4(0.5 * (r - l - t + b), 0.0, 0.0, 1.0);
}
"#;

const INK_VORT_FRAG: &str = r#"#version 330 core
in vec2 vUv; in vec2 vL; in vec2 vR; in vec2 vT; in vec2 vB;
out vec4 o;
uniform sampler2D uVelocity;
uniform sampler2D uCurl;
uniform float curl;
uniform float dt;
void main() {
  float l = texture(uCurl, vL).x;
  float r = texture(uCurl, vR).x;
  float t = texture(uCurl, vT).x;
  float b = texture(uCurl, vB).x;
  float c = texture(uCurl, vUv).x;
  vec2 force = 0.5 * vec2(abs(t) - abs(b), abs(r) - abs(l));
  force /= length(force) + 0.0001;
  force *= curl * c;
  force.y *= -1.0;
  vec2 v = texture(uVelocity, vUv).xy + force * dt;
  o = vec4(clamp(v, -1000.0, 1000.0), 0.0, 1.0);
}
"#;

const INK_PRESSURE_FRAG: &str = r#"#version 330 core
in vec2 vUv; in vec2 vL; in vec2 vR; in vec2 vT; in vec2 vB;
out vec4 o;
uniform sampler2D uPressure;
uniform sampler2D uDivergence;
void main() {
  float l = texture(uPressure, vL).x;
  float r = texture(uPressure, vR).x;
  float t = texture(uPressure, vT).x;
  float b = texture(uPressure, vB).x;
  float d = texture(uDivergence, vUv).x;
  o = vec4((l + r + b + t - d) * 0.25, 0.0, 0.0, 1.0);
}
"#;

const INK_GRAD_FRAG: &str = r#"#version 330 core
in vec2 vUv; in vec2 vL; in vec2 vR; in vec2 vT; in vec2 vB;
out vec4 o;
uniform sampler2D uPressure;
uniform sampler2D uVelocity;
void main() {
  float l = texture(uPressure, vL).x;
  float r = texture(uPressure, vR).x;
  float t = texture(uPressure, vT).x;
  float b = texture(uPressure, vB).x;
  vec2 v = texture(uVelocity, vUv).xy - vec2(r - l, t - b);
  o = vec4(v, 0.0, 1.0);
}
"#;

const INK_SCALE_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uTarget;
uniform float value;
void main() {
  o = value * texture(uTarget, vUv);
}
"#;

const INK_GATHER_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uDye;
uniform sampler2D uMask;
uniform float rate;
void main() {
  vec4 d = texture(uDye, vUv);
  float m = texture(uMask, vUv).r;
  o = vec4(mix(d.r, m, rate), d.g, 0.0, 1.0);
}
"#;

const INK_DISPLAY_FRAG: &str = r#"#version 330 core
in vec2 vUv;
out vec4 o;
uniform sampler2D uDye;
uniform vec3 paper;
uniform vec3 ink;
uniform vec3 accent;
void main() {
  vec4 d = texture(uDye, vUv);
  float a = smoothstep(0.02, 0.85, d.r);
  float b = smoothstep(0.02, 0.85, d.g);
  vec3 c = mix(paper, ink, a * 0.72);
  c = mix(c, accent, b * 0.86);
  o = vec4(clamp(c, 0.0, 1.0), 1.0);
}
"#;

// ---------------------------------------------------------------------------
// Combined GPU State for Kokonut UI Backgrounds
// ---------------------------------------------------------------------------

struct Rng(u32);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) as f32) / 16_777_216.0
    }
}

#[derive(Clone, Copy)]
struct RainDrop {
    x: f32,
    y: f32,
    r: f32,
    vy: f32,
    drift: f32,
    trail: f32,
}

struct DoubleFbo {
    read: (glow::Texture, glow::Framebuffer),
    write: (glow::Texture, glow::Framebuffer),
    w: i32,
    h: i32,
}

impl DoubleFbo {
    fn swap(&mut self) {
        std::mem::swap(&mut self.read, &mut self.write);
    }
}

pub struct KokonutBgEngine {
    quad_vao: glow::VertexArray,
    quad_vbo: glow::Buffer,

    // Caustics
    caustics_prog: glow::Program,
    ripples: [[f32; 4]; CAUSTICS_RIPPLES],
    ripple_cursor: usize,
    caustic_time: f32,
    next_ambient_ripple: f32,

    // Rain Glass
    rain_prog: glow::Program,
    rain_scene_tex: glow::Texture,
    rain_water_tex: glow::Texture,
    rain_clear_tex: glow::Texture,
    rain_sprite: Vec<[u8; 4]>,
    rain_drops: Vec<RainDrop>,
    rain_water_buf: Vec<u8>,
    rain_clear_buf: Vec<f32>,
    rain_spawn: f32,
    rain_fog_clock: f32,
    rain_last_art_ver: u64,
    rain_scene_aspect: f32,

    // Ink Fluid
    ink_splat: glow::Program,
    ink_advect: glow::Program,
    ink_div: glow::Program,
    ink_curl: glow::Program,
    ink_vort: glow::Program,
    ink_pressure: glow::Program,
    ink_grad: glow::Program,
    ink_scale: glow::Program,
    ink_gather: glow::Program,
    ink_display: glow::Program,
    ink_vel: DoubleFbo,
    ink_dye: DoubleFbo,
    ink_press: DoubleFbo,
    ink_div_target: (glow::Texture, glow::Framebuffer),
    ink_curl_target: (glow::Texture, glow::Framebuffer),
    ink_mask_tex: glow::Texture,
    ink_seeded: bool,
    ink_ambient_clock: f32,
    ink_idle_secs: f32,

    rng: Rng,
}

impl KokonutBgEngine {
    pub unsafe fn new<F>(gl: &glow::Context, link: F) -> Result<Self, String>
    where
        F: Fn(&glow::Context, &str, &str) -> Result<glow::Program, String>,
    {
        let quad_vao = gl.create_vertex_array()?;
        let quad_vbo = gl.create_buffer()?;
        let quad: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        gl.bind_vertex_array(Some(quad_vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(quad_vbo));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, as_u8(&quad), glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
        gl.bind_vertex_array(None);

        let caustics_prog = link(gl, QUAD_VERT, CAUSTICS_FRAG)?;
        let rain_prog = link(gl, QUAD_VERT, RAIN_FRAG)?;

        // Build 64x64 droplet normal+thickness sprite once
        let mut rain_sprite = vec![[128u8, 128, 0, 0]; 64 * 64];
        for y in 0..64 {
            for x in 0..64 {
                let dx = ((x as f32 + 0.5) / 64.0) * 2.0 - 1.0;
                let dy = ((y as f32 + 0.5) / 64.0) * 2.0 - 1.0;
                let d = (dx * dx + dy * dy).sqrt();
                let edge = ((1.0 - d) / 0.12).clamp(0.0, 1.0);
                let thick = (1.0 - d * d).max(0.0).sqrt();
                rain_sprite[y * 64 + x] = [
                    (128.0 + dx * 127.0).clamp(0.0, 255.0) as u8,
                    (128.0 + dy * 127.0).clamp(0.0, 255.0) as u8,
                    (thick * 255.0).clamp(0.0, 255.0) as u8,
                    (edge * 255.0).clamp(0.0, 255.0) as u8,
                ];
            }
        }

        let rain_scene_tex = create_rgba_tex(gl, 512, 512, true);
        let rain_water_tex = create_rgba_tex(gl, WATER_W, WATER_H, false);
        let rain_clear_tex = create_r8_tex(gl, CLEAR_W, CLEAR_H);

        let mut rng = Rng(0xA519_5EED);
        let mut rain_drops = Vec::with_capacity(RAIN_MAX_DROPS);
        for _ in 0..46 {
            rain_drops.push(RainDrop {
                x: rng.next_f32() * WATER_W as f32,
                y: rng.next_f32() * WATER_H as f32 * 0.95,
                r: 2.4 + rng.next_f32().powi(2) * (RAIN_RUN_AT - 2.9),
                vy: 0.0,
                drift: (rng.next_f32() - 0.5) * 0.6,
                trail: 0.0,
            });
        }

        // Ink Fluid Programs
        let ink_splat = link(gl, INK_VERT, INK_SPLAT_FRAG)?;
        let ink_advect = link(gl, INK_VERT, INK_ADVECT_FRAG)?;
        let ink_div = link(gl, INK_VERT, INK_DIV_FRAG)?;
        let ink_curl = link(gl, INK_VERT, INK_CURL_FRAG)?;
        let ink_vort = link(gl, INK_VERT, INK_VORT_FRAG)?;
        let ink_pressure = link(gl, INK_VERT, INK_PRESSURE_FRAG)?;
        let ink_grad = link(gl, INK_VERT, INK_GRAD_FRAG)?;
        let ink_scale = link(gl, INK_VERT, INK_SCALE_FRAG)?;
        let ink_gather = link(gl, INK_VERT, INK_GATHER_FRAG)?;
        let ink_display = link(gl, INK_VERT, INK_DISPLAY_FRAG)?;

        let sim_w = 192;
        let sim_h = 128;
        let dye_w = 512;
        let dye_h = 340;
        let ink_vel = create_double_fbo(gl, sim_w, sim_h, glow::RG16F, glow::RG);
        let ink_press = create_double_fbo(gl, sim_w, sim_h, glow::R16F, glow::RED);
        let ink_div_target = create_fbo_target(gl, sim_w, sim_h, glow::R16F, glow::RED);
        let ink_curl_target = create_fbo_target(gl, sim_w, sim_h, glow::R16F, glow::RED);
        let ink_dye = create_double_fbo(gl, dye_w, dye_h, glow::RGBA16F, glow::RGBA);
        let ink_mask_tex = create_ink_ambient_mask(gl);

        let mut engine = Self {
            quad_vao,
            quad_vbo,
            caustics_prog,
            ripples: [[0.0; 4]; CAUSTICS_RIPPLES],
            ripple_cursor: 0,
            caustic_time: 0.0,
            next_ambient_ripple: 0.4,
            rain_prog,
            rain_scene_tex,
            rain_water_tex,
            rain_clear_tex,
            rain_sprite,
            rain_drops,
            rain_water_buf: vec![0u8; (WATER_W * WATER_H * 4) as usize],
            rain_clear_buf: vec![0.0f32; (CLEAR_W * CLEAR_H) as usize],
            rain_spawn: 0.0,
            rain_fog_clock: 0.0,
            rain_last_art_ver: u64::MAX,
            rain_scene_aspect: 1.0,
            ink_splat,
            ink_advect,
            ink_div,
            ink_curl,
            ink_vort,
            ink_pressure,
            ink_grad,
            ink_scale,
            ink_gather,
            ink_display,
            ink_vel,
            ink_dye,
            ink_press,
            ink_div_target,
            ink_curl_target,
            ink_mask_tex,
            ink_seeded: false,
            ink_ambient_clock: 0.0,
            ink_idle_secs: 0.0,
            rng,
        };
        engine.upload_default_rain_scene(gl);
        Ok(engine)
    }

    pub unsafe fn render(
        &mut self,
        gl: &glow::Context,
        preset: BackgroundPreset,
        palette: LyricPalette,
        width: i32,
        height: i32,
        dt_secs: f32,
        ripples: &[[f32; 3]],
        wipes: &[[f32; 4]],
        splats: &[[f32; 5]],
        artwork: Option<&ArtworkData>,
        artwork_version: u64,
    ) {
        self.caustic_time += dt_secs;
        match preset {
            BackgroundPreset::Caustics => {
                self.render_caustics(gl, palette, width, height, ripples);
            }
            BackgroundPreset::RainGlass => {
                self.render_rain_glass(
                    gl,
                    palette,
                    width,
                    height,
                    dt_secs,
                    wipes,
                    artwork,
                    artwork_version,
                );
            }
            BackgroundPreset::Ink => {
                let gtk_fbo_id = gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING);
                let gtk_fbo = if gtk_fbo_id > 0 {
                    std::num::NonZeroU32::new(gtk_fbo_id as u32).map(glow::NativeFramebuffer)
                } else {
                    None
                };
                self.render_ink(gl, palette, width, height, dt_secs, splats);
                self.blit_ink_display(gl, palette, width, height, gtk_fbo);
            }
            _ => {}
        }
    }

    unsafe fn render_caustics(
        &mut self,
        gl: &glow::Context,
        palette: LyricPalette,
        width: i32,
        height: i32,
        new_ripples: &[[f32; 3]],
    ) {
        for r in new_ripples {
            self.ripples[self.ripple_cursor] = [
                r[0] * width as f32,
                r[1] * height as f32,
                self.caustic_time,
                r[2],
            ];
            self.ripple_cursor = (self.ripple_cursor + 1) % CAUSTICS_RIPPLES;
        }
        if self.caustic_time >= self.next_ambient_ripple {
            self.next_ambient_ripple = self.caustic_time + 2.4 + self.rng.next_f32() * 1.8;
            self.ripples[self.ripple_cursor] = [
                (0.2 + self.rng.next_f32() * 0.6) * width as f32,
                (0.2 + self.rng.next_f32() * 0.6) * height as f32,
                self.caustic_time,
                1.05,
            ];
            self.ripple_cursor = (self.ripple_cursor + 1) % CAUSTICS_RIPPLES;
        }

        // Pool dark mode floor tinted softly toward song accent while keeping high contrast
        let water = [
            0.015 + (palette.secondary.r as f32 / 255.0) * 0.04,
            0.095 + (palette.secondary.g as f32 / 255.0) * 0.05,
            0.105 + (palette.secondary.b as f32 / 255.0) * 0.06,
        ];
        let light = [
            0.16 + (palette.highlight.r as f32 / 255.0) * 0.14,
            0.50 + (palette.highlight.g as f32 / 255.0) * 0.18,
            0.48 + (palette.highlight.b as f32 / 255.0) * 0.22,
        ];

        gl.viewport(0, 0, width, height);
        gl.use_program(Some(self.caustics_prog));
        if let Some(l) = gl.get_uniform_location(self.caustics_prog, "uRes") {
            gl.uniform_2_f32(Some(&l), width as f32, height as f32);
        }
        if let Some(l) = gl.get_uniform_location(self.caustics_prog, "uTime") {
            gl.uniform_1_f32(Some(&l), self.caustic_time);
        }
        if let Some(l) = gl.get_uniform_location(self.caustics_prog, "uWater") {
            gl.uniform_3_f32(Some(&l), water[0], water[1], water[2]);
        }
        if let Some(l) = gl.get_uniform_location(self.caustics_prog, "uLight") {
            gl.uniform_3_f32(Some(&l), light[0], light[1], light[2]);
        }
        if let Some(l) = gl.get_uniform_location(self.caustics_prog, "uRipples") {
            let mut flat = [0.0f32; CAUSTICS_RIPPLES * 4];
            for (i, r) in self.ripples.iter().enumerate() {
                let base = i * 4;
                flat[base..base + 4].copy_from_slice(r);
            }
            gl.uniform_4_f32_slice(Some(&l), &flat);
        }
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
    }

    unsafe fn upload_default_rain_scene(&mut self, gl: &glow::Context) {
        self.rain_scene_aspect = 1.0;
        let sz = 512usize;
        let mut rgba = vec![0u8; sz * sz * 4];
        for y in 0..sz {
            let fy = y as f32 / (sz - 1) as f32;
            for x in 0..sz {
                let fx = x as f32 / (sz - 1) as f32;
                // Crisp multi-layer twilight bokeh window scene
                let d1 = ((fx - 0.28).powi(2) + (fy - 0.34).powi(2)).sqrt();
                let d2 = ((fx - 0.72).powi(2) + (fy - 0.60).powi(2)).sqrt();
                let d3 = ((fx - 0.50).powi(2) + (fy - 0.24).powi(2)).sqrt();
                let b1 = (1.0 - d1 * 2.4).max(0.0).powi(2);
                let b2 = (1.0 - d2 * 2.1).max(0.0).powi(2);
                let b3 = (1.0 - d3 * 2.8).max(0.0).powi(2);
                let r = (16.0 + 28.0 * (1.0 - fy) + b1 * 135.0 + b2 * 40.0 + b3 * 95.0).clamp(0.0, 255.0) as u8;
                let g = (22.0 + 34.0 * (1.0 - fy) + b1 * 72.0 + b2 * 112.0 + b3 * 64.0).clamp(0.0, 255.0) as u8;
                let b = (40.0 + 52.0 * (1.0 - fy) + b1 * 104.0 + b2 * 165.0 + b3 * 128.0).clamp(0.0, 255.0) as u8;
                let idx = (y * sz + x) * 4;
                rgba[idx] = r;
                rgba[idx + 1] = g;
                rgba[idx + 2] = b;
                rgba[idx + 3] = 255;
            }
        }
        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.rain_scene_tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA as i32,
            sz as i32,
            sz as i32,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&rgba)),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn render_rain_glass(
        &mut self,
        gl: &glow::Context,
        palette: LyricPalette,
        width: i32,
        height: i32,
        dt_secs: f32,
        wipes: &[[f32; 4]],
        artwork: Option<&ArtworkData>,
        artwork_version: u64,
    ) {
        if artwork_version != self.rain_last_art_ver {
            self.rain_last_art_ver = artwork_version;
            if let Some(art) = artwork {
                self.rain_scene_aspect = (art.width as f32 / art.height.max(1) as f32).max(0.1);
                gl.active_texture(glow::TEXTURE0);
                gl.bind_texture(glow::TEXTURE_2D, Some(self.rain_scene_tex));
                gl.tex_image_2d(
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
                gl.generate_mipmap(glow::TEXTURE_2D);
            } else {
                self.upload_default_rain_scene(gl);
            }
        }

        // Step raindrops
        let dt = dt_secs.min(0.05);
        self.rain_spawn += dt * 16.0;
        while self.rain_spawn > 1.0 {
            self.rain_spawn -= 1.0;
            if self.rain_drops.len() < RAIN_MAX_DROPS {
                self.rain_drops.push(RainDrop {
                    x: self.rng.next_f32() * WATER_W as f32,
                    y: self.rng.next_f32() * WATER_H as f32 * 0.95,
                    r: 2.1 + self.rng.next_f32().powi(2) * 5.2,
                    vy: 0.0,
                    drift: (self.rng.next_f32() - 0.5) * 0.6,
                    trail: 0.0,
                });
            } else if !self.rain_drops.is_empty() {
                let idx = (self.rng.next_f32() * self.rain_drops.len() as f32) as usize
                    % self.rain_drops.len();
                self.rain_drops[idx].r = (self.rain_drops[idx].r + 1.0).min(11.5);
            }
        }

        // Apply pointer fog wipes
        for w in wipes {
            let x0 = w[0] * WATER_W as f32;
            let y0 = w[1] * WATER_H as f32;
            let x1 = w[2] * WATER_W as f32;
            let y1 = w[3] * WATER_H as f32;
            let steps = ((x1 - x0).hypot(y1 - y0) / 4.0).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let f = s as f32 / steps as f32;
                let wx = x0 + (x1 - x0) * f;
                let wy = y0 + (y1 - y0) * f;
                self.wipe_circle(wx, wy, RAIN_WIPE_RADIUS);
                for d in &mut self.rain_drops {
                    if (d.x - wx).hypot(d.y - wy) < RAIN_WIPE_RADIUS * 0.85 {
                        d.r = 0.0;
                    }
                }
            }
        }

        // Advance drops and wipe running trails
        let mut fresh: Vec<RainDrop> = Vec::new();
        let n = self.rain_drops.len();
        for i in 0..n {
            if self.rain_drops[i].r < RAIN_RUN_AT {
                continue;
            }
            let r = self.rain_drops[i].r;
            let pull = 85.0 + r * 14.0;
            let stutter = if self.rng.next_f32() < 0.06 { 0.4 } else { 3.0 };
            self.rain_drops[i].vy += (pull - self.rain_drops[i].vy) * (dt * stutter).min(1.0);
            let dy = self.rain_drops[i].vy * dt;
            let jitter = (self.rng.next_f32() - 0.5) * 0.35;
            self.rain_drops[i].y += dy;
            self.rain_drops[i].x += self.rain_drops[i].drift * dy * 0.25 + jitter;
            self.rain_drops[i].trail += dy;

            let dx = self.rain_drops[i].x;
            let cy = self.rain_drops[i].y;
            self.wipe_circle(dx, cy, r * 0.72);

            if self.rain_drops[i].trail > r * 2.8 {
                self.rain_drops[i].trail = -self.rng.next_f32() * r * 3.5;
                self.rain_drops[i].r *= 0.985;
                fresh.push(RainDrop {
                    x: dx + (self.rng.next_f32() - 0.5) * 1.5,
                    y: cy - r * 1.1,
                    r: r * (0.14 + self.rng.next_f32() * 0.14),
                    vy: 0.0,
                    drift: 0.0,
                    trail: 0.0,
                });
            }

            // Swallow smaller drops in path
            for j in 0..n {
                if i == j || self.rain_drops[j].r <= 0.0 {
                    continue;
                }
                let reach = (self.rain_drops[i].r + self.rain_drops[j].r) * 0.8;
                let odx = self.rain_drops[j].x - self.rain_drops[i].x;
                let ody = self.rain_drops[j].y - self.rain_drops[i].y;
                if odx.abs() < reach && ody.abs() < reach && odx.hypot(ody) < reach {
                    self.rain_drops[i].r = (self.rain_drops[i]
                        .r
                        .hypot(self.rain_drops[j].r * 0.9))
                    .min(12.5);
                    self.rain_drops[j].r = 0.0;
                }
            }

            if self.rain_drops[i].y - self.rain_drops[i].r > WATER_H as f32 {
                self.rain_drops[i].r = 0.0;
            }
        }
        self.rain_drops.retain(|d| d.r > 0.6);
        self.rain_drops.extend(fresh);

        // Fog back over time
        self.rain_fog_clock += dt;
        if self.rain_fog_clock > 0.12 {
            let decay = (1.0 - (self.rain_fog_clock / RAIN_FOG_BACK) * 1.4).max(0.0);
            for v in &mut self.rain_clear_buf {
                *v *= decay;
            }
            self.rain_fog_clock = 0.0;
        }

        // Rasterize drops into RGBA normal/thickness map
        for px in self.rain_water_buf.chunks_exact_mut(4) {
            px[0] = 128;
            px[1] = 128;
            px[2] = 0;
            px[3] = 255;
        }
        for d in &self.rain_drops {
            let rx = d.r;
            let ry = d.r * if d.vy > 15.0 { 1.28 } else { 1.0 };
            let x0 = ((d.x - rx).floor() as i32).max(0);
            let x1 = ((d.x + rx).ceil() as i32).min(WATER_W - 1);
            let y0 = ((d.y - ry).floor() as i32).max(0);
            let y1 = ((d.y + ry).ceil() as i32).min(WATER_H - 1);
            for py in y0..=y1 {
                let sy = (((py as f32 - (d.y - ry)) / (2.0 * ry)) * 63.0).clamp(0.0, 63.0) as usize;
                // Flip Y row so top-to-bottom drop gravity matches GL bottom-up UV and wipe_circle
                let gl_py = WATER_H - 1 - py;
                for px in x0..=x1 {
                    let sx = (((px as f32 - (d.x - rx)) / (2.0 * rx)) * 63.0).clamp(0.0, 63.0) as usize;
                    let mut sp = self.rain_sprite[sy * 64 + sx];
                    if sp[3] == 0 {
                        continue;
                    }
                    sp[1] = 255 - sp[1];
                    let a = sp[3] as f32 / 255.0;
                    let idx = ((gl_py * WATER_W + px) * 4) as usize;
                    for c in 0..3 {
                        let cur = self.rain_water_buf[idx + c] as f32;
                        self.rain_water_buf[idx + c] = (cur * (1.0 - a) + sp[c] as f32 * a) as u8;
                    }
                }
            }
        }

        let clear_bytes: Vec<u8> = self
            .rain_clear_buf
            .iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
            .collect();

        gl.active_texture(glow::TEXTURE0);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.rain_scene_tex));

        gl.active_texture(glow::TEXTURE1);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.rain_water_tex));
        gl.tex_sub_image_2d(
            glow::TEXTURE_2D,
            0,
            0,
            0,
            WATER_W,
            WATER_H,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&self.rain_water_buf)),
        );

        gl.active_texture(glow::TEXTURE2);
        gl.bind_texture(glow::TEXTURE_2D, Some(self.rain_clear_tex));
        gl.tex_sub_image_2d(
            glow::TEXTURE_2D,
            0,
            0,
            0,
            CLEAR_W,
            CLEAR_H,
            glow::RED,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&clear_bytes)),
        );

        // Dark charcoal fog matching #14181b with subtle secondary hue
        let fog = [
            0.055 + (palette.secondary.r as f32 / 255.0) * 0.03,
            0.068 + (palette.secondary.g as f32 / 255.0) * 0.03,
            0.082 + (palette.secondary.b as f32 / 255.0) * 0.035,
        ];

        gl.viewport(0, 0, width, height);
        gl.use_program(Some(self.rain_prog));
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uScene") {
            gl.uniform_1_i32(Some(&l), 0);
        }
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uWater") {
            gl.uniform_1_i32(Some(&l), 1);
        }
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uClear") {
            gl.uniform_1_i32(Some(&l), 2);
        }
        let pane_aspect = width as f32 / height.max(1) as f32;
        let ratio = pane_aspect / self.rain_scene_aspect.max(0.1);
        let sx = if ratio > 1.0 { 1.0 } else { ratio };
        let sy = if ratio > 1.0 { 1.0 / ratio } else { 1.0 };
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uCover") {
            gl.uniform_4_f32(Some(&l), sx, sy, 0.5 - sx * 0.5, 0.5 - sy * 0.5);
        }
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uRes") {
            gl.uniform_2_f32(Some(&l), width as f32, height as f32);
        }
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uFog") {
            gl.uniform_3_f32(Some(&l), fog[0], fog[1], fog[2]);
        }
        if let Some(l) = gl.get_uniform_location(self.rain_prog, "uFogAmount") {
            gl.uniform_1_f32(Some(&l), 0.62);
        }
        gl.bind_vertex_array(Some(self.quad_vao));
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
    }

    fn wipe_circle(&mut self, wx: f32, wy: f32, radius_water: f32) {
        let sx = wx * (CLEAR_W as f32 / WATER_W as f32);
        let sy = (1.0 - wy / WATER_H as f32) * CLEAR_H as f32;
        let r = radius_water * (CLEAR_W as f32 / WATER_W as f32);
        let x0 = ((sx - r).floor() as i32).max(0);
        let x1 = ((sx + r).ceil() as i32).min(CLEAR_W - 1);
        let y0 = ((sy - r).floor() as i32).max(0);
        let y1 = ((sy + r).ceil() as i32).min(CLEAR_H - 1);
        for py in y0..=y1 {
            for px in x0..=x1 {
                let d = ((px as f32 - sx).powi(2) + (py as f32 - sy).powi(2)).sqrt() / r.max(0.5);
                if d < 1.0 {
                    let v = (1.0 - d * d).clamp(0.0, 1.0);
                    let idx = (py * CLEAR_W + px) as usize;
                    if v > self.rain_clear_buf[idx] {
                        self.rain_clear_buf[idx] = v;
                    }
                }
            }
        }
    }

    unsafe fn render_ink(
        &mut self,
        gl: &glow::Context,
        palette: LyricPalette,
        width: i32,
        height: i32,
        dt_secs: f32,
        splats: &[[f32; 5]],
    ) {
        let aspect = (width as f32 / height.max(1) as f32).max(0.1);
        if !self.ink_seeded {
            self.ink_seeded = true;
            for i in 0..9 {
                let x = 0.18 + (0.64 * (i as f32 + 0.3)) / 9.0;
                let y = 0.36 + (self.rng.next_f32() - 0.5) * 0.24;
                let vx = (self.rng.next_f32() - 0.5) * 320.0;
                let vy = (self.rng.next_f32() - 0.5) * 320.0;
                self.ink_splat_pass(gl, aspect, x, y, vx, vy, [0.45, 0.22], 0.004);
            }
        }

        if splats.is_empty() {
            self.ink_idle_secs += dt_secs;
        } else {
            self.ink_idle_secs = 0.0;
        }
        for s in splats {
            let color = if s[4] > 0.5 { [0.0, 0.9] } else { [0.35, 0.18] };
            let rad = if s[4] > 0.5 { 0.0035 } else { 0.0018 };
            self.ink_splat_pass(gl, aspect, s[0], s[1], s[2], s[3], color, rad);
        }

        self.ink_ambient_clock += dt_secs;
        if self.ink_ambient_clock > 1.8 {
            self.ink_ambient_clock = 0.0;
            let x = 0.25 + self.rng.next_f32() * 0.5;
            let y = 0.28 + self.rng.next_f32() * 0.44;
            let ang = self.rng.next_f32() * TAU;
            let speed = 180.0;
            self.ink_splat_pass(
                gl,
                aspect,
                x,
                y,
                ang.cos() * speed,
                ang.sin() * speed,
                [0.24, 0.35],
                0.003,
            );
        }

        let dt = dt_secs.min(1.0 / 30.0);
        let sim_texel = [1.0 / self.ink_vel.w as f32, 1.0 / self.ink_vel.h as f32];
        let dye_texel = [1.0 / self.ink_dye.w as f32, 1.0 / self.ink_dye.h as f32];

        gl.bind_vertex_array(Some(self.quad_vao));

        // Curl
        self.run_prog(gl, self.ink_curl, sim_texel);
        self.bind_tex(gl, self.ink_curl, "uVelocity", self.ink_vel.read.0, 0);
        self.blit_fbo(gl, Some(self.ink_curl_target.1), self.ink_vel.w, self.ink_vel.h);

        // Vorticity
        self.run_prog(gl, self.ink_vort, sim_texel);
        self.bind_tex(gl, self.ink_vort, "uVelocity", self.ink_vel.read.0, 0);
        self.bind_tex(gl, self.ink_vort, "uCurl", self.ink_curl_target.0, 1);
        set_u1f(gl, self.ink_vort, "curl", 22.0);
        set_u1f(gl, self.ink_vort, "dt", dt);
        self.blit_fbo(gl, Some(self.ink_vel.write.1), self.ink_vel.w, self.ink_vel.h);
        self.ink_vel.swap();

        // Divergence
        self.run_prog(gl, self.ink_div, sim_texel);
        self.bind_tex(gl, self.ink_div, "uVelocity", self.ink_vel.read.0, 0);
        self.blit_fbo(gl, Some(self.ink_div_target.1), self.ink_vel.w, self.ink_vel.h);

        // Scale pressure
        self.run_prog(gl, self.ink_scale, sim_texel);
        self.bind_tex(gl, self.ink_scale, "uTarget", self.ink_press.read.0, 0);
        set_u1f(gl, self.ink_scale, "value", 0.8);
        self.blit_fbo(gl, Some(self.ink_press.write.1), self.ink_press.w, self.ink_press.h);
        self.ink_press.swap();

        // Jacobi pressure
        for _ in 0..16 {
            self.run_prog(gl, self.ink_pressure, sim_texel);
            self.bind_tex(gl, self.ink_pressure, "uPressure", self.ink_press.read.0, 0);
            self.bind_tex(gl, self.ink_pressure, "uDivergence", self.ink_div_target.0, 1);
            self.blit_fbo(gl, Some(self.ink_press.write.1), self.ink_press.w, self.ink_press.h);
            self.ink_press.swap();
        }

        // Gradient subtract
        self.run_prog(gl, self.ink_grad, sim_texel);
        self.bind_tex(gl, self.ink_grad, "uPressure", self.ink_press.read.0, 0);
        self.bind_tex(gl, self.ink_grad, "uVelocity", self.ink_vel.read.0, 1);
        self.blit_fbo(gl, Some(self.ink_vel.write.1), self.ink_vel.w, self.ink_vel.h);
        self.ink_vel.swap();

        // Advect velocity
        self.run_prog(gl, self.ink_advect, sim_texel);
        self.bind_tex(gl, self.ink_advect, "uVelocity", self.ink_vel.read.0, 0);
        self.bind_tex(gl, self.ink_advect, "uSource", self.ink_vel.read.0, 1);
        set_u2f(gl, self.ink_advect, "simTexel", sim_texel[0], sim_texel[1]);
        set_u1f(gl, self.ink_advect, "dt", dt);
        set_u1f(gl, self.ink_advect, "fade", 1.15);
        self.blit_fbo(gl, Some(self.ink_vel.write.1), self.ink_vel.w, self.ink_vel.h);
        self.ink_vel.swap();

        // Advect dye
        self.run_prog(gl, self.ink_advect, dye_texel);
        self.bind_tex(gl, self.ink_advect, "uVelocity", self.ink_vel.read.0, 0);
        self.bind_tex(gl, self.ink_advect, "uSource", self.ink_dye.read.0, 1);
        set_u2f(gl, self.ink_advect, "simTexel", sim_texel[0], sim_texel[1]);
        set_u1f(gl, self.ink_advect, "dt", dt);
        set_u1f(gl, self.ink_advect, "fade", 0.34);
        self.blit_fbo(gl, Some(self.ink_dye.write.1), self.ink_dye.w, self.ink_dye.h);
        self.ink_dye.swap();

        // Gentle gather toward soft ink halo only when idle > 1.2s (matching ink.md GATHER_AFTER)
        if self.ink_idle_secs > 1.2 {
            let gather = ((self.ink_idle_secs - 1.2) / 1.5).min(1.0) * 0.032;
            self.run_prog(gl, self.ink_gather, dye_texel);
            self.bind_tex(gl, self.ink_gather, "uDye", self.ink_dye.read.0, 0);
            self.bind_tex(gl, self.ink_gather, "uMask", self.ink_mask_tex, 1);
            set_u1f(gl, self.ink_gather, "rate", gather);
            self.blit_fbo(gl, Some(self.ink_dye.write.1), self.ink_dye.w, self.ink_dye.h);
            self.ink_dye.swap();
        }

        // Display to GTK GLArea default FBO (note: query current bound framebuffer if needed,
        // wait: GTK4 binds its own FBO before `connect_render`!! Store current DRAW_FRAMEBUFFER_BINDING first!).
        // Handled cleanly in `gradient_wave.rs` by saving/restoring `GL_DRAW_FRAMEBUFFER_BINDING`!
        let _ = (palette, width, height);
        gl.bind_vertex_array(None);
    }

    pub unsafe fn blit_ink_display(
        &self,
        gl: &glow::Context,
        palette: LyricPalette,
        width: i32,
        height: i32,
        target_fbo: Option<glow::Framebuffer>,
    ) {
        let dye_texel = [1.0 / self.ink_dye.w as f32, 1.0 / self.ink_dye.h as f32];
        let paper = [0.032, 0.036, 0.052];
        let ink = [
            (palette.secondary.r as f32 / 255.0) * 0.42,
            (palette.secondary.g as f32 / 255.0) * 0.44,
            (palette.secondary.b as f32 / 255.0) * 0.50,
        ];
        let accent = [
            (palette.highlight.r as f32 / 255.0) * 0.65,
            (palette.highlight.g as f32 / 255.0) * 0.65,
            (palette.highlight.b as f32 / 255.0) * 0.65,
        ];

        gl.bind_vertex_array(Some(self.quad_vao));
        self.run_prog(gl, self.ink_display, dye_texel);
        self.bind_tex(gl, self.ink_display, "uDye", self.ink_dye.read.0, 0);
        if let Some(l) = gl.get_uniform_location(self.ink_display, "paper") {
            gl.uniform_3_f32(Some(&l), paper[0], paper[1], paper[2]);
        }
        if let Some(l) = gl.get_uniform_location(self.ink_display, "ink") {
            gl.uniform_3_f32(Some(&l), ink[0], ink[1], ink[2]);
        }
        if let Some(l) = gl.get_uniform_location(self.ink_display, "accent") {
            gl.uniform_3_f32(Some(&l), accent[0], accent[1], accent[2]);
        }
        self.blit_fbo(gl, target_fbo, width, height);
        gl.bind_vertex_array(None);
    }

    unsafe fn ink_splat_pass(
        &mut self,
        gl: &glow::Context,
        aspect: f32,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        ink: [f32; 2],
        radius: f32,
    ) {
        let r = radius * if aspect > 1.0 { aspect } else { 1.0 };
        let vel_texel = [1.0 / self.ink_vel.w as f32, 1.0 / self.ink_vel.h as f32];
        gl.bind_vertex_array(Some(self.quad_vao));

        self.run_prog(gl, self.ink_splat, vel_texel);
        self.bind_tex(gl, self.ink_splat, "uTarget", self.ink_vel.read.0, 0);
        set_u1f(gl, self.ink_splat, "aspect", aspect);
        set_u2f(gl, self.ink_splat, "point", x, y);
        if let Some(l) = gl.get_uniform_location(self.ink_splat, "color") {
            gl.uniform_3_f32(Some(&l), vx, vy, 0.0);
        }
        set_u1f(gl, self.ink_splat, "radius", r);
        self.blit_fbo(gl, Some(self.ink_vel.write.1), self.ink_vel.w, self.ink_vel.h);
        self.ink_vel.swap();

        if ink[0] > 0.0 || ink[1] > 0.0 {
            let dye_texel = [1.0 / self.ink_dye.w as f32, 1.0 / self.ink_dye.h as f32];
            self.run_prog(gl, self.ink_splat, dye_texel);
            self.bind_tex(gl, self.ink_splat, "uTarget", self.ink_dye.read.0, 0);
            set_u1f(gl, self.ink_splat, "aspect", aspect);
            set_u2f(gl, self.ink_splat, "point", x, y);
            if let Some(l) = gl.get_uniform_location(self.ink_splat, "color") {
                gl.uniform_3_f32(Some(&l), ink[0], ink[1], 0.0);
            }
            set_u1f(gl, self.ink_splat, "radius", r);
            self.blit_fbo(gl, Some(self.ink_dye.write.1), self.ink_dye.w, self.ink_dye.h);
            self.ink_dye.swap();
        }
    }

    unsafe fn run_prog(&self, gl: &glow::Context, prog: glow::Program, texel: [f32; 2]) {
        gl.use_program(Some(prog));
        set_u2f(gl, prog, "texel", texel[0], texel[1]);
    }

    unsafe fn bind_tex(
        &self,
        gl: &glow::Context,
        prog: glow::Program,
        name: &str,
        tex: glow::Texture,
        unit: u32,
    ) {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        if let Some(l) = gl.get_uniform_location(prog, name) {
            gl.uniform_1_i32(Some(&l), unit as i32);
        }
    }

    unsafe fn blit_fbo(
        &self,
        gl: &glow::Context,
        fbo: Option<glow::Framebuffer>,
        w: i32,
        h: i32,
    ) {
        gl.bind_framebuffer(glow::FRAMEBUFFER, fbo);
        gl.viewport(0, 0, w, h);
        gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
    }

    pub unsafe fn destroy(&self, gl: &glow::Context) {
        gl.delete_vertex_array(self.quad_vao);
        gl.delete_buffer(self.quad_vbo);
        gl.delete_program(self.caustics_prog);
        gl.delete_program(self.rain_prog);
        gl.delete_texture(self.rain_scene_tex);
        gl.delete_texture(self.rain_water_tex);
        gl.delete_texture(self.rain_clear_tex);
        for p in [
            self.ink_splat,
            self.ink_advect,
            self.ink_div,
            self.ink_curl,
            self.ink_vort,
            self.ink_pressure,
            self.ink_grad,
            self.ink_scale,
            self.ink_gather,
            self.ink_display,
        ] {
            gl.delete_program(p);
        }
        for (t, f) in [
            self.ink_vel.read,
            self.ink_vel.write,
            self.ink_dye.read,
            self.ink_dye.write,
            self.ink_press.read,
            self.ink_press.write,
            self.ink_div_target,
            self.ink_curl_target,
        ] {
            gl.delete_texture(t);
            gl.delete_framebuffer(f);
        }
        gl.delete_texture(self.ink_mask_tex);
    }
}

unsafe fn set_u1f(gl: &glow::Context, p: glow::Program, name: &str, v: f32) {
    if let Some(l) = gl.get_uniform_location(p, name) {
        gl.uniform_1_f32(Some(&l), v);
    }
}

unsafe fn set_u2f(gl: &glow::Context, p: glow::Program, name: &str, x: f32, y: f32) {
    if let Some(l) = gl.get_uniform_location(p, name) {
        gl.uniform_2_f32(Some(&l), x, y);
    }
}

unsafe fn create_rgba_tex(gl: &glow::Context, w: i32, h: i32, mipmap: bool) -> glow::Texture {
    let tex = gl.create_texture().expect("rgba tex");
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(
        glow::TEXTURE_2D,
        glow::TEXTURE_MIN_FILTER,
        if mipmap {
            glow::LINEAR_MIPMAP_LINEAR as i32
        } else {
            glow::LINEAR as i32
        },
    );
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    let zeros = vec![0u8; (w * h * 4) as usize];
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::RGBA as i32,
        w,
        h,
        0,
        glow::RGBA,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(&zeros)),
    );
    tex
}

unsafe fn create_r8_tex(gl: &glow::Context, w: i32, h: i32) -> glow::Texture {
    let tex = gl.create_texture().expect("r8 tex");
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    let zeros = vec![0u8; (w * h) as usize];
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::R8 as i32,
        w,
        h,
        0,
        glow::RED,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(&zeros)),
    );
    tex
}

unsafe fn create_ink_ambient_mask(gl: &glow::Context) -> glow::Texture {
    let w = 256;
    let h = 256;
    let mut data = vec![0u8; (w * h) as usize];
    for y in 0..h {
        let fy = (y as f32 / (h - 1) as f32) * 2.0 - 1.0;
        for x in 0..w {
            let fx = (x as f32 / (w - 1) as f32) * 2.0 - 1.0;
            let r = (fx * 0.72).hypot(fy);
            let ring = (-(r - 0.56).powi(2) / 0.018).exp();
            let core = (-r.powi(2) / 0.08).exp() * 0.55;
            data[(y * w + x) as usize] = ((ring * 0.7 + core).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    let tex = gl.create_texture().expect("ink mask");
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        glow::R8 as i32,
        w,
        h,
        0,
        glow::RED,
        glow::UNSIGNED_BYTE,
        glow::PixelUnpackData::Slice(Some(&data)),
    );
    tex
}

unsafe fn create_fbo_target(
    gl: &glow::Context,
    w: i32,
    h: i32,
    internal: u32,
    format: u32,
) -> (glow::Texture, glow::Framebuffer) {
    let tex = gl.create_texture().expect("fbo tex");
    gl.bind_texture(glow::TEXTURE_2D, Some(tex));
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
    gl.tex_image_2d(
        glow::TEXTURE_2D,
        0,
        internal as i32,
        w,
        h,
        0,
        format,
        glow::HALF_FLOAT,
        glow::PixelUnpackData::Slice(None),
    );
    let fbo = gl.create_framebuffer().expect("fbo");
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
    gl.framebuffer_texture_2d(
        glow::FRAMEBUFFER,
        glow::COLOR_ATTACHMENT0,
        glow::TEXTURE_2D,
        Some(tex),
        0,
    );
    gl.viewport(0, 0, w, h);
    gl.clear_color(0.0, 0.0, 0.0, 1.0);
    gl.clear(glow::COLOR_BUFFER_BIT);
    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
    (tex, fbo)
}

unsafe fn create_double_fbo(
    gl: &glow::Context,
    w: i32,
    h: i32,
    internal: u32,
    format: u32,
) -> DoubleFbo {
    DoubleFbo {
        read: create_fbo_target(gl, w, h, internal, format),
        write: create_fbo_target(gl, w, h, internal, format),
        w,
        h,
    }
}

fn as_u8<T>(slice: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(slice.as_ptr() as *const u8, std::mem::size_of_val(slice))
    }
}
