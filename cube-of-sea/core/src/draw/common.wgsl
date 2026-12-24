// Shared by all that draws the scene. Lengths are in block units: the block is 10 x 10, water level at y = 0.
// "Block space" turns with the block when it tilts; "world space" keeps gravity pointing down.

diagnostic(off, derivative_uniformity);

const SIDE = 10.0;
const HALF = 5.0;
const PI = 3.14159265;
const INDEX = 1.333; // of light in water

/// The same for everything in one picture. Filled in by frame.rs.
struct Frame {
    view: mat4x4f,      // block to clip space
    back: mat4x4f,      // and back
    to_boat: mat4x4f,   // block space to the frame of the yacht
    from_boat: mat4x4f,
    to_shadow: mat4x4f, // block space to a place and depth on a shadow map: of the yacht,
    to_cast: mat4x4f,   // of whatever else stands out of the water,
    to_sunk: mat4x4f,   // and of what is in it
    to_world: mat3x3f,  // block to world, directions only
    apart: mat2x3f,     // from one pixel to the next on the right, and below it, at a distance of 1 straight ahead

    eye: vec3f,
    aspect: f32,
    sun: vec3f,         // towards the sun
    dt: f32,            // since the last picture
    sun_world: vec3f,
    ahead: f32,         // time since the last step of the simulation
    up: vec3f,          // of the world
    floor_at: f32,      // height of the floor of the room
    ray: vec3f,         // average sun ray under water, pointing down
    base: f32,          // underside of the block
    ray_x: vec3f,       // the same for sun that enters through the cut face across x
    seam: f32,          // how high the rock under the ice reaches
    beam: vec3f,        // strength of those two beams
    wash: f32,          // how much the propellers churn the water
    beam_x: vec3f,
    hull_foam: f32,
    field_min: vec3f,   // where the distance field of the yacht is, in its own frame
    chop: f32,          // how far waves carry water sideways
    field_size: vec3f,
    fine: f32,          // height of the short waves

    // Colours, see look.rs
    sunlight: vec3f,
    focus: f32,
    sky_up: vec3f,
    sides: f32,
    sky_side: vec3f,
    break_at: f32,      // how far waves have to fold over before they foam
    sky_down: vec3f,
    ripple: f32,        // strength of the wavelets that break up the reflection of the sun
    horizon: vec3f,
    side_drift: f32,    // how far the film of water on the cut faces has run down
    zenith: vec3f,
    stuff: u32,         // what the block is made of: 0 sand, 1 limestone, 2 dark rock, 3 ice on rock
    ground: vec3f,
    things: u32,        // adds up: 1 there are things in the water, 2 and things above it
    glow: vec3f,
    splash_count: u32,
    absorb: vec3f,
    bounces: u32,       // how much work to do, see quality.rs. Not constants, so that compilers do not unroll the loops
    scatter: vec3f,
    haze: u32,
    bounce: vec3f,
    land: u32,
    pool: vec3f,
    search: u32,
    pool_far: vec3f,
    shell: u32,         // cells across the mesh of the block
    back_light: vec3f,
    grid: u32,          // and across that of the caustics
    back_mid: vec3f,
    texel: f32,         // size of one on the map of the caustics
    back_dark: vec3f,
    froth: f32,         // drifts through the foam along the shore
    shadow_tint: vec3f,

    share: vec2f,       // pixels of the water and the ground, which may be worked out more coarsely, to one of the picture
    bed: vec2f,         // the beam through the cut face fades out between these heights
    drift: vec2f,       // of the foam with the wind
    // What drifts with time comes ready made, wrapped round: seconds alone would grow too coarse within hours
    gust: vec2f,        // slow patches of rough water
    churn: vec2f,       // torn foam in the wake
    wavelets: vec2f,
    wavelets_across: vec2f,
    flag: vec2f,        // phases of the waves in the flag
    sway: vec2f,        // and of whatever grows in the water
    splashes: array<vec4f, 12>, // x, z, radius, strength
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var clamped: sampler;
@group(0) @binding(2) var tiled: sampler;
@group(0) @binding(3) var slanted: sampler;             // tiled, and sharp when seen at an angle
@group(0) @binding(4) var shade: sampler_comparison;
@group(0) @binding(5) var noise_map: texture_2d<f32>;   // see patterns.wgsl
@group(0) @binding(6) var sand_map: texture_2d<f32>;
@group(0) @binding(7) var boat_field: texture_3d<f32>;
@group(0) @binding(8) var terrain: texture_2d<f32>;     // height, normal x, normal z, openness to the sky
@group(0) @binding(9) var ground_tint: texture_2d<f32>; // colour of the ground where it is not plain sand, and how much it covers

/// Runs smoothly from 0 at a to 1 at b, which may also be the smaller one.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
/// A place on a map of the block.
fn on_map(x: vec2f) -> vec2f {
    return x / SIDE + 0.5;
}
/// The level of detail, less than 0 for too fine, at which something as large as a texel counts, for a map of the block.
fn map_lod(size_in_block: f32, map: texture_2d<f32>) -> f32 {
    return log2(size_in_block * f32(textureDimensions(map).x) / SIDE);
}
fn land(x: vec2f) -> f32 {
    return textureSampleLevel(terrain, clamped, on_map(x), 0.0).x;
}
fn ground_normal(g: vec4f) -> vec3f { // g: from the map of the ground
    return vec3f(g.y, sqrt(max(1.0 - g.y * g.y - g.z * g.z, 0.02)), g.z);
}
fn noise(at: vec2f, lod: f32) -> vec4f {
    return textureSampleLevel(noise_map, tiled, at, lod);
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
