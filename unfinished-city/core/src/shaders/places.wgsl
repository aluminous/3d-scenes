// Moving things: one mesh, many places.
struct Place {
  @location(4) p: vec3f,
  @location(5) scale: f32,
  /// cos and sin of its yaw, sin and cos of its pitch.
  @location(6) turn: vec4f,
}
fn turned(p: vec3f, by: vec4f) -> vec3f {
  let q = vec3f(p.x, p.y * by.w - p.z * by.z, p.y * by.z + p.z * by.w);
  return vec3f(q.x * by.x + q.z * by.y, q.y, -q.x * by.y + q.z * by.x);
}
