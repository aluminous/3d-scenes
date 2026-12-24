// One triangle that covers the picture. uv has y up, like everything stored bottom row first.
struct Screen { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs_screen(@builtin(vertex_index) i: u32) -> Screen {
  let p = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
  return Screen(vec4f(p.x, -p.y, 1.0, 1.0), p * 0.5 + 0.5);
}
