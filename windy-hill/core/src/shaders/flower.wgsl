struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) @interpolate(flat) C: vec3f,
  @location(2) @interpolate(flat) K: vec4f,
  @location(3) @interpolate(flat) W: vec3f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) instance: u32) -> V {
  var out: V;
  let U = tile_of(instance);
  let ii = number_in(instance);
  out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
  out.U = vec2f(0.0);
  out.C = vec3f(0.0);
  out.K = vec4f(0.0);
  out.W = vec3f(0.0);
  let r = rnd3(vec3i(ii + 31337, U.tile.x + 4096, U.tile.y*8 + 32768 + U.tile.z));
  let p = (vec2f(U.tile.xy) + r.xy)*U.lod.x;
  if abs(p.x) > HALF - 4.0 || abs(p.y) > HALF - 4.0 {
    return out;
  }
  let hg = h_grad(p);
  let d = eye_to(p, hg.x);
  var win = sstep(U.lod.y*0.85, U.lod.y + 0.01, d)*(1.0 - sstep(U.lod.z*0.85, U.lod.z, d));
  if U.lod.y < 0.01 {
    win = sstep(6.0, 6.9, d)*(1.0 - sstep(U.lod.z*0.85, U.lod.z, d));
  }
  let a = nz(p/31.0);
  let b = nz(p/12.0 + 0.21);
  let red = sstep(0.50, 0.64, a.z*0.6 + b.x*0.4);
  let wht = sstep(0.57, 0.72, a.x*0.55 + b.z*0.45);
  var kind = select(select(select(-1, 1, r.z > 1.0 - wht*0.45), 0, r.z < red*0.75), -1, U.lod.y < 0.01 && ii >= 220);
  // the poppy field
  let dr = sstep(9.5, 9.5*0.45, distance(p, vec2f(194.5, 168.8)));
  if U.lod.y < 0.01 && kind < 0 && dr > 0.0 && fract(r.z*7.13) < dr*0.85 {
    kind = select(1, 0, fract(r.z*31.7) < 0.66);
  }
  if kind < 0 || win < 0.02 {
    return out;
  }
  let mk = mask_at(p);
  if mk.x < 1.5 || mk.y < 0.4 {
    return out;
  }
  let s = rnd3(vec3i(ii + 555, U.tile.x + 9, U.tile.y + U.tile.z*64 + 777));
  if bare(p, hg) {
    return out;
  }
  let w = wind_at(p);
  let h = (0.34 + 0.30*s.x)*(0.7 + 0.6*nz(p/3.3).x)*win*(1.0 + 0.35*dr);
  let fl = sin(F.cam.w*2.6 + s.z*6.28)*0.05;
  var c = vec3f(p.x, hg.x + h, p.y);
  let t1 = c.xz + (w.xy*0.55 + fl)*h;
  c.x = t1.x;
  c.z = t1.y;
  c.y -= dot(w.xy, w.xy)*0.16*h;
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  let sz = max(U.lod.w*(0.7 + 0.6*s.y), d*F.right.w*1.1)*win;
  out.pos = clip(F.vp*vec4f(c + (F.right.xyz*q.x + F.up.xyz*q.y*0.82)*sz, 1.0));
  out.U = q;
  out.K = vec4f(f32(kind), s.z*6.28, d, s.y);
  out.C = select(mix(vec3f(0.98, 0.97, 0.92), vec3f(0.98, 0.86, 0.30), step(0.80, s.y)), mix(vec3f(0.90, 0.24, 0.12), vec3f(0.97, 0.55, 0.14), step(0.68, s.y)), kind == 0);
  let lit = shadow_at(c)*mix(0.3, 1.0, cloud_shade_v(p));
  out.C = light(out.C, lit);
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
