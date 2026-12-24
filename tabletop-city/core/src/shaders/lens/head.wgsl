// What the passes behind the lens share. Each covers the whole picture; row 0 is the lowest until the last pass.

struct Lens {
    // from the camera's space to the city
    to_world: mat4x4f,
    // half the width and height of the view, one metre away
    spread: vec2f,
    near: f32,
    far: f32,
    // from this distance on there is only sky
    sky: f32,
    // how far neighbours take light from each other, in metres
    reach: f32,
    // distance of what is sharp, and its height in the picture
    focus: f32,
    band: f32,
    // blur of the background in pixels, and of the half-sized picture at most
    blur: f32,
    max_blur: f32,
    // how densely the blur is sampled
    step: f32,
    // brightness at which things begin to bloom, and how much they do
    threshold: f32,
    bloom: f32,
    exposure: f32,
    saturation: f32,
    time: f32,
    map: u32,
}
@group(0) @binding(0) var<uniform> lens: Lens;
@group(0) @binding(1) var smooth_edge: sampler;

struct Flat {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.) * vec4f(1., -1., 1., 1.), uv);
}
// For the last pass: screens want their top row first.
@vertex
fn vs_upright(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.), uv);
}

fn rise(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3. - 2. * t);
}
// Noise that hides patterns of sampling: neighbouring pixels differ as much as they can.
fn dither(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(.06711056, .00583715))));
}
fn pixel(t: texture_2d<f32>) -> vec2f {
    return 1. / vec2f(textureDimensions(t));
}
fn read(t: texture_2d<f32>, uv: vec2f) -> vec4f {
    return textureSampleLevel(t, smooth_edge, uv, 0.);
}
// Distance along the line of sight in metres.
fn distance_in(t: texture_2d<f32>, uv: vec2f) -> f32 {
    let size = vec2f(textureDimensions(t));
    return textureLoad(t, vec2i(clamp(floor(uv * size), vec2f(0.), size - 1.)), 0).r;
}
// The place in the camera's space that is seen here at this distance.
fn seen(uv: vec2f, z: f32) -> vec3f {
    return vec3f((uv * 2. - 1.) * lens.spread * z, -z);
}
