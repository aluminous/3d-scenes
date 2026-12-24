struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) D: f32,
}

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) D: f32,
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  out.W = vert.P;
  out.N = vert.N;
  out.D = vert.D;
  out.pos = clip(F.vp*vec4f(vert.P, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let n = normalize(frag.N);
  let V_ = normalize(F.cam.xyz - frag.W);
  let p = frag.W.xz;
  let d = distance(frag.W, F.cam.xyz);
  let cs = mix(cloud_shade(p), cloud_far(p), sstep(420.0, 640.0, length(p)));
  var ink = 0.0;
  var c: vec3f;
  let bay = max(abs(p.x), abs(p.y)) < HALF - 0.5 && p.x > 200.0 && frag.W.y < -37.0;
  var D_: f32;
  if bay {
    D_ = h_grad(p).x + 40.0;
  } else {
    D_ = frag.D;
  }
  // sea, stroked in bands that keep their size on the page
  if D_ < 0.0 || bay {
    let v = p - F.cam.xz;
    let th = (F.cam.y - frag.W.y)/d;
    let az = atan2(v.x, -v.y);
    let t = F.cam.w;
    let y = pow(max(th, 0.0), 0.62);
    let s = vec2f(az*1.6, y*15.0);
    let a = textureSample(t_noise, s_noise, s + vec2f(t*0.0025, -t*0.0040)).z;
    let b = textureSample(t_noise, s_noise, s*vec2f(2.7, 2.2) + vec2f(-t*0.004, -t*0.007)).x;
    let k = a*0.62 + b*0.38;
    let deep = mix(vec3f(0.17, 0.42, 0.50), vec3f(0.45, 0.72, 0.78), sstep(1300.0, 7000.0, d));
    c = mix(deep*0.94, deep*1.12 + vec3f(0.02, 0.04, 0.04), sstep(0.46, 0.49, k));
    c = mix(c, vec3f(0.62, 0.88, 0.91), sstep(0.585, 0.605, k)*0.7);
    let fw = fwidth(k) + 0.002;
    c = mix(c, c*vec3f(0.46, 0.60, 0.72), sstep(0.005 + fw*0.8, 0.0, abs(k - 0.43))*sstep(0.42, 0.56, b)*0.75);
    // shallows and the surf coming in
    let dp = -D_ + (textureSample(t_noise, s_noise, p/310.0).x - 0.5)*5.0;
    c = mix(c, vec3f(0.30, 0.70, 0.68), sstep(9.0, 1.0, dp)*0.75);
    let sw = sin(dp*1.15 + t*0.55 + textureSample(t_noise, s_noise, p/140.0).z*5.0);
    c = mix(c, vec3f(0.95, 0.98, 0.97), sstep(0.80, 0.92, sw)*sstep(7.0, 1.5, dp) + sstep(1.1, 0.6, dp));
    c = mix(c, vec3f(0.95, 0.98, 0.97), sstep(0.735, 0.75, textureSample(t_noise, s_noise, mat2x2f(0.94, 0.34, -0.34, 0.94)*s*vec2f(2.6, 5.2) + vec2f(t*0.006, 0.0)).x*0.72 + textureSample(t_noise, s_noise, s*vec2f(0.61, 0.83) + 0.4).z*0.28 + 0.03)*sstep(4200.0, 1800.0, d)*0.7);
    let gl = pow(sat(dot(reflect(-V_, normalize(vec3f((a - 0.5)*0.3, 1.0, (b - 0.5)*0.3))), F.disc.xyz)), 60.0);
    let nr = sstep(1500.0, 650.0, d);
    if nr > 0.0 {
      var ik: f32;
      let sd = min(shore_at(p), 64.0);
      let cn = sea_near(p, d, sd, &ik);
      c = mix(c, mix(cn, F.c_ink.xyz*0.5 + cn*0.3, ik), nr);
    }
    c = light(c, mix(0.76, 1.0, cs));
    c += F.c_sun.xyz*gl*0.8*F.disc.w;
    c = mix(c, F.c_fog.xyz, (1.0 - exp(-pow(d/12500.0, 1.4)))*0.9);
    c = mix(c, F.c_air.xyz, 0.18*sstep(900.0, 4000.0, d));
    out = put(c, n, 0.0);
    return out;
  } else {
    let r = length(p);
    let far = sstep(1500.0, 2800.0, d);
    let B = textureSample(t_noise, s_noise, p/430.0);
    var C = textureSample(t_noise, s_noise, p/88.0);
    var D = textureSample(t_noise, s_noise, p/23.0);
    // coarser marks far out, or the tiles would show
    let fk = sstep(1300.0, 3000.0, d);
    C = mix(C, textureSample(t_noise, s_noise, p/643.0), fk);
    D = mix(D, textureSample(t_noise, s_noise, p/271.0), fk);
    var id: vec2i;
    var nb: vec2i;
    var e: f32;
    var g: vec2f;
    plates2(field_warp(p)/SF, SF, 5, &id, &nb, &e, &g);
    let k = h3(vec3i(id, 2), 9);
    var wd = wood_at(p, id, e);
    let pw = max(abs(dot(g, dpdx(p))) + abs(dot(g, dpdy(p))), 0.02);
    // each field is one or two flat tones: hay, pasture, young corn; dry on the crests, greener in the hollows
    let y1 = vec3f(0.80, 0.74, 0.33);
    let y2 = vec3f(0.68, 0.68, 0.27);
    let g1 = vec3f(0.54, 0.62, 0.25);
    let g2 = vec3f(0.36, 0.50, 0.23);
    let dry = k.x*0.86 + (B.x - 0.5)*0.55 + (frag.W.y - 4.0)*0.007;
    let m = C.x*0.6 + D.z*0.4;
    var fi = select(select(mix(g2, g1, sstep(0.50, 0.53, m)), mix(g1, y2, sstep(0.55, 0.58, m)), dry > 0.32), mix(y2, y1, sstep(0.45, 0.48, m)), dry > 0.58);
    let an = k.y*3.1416;
    let dr = vec2f(cos(an), sin(an));
    let ro = dot(p + C.xz*3.0, dr);
    // rows of hay
    if k.z < 0.30 {
      let z = ro/8.0;
      let f = fwidth(z);
      fi *= 1.0 - 0.17*mix(sstep(0.30, 0.20, abs(fract(z) - 0.5)), 0.45, sstep(0.12, 0.40, f));
    } else if k.z < 0.46 {
      // mown in swathes
      let z = ro/26.0;
      let f = fwidth(z);
      fi *= mix(0.90, 1.07, mix(sstep(0.25 - f, 0.25 + f, abs(fract(z) - 0.5)), 0.5, sstep(0.3, 0.9, f)));
    } else if k.z > 0.84 {
      // gorse, in clumps
      let R = 0.33*sstep(0.50, 0.74, D.z*0.62 + C.x*0.38);
      fi = mix(fi, vec3f(0.27, 0.39, 0.17), sstep(R, R - 0.035, C.y)*step(0.05, R)*step(0.45, B.z)*0.72);
    }
    // the foot of the hill is open meadow; fields begin where it levels out
    let mead = sstep(550.0, 465.0, sqrt(length(p*p)) + (B.x - 0.5)*110.0);
    var me = grass_col(textureSample(t_noise, s_noise, p/170.0).x, textureSample(t_noise, s_noise, p/43.0).x, textureSample(t_noise, s_noise, p/170.0).z);
    let q = mat2x2f(F.wind.x, F.wind.y, -F.wind.y, F.wind.x)*p;
    me *= 1.0 - 0.105*sstep(0.60, 0.66, textureSample(t_noise, s_noise, q*vec2f(0.055, 0.36)).z);
    me = mix(me, me*vec3f(1.10, 1.07, 1.02), sstep(0.60, 0.64, textureSample(t_noise, s_noise, q*vec2f(0.02, 0.11) + 0.3).z));
    me = strokes(me, p, frag.W.y, sstep(70.0, 210.0, d)*grazing(frag.W));
    c = mix(fi, me, mead);
    // hedge banks and lanes between the fields, then the floor of the woods
    let hk = h3(vec3i(min(id, nb), 3), 9).x;
    let open = (1.0 - mead)*(1.0 - far);
    c = mix(c, vec3f(0.80, 0.73, 0.55), cov(e, 1.7, max(pw, 0.4))*step(hk, 0.12)*open*0.9);
    let dk = mix(vec3f(0.12, 0.23, 0.13), vec3f(0.20, 0.34, 0.16), sstep(0.47, 0.53, D.z));
    c = mix(c, dk, cov(e, 4.6 + (D.x - 0.5)*7.0 + (C.z - 0.5)*5.0, max(pw, 2.0))*step(0.12, hk)*open*0.94);
    var can = mix(vec3f(0.13, 0.25, 0.15), vec3f(0.25, 0.39, 0.18), sstep(0.46, 0.50, C.x*0.5 + D.z*0.5));
    can = mix(can, vec3f(0.38, 0.49, 0.21), sstep(0.56, 0.59, C.x*0.45 + D.x*0.55));
    c = mix(c, can, wd);
    // far out it all runs together into long brush marks. They keep their size on the page and lie across the view, on flat land by
    // its distance and on the slopes of the last hills, all about as far away, by their height
    let pr = vec2f(atan2(p.x, -p.y)*2.6, pow(60.0/r, 0.55)*11.0 + frag.W.y/r*12.0);
    let b1 = textureSample(t_noise, s_noise, pr).z;
    let b2 = textureSample(t_noise, s_noise, pr*vec2f(2.3, 2.6) + 0.3).x;
    let bv = b1*0.55 + b2*0.45;
    let bw = fwidth(bv) + 0.004;
    var fc = mix(vec3f(0.17, 0.27, 0.18), vec3f(0.36, 0.46, 0.25), sstep(0.43 - bw, 0.43 + bw, bv));
    fc = mix(fc, vec3f(0.52, 0.59, 0.29), sstep(0.52 - bw, 0.52 + bw, bv));
    fc = mix(fc, vec3f(0.86, 0.82, 0.48), sstep(0.60 - bw, 0.60 + bw, bv));
    fc *= mix(1.0, 0.70, sstep(3500.0, 8000.0, d));
    c = mix(c, fc, far);
    ink = sstep(0.007 + bw, 0.0, abs(bv - 0.43))*sstep(0.45, 0.55, b2)*far*0.45;
    ink = max(ink, dashes(p, frag.W.y)*sstep(110.0, 230.0, d)*mix(0.55, 1.0, mead)*(1.0 - wd)*(1.0 - far)*mix(0.1, 1.0, grazing(frag.W))*0.8);
    // the river
    let rv = river_at(p);
    let wr = 9.0 + 5.0*C.z;
    if rv < 60.0 {
      let rp = max(fwidth(rv), 0.05);
      let wa = sstep(wr + rp, wr - rp, rv);
      let wn = textureSample(t_noise, s_noise, vec2f(p.x/70.0, p.y/17.0) + F.cam.w*0.004).z;
      let w2 = textureSample(t_noise, s_noise, p/vec2f(31.0, 11.0) - F.cam.w*0.006).x;
      // it carries the sky toward us along the ground, and shows its own green depth to whoever looks down
      let wc = mix(mix(vec3f(0.17, 0.41, 0.47), vec3f(0.25, 0.54, 0.59), sstep(0.47, 0.50, w2)), mix(vec3f(0.50, 0.76, 0.84), vec3f(0.80, 0.92, 0.94), sstep(0.46, 0.50, wn)), sstep(0.40, 0.56, pow(1.0 - sat(V_.y), 2.2) + (wn - 0.5)*0.55));
      c = mix(c, vec3f(0.24, 0.36, 0.18), sstep(wr + 9.0, wr + 3.0, rv + (D.z - 0.5)*9.0)*0.8);
      c = mix(c, wc, wa);
      ink = max(ink*(1.0 - wa), cov(abs(rv - wr), rp*0.45, rp)*0.7);
      wd *= 1.0 - wa;
    }
    // folds: one side takes the sun, the other goes a tone down, with a brushed edge between them
    let nn = normalize(vec3f(n.x*2.6, n.y, n.z*2.6));
    let nl = dot(nn, F.sun.xyz);
    let tn = nl - F.sun.y + (B.z - 0.5)*0.12 + (C.x - 0.5)*0.07;
    let bl = sstep(0.0, 90.0, max(abs(p.x), abs(p.y)) - HALF);
    c *= mix(vec3f(1.0), vec3f(0.66, 0.78, 0.76), sstep(-0.045, -0.075, tn)*bl);
    c *= 1.0 + 0.07*sstep(0.06, 0.09, tn)*bl;
    // pen: patches are outlined, and broken lines run with the contours as if following the fall of the ground
    ink = max(ink, cov(e, pw*0.40, pw)*sstep(26.0, 7.0, pw)*sstep(0.15, 0.45, pw)*sstep(0.36, 0.46, D.x*0.5 + C.y*0.5)*open*0.8);
    let hc = frag.W.y/3.6 + B.x*2.6 + C.z*0.35;
    let hw = fwidth(hc);
    ink = max(ink, sstep(min(0.07, hw*1.3) + hw*0.9, min(0.01, hw*0.3), abs(fract(hc) - 0.5))*sstep(0.55, 0.60, textureSample(t_noise, s_noise, p/vec2f(150.0, 95.0) + 0.6).z)*sstep(0.45, 0.16, hw)*(1.0 - wd)*(1.0 - far)*(1.0 - mead)*0.26*sstep(0.45, 0.95, grazing(frag.W)));
    // sand along the shore
    let st = sstep(0.80, 0.70, n.y)*step(250.0, p.x);
    if st > 0.0 {
      var ik: f32;
      var rk = cliff_rock(frag.W, n, d, &ik);
      fringe(frag.W, me, 10.0 - 10.0*sstep(0.16, 0.48, n.y), &rk, &ik);
      c = mix(c, rk, st);
      ink = mix(ink, ik, st);
    }
    c = mix(c, sand_col(p, frag.D), sstep(3.4, 2.4, frag.D)*(1.0 - st));
    let ga = wind_at(p*0.22).z;
    c *= 1.0 + 0.13*ga*(1.0 - wd)*(1.0 - far);
    c = light(c, sstep(0.02, 0.16, nl)*mix(mix(0.40, 0.80, far), 1.0, max(cs, sstep(4200.0, 6500.0, d))));
    c = mix(c, F.c_ink.xyz*0.5 + c*0.22, ink);
  }
  out = put(fog_it(c, frag.W), n, mix(0.75, 0.30, sstep(700.0, 3000.0, d))*step(0.0, frag.D));
  return out;
}
