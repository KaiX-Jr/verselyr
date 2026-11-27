// Radial fisheye lens shader matching Verci's Fisheye / Fisheye Visual styles.
struct FisheyeUniforms {
    size: vec2<f32>,
    strength: f32,
    power: f32,
};

@group(0) @binding(0) var layer_tex: texture_2d<f32>;
@group(0) @binding(1) var layer_sampler: sampler;
@group(0) @binding(2) var<uniform> u: FisheyeUniforms;

@fragment
fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let aspect = vec2<f32>(u.size.x / max(u.size.y, 1.0), 1.0);
    let centered = (uv - vec2<f32>(0.5, 0.5)) * aspect;
    let dist = length(centered);
    let falloff = pow(max(0.0, 1.0 - min(dist, 1.0)), max(u.power, 0.01));
    let scale = 1.0 - u.strength * falloff;
    let warped_uv = vec2<f32>(0.5, 0.5) + (centered * scale) / aspect;

    if (warped_uv.x < 0.0 || warped_uv.x > 1.0 || warped_uv.y < 0.0 || warped_uv.y > 1.0) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    return textureSample(layer_tex, layer_sampler, warped_uv);
}

