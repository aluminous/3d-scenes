// What the shaders share, whatever they draw.

const PI = 3.14159265;

/// Runs smoothly from 0 at a to 1 at b, which may also be the smaller one.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}

struct Screen {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f, // from the top left
}
/// Covers everything with one triangle.
@vertex
fn screen(@builtin(vertex_index) i: u32) -> Screen {
    let uv = vec2f(f32((i << 1) & 2), f32(i & 2));
    return Screen(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 1.0, 1.0), uv);
}

