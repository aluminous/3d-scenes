// The shadow map of the sun: how far down its light gets. It only comes in where the open sky is above a room (`panes`). So all is
// dark at first, every opening makes the map light where it is seen from the sun (`opening`), and then what is below it throws its
// shadow (`shadow`). What is higher than the opening counts for nothing.

struct Shade { clip: mat4x4f }
struct Places { all: array<vec4f, 64> }
@group(0) @binding(0) var<uniform> shade: Shade;
@group(0) @binding(1) var<uniform> tables: Tables;
@group(0) @binding(2) var<uniform> places: Places;
@group(1) @binding(0) var heights: texture_depth_2d;

const AWAY = vec4f(0.0, 0.0, -1.0, 1.0);

fn seen(at: vec4i, which: u32) -> vec4f {
    let place = places.all[which];
    return shade.clip * vec4f(vec3f(at.xyz) / 256.0 + vec3f(place.x, 0.0, place.y), 1.0);
}
fn is_sky(marks: vec4u) -> bool { return (marks.w & 128u) != 0u && tables.glows[marks.x].w == 2.0; }

@vertex
fn panes(@location(0) at: vec4i, @location(1) marks: vec4u, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (!is_sky(marks)) { return AWAY; }
    return seen(at, which);
}
@vertex
fn opening(@location(0) at: vec4i, @location(1) marks: vec4u, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (!is_sky(marks)) { return AWAY; }
    let p = seen(at, which);
    return vec4f(p.xy, 0.0, p.w);
}
@vertex
fn shadow(@location(0) at: vec4i, @location(1) marks: vec4u, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (is_sky(marks)) { return AWAY; }
    return seen(at, which);
}
@fragment
fn below(@builtin(position) at: vec4f) {
    if (at.z > textureLoad(heights, vec2i(at.xy) / 2, 0)) { discard; }
}
