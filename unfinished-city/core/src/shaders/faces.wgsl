// Which face shows at every pixel: its group's place in the list, its number in the group, and which of its two halves; plus one, as
// 0 is the sky.
struct Mark {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) id: u32,
}
@vertex
fn city(@builtin(vertex_index) vertex: u32, @builtin(instance_index) place: u32, @location(0) g: u32) -> Mark {
  let p = bitcast<vec3f>(table[first_row(g) + vertex * 2u].xyz) + tile_of(g, frame.eye);
  // a half goes by its first corner: 0 or 2
  return Mark(to_picture(frame.view * vec4f(p, 1.0)), (place << 7u) + (vertex >> 1u) + 1u);
}
@fragment
fn mark(v: Mark) -> @location(0) u32 {
  return v.id;
}
