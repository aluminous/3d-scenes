// Who looks at the maze, and what they need to know about it.

struct View {
    clip: mat4x4f,
    // w: how wide a pixel is one tile away
    eye: vec4f,
    // which way it looks. w: 0 for the picture itself, 1 for the mirrored one, 2 for the one under water
    ahead: vec4f,
    // the sun as in `bake.wgsl`, and the way into its shadow maps. w: how far away the nearest things are that are drawn
    sun: vec4f,
    sun_under: vec4f,
    sunlight: vec4f,
    shade: mat4x4f,
    // width and height in pixels, and one divided by them
    size: vec4f,
    // how high the waves are; how thick the air is, for each tile; how strong the nets of light are; seconds
    ways: vec4f,
    // from where to where the maze is known: x, z, x, z
    known: vec4f,
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> tables: Tables;

// A little noise hides the steps between the shades that ten bits can tell apart.
fn finish(c: vec3f, a: f32, at: vec2f) -> vec4f { return vec4f(squeeze(c) + (hash(at) - 0.5) / 1023.0, a); }
