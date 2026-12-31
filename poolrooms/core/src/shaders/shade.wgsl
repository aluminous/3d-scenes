// The shadow maps of the sun: how far down its light gets. It only comes in where the open sky is above a room (`panes`). So all is
// dark at first, every opening makes the map light where it is seen from the sun (`opening`), and then what is below it throws its
// shadow (`shadow`). What is higher than the opening counts for nothing.
// Where the light of a high hall and that of a lower room behind it lie in one line, one map would not do for both. So there are two:
// one for the highest pane there, the other for the lowest.

struct Shade {
    clip: mat4x4f,
    // where the sun is
    sun: vec4f,
}
struct Places { all: array<vec4f, 64> }
@group(0) @binding(0) var<uniform> shade: Shade;
@group(0) @binding(1) var<uniform> tables: Tables;
@group(0) @binding(2) var<uniform> places: Places;
@group(1) @binding(0) var heights: texture_depth_2d;

const AWAY = vec4f(0.0, 0.0, -1.0, 1.0);

struct Corner { @location(0) at: vec4i, @location(1) up: vec4f, @location(2) marks: vec4u }

fn seen(at: vec4i, which: u32) -> vec4f {
    let place = places.all[which];
    return shade.clip * vec4f(vec3f(at.xyz) / 256.0 + vec3f(place.x, 0.0, place.y), 1.0);
}
fn is_sky(marks: vec4u) -> bool { return (marks.w & 128u) != 0u && tables.glows[marks.x].w == 2.0; }
// The sun only comes in through a pane that it stands behind.
fn lets_in(in: Corner) -> bool { return is_sky(in.marks) && dot(in.up.xyz, shade.sun.xyz) < 0.0; }

@vertex
fn panes(in: Corner, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (!lets_in(in)) { return AWAY; }
    return seen(in.at, which);
}
@vertex
fn opening(in: Corner, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (!lets_in(in)) { return AWAY; }
    let p = seen(in.at, which);
    return vec4f(p.xy, 0.0, p.w);
}
@vertex
fn shadow(in: Corner, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    if (is_sky(in.marks)) { return AWAY; }
    return seen(in.at, which);
}
@fragment
fn below(@builtin(position) at: vec4f) {
    // that picture is only half as fine: at the edge of a pane it may have missed what lies beside it
    let here = vec2i(at.xy);
    let side = (here & vec2i(1)) * 2 - 1;
    for (var k = 0; k < 4; k++) {
        let pane = textureLoad(heights, here / 2 + side * vec2i(k & 1, k >> 1u), 0);
        if (pane > 0.0 && at.z > pane) { discard; }
    }
}
