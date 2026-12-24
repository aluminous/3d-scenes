/// The corners of a card, by how its two triangles name them: left or right, and bottom or top.
fn card(vertex: u32) -> vec2f {
  let q = vertex & 3u;
  return vec2f(vec2u((q ^ (q >> 1u)) & 1u, q >> 1u));
}
