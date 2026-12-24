struct V {
  @builtin(position) pos: vec4f,
  @location(0) C: vec3f,
  @location(1) U: vec2f,
  @location(2) @interpolate(flat) N: vec3f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) instance: u32) -> V {
  var out: V;
  let U = tile_of(instance);
  let ii = number_in(instance);
  out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
  out.C = vec3f(0.0);
  out.U = vec2f(0.0);
  out.N = vec3f(0.0, 1.0, 0.0);
  let r = rnd3(vec3i(ii + 91, U.tile.x + 4096, U.tile.y*8 + 32768 + U.tile.z));
  // blades come in tufts: every sixth instance number shares a root
  let tr = rnd3(vec3i(ii/7 + 40961, U.tile.x + 4096, U.tile.y*8 + 32768 + U.tile.z));
  let c = (vec2f(U.tile.xy) + tr.xy)*U.lod.x;
  let p = c + (r.xy - 0.5)*0.13;
  if abs(p.x) > HALF - 2.0 || abs(p.y) > HALF - 2.0 {
    return out;
  }
  let mk = mask4(p);
  if mk.y < 0.03 {
    return out;
  }
  // un: under the tall grass, only near the eye
  let hg = h_grad(p);
  let w = rough_path(p, mk);
  let d = eye_to(p, hg.x);
  let un = sstep(1.7, 2.1, max(w, mk.x - 1.4));
  let win = sstep(U.lod.z, U.lod.z*0.7, d)*mix(1.0, sstep(10.5, 7.0, d), un);
  if win < 0.05 {
    return out;
  }
  // deep in the path only the joints are green
  let in_ = sstep(0.85, 0.45, w);
  if in_ > 0.02 && tr.z > mix(0.10, 0.62, sstep(0.45, 0.95, mk.z)) + 0.9*(1.0 - in_) {
    return out;
  }
  if on_slab(c) > 0.4 {
    return out;
  }
  let s = rnd3(vec3i(ii + 777, U.tile.x + 99, U.tile.y + U.tile.z*512 + 5555));
  let root = vec3f(p.x, hg.x - 0.01, p.y);
  let n = normalize(vec3f(-hg.y, 1.0, -hg.z));
  var h = mix(0.105, 0.20, sstep(0.6, 1.5, w))*(0.5 + s.x)*win*(1.0 + 0.25*un);
  let wi = wind_at(p);
  let out_ = (p - c)*7.0;
  var lean = wi.xy*0.5 + out_*0.9 + F.wind.xy*sin(F.cam.w*(3.0 + s.y*2.0) + s.z*6.28)*0.06*(1.0 + wi.z);
  for (var i = 0; i < 8; i++) {
    let v = p - F.touch[i].xy;
    let q = F.touch[i].z*exp(-dot(v, v)*1.6);
    lean += v/(length(v) + 0.05)*q;
    h *= 1.0 - 0.3*q;
  }
  let row = i32(vi)/2;
  let rows = i32(U.lod2.y);
  let t = f32(row)/f32(rows);
  let side = select(f32(i32(vi) & 1)*2.0 - 1.0, 0.0, row == rows);
  var P = root + vec3f(lean.x*t*t, t*(1.0 - 0.22*dot(lean, lean)*t), lean.y*t*t)*h;
  let V_ = normalize(root - F.cam.xyz);
  let sd = normalize(cross(V_, vec3f(0, 1, 0)) + vec3f(cos(s.z*6.28), 0.0, sin(s.z*6.28))*0.6);
  P += sd*side*max(0.0042*(0.7 + 0.7*s.y), d*F.right.w*0.55)*(1.0 - pow(t, 1.6)*0.86);
  out.pos = clip(F.vp*vec4f(P, 1.0));
  let lit = sstep(-0.06, 0.14, dot(n, F.sun.xyz))*shadow_at(root + vec3f(0.0, 0.09, 0.0))*mix(0.25, 1.0, cloud_shade_v(p));
  var b = grass_col(nz(p/170.0).x, nz(p/43.0).x, nz(p/170.0).z)*mix(0.82, 1.14, floor(tr.x*3.0)/2.0);
  b = mix(b, vec3f(0.80, 0.72, 0.36), step(0.93, s.y)*0.7);
  out.C = fog_it(light(mix(b*vec3f(0.36, 0.46, 0.42), b*1.12, sstep(0.0, 0.8, t))*mix(1.0, 0.45, step(s.x, 0.14))*mix(1.0, 0.78, un), lit), root);
  out.U = vec2f(side, d);
  out.N = n;
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let e = sstep(0.55, 0.95, abs(frag.U.x))*sstep(9.0, 2.0, frag.U.y);
  out = put(frag.C*(1.0 - 0.42*e), frag.N, 0.0);
  return out;
}
