struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) P: vec3f,
  @location(3) @interpolate(flat) K: vec4f,
  @location(4) @interpolate(flat) L: f32,
}

struct A {
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
}

// x, z, height, seed | size, tint, openness, base height or -1000
// 0 poppy, 1 daisy or cornflower, 2 bud or seed head, 3 water lily
override KIND: i32;
const PI = 3.14159;
var<private> q0: vec3f;
var<private> op: f32;
var<private> sd: f32;
var<private> tint: f32;

// a point of a petal in the frame of the flower: y up its axis, sizes in radii. u across, v outward, a its bearing, w its whorl
fn petal(u: f32, v_in: f32, a: f32, w: f32) -> vec3f {
  var v = v_in;
  let s = h3(vec3i(i32(a*50.0), i32(w), i32(sd*999.0)), 3);
  var r: f32;
  var y: f32;
  var b: f32;
  if KIND == 0 {
    v *= 1.0 - 0.17*pow(abs(u), 3.0) + 0.030*sin(u*8.0 + s.x*20.0) + 0.018*sin(u*21.0 + s.y*30.0);
    b = a + u*mix(0.98, 0.86, w)*(1.0 - 0.12*v);
    let cup = mix(1.55, 0.50, op)*(1.0 + 0.25*(s.z - 0.5));
    r = v*mix(0.70, 1.0, op);
    y = cup*(0.10*v + 0.52*v*v) + 0.03*w + v*v*(0.030*sin(b*15.0 + s.x*9.0) + 0.022*sin(b*27.0 + s.y*9.0)) + 0.10*v*v*u*u*(s.x - 0.3);
  } else if KIND == 3 {
    let l = mix(1.0, 0.62, w/2.0);
    b = a;
    let wd = 0.34*l*pow(max(sin(PI*pow(v, 0.72)), 0.0), 0.75);
    r = v*l*mix(0.95, 0.55, w/2.0);
    y = 0.05 + l*(mix(0.12, 0.75, w/2.0)*v + mix(0.10, 0.32, w/2.0)*v*v) + u*u*wd*0.45;
    return vec3f(sin(b)*r + cos(b)*u*wd, y, cos(b)*r - sin(b)*u*wd);
  } else if tint > 0.72 {
    // cornflower: trumpets with toothed mouths
    v *= 1.0 - 0.20*(0.5 + 0.5*cos(u*9.42))*sstep(0.5, 1.0, v);
    b = a + (s.x - 0.5)*0.25;
    let wd = mix(0.05, 0.30, pow(v, 1.6));
    r = v*(0.85 + 0.3*s.y);
    y = 0.30*v + 0.12*(s.z - 0.3)*v;
    return vec3f(sin(b)*r + cos(b)*u*wd, y - u*u*wd*0.35, cos(b)*r - sin(b)*u*wd);
  } else {
    // daisy
    b = a + (s.x - 0.5)*0.10;
    let wd = 0.125*pow(sin(PI*(0.10 + 0.78*v)), 0.55);
    r = 0.16 + v*(0.80 + 0.10*s.y);
    y = 0.10 + mix(0.55, 0.02, op)*v - 0.16*v*v*s.z;
    return vec3f(sin(b)*r + cos(b)*u*wd, y - u*u*0.02, cos(b)*r - sin(b)*u*wd);
  }
  return vec3f(sin(b)*r, y, cos(b)*r);
}

fn dome(a: f32, v: f32, rc: f32, hc: f32) -> vec3f {
  let t = v*PI*0.5;
  return vec3f(sin(a)*sin(t)*rc, hc*cos(t), cos(a)*sin(t)*rc);
}

fn urn(a: f32, v: f32, pod: f32) -> vec3f {
  var r: f32;
  var y: f32;
  if pod < 0.5 {
    r = 0.34*pow(sin(PI*clamp(v, 0.0, 1.0)), 0.72);
    y = mix(-0.05, 1.05, v);
  } else {
    r = select(select(0.36, 0.20, v < 0.86), 0.10 + 0.27*sin(PI*pow(v/0.78, 1.25)*0.86), v < 0.78);
    y = select(0.90 + (v - 0.86)*0.4, v*1.0, v < 0.86);
    if v > 0.97 {
      r = 0.0;
    }
  }
  return vec3f(sin(a)*r, y, cos(a)*r);
}

// what stands in the middle of the petals
fn heart(a: f32, v: f32) -> vec3f {
  if KIND == 2 {
    return urn(a, v, select(1.0, 0.0, tint < 0.55));
  }
  if KIND == 0 {
    return dome(a, v, 0.17, 0.30) + vec3f(0.0, 0.02, 0.0);
  }
  if KIND == 3 {
    return dome(a, v, 0.22, 0.22) + vec3f(0.0, 0.08, 0.0);
  }
  if tint > 0.72 {
    return dome(a, v, 0.20, 0.40);
  }
  return dome(a, v, 0.25, 0.20) + vec3f(0.0, 0.05, 0.0);
}

