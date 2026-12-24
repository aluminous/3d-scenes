struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) P: vec3f,
  @location(3) @interpolate(flat) K: vec4f,
}

// place, size | heading, climb, bank, beat | how hard it beats, seed, turn of the head
const PI = 3.14159;
const BR = array<f32, 15>(0.003, 0.0085, 0.0125, 0.0235, 0.0325, 0.0335, 0.032, 0.0365, 0.046, 0.054, 0.057, 0.054, 0.045, 0.030, 0.013);
const BY = array<f32, 15>(-0.004, 0.002, 0.004, 0.007, 0.009, 0.009, 0.008, 0.004, -0.002, -0.006, -0.008, -0.007, -0.003, 0.002, 0.004);
var<private> amp: f32;
var<private> ph: f32;
var<private> hd: f32;

fn tab(v: f32, y: bool) -> f32 {
  let t = clamp(v, 0.0, 1.0)*13.999;
  let i = i32(t);
  let f = t - f32(i);
  return select(mix(BR[i], BR[i + 1], f), mix(BY[i], BY[i + 1], f), y);
}

fn body(a: f32, v: f32) -> vec3f {
  let r = tab(v, false);
  let z = mix(0.305, -0.245, v);
  var p = vec3f(sin(a)*r*mix(0.72, 1.0, sstep(0.05, 0.2, v)), cos(a)*r*select(0.94, 1.08, cos(a) < 0.0) + tab(v, true), z);
  let t = hd*sstep(0.36, 0.20, v);
  let c = cos(t);
  let s = sin(t);
  p.z -= 0.17;
  let t1 = mat2x2f(c, -s, s, c)*p.xz;
  p.x = t1.x;
  p.z = t1.y;
  p.z += 0.17;
  return p;
}

