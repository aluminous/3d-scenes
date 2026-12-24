struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) @interpolate(flat) K: vec2f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> V {
  var out: V;
  let m = mote_at(ii);
  let p = m.at;
  let s = m.s;
  let nt = m.night;
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  var sz = mix(0.009 + 0.012*s.z, 0.10, nt);
  let d = distance(p, F.cam.xyz);
  let s0 = sz;
  sz = max(sz, d*F.right.w*1.5);
  let lo = sstep(0.45, 0.25, F.sun.y)*(1.0 - nt)*pow(sat(dot(normalize(p - F.cam.xyz), F.sun.xyz)), 3.0);
  sz *= 1.0 + lo*0.8;
  out.K = vec2f(mix((0.9 + lo*0.6)*sstep(1.0, 3.0, d)*sstep(15.0 + lo*12.0, 9.0 + lo*8.0, d)*sstep(0.12*(1.0 - lo), 0.75*(1.0 - lo*0.5), s0/sz), m.bright*sstep(0.7, 2.4, d), nt)*m.there, nt);
  out.U = q;
  out.pos = clip(F.vp*vec4f(p + (F.right.xyz*q.x + F.up.xyz*q.y)*sz, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let r = length(frag.U);
  if r > 1.0 {
    discard;
  }
  let a = mix(sstep(1.0, 0.3, r), pow(1.0 - r, 2.0)*1.6, frag.K.y)*frag.K.x;
  out.c = vec4f(mix(vec3f(1.0, 0.99, 0.94)*F.c_sun.xyz, vec3f(0.95, 1.0, 0.45), frag.K.y), a);
  out.n = vec4f(0.0);
  return out;
}