@vertex
fn vs(vert: A, @builtin(vertex_index) vi: u32) -> V {
  var out: V;
  out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
  out.P = vec3f(0.0);
  out.N = out.P;
  out.W = out.N;
  out.K = vec4f(0.0);
  out.L = 0.0;
  sd = vert.i0.w;
  op = vert.i1.z;
  tint = vert.i1.y;
  let s = h3(vec3i(i32(sd*4096.0), 7, KIND), 5);
  let hg = h_grad(vert.i0.xy);
  let w = wind_at(vert.i0.xy);
  let water = vert.i1.w > -999.0;
  let d = eye_to(vert.i0.xy, hg.x);
  let win = select(1.0 - sstep(6.2, 7.2, d), 1.0, water);
  if win < 0.02 {
    return out;
  }
  let h = vert.i0.z*win;
  let R = vert.i1.x*win;
  let up = vec3f(0, 1, 0);
  let root = vec3f(vert.i0.x, select(hg.x - 0.02, vert.i1.w, water), vert.i0.y);
  var C = vec3f(vert.i0.x, root.y + h, vert.i0.y);
  if !water {
    let t1 = C.xz + (w.xy*0.55 + sin(F.cam.w*2.6 + s.z*6.28)*0.05)*h;
    C.x = t1.x;
    C.z = t1.y;
    C.y -= dot(w.xy, w.xy)*0.16*h;
  } else {
    let t2 = C.xz + 0.02*vec2f(sin(F.cam.w*0.5 + s.x*9.0), cos(F.cam.w*0.4 + s.y*9.0));
    C.x = t2.x;
    C.z = t2.y;
  }
  let bud = KIND == 2 && vert.i1.y < 0.55;
  var A = select(normalize(up + vec3f(w.x, 0.0, w.y)*0.55 + F.sun.xyz*0.38 + vec3f(s.x - 0.5, 0.0, s.y - 0.5)*0.85), normalize(up + vec3f(s.x - 0.5, 0.0, s.y - 0.5)*0.25), water);
  if bud {
    A = normalize(-up + vec3f(s.x - 0.5, 0.0, s.y - 0.5)*0.7 + vec3f(w.x, 0.0, w.y)*0.3);
    C += vec3f(cos(s.z*6.28), 0.0, sin(s.z*6.28))*0.035;
  }
  let E1 = normalize(cross(A, select(vec3f(1, 0, 0), up, abs(A.y) < 0.95)));
  let E2 = cross(E1, A);
  var id = i32(vi);
  let k = id % 6;
  let c = vec2f(select(0.0, 1.0, k == 1 || k == 2 || k == 4), select(0.0, 1.0, k == 2 || k == 4 || k == 5));
  var P: vec3f;
  var N: vec3f;
  // the stem
  if id < 72 {
    if water {
      return out;
    }
    let t = 1.0 - pow(1.0 - (f32(id/6) + c.y)/12.0, 1.5);
    var q = 1.0 - t;
    var a = root;
    let b = root + up*h*0.55;
    let e = select(C - A*h*0.24, C + up*0.12, bud);
    let g = C;
    P = q*q*q*a + 3.0*q*q*t*b + 3.0*q*t*t*e + t*t*t*g;
    let T = normalize(q*q*(b - a) + 2.0*q*t*(e - b) + t*t*(g - e) + 1e-5);
    let V_ = normalize(P - F.cam.xyz);
    let S_ = normalize(cross(V_, T));
    let r = max(0.0019*(1.2 - 0.35*t)*select(1.0, 0.75, KIND == 1), distance(P, F.cam.xyz)*F.right.w*0.5);
    let fz = select(2.6, 1.0, KIND == 1);
    P += S_*(c.x*2.0 - 1.0)*r*fz;
    N = S_*(c.x*2.0 - 1.0)*0.8 - V_*0.6;
    out.P = vec3f((c.x*2.0 - 1.0)*fz, t*h/0.0022, 0.0);
  } else {
    id -= 72;
    var q = id/6;
    var L: vec3f;
    var L1: vec3f;
    var L2: vec3f;
    let e = 0.012;
    let np = select(select(select(0, 1152, KIND == 3), 252, KIND == 1), 720, KIND == 0);
    if id < np {
      var a: f32;
      var u: f32;
      var v: f32;
      var wh = 0.0;
      var m: f32;
      if KIND == 0 {
        let p = q/30;
        let i = q % 30;
        u = (f32(i % 6) + c.x)/3.0 - 1.0;
        v = (f32(i/6) + c.y)/5.0;
        wh = f32(p/2);
        a = f32(p % 2)*PI + wh*1.5708 + s.z*6.28;
      } else if KIND == 3 {
        let p = q/8;
        let i = q % 8;
        u = f32(i % 2) + c.x - 1.0;
        v = (f32(i/2) + c.y)/4.0;
        wh = f32(p/8);
        a = f32(p % 8)*0.7854 + wh*0.39 + s.z;
      } else {
        let p = q/3;
        let i = q % 3;
        let n = select(14.0, 9.0, vert.i1.y > 0.72);
        if f32(p) >= n {
          return out;
        }
        u = c.x*2.0 - 1.0;
        v = (f32(i) + c.y)/3.0;
        a = f32(p)*6.28318/n + s.z;
      }
      v = max(v, 0.004);
      L = petal(u, v, a, wh);
      L1 = petal(u + e, v, a, wh) - L;
      L2 = petal(u, v + e, a, wh) - L;
      out.P = vec3f(u, v, 1.0);
    } else {
      id -= np;
      q = id/6;
      let nv = select(3, 6, KIND == 2);
      if q >= 8*nv {
        return out;
      }
      var a = (f32(q % 8) + c.x)*0.785398;
      var v = (f32(q/8) + c.y)/f32(nv);
      L = heart(a, v);
      L1 = heart(a + e, v) - L;
      L2 = heart(a, min(v + e, 1.0)) - L;
      if dot(L1, L1) < 1e-9 {
        L1 = vec3f(cos(a), 0.0, -sin(a))*e;
      }
      out.P = vec3f(a, v, select(2.0, 3.0, KIND == 2));
    }
    let n = normalize(cross(L2, L1) + vec3f(0.0, 1e-7, 0.0));
    let M = mat3x3f(E1, A, E2);
    P = C + M*L*R;
    N = M*n;
  }
  out.pos = clip(F.vp*vec4f(P, 1.0));
  out.W = P;
  out.N = N;
  out.K = vec4f(f32(KIND), vert.i1.y, s.x, R);
  out.L = shadow_at(C + up*0.05)*mix(0.3, 1.0, cloud_shade_v(vert.i0.xy));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  var n = normalize(frag.N);
  let V_ = normalize(F.cam.xyz - frag.W);
  if dot(n, V_) < 0.0 {
    n = -n;
  }
  // px: a pixel, in radii of the flower
  let d = distance(frag.W, F.cam.xyz);
  let px = d*F.right.w/frag.K.w;
  let u = frag.P.x;
  let v = frag.P.y;
  var line = 0.0;
  var thin = 0.0;
  let part = i32(frag.P.z + 0.5);
  let kd = i32(frag.K.x + 0.5);
  var c: vec3f;
  var al = 1.0;
  if part == 0 {
    c = mix(vec3f(0.38, 0.48, 0.19), vec3f(0.54, 0.62, 0.27), step(0.1, dot(n, F.sun.xyz)));
    thin = 0.45;
    // the stem of a poppy is hairy, and the hairs catch the light
    let s = abs(u) - 1.0;
    if s > 0.0 {
      let sd = select(0.5, 0.0, u > 0.0);
      let k = v*0.55 + sd - s*0.35;
      let w = (1.0 - s/1.6)*(0.5 + 0.5*h3(vec3i(i32(floor(k)), i32(sd*2.0), 3), 8).x);
      al = cov(abs(fract(k) - 0.5)*1.8, 0.16*step(0.12, w), fwidth(v) + 0.08)*step(s, w*1.6);
      c = vec3f(0.62, 0.66, 0.40);
      thin = 1.0;
      if al < 0.05 {
        discard;
      }
    }
  } else if part == 1 {
    thin = 1.0;
    let fan = abs(fract(u*select(select(1.5, 2.5, kd == 3), 6.5, kd == 0) + 0.5) - 0.5)/select(select(1.5, 2.5, kd == 3), 6.5, kd == 0)*v;
    if kd == 0 {
      c = mix(vec3f(0.74, 0.10, 0.07), vec3f(0.93, 0.24, 0.11), sstep(0.20, 0.62, v));
      c = mix(c, vec3f(0.98, 0.43, 0.18), step(0.80, frag.K.y)*0.75);
      // crumpled silk, in two tones, with a pale hem
      let wv = sin(u*8.0 + frag.K.z*9.0)*0.6 + sin(u*17.0 + v*3.0 + frag.K.z*20.0)*0.4;
      c *= mix(0.80, 1.06, sstep(-0.12, 0.02, wv + (v - 0.55)*0.9));
      c = mix(c, c*1.16 + vec3f(0.03, 0.06, 0.03), sstep(0.02, 0.05, v - 0.86 - 0.035*sin(u*11.0 + frag.K.z*30.0)));
      let bl = sstep(0.27, 0.22, v + 0.05*sin(u*7.0) + 0.02*sin(u*19.0));
      c = mix(c, vec3f(0.13, 0.05, 0.11), bl);
      thin *= 1.0 - bl*0.8;
      line = cov(fan, 0.0032, px)*sstep(0.02, 0.008, px)*0.42*sstep(1.0, 0.55, v) + 0.30*cov(1.0 - v, 0.010, px)*sstep(0.03, 0.01, px);
    } else if kd == 3 {
      c = mix(vec3f(0.97, 0.70, 0.74), vec3f(0.99, 0.95, 0.92), sstep(0.95, 0.35, v + frag.K.z*0.4));
      line = cov(fan, 0.004, px)*0.25;
    } else if frag.K.y > 0.72 {
      c = mix(vec3f(0.25, 0.28, 0.68), vec3f(0.36, 0.47, 0.88), sstep(0.3, 0.6, v));
      line = cov(fan, 0.006, px)*0.35;
    } else {
      c = mix(vec3f(0.90, 0.90, 0.80), vec3f(0.99, 0.99, 0.95), sstep(0.1, 0.35, v));
      line = cov(abs(abs(u) - 0.42), 0.05, px*7.0)*0.20*sstep(0.95, 0.6, v);
      thin = 0.8;
    }
  } else if part == 2 {
    if kd == 0 {
      c = mix(vec3f(0.46, 0.50, 0.26), vec3f(0.15, 0.09, 0.14), sstep(0.45, 0.55, v + 0.10*sin(u*8.0)));
      line = sstep(0.6, 0.9, cos(u*8.0))*step(v, 0.45)*0.7;
    } else if kd == 3 {
      c = mix(vec3f(0.96, 0.76, 0.22), vec3f(0.90, 0.55, 0.14), step(0.4, fract(u*2.5 + v*3.0)));
    } else if frag.K.y > 0.72 {
      c = mix(vec3f(0.30, 0.20, 0.52), vec3f(0.44, 0.32, 0.70), step(0.5, fract(u*2.6 + v*2.0)));
    } else {
      c = mix(vec3f(0.90, 0.62, 0.10), vec3f(1.0, 0.80, 0.20), step(0.5, fract(u*2.55 + floor(v*5.0)*0.5)));
      c *= mix(1.0, 0.80, sstep(0.7, 1.0, v));
    }
  } else if frag.K.y < 0.55 {
    // some buds have begun to split
    c = mix(vec3f(0.33, 0.43, 0.18), vec3f(0.50, 0.58, 0.27), sstep(0.4, 0.45, 0.5 + 0.5*sin(u*2.0 + 1.0)));
    line = cov(abs(fract(u*2.2 + v*1.7) - 0.5)*0.3, 0.006, px)*0.5 + cov(abs(sin(u*0.5))*0.3, 0.012, px)*0.8;
    c = mix(c, vec3f(0.93, 0.28, 0.13), sstep(0.10, 0.05, abs(sin(u*0.5)))*step(0.62, frag.K.z)*step(0.25, v));
  } else {
    c = mix(vec3f(0.55, 0.54, 0.33), vec3f(0.70, 0.67, 0.44), step(0.5, fract(u*1.2732)));
    c = mix(c, vec3f(0.45, 0.38, 0.26), step(0.86, v));
    line = cov(abs(fract(u*1.2732) - 0.5)*0.25, 0.006, px)*0.6;
  }
  // petals let the light through: from below they glow
  let nl = dot(n, F.sun.xyz);
  let front = sstep(0.0, 0.05, nl);
  let tl = sstep(0.0, 0.30, -nl)*thin*(1.0 - F.sun.w);
  var col = light(c*mix(1.0, 0.86, sstep(0.5, 0.45, nl)*front), front*frag.L);
  col += c*c*vec3f(1.35, 1.05, 0.80)*F.c_sun.xyz*tl*frag.L*0.95;
  if part == 0 {
    let s = sstep(0.35, 0.95, abs(u))*sstep(-0.25, 0.35, nl);
    col = mix(col, vec3f(0.66, 0.74, 0.34)*F.c_sun.xyz*mix(0.55, 1.0, frag.L), s*0.8*(1.0 - F.sun.w));
  }
  col = mix(col, F.c_ink.xyz*0.4 + col*0.25, line);
  out = put(fog_it(col, frag.W), n, select(select(0.7, 0.62, part == 1), 0.10, part == 0));
  out.c.w = al;
  return out;
}
