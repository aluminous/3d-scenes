struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) @interpolate(flat) C: vec3f,
  // poppy or daisy, how it is turned, how far away
  @location(2) @interpolate(flat) K: vec3f,
  @location(3) @interpolate(flat) W: vec3f,
}

// 64 flowers to an instance, four corners each
@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) lot: u32) -> V {
  let g = grown[field.first + lot*64u + (vi >> 2u)];
  let c = bitcast<vec3f>(g.a.xyz);
  let q = vec2f(vec2u(vi & 1u, (vi >> 1u) & 1u))*2.0 - 1.0;
  var out: V;
  out.pos = clip(F.vp*vec4f(c + (F.right.xyz*q.x + F.up.xyz*q.y*0.82)*bitcast<f32>(g.a.w), 1.0));
  out.U = q;
  out.K = vec3f(bitcast<vec2f>(g.b.yz), distance(c, F.cam.xyz));
  out.C = unpack_color(g.b.x);
  out.W = c;
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let a = atan2(frag.U.y, frag.U.x) + frag.K.y;
  let r = length(frag.U);
  let np = select(4.5, 2.5, frag.K.x < 0.5);
  let near = sstep(26.0, 8.0, frag.K.z);
  let R = mix(0.8, 0.62 + 0.34*abs(cos(a*np)), near);
  if r > R {
    discard;
  }
  var c = frag.C;
  c *= 1.0 - 0.45*sstep(R - 0.2, R - 0.05, r)*near;
  c = mix(c, select(vec3f(0.95, 0.70, 0.12)*mix(F.c_shade.xyz, F.c_sun.xyz, 0.9), c*0.35, frag.K.x < 0.5), sstep(0.30, 0.24, r)*near);
  c *= 1.0 - 0.16*step(0.0, -frag.U.y);
  out = put(fog_it(c, frag.W), vec3f(0, 1, 0), 0.0);
  return out;
}
