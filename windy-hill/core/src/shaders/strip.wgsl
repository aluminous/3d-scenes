// A rock is a ball cut into five strips from pole to pole. Each is a grid of 8a by 4a squares of two triangles, and a by a patches of
// 8 by 4 squares lie in it. a is a power of two: `fold` says which

// Corner i of patch k: how far along the row, which row, which strip. The lowest four bits of i count along the row, the others count
// rows
fn corner_at(k: u32, i: u32, fold: u32) -> vec3u {
  let side = (1u << fold) - 1u;
  return vec3u(((k & side) << 3u) + (i & 15u), (((k >> fold) & side) << 2u) + (i >> 4u), k >> (2u*fold));
}

// The number of a corner in the mesh. The rock's next coarser mesh follows, with the number of the first corner of a sixth strip
fn number_of(c: vec3u, fold: u32) -> u32 {
  return (c.z*((4u << fold) + 1u) + c.y)*((8u << fold) + 1u) + c.x;
}

// Where a corner lies in the next coarser mesh: in the middle between these two, which may be the same
fn coarser(c: vec3u, up: u32) -> vec3u {
  return vec3u((c.x + up) >> 1u, (c.y + 1u - up) >> 1u, c.z);
}
