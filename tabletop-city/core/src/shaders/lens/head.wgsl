// What the passes behind the lens share.

struct Lens {
    // from the camera's space to the city, and into the picture before this one
    to_world: mat4x4f,
    before: mat4x4f,
    // half the width and height of the view, one metre away, and how far beside itself a pixel looks, 1 being all of that
    spread: vec2f,
    shift: vec2f,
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
    // how much more bright spots count in the blur: they grow into discs
    sparkle: f32,
    // 1 if neighbours have already taken their light from each other
    shaded: u32,
    // for how many pictures the camera has stood still, and 1 if nothing is known of those before
    calm: u32,
    fresh: u32,
}
@group(0) @binding(0) var<uniform> lens: Lens;
@group(0) @binding(1) var smooth_edge: sampler;

// For the last pass: screens want their top row first.
@vertex
fn vs_upright(@builtin(vertex_index) i: u32) -> Flat {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.;
    return Flat(vec4f(uv * 2. - 1., 0., 1.), uv);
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
    return vec3f((uv * 2. - 1. + lens.shift) * lens.spread * z, -z);
}
