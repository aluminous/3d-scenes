struct V {
  @builtin(position) pos: vec4f,
  @location(0) C: vec3f,
  @location(1) U: vec2f,
  @location(2) @interpolate(flat) N: vec3f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> V {
  var out: V;
  out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
  out.C = vec3f(0.0);
  out.U = vec2f(0.0);
  out.N = vec3f(0.0, 1.0, 0.0);
  let r = rnd3(vec3i(i32(ii)/9, 411, 7));
  let s = rnd3(vec3i(i32(ii), 412, 8));
  let q = rnd3(vec3i(i32(ii), 413, 9));
  let a = r.x*6.2832;
  let T = mix(-3.4, 0.6, r.y*r.y*0.6 + r.y*0.4);
  // kept clear of the landing
  let bed = sstep(0.40, 0.52, nz(vec2f(a*0.39 + 0.21, 0.37)).x)*sstep(0.34, 0.60, abs(mod1(a - 1.50 + 3.1416, 6.2832) - 3.1416)) + sstep(0.16, 0.06, abs(a - 2.10));
  if r.z > bed {
    return out;
  }
  let p = on_shore(a, T) + (s.xy - 0.5)*vec2f(0.9, 0.9);
  let hg = h_grad(p);
  let rush = q.x < 0.13;
  var h = select(1.05 + 1.15*s.z, 1.55 + 0.75*s.z, rush)*mix(0.75, 1.15, nz(p/9.0).x);
  let d = eye_to(p, TARN.y);
  let root = vec3f(p.x, min(hg.x, TARN.y + 0.4), p.y);
  let w = wind_at(p);
  h += max(0.0, TARN.y - hg.x);
  let lean = (w.xy*0.42 + F.wind.xy*sin(F.cam.w*(1.5 + q.y) + q.z*6.28)*(0.03 + 0.05*w.z))*select(1.0, 0.55, rush) + (q.yz - 0.5)*select(0.62, 0.16, rush);
  let row = i32(vi)/2;
  let N = 9.0;
  let t = f32(row)/N;
  let side = select(f32(i32(vi) & 1)*2.0 - 1.0, 0.0, row == 9);
  var P = root + vec3f(lean.x*t*t*h, h*t*(1.0 - 0.16*dot(lean, lean)*t), lean.y*t*t*h);
  if !rush {
    P.y -= 0.22*h*pow(max(t - 0.62, 0.0)/0.38, 2.0)*q.y;
  }
  var wd = select(0.0135*(0.7 + 0.6*q.z)*(1.0 - pow(t, 2.6)*0.93), select(0.0055, 0.019, t > 0.72 && t < 0.93), rush);
  wd = max(wd, d*F.right.w*0.5*select(1.0 - t*0.7, 1.0, rush));
  let V_ = normalize(root - F.cam.xyz);
  let sd = normalize(cross(V_, vec3f(0, 1, 0)) + vec3f(cos(q.z*6.28), 0.0, sin(q.z*6.28))*select(0.45, 0.0, rush));
  P += sd*side*wd;
  out.pos = clip(F.vp*vec4f(P, 1.0));
  let lit = mix(0.35, 1.0, shadow_at(root + vec3f(0.0, h*0.6, 0.0)))*mix(0.35, 1.0, cloud_shade_v(p));
  let bk = pow(sat(dot(V_, F.sun.xyz)), 4.0)*(1.0 - F.sun.w);
  var c = mix(vec3f(0.40, 0.52, 0.20), vec3f(0.66, 0.68, 0.27), s.z);
  c = mix(c, vec3f(0.80, 0.70, 0.38), step(0.80, q.y)*0.8)*mix(0.42, 1.12, sstep(0.0, 0.75, t))*(1.0 + bk*0.6*lit);
  if rush {
    c = mix(vec3f(0.38, 0.44, 0.20), vec3f(0.52, 0.54, 0.26), t);
    if t > 0.72 && t < 0.93 {
      c = vec3f(0.36, 0.21, 0.13)*select(0.85, 1.25, side > 0.0);
    } else if t >= 0.93 {
      c = vec3f(0.62, 0.52, 0.32);
    }
  }
  c *= step(0.12, s.x)*0.45 + 0.55;
  out.C = fog_it(light(c, lit), root);
  out.U = vec2f(side, d);
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let e = sstep(0.55, 0.95, abs(frag.U.x))*sstep(9.0, 2.0, frag.U.y);
  out = put(frag.C*(1.0 - 0.42*e), frag.N, 0.0);
  return out;
}
