struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) E: vec3f,
  @location(3) @interpolate(flat) R: vec4f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) instance: u32) -> V {
  var out: V;
  let U = tile_of(instance);
  let ii = number_in(instance);
  out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
  out.W = vec3f(0.0);
  out.N = vec3f(0.0, 1.0, 0.0);
  out.E = vec3f(0.0);
  out.R = vec4f(0.0);
  let id = U.tile.xy*vec2i(5, 10) + vec2i(ii % 5, ii/5);
  var h: f32;
  var r: vec3f;
  if laid(id, SA, 3, &h, &r) < 0.5 {
    return out;
  }
  let c = 0.5 + (h3(vec3i(id, 0), 3).xy - 0.5)*0.85;
  let C = (vec2f(id) + c)*SA;
  let d = distance(C, F.cam.xz);
  if d > NEAR3D {
    return out;
  }
  let ty = mask4(C).z;
  let v = i32(vi);
  var ring: i32;
  var sg: i32;
  if v < 48 {
    let k = v % 3;
    ring = min(k, 1);
    sg = v/3 + select(k, 0, k == 2);
  } else {
    let q = (v - 48)/6;
    let k = (v - 48) % 6;
    let o = array<vec2i, 6>(vec2i(0, 0), vec2i(0, 1), vec2i(1, 1), vec2i(0, 0), vec2i(1, 1), vec2i(1, 0))[k];
    ring = 1 + q/16 + o.y;
    sg = q % 16 + o.x;
  }
  let a = f32(sg % 16)*0.392699;
  let jo = gap_of(r, ty);
  var acc = 0.0;
  let dir = vec2f(cos(a), sin(a));
  for (var i = 0; i < 9; i++) {
    if i == 4 {
      continue;
    }
    let o = vec2i(i % 3, i/3) - 1;
    let w = vec2f(o) + 0.5 + (h3(vec3i(id + o, 0), 3).xy - 0.5)*0.85 - c;
    let q = w/SA;
    let g = dot(dir, q)/max(0.5*dot(w, w) - jo*length(q), 0.001);
    if g > 0.0 {
      acc += pow(g, 14.0);
    }
  }
  let R = pow(acc, -1.0/14.0)*(0.86 + 0.17*nz(C*0.37 + dir*0.06).x + 0.10*nz(C*0.71 + dir*0.17).z);
  let H = mix(0.030, 0.125, ty)*h*sstep(NEAR3D, NEAR3D*0.78, d);
  let rad = select(select(select(select(R + 0.012, R, ring == 3), max(R - 0.028, R*0.86), ring == 2), R*0.66, ring == 1), 0.0, ring == 0);
  let y = select(select(select(-0.4, 0.62, ring == 3), 0.93, ring == 2), 1.0, ring < 2);
  let tl = (h3(vec3i(id, 2), 3).xy - 0.5)*0.20*ty;
  let q = C + dir*rad;
  var p = q;
  for (var i = 0; i < 3; i++) {
    p = q - (wander(p) - p);
  }
  let hg = h_grad(p);
  let o3 = vec3f(dir.x, 0.0, dir.y);
  let up = normalize(vec3f(-hg.y - tl.x, 1.0, -hg.z - tl.y));
  var pick: f32;
  if ring < 3 {
    pick = (nz(p*0.8 + r.xy).x - 0.5)*0.5;
  } else {
    pick = 0.0;
  }
  out.W = vec3f(p.x, hg.x + (y + pick)*H + select(0.0, dot(tl, p - C)*step(0.01, H), ring < 4), p.y);
  out.N = select(select(select(select(normalize(o3 + up*0.05), normalize(up*0.40 + o3), ring == 3), normalize(up + o3*0.22), ring == 2), up, ring == 1), up, ring == 0);
  out.E = vec3f(q, f32(ring));
  out.R = vec4f(r, ty);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let n = normalize(frag.N);
  let r = frag.R.xyz;
  let ty = frag.R.w;
  let d = distance(frag.W, F.cam.xyz);
  let px = d*F.right.w;
  let p = frag.W.xz;
  var c = stone_col(ty, r);
  // marks run along the stone, each stone turned its own way
  let an = (r.x - 0.5)*1.1;
  var s = mat2x2f(cos(an), sin(an), -sin(an), cos(an))*p;
  s.y += frag.W.y*1.6;
  let q = textureSample(t_noise, s_noise, s*vec2f(0.95, 2.9) + r.xy*7.0);
  let q2 = textureSample(t_noise, s_noise, s*vec2f(0.42, 1.7) + r.yz*5.0);
  let q3 = textureSample(t_noise, s_noise, s*vec2f(2.4, 6.1) + r.zx*3.0);
  let v = dot(normalize(n + vec3f(q.x - 0.5, 0.0, q.z - 0.5)*0.7), F.sun.xyz) + (q3.x - 0.5)*0.34 + (q2.z - 0.5)*0.25;
  c = mix(c, c*vec3f(0.87, 0.84, 0.83), sstep(0.54, 0.56, q.z)*0.85);
  c = mix(c, c*1.07 + 0.025, sstep(0.57, 0.59, q2.x));
  c = mix(c, c*vec3f(0.90, 0.97, 0.84), step(0.55, r.y)*0.8);
  let rim = sstep(1.3, 2.2, frag.E.z);
  c = mix(c, vec3f(0.42, 0.48, 0.21), sstep(0.70, 0.74, q2.y*0.35 + q3.z*0.45 + rim*0.22 + r.y*0.16)*sstep(0.3, 0.8, ty)*0.8);
  c *= 0.72 + 0.15*sstep(0.40, 0.43, v) + 0.17*sstep(0.78, 0.81, v);
  // worn, paler arris
  c *= 1.0 + 0.16*sstep(1.55, 1.95, frag.E.z)*sstep(2.35, 2.05, frag.E.z)*sstep(0.42, 0.52, q3.y);
  let side = sstep(0.72, 0.55, n.y);
  let cw = fwidth(q2.x)*1.1 + 0.002;
  let cr = cov(abs(q2.x - 0.47), 0.0035, cw)*sstep(0.50, 0.60, q3.w*0.25 + q.y*0.3 + q.z*0.6)*sstep(0.12, 0.03, cw);
  let gl = frag.W.y*42.0 + q.x*3.0;
  let gw = fwidth(gl);
  let st = side*sstep(0.10 + gw, 0.02, abs(fract(gl) - 0.5))*sstep(0.45, 0.55, q3.z)*sstep(0.6, 0.2, gw);
  let lit = sstep(-0.02, 0.05, v)*shadow_at(frag.W + n*0.1)*mix(0.25, 1.0, cloud_shade(p));
  var col = mix(c*vec3f(1.22, 1.02, 1.02)*F.c_shade.xyz, c*F.c_sun.xyz, lit);
  let N = 0.62*F.sun.w;
  col = mix(col, dot(col, vec3f(0.3, 0.59, 0.11))*vec3f(0.82, 1.0, 1.12), N);
  col *= 1.0 - 0.45*sstep(3.0, 3.8, frag.E.z);
  col = mix(col, F.c_ink.xyz*0.5 + col*0.18, max(cr*0.8, st*0.6));
  out = put(fog_it(col, frag.W), n, 0.85);
  return out;
}
