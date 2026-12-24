// light that streams from the sun: first where it is bright round the sun, then smeared away from it
override SMEAR: bool;

@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  let D = F.shaft.xy - frag.U;
  let a = vec2f(F.res.x/F.res.y, 1.0);
  var s = 0.0;
  let j = textureSample(t_noise, s_noise, frag.pos.xy/256.0).w;
  for (var i = 0; i < 10; i++) {
    let u = frag.U + D*0.88*select(f32(i)*0.1, (f32(i) + j)*0.01, !SMEAR);
    let in_ = step(abs(u.x - 0.5), 0.5)*step(abs(u.y - 0.5), 0.5);
    if !SMEAR {
      let q = (F.shaft.xy - u)*a;
      s += in_*step(0.999999, depth_at(u))*exp(-dot(q, q)*5.0)*sstep(0.55, 0.85, dot(textureSampleLevel(t_col, s_clamp, u, 0.0).xyz, vec3f(0.3, 0.59, 0.11)));
    } else {
      s += in_*textureSampleLevel(t_src, s_clamp, u, 0.0).x*(1.0 - 0.055*f32(i));
    }
  }
  out = vec4f(vec3f(s*0.1), 1.0);
  return out;
}
