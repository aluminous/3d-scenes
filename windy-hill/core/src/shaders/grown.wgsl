// Grass, flowers and paving are worked out anew for every frame by the shaders `sow_*`, one of these for each that can be seen.
// What the numbers mean is up to each kind.
struct Grown {
  a: vec4u,
  b: vec4u,
}

// One ring of one crop
struct Field {
  // where its part of `grown` begins, how much fits there, and how much of it goes into one instance
  first: u32,
  most: u32,
  lot: u32,
  // which part of the index list draws one instance: how much of it, from where
  corners: u32,
  corner: u32,
  // where its part of `chunks` begins
  chunk: u32,
  // how many joints its blades have
  @size(232) joints: u32,
}

// Colours up to twice as bright as white, in one number
fn pack_color(c: vec3f) -> u32 {
  let q = vec3u(clamp(c*0.5, vec3f(0.0), vec3f(1.0))*vec3f(2047.0, 2047.0, 1023.0) + 0.5);
  return q.x | (q.y << 11u) | (q.z << 22u);
}

fn unpack_color(c: u32) -> vec3f {
  return vec3f(vec3u(c & 2047u, (c >> 11u) & 2047u, c >> 22u))/vec3f(2047.0, 2047.0, 1023.0)*2.0;
}