// the wing: s from shoulder to tip, c from the leading edge back. Arm and hand bend at the wrist, the tips lag behind the stroke
fn wing(s: f32, c: f32) -> vec3f {
  let beat = sin(ph);
  let lag = sin(ph - 1.05);
  let a1 = mix(0.24, 0.10 + 0.62*beat, amp);
  let a2 = mix(-0.33, -0.20 + 0.46*lag, amp);
  var x = 0.030;
  var y = 0.034;
  for (var i = 0; i < 8; i++) {
    let q = s*(f32(i) + 0.5)/8.0;
    let g = a1 + a2*sstep(0.30, 0.58, q) - mix(-0.10, 0.30*cos(ph), amp)*q*q;
    x += cos(g)*s*0.0875;
    y += sin(g)*s*0.0875;
  }
  let w = max(s - 0.42, 0.0)/0.58;
  let le = select(0.124 - 0.306*pow(w, 1.55), mix(0.062, 0.124, sstep(0.0, 0.42, s)), s < 0.42);
  let te = select(mix(-0.082, -0.186, pow(w, 1.12)), mix(-0.118, -0.082, s/0.42), s < 0.42);
  let ch = le - te;
  // the hand folds a little on the way up
  let sw = mix(1.0, 0.82, amp*sstep(-0.2, 0.9, cos(ph + 0.5))*w);
  y += ch*(0.34*c*(1.0 - c)*mix(1.0, 0.5, w) - (c - 0.25)*mix(0.05, 0.34*cos(ph)*s, amp));
  return vec3f(x*sw, y, mix(le, te, c));
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @location(3) A: vec4f, @location(4) B: vec4f, @location(5) C: vec4f) -> V {
  var out: V;
  amp = C.x;
  ph = B.w;
  hd = C.z;
  var id = i32(vi);
  let k = id % 6;
  let q = vec2f(select(0.0, 1.0, k == 1 || k == 2 || k == 4), select(0.0, 1.0, k == 2 || k == 4 || k == 5));
  var P: vec3f;
  var U_: vec3f;
  var V_: vec3f;
  let e = 0.01;
  var sd = 1.0;
  if id < 1344 {
    let i = id/6;
    let a = (f32(i % 16) + q.x)*PI/8.0;
    let v = (f32(i/16) + q.y)/14.0;
    P = body(a, v);
    U_ = body(a + e, v) - P;
    V_ = body(a, min(v + e, 1.0)) - body(a, min(v + e, 1.0) - e);
    out.P = vec3f(a, v, 0.0);
  } else if id < 2784 {
    id -= 1344;
    let i = id/6 % 120;
    sd = select(-1.0, 1.0, id < 720);
    var s = (f32(i % 20) + q.x)/20.0;
    let c = (f32(i/20) + q.y)/6.0;
    s = mix(s, s*s*(3.0 - 2.0*s), 0.3);
    P = wing(s, c);
    U_ = wing(min(s + e, 1.0), c) - wing(min(s + e, 1.0) - e, c);
    V_ = wing(s, c + e) - P;
    out.P = vec3f(s, c, 1.0);
  } else {
    id -= 2784;
    let i = id/6;
    let u = (f32(i % 8) + q.x)/4.0 - 1.0;
    let v = (f32(i/8) + q.y)/2.0;
    let a = u*mix(0.20, 0.44, amp*0.5 + 0.2);
    P = vec3f(sin(a)*(0.05 + v*0.125), 0.006 - 0.010*v - abs(u)*0.012*v, -0.175 - cos(a)*(0.05 + v*0.125));
    U_ = vec3f(cos(a), 0.0, sin(a));
    V_ = vec3f(sin(a), -0.08, -cos(a));
    out.P = vec3f(u, v, 2.0);
  }
  var N = normalize(cross(U_, V_) + vec3f(0.0, 1e-7, 0.0));
  P.x *= sd;
  N.x *= sd;
  N *= sd;
  if out.P.z < 0.5 {
    N = -N;
  }
  // the body rises as the wings go down
  P.y -= amp*sin(ph)*0.022;
  let cy = cos(B.x);
  let sy = sin(B.x);
  let cp = cos(B.y);
  let sp = sin(B.y);
  let cb = cos(B.z);
  let sb = sin(B.z);
  let F_ = vec3f(sy*cp, sp, -cy*cp);
  let R0 = vec3f(cy, 0.0, sy);
  let U0 = cross(R0, F_);
  let R = R0*cb + U0*sb;
  let Up = U0*cb - R0*sb;
  out.W = A.xyz + (R*P.x + Up*P.y + F_*P.z)*A.w;
  out.N = R*N.x + Up*N.y + F_*N.z;
  out.K = vec4f(Up, C.y);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  var n = normalize(frag.N);
  let V_ = normalize(F.cam.xyz - frag.W);
  let top = dot(frag.K.xyz, V_) > 0.0;
  let d = distance(frag.W, F.cam.xyz);
  let px = d*F.right.w;
  var line = 0.0;
  var al = 1.0;
  var thin = 0.0;
  let ink = 0.75;
  var c: vec3f;
  let part = i32(frag.P.z + 0.5);
  if part == 0 {
    if dot(n, V_) < 0.0 {
      n = -n;
    }
    let a = frag.P.x;
    let v = frag.P.y;
    let sa = sin(a);
    let ca = cos(a);
    c = vec3f(0.985, 0.985, 0.97);
    // the grey of the back
    c = mix(c, vec3f(0.70, 0.75, 0.81), sstep(0.02, 0.03, ca - 0.42 - 0.30*sstep(0.62, 0.40, v))*sstep(0.43, 0.45, v)*sstep(0.985, 0.93, v));
    if v < 0.142 + 0.02*ca {
      c = mix(vec3f(0.96, 0.72, 0.18), vec3f(0.88, 0.24, 0.12), sstep(0.030, 0.026, length(vec2f(v - 0.055, (ca + 0.75)*0.045))));
      line = cov(abs(ca + 0.12)*0.012, 0.0011, px)*0.9*step(0.012, v);
    }
    let q = vec2f((v - 0.212)*0.55, (ca - 0.30)*0.036);
    let r = length(q);
    if abs(sa) > 0.5 {
      c = mix(c, vec3f(0.93, 0.70, 0.16), sstep(0.0098, 0.0088, r));
      c = mix(c, vec3f(0.07, 0.08, 0.10), sstep(0.0072, 0.0062, r));
      c = mix(c, vec3f(1.0), sstep(0.0024, 0.0016, length(q - vec2f(-0.0018, 0.0020))));
    }
  } else if part == 1 {
    // whichever side we see, light falls on it
    let s = frag.P.x;
    let k = frag.P.y;
    let sm = frag.K.w;
    if dot(n, V_) < 0.0 {
      n = -n;
    }
    let w = max(s - 0.42, 0.0)/0.58;
    let N = select(11.0, 13.0, s < 0.42);
    let x = select(w*N + 13.0*step(9.0, N), s/0.42*N, s < 0.42);
    let f = fract(x);
    let fd = abs(f - 0.5)*2.0;
    let cw = 0.70/select(19.0, 31.0, s < 0.42);
    let edge = 1.0 - select(0.10*(0.6 + w), 0.055, s < 0.42)*fd*fd - select(0.0, 0.05*sstep(0.8, 1.0, f), s > 0.42);
    al = clamp((edge - k)/max(fwidth(k), 1e-4) + 0.5, 0.0, 1.0);
    if al < 0.02 {
      discard;
    }
    // small feathers lie over the root of the long ones
    let cv = 0.40 + 0.05*sqrt(max(0.0, 1.0 - pow(abs(fract(x*1.6) - 0.5)*2.0, 2.0))) - 0.10*w;
    let tip = sstep(0.775, 0.785, s - 0.035*(1.0 - k) + 0.012*fd);
    c = select(mix(vec3f(0.93, 0.94, 0.95), vec3f(0.985, 0.985, 0.97), step(k, cv)), mix(vec3f(0.67, 0.72, 0.79), vec3f(0.74, 0.785, 0.84), step(k, cv)), top);
    c = mix(c, vec3f(0.99), sstep(0.0, 0.01, k - 0.84 + 0.03*fd)*step(s, 0.66));
    c = mix(c, vec3f(0.99), sstep(0.075, 0.055, k)*step(s, 0.55));
    c = mix(c, select(vec3f(0.24, 0.25, 0.29), vec3f(0.13, 0.14, 0.17), top), tip);
    c = mix(c, vec3f(0.98), tip*sstep(0.017, 0.013, length(vec2f((s - 0.925)*0.70, (k - 0.62)*0.030))));
    c = mix(c, vec3f(0.97), sstep(0.0, 0.02, k - edge + 0.055)*tip);
    let lw = min(f, 1.0 - f)*cw;
    line = cov(lw, 0.0010, px)*sstep(cv + 0.02, cv + 0.10, k)*0.62 + cov(abs(k - cv)*0.14, 0.0010, px)*0.40*(1.0 - tip);
    line *= 1.0 - 0.6*tip;
    thin = sstep(0.30, 0.55, k)*(1.0 - tip*0.8);
  } else {
    if dot(n, V_) < 0.0 {
      n = -n;
    }
    let f = fract((frag.P.x + 1.0)*3.5);
    let ed = 0.985 - 0.10*pow(abs(f - 0.5)*2.0, 2.0);
    al = clamp((ed - frag.P.y)/max(fwidth(frag.P.y), 1e-4) + 0.5, 0.0, 1.0);
    if al < 0.02 {
      discard;
    }
    c = vec3f(0.985, 0.985, 0.97);
    line = cov(min(f, 1.0 - f)*0.022, 0.0009, px)*0.5;
    thin = 0.8;
  }
  let nl = dot(n, F.sun.xyz);
  let lit = sstep(0.02, 0.07, nl)*mix(0.45, 1.0, cloud_shade(frag.W.xz));
  let up = 0.5 + 0.5*n.y;
  var col = light(c, mix(0.24, 1.0, lit));
  // the sun comes through the flight feathers
  col += c*F.c_sun.xyz*vec3f(1.0, 0.93, 0.78)*(1.0 - F.sun.w)*thin*0.36*sstep(0.0, 0.35, -nl);
  // and sea and grass throw some back from below
  col += c*vec3f(0.05, 0.08, 0.07)*(1.0 - up)*(1.0 - lit)*F.c_sun.xyz;
  col = mix(col, F.c_ink.xyz*0.5 + col*0.2, line*sstep(26.0, 9.0, d));
  out = put(fog_it(col, frag.W), n, ink*sstep(30.0, 9.0, d));
  out.c.w = al;
  return out;
}
