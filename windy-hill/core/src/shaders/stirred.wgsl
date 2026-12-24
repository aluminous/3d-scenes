// What is left where something has moved through grass or water; `stir.wgsl` has worked it out
fn stirred(p: vec2f) -> vec4f {
  let e = max(abs(p.x - F.stir.y), abs(p.y - F.stir.z));
  if F.stir.x == 0.0 || e > 25.0 {
    return vec4f(0.0);
  }
  return textureSampleLevel(t_stirred, s_repeat, p/51.2, 0.0)*sstep(25.0, 22.0, e);
}
