struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
}

// The corners of the grid are numbered row by row. `block`: which one it is, x and y, and the levels of those to its west, east, north
// and south (`ground.rs`)
@vertex
fn vs(@builtin(vertex_index) corner: u32, @builtin(instance_index) block: u32) -> V {
  var out: V;
  var i = vec2u(corner % 513u, corner/513u);
  // along a coarser neighbour only its own corners count: the others move onto them, so that no gap opens
  let at = i - vec2u(block & 15u, (block >> 4u) & 15u)*32u;
  let side = vec4u(block >> 8u, block >> 11u, block >> 14u, block >> 17u) & vec4u(7u);
  let y = select(0u, side.x, at.x == 0u) + select(0u, side.y, at.x == 32u);
  let x = select(0u, side.z, at.y == 0u) + select(0u, side.w, at.y == 32u);
  i = (i >> vec2u(x, y)) << vec2u(x, y);
  let p = vec2f(i)/HN*2.0*HALF - HALF;
  out.W = vec3f(p.x, textureLoad(t_height, i, 0).x, p.y);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

fn normal_at(p: vec2f) -> vec3f {
  let n = textureSample(t_normal, s_clamp, ((p + HALF)/(2.0*HALF)*HN + 0.5)/(HN + 1.0)).xy;
  return vec3f(n.x, sqrt(max(1.0 - dot(n, n), 0.0)), n.y);
}

struct Mat { al: vec3f, t: vec2f, ink: f32, shd: f32, v: f32 }

fn stones(p: vec2f, S: vec2f, seed: i32, px: f32, rel: f32, ty: f32, vis: f32, m: ptr<function, Mat>) {
  var id: vec2i;
  var nb: vec2i;
  var e: f32;
  var g: vec2f;
  plates2(wander(p)/S, S, seed, &id, &nb, &e, &g);
  var h: f32;
  var hn: f32;
  var r: vec3f;
  var rn: vec3f;
  let on = laid(id, S, seed, &h, &r);
  let no = laid(nb, S, seed, &hn, &rn);
  h *= on;
  hn *= no;
  let aa = px*0.7;
  let jo = S.y*(0.045 + 0.07*r.z)*(1.0 - 0.75*step(ty, 0.12));
  var fade = sstep(0.55, 0.20, px/S.y);
  let sl = dot(g, normalize(F.sun.xz));
  let cot = length(F.sun.xz)/max(F.sun.y, 0.2);
  let ins = on*sstep(jo - aa, jo + aa, e)*vis;
  fade *= vis;
  // shadow thrown by the neighbour if it stands higher and the light comes over it
  let ws = max(0.0, hn - h)*rel*max(sl, 0.0)*cot + jo*step(0.001, hn - h)*step(0.0, sl);
  let shd = sstep(ws + aa, ws - aa, e)*step(0.001, ws)*fade;
  if on < 0.5 {
    (*m).shd = max((*m).shd, shd);
    let wl = px*0.5 + S.y*0.02;
    (*m).ink = max((*m).ink, no*sstep(jo + wl + aa, jo + wl - aa, e)*fade*0.55);
    return;
  }
  var c = stone_col(ty, r);
  let q = textureSample(t_noise, s_noise, p*vec2f(0.55, 1.5)/S.y*0.36 + r.xy*7.0);
  let q2 = textureSample(t_noise, s_noise, p/S.y*0.30 + r.yz*5.0);
  // worn face: a second flat tone, hairline cracks, a scatter of pits
  c = mix(c, c*vec3f(0.86, 0.83, 0.82), sstep(0.535, 0.555, q.z)*0.9);
  c = mix(c, c*1.10 + 0.02, sstep(0.60, 0.62, q2.x));
  let cw = fwidth(q2.x)*1.1 + 0.002;
  let cr = cov(abs(q2.x - 0.5), 0.004, cw)*sstep(0.50, 0.62, q.z)*sstep(0.10, 0.03, cw);
  let edge = sstep(jo + px*1.1 + S.y*(0.018 + 0.05*max(0.0, hn - h)) + aa, jo + px*0.3, e);
  // near the camera the two stones share the joint; the lower one carries the heavier line
  let b = sstep(max(rel*0.55, px*1.7) + jo, jo, e);
  let t = (h3(vec3i(id, 2), seed).xy - 0.5)*0.85*min(1.0, rel*16.0) + g*b*select(-0.35, 0.95, hn <= h);
  (*m).al = mix((*m).al, c, ins);
  (*m).t = mix((*m).t, t, ins);
  (*m).shd = mix(max((*m).shd, shd), shd, ins);
  // a gap thinner than a pixel is simply part of the line
  (*m).ink = max((*m).ink, max(sstep(1.3, 0.4, 2.0*jo/px), 0.55*(1.0 - no))*fade*sstep(jo + aa, jo - aa, e));
  var ik = max(edge*mix(0.75, 1.0, step(h, hn)), cr*0.75)*fade;
  // the crust only cracks here and there
  ik *= mix(1.0, sstep(0.44, 0.52, q.x + 0.10*step(h, hn)), step(ty, 0.12));
  (*m).ink = mix((*m).ink, ik, ins);
  (*m).v = mix((*m).v, (r.x - 0.5)*0.12, ins);
}

// fallen blades: sheets of thin leaves lying over one another, one leaf to a cell, every sheet at its own slant
fn leafs(p: vec2f, an: f32, s: i32, px: f32, r: ptr<function, vec3f>, sh: ptr<function, f32>) -> f32 {
  let c = cos(an);
  let k = sin(an);
  var q = mat2x2f(c, -k, k, c)*p/vec2f(0.31, 0.048);
  let u = mat2x2f(c, -k, k, c)*F.sun.xz;
  let j = floor(q.y);
  q.x += h3(vec3i(i32(j), s, 1), 31).x;
  let i = floor(q.x);
  let f = vec2f(q.x - i, q.y - j);
  (*r) = h3(vec3i(i32(i), i32(j), s), 33);
  let x = (f.x - 0.5)/(0.62 + 0.36*(*r).y) + 0.5;
  let b = 4.0*x*(1.0 - x);
  let y = f.y - 0.5 + ((*r).x - 0.5)*0.30 + ((*r).z - 0.5)*0.34*b;
  let w = (0.09 + 0.08*(*r).y)*sqrt(max(b, 0.0));
  let on = step(0.0, b);
  let a = px/0.048;
  (*sh) = on*sat((w - abs(y + sign(u.y)*0.17))/a + 0.5);
  return on*sat((w - abs(y))/a + 0.5);
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let p = frag.W.xz;
  let n = normal_at(p);
  let V_ = normalize(F.cam.xyz - frag.W);
  let d = distance(frag.W, F.cam.xyz);
  let px = d*F.right.w/clamp(dot(n, V_), 0.30, 1.0);
  let A = textureSample(t_noise, s_noise, p/170.0);
  let B = textureSample(t_noise, s_noise, p/43.0);
  let C = textureSample(t_noise, s_noise, p/11.0);
  let D = textureSample(t_noise, s_noise, p/3.1);
  let E = textureSample(t_noise, s_noise, p/0.83);
  let mk = mask4(p);
  var g = grass_col(A.x, B.x, A.z);
  // brush strokes: noise stretched along the lie of the grass, cut to flat marks
  var q = mat2x2f(F.wind.x, F.wind.y, -F.wind.y, F.wind.x)*p;
  let st = textureSample(t_noise, s_noise, q*vec2f(0.055, 0.36)).z;
  let st2 = textureSample(t_noise, s_noise, q*vec2f(0.02, 0.11) + 0.3).z;
  // brd: the grass thins out toward the plain
  let brd = sstep(345.0, 394.0, rim_of(p));
  let far = max(sstep(60.0, 240.0, d), brd);
  let w = mk.x*mix(0.70, 1.0, sstep(0.0, 0.5, mk.z)) + (C.x - 0.5)*1.7 + (D.x - 0.5)*0.7 + isle(textureSample(t_noise, s_noise, p/4.3 + 0.2).z, mk.z);
  g *= mix(mix(0.72, 0.52, sstep(1.0, 2.6, mk.x)), 1.02, far);
  g *= 1.0 - 0.30*sstep(0.60, 0.66, st)*mix(0.6, 0.35, far);
  g = mix(g, g*vec3f(1.10, 1.07, 1.02), sstep(0.60, 0.64, st2)*far);
  g = strokes(g, p, frag.W.y, sstep(70.0, 210.0, d)*grazing(frag.W));
  // close to the eye: last year's blades lying under this year's
  let nr = sstep(15.0, 7.0, d)*sstep(0.14, 0.36, dot(n, V_));
  let dn = sstep(1.0, 2.6, mk.x);
  if nr > 0.0 {
    var l = g*vec3f(0.56, 0.62, 0.48);
    var r: vec3f;
    var sh: f32;
    for (var i = 0; i < 5; i++) {
      let fi = f32(i);
      var k = leafs(p + fi*3.7, -atan2(F.wind.y, F.wind.x) + (fract(fi*0.618 + 0.1) - 0.5)*1.35, i, px, &r, &sh);
      let b = select(select(g*vec3f(0.72, 0.76, 0.60), g*vec3f(1.02, 1.06, 0.84)*(0.86 + 0.40*r.y), r.z < 0.80), vec3f(0.68, 0.62, 0.30)*(0.60 + 0.40*r.x), r.z < mix(0.30, 0.13, dn));
      l *= 1.0 - 0.42*sh;
      l = mix(l, b*(0.62 + 0.11*fi), k);
    }
    g = mix(g, l, nr);
  }
  // pen flicks in the turf, dense where the grass is short
  let fl = textureSample(t_noise, s_noise, q*vec2f(0.9, 4.2)).x;
  let ff = fwidth(fl);
  g *= 1.0 - 0.34*sstep(0.030 + ff, 0.0, abs(fl - 0.52))*sstep(0.47, 0.56, D.z)*sstep(0.12, 0.03, ff)*(1.0 - far);
  let gust = wind_at(p).z;
  g *= 1.0 + 0.16*gust*far;
  var m = Mat(g, vec2f(0.0), 0.0, 0.0, 0.0);
  let wf = max(fwidth(w)*0.7, 0.012);
  let soil = sstep(0.76 + wf, 0.76 - wf, w);
  let ty = mk.z;
  if w < 2.3 && d < 150.0 {
    // earth: damp and dry patches, long drag marks across the slope, crumbs
    let s1 = mix(vec3f(0.50, 0.34, 0.22), vec3f(0.80, 0.56, 0.36), sstep(0.75, 0.05, ty));
    let s2 = mix(vec3f(0.62, 0.44, 0.29), vec3f(0.93, 0.71, 0.48), sstep(0.75, 0.05, ty));
    var so = mix(s1, s2, sstep(0.40, 0.45, C.z*0.6 + D.x*0.4));
    let G = textureSample(t_noise, s_noise, p*vec2f(0.34, 1.35) + 0.3);
    so = mix(so, so*vec3f(0.80, 0.75, 0.74), sstep(0.565, 0.585, G.z));
    so = mix(so, so*vec3f(1.10, 1.09, 1.05), sstep(0.60, 0.62, E.x*0.5 + D.z*0.5));
    let gw = fwidth(G.x)*1.1 + 0.003;
    let dash = cov(abs(G.x - 0.5), 0.007, gw)*sstep(0.50, 0.60, D.z)*sstep(0.14, 0.04, gw);
    // turf creeps into the joints of the paving
    let gap = mix(so, g*vec3f(0.62, 0.70, 0.60), sstep(0.45, 0.95, ty)*sstep(0.30, 0.42, D.z + 0.12*C.x));
    m.al = mix(g, gap, soil);
    m.ink = dash*soil*0.7;
    // the lip where the turf has been cut away: a dark line and its shadow on the earth
    let lip = cov(abs(w - 0.775), 0.022, wf*1.6)*sstep(0.36, 0.48, D.z);
    m.ink = max(m.ink, lip*0.85);
    m.shd = max(m.shd, sstep(0.60, 0.70, w)*soil*0.65*step(0.42, D.x));
    if px < 0.020 {
      stones(p, vec2f(0.075, 0.050), 11, px, 0.018, min(ty + 0.12, 1.0), 1.0, &m);
    }
    if px < 0.075 {
      stones(p, SB, 7, px, 0.040, ty, 1.0, &m);
    }
    let flat_ = sstep(NEAR3D*0.72, NEAR3D*0.95, d);
    if flat_ > 0.01 {
      stones(p, SA, 3, px, 0.105, ty, flat_, &m);
    }
    // up close the stones stand on the ground: only their shadow is drawn here
    if flat_ < 0.99 {
      var id: vec2i;
      var nb: vec2i;
      var e: f32;
      var h: f32;
      var q = vec2f(0.0);
      var r: vec3f;
      let hT = mix(0.03, 0.12, ty);
      var k = 0.0;
      for (var i = 0; i < 2; i++) {
        plates2(wander(p + q)/SA, SA, 3, &id, &nb, &e, &q);
        let on = laid(id, SA, 3, &h, &r);
        k = max(k, on*sstep(gap_of(r, ty) - 0.035, gap_of(r, ty) + 0.02, e)*select(1.0, 0.8, i == 0));
        q = F.sun.xz/max(F.sun.y, 0.3)*hT*0.6;
      }
      m.shd = max(m.shd, k*(1.0 - flat_));
      m.al *= 1.0 - 0.35*k*(1.0 - flat_);
    }
  }
  m.al *= mix(0.42, 1.0, sstep(-0.3, 0.75, mk.y + (D.x - 0.5)*0.5));
  let nn = normalize(n + vec3f(m.t.x, 0.0, m.t.y)*0.55);
  let ndl = dot(nn, F.sun.xyz) + m.v;
  let on = sstep(2.3, 1.6, w);
  // stones take three cut tones; the meadow keeps its soft one
  let tone = mix(1.0, 0.80 + 0.14*sstep(0.44, 0.48, ndl) + 0.16*sstep(0.76, 0.80, ndl), on*step(0.0001, abs(m.t.x) + abs(m.t.y)));
  let lit = sstep(-0.04, 0.16, ndl)*shadow_at(frag.W + n*0.12)*mix(mix(0.25, 0.50, far), 1.0, cloud_shade(p))*(1.0 - m.shd*0.92);
  if p.x > 250.0 {
    let st = sstep(0.66, 0.56, n.y + (D.x - 0.5)*0.1);
    let lo = sstep(-36.2, -37.0, frag.W.y + (D.x - 0.5)*1.2);
    if st + lo > 0.0 {
      var ik: f32;
      var rk = cliff_rock(frag.W, n, d, &ik)*mix(1.0, 0.45, sstep(-470.0, -455.0, p.y)*sstep(345.0, 330.0, p.y));
      let uh = n.xz/-max(length(n.xz), 0.05);
      fringe(frag.W, g, h_grad(p + uh*9.0).x - frag.W.y - 9.0*sstep(0.28, 0.52, n.y), &rk, &ik);
      m.al = mix(m.al, sand_col(p, frag.W.y + 40.0), lo*(1.0 - st));
      m.al = mix(m.al, rk, st);
      m.ink = mix(m.ink, ik, max(st, lo));
      m.shd *= 1.0 - max(st, lo);
    }
  }
  if p.x < -240.0 && p.y > 160.0 && abs(frag.W.y - 7.5) < 0.7 {
    var q = p - vec2f(-296.0, 216.0);
    let mu = sstep(7.95, 7.68, frag.W.y + (D.x - 0.5)*0.24)*sstep(3000.0, 2600.0, dot(q, q));
    let w1 = mix(vec3f(0.42, 0.34, 0.24), vec3f(0.60, 0.50, 0.36), sstep(0.46, 0.50, D.z));
    m.al = mix(m.al, w1*mix(0.72, 1.0, sstep(7.60, 7.75, frag.W.y)), mu);
  }
  if far > 0.02 {
    m.ink = max(m.ink, (1.0 - step(250.0, p.x)*sstep(0.85, 0.75, n.y))*dashes(p, frag.W.y)*sstep(110.0, 230.0, d)*grazing(frag.W)*(1.0 - soil)*0.75);
  }
  var col = light(m.al*tone, lit);
  col = mix(col, F.c_ink.xyz*0.55 + col*0.16, m.ink*0.92);
  out = put(fog_it(col, frag.W), n, soil*0.2);
  return out;
}
