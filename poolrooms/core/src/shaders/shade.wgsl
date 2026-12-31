// The shadow map of the sun: how far down its light gets.

struct Shade { clip: mat4x4f }
struct Places { all: array<vec4f, 64> }
@group(0) @binding(0) var<uniform> shade: Shade;
@group(0) @binding(1) var<uniform> tables: Tables;
@group(0) @binding(2) var<uniform> places: Places;

@vertex
fn shadow(@location(0) at: vec4i, @location(1) marks: vec4u, @builtin(instance_index) which: u32) -> @builtin(position) vec4f {
    // the sun shines through the open sky
    if ((marks.w & 128u) != 0u && tables.glows[marks.x].w == 2.0) { return vec4f(0.0, 0.0, -1.0, 1.0); }
    let place = places.all[which];
    return shade.clip * vec4f(vec3f(at.xyz) / 256.0 + vec3f(place.x, 0.0, place.y), 1.0);
}
