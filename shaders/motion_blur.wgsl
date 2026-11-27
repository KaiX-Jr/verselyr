// Directional velocity motion-blur shader matching Verci's motionBlur shader.
struct MotionBlurUniforms {
    size: vec2<f32>,
    velocity: vec2<f32>,
};

@group(0) @binding(0) var layer_tex: texture_2d<f32>;
@group(0) @binding(1) var layer_sampler: sampler;
@group(0) @binding(2) var<uniform> u: MotionBlurUniforms;

@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let px_step = u.velocity / max(u.size, vec2<f32>(1.0, 1.0));
    let taps: i32 = 9;
    var accum = vec4<f32>(0.0);
    var weight_sum: f32 = 0.0;

    for (var i: i32 = 0; i < taps; i = i + 1) {
        let t = (f32(i) / f32(taps - 1)) - 0.5;
        let w = 1.0 - abs(t) * 1.5;
        let sample_uv = clamp(uv + px_step * t, vec2<f32>(0.0), vec2<f32>(1.0));
        accum = accum + textureSample(layer_tex, layer_sampler, sample_uv) * max(w, 0.1);
        weight_sum = weight_sum + max(w, 0.1);
    }
    return accum / weight_sum;
}

