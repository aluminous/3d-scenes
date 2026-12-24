// Bands of cloud and tower shadow over the whole tile, one soft-edged bar at a time.
struct Bar {
  @builtin(position) at: vec4f,
  @location(0) q: vec2f,
  /// Length, width and tone.
  @location(1) @interpolate(flat) size: vec3f,
}
@vertex
fn lay(@builtin(vertex_index) vertex: u32, @location(0) line: vec4f, @location(1) size: vec3f) -> Bar {
  let c = card(vertex);
  let q = mix(vec2f(-1.0, -size.y * 0.5 - 1.0), vec2f(size.x + 1.0, size.y * 0.5 + 1.0), c);
  let p = line.xy + line.zw * q.x + vec2f(-line.w, line.z) * q.y;
  return Bar(vec4f(p.x / 256.0 - 1.0, 1.0 - p.y / 256.0, 0.0, 1.0), q, size);
}
@fragment
fn shade(v: Bar) -> @location(0) vec4f {
  let e = saturate(vec2f(min(v.q.x, v.size.x - v.q.x), v.size.y * 0.5 - abs(v.q.y)) + 0.5);
  return vec4f(vec3f(v.size.z), e.x * e.y);
}
