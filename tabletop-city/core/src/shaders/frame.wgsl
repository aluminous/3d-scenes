diagnostic(off, derivative_uniformity);
// What all passes over the city share. Pictures are kept with their bottom row first until the last pass.

struct Frame {
    // Of each pair, the first belongs to the paper look, the second to the realistic one.
    sun_light: array<vec4f, 2>,
    sky_light: array<vec4f, 2>,
    ground_light: array<vec4f, 2>,
    zenith: array<vec4f, 2>,
    middle: array<vec4f, 2>,
    horizon: array<vec4f, 2>,
    cloud_sun: array<vec4f, 2>,
    cloud_sky: array<vec4f, 2>,

    // from places in the city to the shadow maps: the one round the spot in view, and the one of the whole city
    near_shade: mat4x4f,
    far_shade: mat4x4f,
    // how far to step off a surface before looking into each map, and how wide the samples lie
    shade_step: vec2f,
    shade_spread: vec2f,

    sun: vec3f,
    night: f32,
    eye: vec3f,
    // starts again every 10000 seconds: whatever moves must fit into that a whole number of times
    time: f32,
    // the circle in which a new look applies: middle, radius, brightness of its rim
    wipe: vec4f,
    // corner of the height map, 1 / its size
    heights: vec4f,
    // the same for the map of the shore
    shore: vec4f,
    // height of a sheet of card, snow line, share of conifers, how early a slope turns to rock
    relief: vec4f,
    // where haze begins, and how far it takes
    haze: vec2f,
    // the look outside the circle and inside it
    look_out: f32,
    look_in: f32,

    lit: f32,
    glow: f32,
    sky_look: f32,
    cloud_mix: f32,
    drift: f32,
    // 1 when the camera stands in the street
    close: f32,
    sea: f32,
    has_shore: u32,
    // 0 the finished picture, 1 colours, 2 relief, 3 reflectivity
    map: u32,
    // how wide a pixel is one metre away
    grain: f32,
    // how many pixels are drawn for each one that is shown, along an edge: patterns are as fine as if all were drawn
    fine: f32,
    // of the first eight boats
    wakes: array<Wake, 8>,
}
// What a boat does to the water.
struct Wake {
    // of the boat
    middle: vec2f,
    // where it is heading, 1 long
    ahead: vec2f,
    // half of its length and of its width
    half: vec2f,
    // from 0, for no wake, to 1
    force: f32,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<uniform> to_clip: mat4x4f;

// x to the fifth power; rounding may have made it a little less than 0, which `pow` cannot take.
fn fifth(x: f32) -> f32 {
    let s = x * x;
    return s * s * x;
}
// The rest of x / y, never negative.
fn rest(x: f32, y: f32) -> f32 {
    return x - y * floor(x / y);
}
fn hash(p: vec2f) -> f32 {
    var q = fract(p.xyx * .1031);
    q += vec3f(dot(q, q.yzx + 33.33));
    return fract((q.x + q.y) * q.z);
}
