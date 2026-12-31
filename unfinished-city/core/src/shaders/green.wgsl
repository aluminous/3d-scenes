// Bushes and trees: cards that always face the page.
@group(2) @binding(0) var leaves: texture_2d<f32>;
@group(2) @binding(1) var soft: sampler;

struct Leaf {
  @builtin(position) at: vec4f,
  @location(0) uv: vec2f,
  @location(1) corner: vec2f,
  @location(2) @interpolate(flat) id: f32,
  @location(3) @interpolate(flat) ahead: vec3f,
}
@vertex
fn grow(@builtin(vertex_index) vertex: u32, @location(0) g: u32) -> Leaf {
  let i = first_row(g) + (vertex >> 2u) * 2u;
  let b = table[i + 1u];
  if b.w == 0u {
    return Leaf(NOWHERE, vec2f(0.0), vec2f(0.0), 0.0, vec3f(0.0));
  }
  let a = bitcast<vec4f>(table[i]);
  let r = a.xyz + tile_of(g, frame.eye);
  let size = a.w;
  // kind, a number of its own, and which way round
  let marks = bytes(b.x);
  let id = f32(marks.y) / 255.0;
  let c = card(vertex);
  let ahead = normalize(vec3f(r.x, 0.0, r.z));
  let side = vec3f(-ahead.z, 0.0, ahead.x);
  let tree = select(1.0, 2.0, marks.x > 3u);
  let sway = sin(frame.time * 0.9 + id * 40.0) * 0.012 * c.y * tree;
  let p = r + side * ((c.x - 0.5) * size * 1.05 + sway * size) + vec3f(0.0, c.y * size - 0.04 * size, 0.0);
  let x = select(c.x, 1.0 - c.x, marks.z < 128u);
  let uv = vec2f((f32(marks.x & 3u) + mix(0.5, x, 0.98)) / 4.0, (f32(marks.x >> 2u) + 1.0 - c.y) * 0.5);
  let at = select(to_picture(frame.view * vec4f(p, 1.0)), NOWHERE, size < 3.0 * length(r) * frame.fine);
  return Leaf(at, uv, c, id, ahead);
}

struct Forms {
  @location(0) strokes: vec4f,
  @location(1) form: vec4f,
}
@fragment
fn leaf(v: Leaf) -> Forms {
  let c = textureSample(leaves, soft, v.uv);
  if c.g < 0.5 {
    discard;
  }
  let q = v.corner * 2.0 - 1.0;
  let n = normalize(vec3f(-v.ahead.z, 0.0, v.ahead.x) * q.x * 0.8 + vec3f(0.0, q.y * 0.7 + 0.35, 0.0) - v.ahead * 0.7);
  return Forms(vec4f(0.5, 0.5, c.r * 0.8, 0.42), vec4f(fold(n), v.id, f32(SKIN_GREEN | OUTLINED) / 255.0));
}
