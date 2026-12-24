@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  let e = F.res.zw*1.5;
  let c = (textureSampleLevel(t_col, s_clamp, frag.U + e*vec2f(-1, -1), 0.0).xyz + textureSampleLevel(t_col, s_clamp, frag.U + e*vec2f(1, -1), 0.0).xyz + textureSampleLevel(t_col, s_clamp, frag.U + e*vec2f(-1, 1), 0.0).xyz + textureSampleLevel(t_col, s_clamp, frag.U + e, 0.0).xyz)*0.25;
  let l = dot(c, vec3f(0.3, 0.59, 0.11));
  out = vec4f(c*sstep(0.62, 1.0, l), 1.0);
  return out;
}
