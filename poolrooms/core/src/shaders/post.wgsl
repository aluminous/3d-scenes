// The last step: from light to the colours of the screen.

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_: sampler;

struct Whole { @builtin(position) clip: vec4f, @location(0) uv: vec2f }
@vertex
fn whole(@builtin(vertex_index) i: u32) -> Whole {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Whole(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

fn tone(x: vec3f) -> vec3f {
    // a soft shoulder: bright things grow pale instead of being cut off
    return (x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14);
}
fn srgb(c: vec3f) -> vec3f {
    return select(1.055 * pow(max(c, vec3f(0.0031308)), vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c < vec3f(0.0031308));
}

@fragment
fn post(in: Whole) -> @location(0) vec4f {
    let c = unsqueeze(textureSampleLevel(picture, smooth_, in.uv, 0.0).xyz);
    return vec4f(srgb(saturate(tone(c * 0.62))), 1.0);
}
