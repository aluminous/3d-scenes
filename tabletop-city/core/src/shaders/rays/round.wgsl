// What the passes share that send out rays from every pixel, or from one in four.

struct Round {
    // from the camera's space to the city, and from there into the picture before this one
    to_world: mat4x4f,
    before: mat4x4f,
    // half the width and height of the view, one metre away, and how far beside itself a pixel looks, 1 being all of that
    spread: vec2f,
    shift: vec2f,
    near: f32,
    far: f32,
    // how many pictures are remembered at most, and the number of this one
    memory: f32,
    number: f32,
}
@group(3) @binding(0) var<uniform> round: Round;
// how far everything is, and what it is: see pixel.wgsl
@group(3) @binding(1) var depth_map: texture_depth_2d;
@group(3) @binding(2) var shape_map: texture_2d<f32>;
// what earlier passes have found out, for one pixel in four: the light, and what there is to know about it
@group(3) @binding(3) var light_map: texture_2d<f32>;
@group(3) @binding(4) var known_map: texture_2d<f32>;

// Metres along the line of sight.
fn distance_at(at: vec2i) -> f32 {
    let d = textureLoad(depth_map, at, 0);
    return round.near * round.far / (round.far - d * (round.far - round.near));
}
// The place in the city that is seen in this pixel, so far away.
fn place_at(at: vec2i, z: f32) -> vec3f {
    let uv = (vec2f(at) + .5) / vec2f(textureDimensions(depth_map));
    return (round.to_world * vec4f((uv * 2. - 1. + round.shift) * round.spread * z, -z, 1.)).xyz;
}

// Marks for the pixels from which rays go out: towards a mirror image, towards the sun, or both.
const MIRROR_MARK = .3;
const BOTH_MARK = .6;
const SUN_MARK = .9;
// Covers what is marked for the sun.
@vertex
fn vs_sun(@builtin(vertex_index) i: u32) -> Flat {
    return flat_corner(i, .5);
}
// Covers all that is marked.
@vertex
fn vs_mirrors(@builtin(vertex_index) i: u32) -> Flat {
    return flat_corner(i, .2);
}

// The sun as wide as it looks, as half its width one metre away. A model stands under a lamp, which is closer.
const LAMP_WIDE = .012;
const SUN_WIDE = .0055;
fn wide_sun(look: f32) -> f32 {
    return mix(LAMP_WIDE, SUN_WIDE, look);
}
// Towards one of its points. `pick`: two numbers from 0 to 1.
fn way_to_sun(pick: vec2f, wide: f32) -> vec3f {
    let x = normalize(cross(frame.sun, vec3f(0., 1., 0.)));
    let y = cross(x, frame.sun);
    let a = pick.x * 6.2831853;
    return normalize(frame.sun + (x * cos(a) + y * sin(a)) * wide * sqrt(pick.y));
}
// Edges of shadows get the wider the further away the thing is that throws them. When they are wider than so many pixels it is
// enough to know them from one pixel in four.
const SOFT = 10.;
// Things that stand still throw such edges from this distance on.
fn soft_from(z: f32, look: f32) -> f32 {
    return SOFT * z * frame.grain / (2. * wide_sun(look));
}
// Where pixels are larger than this, in metres, nobody sees whether an edge is quite right.
const COARSE = .3;
// What moves and may stand in the way. People have a simpler shape for rays, which would get in their own way.
fn movers_by(shape: vec4f) -> u32 {
    return select(THINGS | FOLK | LEAVES, THINGS | LEAVES, shape.z == ALIVE);
}
