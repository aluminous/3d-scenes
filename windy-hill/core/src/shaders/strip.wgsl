// A rock is a ball cut into five strips from pole to pole. Each is a grid of 8a by 4a squares of two triangles, and a by a patches of
// 8 by 4 squares lie in it

// the first corner of patch k
fn patch_corner(k: u32, a: u32) -> u32 {
  let row = 8u*a + 1u;
  let i = k % (a*a);
  return (k/(a*a))*row*(4u*a + 1u) + (i/a)*4u*row + (i % a)*8u;
}

// from there to one of the others: the lowest four bits of i count along the row, the others count rows
fn corner_in(i: u32, a: u32) -> u32 {
  return (i >> 4u)*(8u*a + 1u) + (i & 15u);
}
