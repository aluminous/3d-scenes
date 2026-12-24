// How fast the picture widens with distance, sideways and up: the scale of the projection, read back from the matrix
fn spread() -> vec2f {
  let m = F.view_proj;
  return vec2f(length(vec3f(m[0].x, m[1].x, m[2].x)), length(vec3f(m[0].y, m[1].y, m[2].y)));
}
fn ball_in_view(P: vec3f, r: f32) -> bool {
  let q = F.view_proj * vec4f(P, 1.0);
  let k = spread();
  return q.w > -r && all(abs(q.xy) < q.w + sqrt(k * k + 1.0) * r);
}
// The arguments of one indexed indirect draw. The CPU sets them up with no instances; compute shaders count those.
struct Draw {
  indices: u32,
  instances: atomic<u32>,
  first_index: u32,
  base_vertex: i32,
  first_instance: u32,
}
