// The city is one table of numbers. An instance is a group of 64 faces, strokes, people or leaves: which copy of the tile it is in
// (three bits each way, on top), and where its rows begin.
@group(1) @binding(0) var<storage, read> table: array<vec4u>;

fn first_row(g: u32) -> u32 {
  return g & 0x3fffffu;
}
/// Where its tile begins, seen from the eye.
fn tile_of(g: u32, eye: vec3f) -> vec3f {
  return vec3f(f32((g >> 22u) & 7u) - 3.0, 0.0, f32((g >> 25u) & 7u) - 3.0) * PERIOD - eye;
}
/// The four bytes of a number.
fn bytes(a: u32) -> vec4u {
  return vec4u(a, a >> 8u, a >> 16u, a >> 24u) & vec4u(255u);
}
