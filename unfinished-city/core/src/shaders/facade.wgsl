// The pattern book: what is drawn on every skin. p is metres across and up the surface, f metres to a reference pixel each way.

/// A line at distance d, w reference pixels wide.
fn ln(d: f32, f: f32, w: f32) -> f32 {
  let blur = 0.5 / frame.px;
  return 1.0 - ramp(w * 0.5 - blur, w * 0.5 + blur, abs(d) / f);
}
/// Can the pencil hold details of this size?
fn holds(s: f32, f: f32) -> f32 {
  return ramp(4.0, 11.0, s / f);
}
/// Lines at every s metres.
fn rep(x: f32, s: f32, f: f32, w: f32) -> f32 {
  return ln((fract(x / s + 0.5) - 0.5) * s, f, w) * holds(s, f);
}
/// Uneven divisions: number, low edge, high edge.
fn cells(x: f32, s: f32, k: i32) -> vec3f {
  let q = x / s;
  let i = floor(q + 0.5);
  let n = i32(i);
  let b = i + 0.6 * (h1(n * 7 + k) - 0.5);
  if q < b {
    let a = i - 1.0 + 0.6 * (h1((n - 1) * 7 + k) - 0.5);
    return vec3f(i - 1.0, a * s, b * s);
  }
  let c = i + 1.0 + 0.6 * (h1((n + 1) * 7 + k) - 0.5);
  return vec3f(i, b * s, c * s);
}
fn in_box(q: vec2f, a: vec2f, b: vec2f, f: vec2f) -> f32 {
  let e = min(q - a, b - q) / f;
  return ramp(-0.6, 0.6, min(e.x, e.y));
}
fn box_line(q: vec2f, a: vec2f, b: vec2f, f: vec2f, w: f32) -> f32 {
  let lo = q - a;
  let hi = b - q;
  let in_x = step(0.0, min(lo.x, hi.x) + f.x);
  let in_y = step(0.0, min(lo.y, hi.y) + f.y);
  return max(max(ln(lo.x, f.x, w), ln(hi.x, f.x, w)) * in_y, max(ln(lo.y, f.y, w), ln(hi.y, f.y, w)) * in_x);
}

/// Panels of all sizes, each with something of its own on it.
fn panels(p: vec2f, seed: i32, f: vec2f, big: vec2f, busy: f32) -> vec3f {
  let row = cells(p.y, big.y, seed);
  let r = i32(row.x) * 31 + seed * 17;
  let shift = h1(r) * 200.0;
  let column = cells(p.x + shift, mix(0.55, 1.7, h1(r + 5)) * big.x, r);
  let lo = vec2f(column.y - shift, row.y);
  let sz = vec2f(column.z - shift, row.z) - lo;
  let q = p - lo;
  let e = min(q, sz - q);
  var ink = max(ln(e.x, f.x, 0.95) * holds(sz.x, f.x), ln(e.y, f.y, 0.95) * holds(sz.y, f.y)) * 0.75;
  let k = i32(column.x) * 131 + r * 7;
  let kind = h1(k) / busy;
  var add = (h1(k + 1) - 0.5) * 0.1;
  var win = 0.0;
  let fm = max(f.x, f.y);
  if kind < 0.16 {
    let n = 2.0 + floor(h1(k + 2) * 4.0);
    ink = max(ink, rep(q.y, sz.y / n, f.y, 0.8) * 0.55);
  } else if kind < 0.3 {
    ink = max(ink, rep(q.x, 3.2, f.x, 0.8) * 0.6);
    add += 0.05;
  } else if kind < 0.44 {
    let a = sz * vec2f(0.18 + 0.2 * h1(k + 3), 0.2 + 0.3 * h1(k + 4));
    let b = a + sz * vec2f(0.3 + 0.2 * h1(k + 5), 0.16 + 0.2 * h1(k + 6));
    let m = in_box(q, a, b, f);
    let v = holds(min(b.x - a.x, b.y - a.y), fm);
    ink = max(ink, box_line(q, a, b, f, 1.0) * v);
    ink = max(ink, rep(q.y - a.y, 1.7, f.y, 0.9) * m * 0.8);
    add += m * 0.22 * v;
  } else if kind < 0.56 {
    let g = vec2f(3.4, 4.4);
    let on = step(0.35, h2(vec2i(floor(q / g)), k));
    let lim = step(g * 0.5, q) * step(q, sz - g * 0.5);
    let m = in_box(fract(q / g) * g, g * vec2f(0.22, 0.24), g * vec2f(0.78, 0.72), f) * on * lim.x * lim.y;
    let v = holds(3.4, fm);
    ink = max(ink, m * v * 0.82);
    win = m * v;
    add += 0.08 * (1.0 - v);
  } else if kind < 0.66 {
    let o = min(sz.x, sz.y) * 0.09 + 0.6;
    ink = max(ink, box_line(q, vec2f(o), sz - o, f, 0.85) * holds(o * 3.0, fm) * 0.6);
  } else if kind < 0.73 {
    let a = vec2f(sz.x * (0.2 + 0.5 * h1(k + 3)), sz.y * 0.12);
    let b = a + vec2f(min(2.6, sz.x * 0.2), sz.y * (0.3 + 0.4 * h1(k + 4)));
    ink = max(ink, in_box(q, a, b, f) * 0.85 * holds(5.0, f.x));
  } else if kind < 0.79 {
    ink = max(ink, ln((q.y - q.x * sz.y / sz.x) * 0.7, fm, 0.8) * 0.6);
  }
  return vec3f(ink, add, win);
}

/// Ink, extra tone, and a mask for windows that glow.
fn facade(skin: i32, p: vec2f, seed: i32, f: vec2f) -> vec3f {
  var ink = 0.0;
  var add = 0.0;
  var win = 0.0;
  let fm = max(f.x, f.y);
  switch skin {
    case SKIN_PANELS: {
      let a = panels(p, seed, f, vec2f(26.0, 30.0), 1.0);
      ink = a.x;
      add = a.y;
      win = a.z;
    }
    case SKIN_WINDOWS: { // lit floors in uneven groups
      let g = cells(p.y, 46.0, seed);
      let y = p.y - g.y;
      let high = g.z - g.y;
      let c = vec2f(3.6, 4.4);
      let band = step(6.0, y) * step(y, high - 5.0);
      let on = step(0.22 + 0.3 * h1(i32(g.x) + seed), h2(vec2i(floor(p / c)), seed));
      let v = holds(3.6, fm);
      let m = in_box(fract(p / c) * c, c * vec2f(0.18, 0.22), c * vec2f(0.8, 0.74), f) * band;
      win = m * on * v;
      ink = win * 0.8;
      add = band * 0.13 * (1.0 - v * 0.7);
      ink = max(ink, max(ln(y, f.y, 1.0), ln(high - y, f.y, 1.0)) * 0.7 * holds(high, f.y));
      ink = max(ink, rep(p.x, 14.4, f.x, 0.8) * band * 0.4);
    }
    case SKIN_RIBS: { // fluting: each rib has its own shaded side
      let s = select(5.25, 21.0, f.x > 1.1);
      let x = fract(p.x / s);
      add = (ramp(0.0, 0.12, x) - ramp(0.42, 0.5, x)) * 0.17;
      let g = cells(p.y, 58.0, seed);
      let y = p.y - g.y;
      ink = max(rep(p.x, s, f.x, 0.85) * 0.7, max(ln(y, f.y, 1.0), ln(y - 2.4, f.y, 0.8) * holds(2.4, f.y)) * 0.8);
      if h1(i32(g.x) * 3 + seed) > 0.6 {
        add += 0.07;
      }
    }
    case SKIN_WAFFLE: { // deep concrete grid
      let c = vec2f(7.2, 5.8);
      let u = fract(p / c) * c;
      let v = holds(5.8, fm);
      let m = in_box(u, vec2f(1.0), c - 1.0, f);
      let d = ramp(c.y, 1.0, u.y) * 0.35 + ramp(1.0, c.x, u.x) * 0.15;
      ink = box_line(u, vec2f(1.0), c - 1.0, f, 0.8) * v * 0.8;
      add = m * (0.62 - d) * v + (1.0 - v) * 0.2;
      win = m * v * step(0.62, h2(vec2i(floor(p / c)), seed));
    }
    case SKIN_FLOORS: { // storeys, with runs of dark glass
      let s = select(5.0, 20.0, f.y > 0.9);
      let j = i32(floor(p.y / s));
      let g = cells(p.x, 17.0, j * 13 + seed);
      let on = step(0.62, h2(vec2i(i32(g.x), j), seed));
      let q = vec2f(p.x - g.y, fract(p.y / s) * s);
      let m = in_box(q, vec2f(0.6, s * 0.24), vec2f(g.z - g.y - 0.6, s * 0.74), f) * on * holds(s, f.y);
      ink = max(max(rep(p.y, s, f.y, 0.8) * 0.55, m * 0.72), rep(p.x, 51.0, f.x, 0.8) * 0.4);
      win = m;
      add = on * 0.05;
    }
    case SKIN_UNDER: { // coffered underside
      let c = vec2f(9.0, 7.5);
      let q = fract(p / c) * c;
      let a = holds(7.5, fm);
      let m = in_box(q, vec2f(0.9), vec2f(8.1, 6.6), f);
      ink = max(box_line(q, vec2f(0.9), vec2f(8.1, 6.6), f, 0.9) * a * 0.85, rep(p.x, 54.0, f.x, 1.4) * 0.9);
      add = m * (0.1 + 0.16 * h2(vec2i(floor(p / c)), seed)) * a;
    }
    case SKIN_ROCK: { // strata and fractures
      let a = vec2f(p.x * 0.86 + p.y * 0.5, p.y * 0.86 - p.x * 0.5);
      let wob = n2(p * 0.06, seed) * 9.0;
      let g = cells(a.x + wob, 15.0, seed);
      let r = n2(a * vec2f(0.09, 0.045) + 7.0, seed + 3);
      let h = cells(a.y - wob * 0.7, 9.0, seed + 9);
      let r2 = n2(a * vec2f(0.05, 0.12), seed + 5);
      ink = max(
        ln(a.x + wob - g.y, fm, 1.0) * ramp(0.45, 0.62, r) * holds(15.0, fm) * 0.9,
        ln(a.y - wob * 0.7 - h.y, fm, 0.9) * ramp(0.55, 0.7, r2) * holds(9.0, fm) * 0.7,
      );
      add = (h1(i32(g.x) * 3 + i32(h.x) * 5 + seed) - 0.4) * 0.16;
    }
    case SKIN_PAVING: { // paving, left nearly bare
      let g = cells(p.x, 17.0, seed);
      let h = cells(p.y, 9.0, seed + 4 + i32(g.x));
      ink = max(
        ln(p.x - g.y, f.x, 0.8) * holds(17.0, f.x) * 0.42 * step(0.3, h1(i32(g.x) + seed * 3)),
        ln(p.y - h.y, f.y, 0.75) * holds(9.0, f.y) * 0.3 * step(0.45, h1(i32(h.x) * 3 + i32(g.x) * 5 + seed)),
      );
    }
    case SKIN_TRAIN: { // coachwork: along the car and up its side
      let y = p.y;
      let x = fract(p.x / 2.7) * 2.7;
      let q = vec2f(fract(p.x / 13.5) * 13.5, y);
      let band = ramp(-0.5, 0.5, (y - 2.35) / f.y) * ramp(-0.5, 0.5, (3.75 - y) / f.y);
      let post = ln(x - 1.35, f.x, 1.6) * holds(2.7, f.x) * 0.8;
      ink = band * (0.86 - post * 0.7);
      win = band * (1.0 - post);
      ink = max(ink, max(ln(y - 1.35, f.y, 0.8), ln(y - 4.35, f.y, 0.7)) * 0.7 * holds(1.5, f.y));
      let door = in_box(q, vec2f(5.6, 0.75), vec2f(7.5, 4.0), f);
      ink = max(ink * (1.0 - door), box_line(q, vec2f(5.6, 0.75), vec2f(7.5, 4.0), f, 0.9) * holds(2.0, fm));
      ink = max(ink, in_box(q, vec2f(5.95, 2.3), vec2f(7.15, 3.6), f) * holds(2.0, fm) * 0.8);
    }
    case SKIN_SHARDS: { // great plain slabs crossed by a few long lines
      let row = cells(p.y, 120.0, seed);
      let r = i32(row.x) * 37 + seed;
      let column = cells(p.x, 74.0, r);
      let lo = vec2f(column.y, row.y);
      let sz = vec2f(column.z, row.z) - lo;
      let q = p - lo;
      let k = i32(column.x) * 113 + r * 5;
      ink = max(ln(q.x, f.x, 0.9) * holds(sz.x, f.x), ln(q.y, f.y, 0.9) * holds(sz.y, f.y) * 0.8) * 0.62;
      for (var i = 0; i < 3; i++) {
        if h1(k + i * 4 + 3) > 0.34 {
          let a = h1(k + i * 4);
          let b = h1(k + i * 4 + 1);
          let bend = (h1(k + i * 4 + 2) - 0.5) * sz.x * 0.22;
          let y = q.y / sz.y;
          let x = mix(a, b, y) * sz.x + bend * (1.0 - abs(y * 2.0 - 1.0));
          let slope = abs((b - a) * sz.x / sz.y);
          let fades = ramp(0.0, 0.08, y) * ramp(1.0, 0.75, y + h1(k + i) * 0.4);
          ink = max(ink, ln((q.x - x) / sqrt(1.0 + slope * slope), fm, 0.9) * holds(40.0, fm) * 0.6 * fades);
        }
      }
      add = (h1(k + 9) - 0.5) * 0.05;
      if h1(k + 20) > 0.72 {
        let a = sz * vec2f(0.3, 0.25 + 0.4 * h1(k + 21));
        let b = a + vec2f(9.0, 5.0);
        let slats = rep(q.y - a.y, 1.25, f.y, 0.8) * in_box(q, a, b, f);
        ink = max(ink, max(box_line(q, a, b, f, 0.8), slats) * holds(6.0, fm) * 0.7);
      }
    }
    case SKIN_WATER: { // the river: bare paper and a few current lines
      let y = p.y + 7.0 * sin(p.x * 0.021 + f32(seed)) + 3.0 * sin(p.x * 0.057 + p.y * 0.03);
      let g = cells(y, 11.0, seed);
      let r = n2(vec2f(p.x * 0.012, g.x * 3.7), seed);
      ink = ln(y - g.y, f.y, 0.8) * holds(11.0, f.y) * ramp(0.5, 0.72, r) * 0.6;
    }
    case SKIN_LOUVRE: { // louvres and dark plant
      ink = max(rep(p.y, 2.1, f.y, 1.0) * 0.85, rep(p.x, 8.4, f.x, 1.0) * 0.7);
      add = 0.24;
    }
    case SKIN_ROOF: { // roofs: hatches, vents, a few seams
      let a = panels(p, seed, f, vec2f(24.0, 20.0), 0.9);
      return vec3f(a.x * 0.7, a.y * 0.6, 0.0);
    }
    case SKIN_DARK: {
      add = 0.5;
      ink = rep(p.x, 3.0, f.x, 1.0) * 0.5;
    }
    case SKIN_WHITE: {
      add = -0.6;
      ink = rep(p.x, 12.0, f.x, 0.8) * 0.55;
    }
    case SKIN_SIGN: { // stencilled numbers
      let c = vec2f(vec2i(seed & 7, (seed >> 3u) & 1));
      let level = max(0.0, log2(fm * 128.0 / frame.px));
      ink = textureSampleLevel(signs, soft, (c + vec2f(p.x, 1.0 - p.y)) / vec2f(8.0, 2.0), level).r * 0.85;
    }
    case SKIN_PIPE: {
      let x = p.x - cells(p.x, 16.0, seed).y;
      ink = max(ln(x, f.x, 0.9), ln(x - 1.3, f.x, 0.9) * holds(1.3, f.x)) * holds(16.0, f.x) * 0.8;
    }
    case SKIN_HULL: { // plated hull with ribs
      let a = panels(p, seed, f, vec2f(12.0, 15.0), 1.0);
      let x = fract(p.x / 15.0) * 15.0;
      let rib = max(ln(x - 1.0, f.x, 1.0), ln(x - 3.2, f.x, 1.0)) * holds(6.0, f.x);
      ink = max(a.x * 0.8, rib * 0.9);
      add = a.y - 0.08 * step(1.0, x) * step(x, 3.2) + 0.06;
      win = a.z * 0.5;
    }
    case SKIN_TRACK: { // permanent way
      let y = (fract(p.y / 7.0) - 0.5) * 7.0;
      let rails = max(ln(abs(y) - 1.1, f.y, 1.2), ln(abs(y) - 1.5, f.y, 0.8) * holds(1.0, f.y)) * holds(2.0, f.y);
      ink = max(rep(p.x, 1.9, f.x, 1.0) * 0.55 * step(1.2, 3.5 - abs(y)), rails);
      add = 0.08;
    }
    case SKIN_GLASS: { // glazing
      let c = vec2f(4.2, 3.1);
      let q = h2(vec2i(floor(p / c)), seed);
      let v = holds(3.1, fm);
      ink = max(rep(p.x, c.x, f.x, 0.85), rep(p.y, c.y, f.y, 0.75)) * 0.7;
      ink = max(ink, ln((fract((p.x + p.y) * 0.07) - 0.5) * 14.0, fm, 0.7) * step(0.6, q) * 0.35 * holds(5.0, fm));
      add = (q - 0.35) * 0.42 * v;
      win = step(0.55, q) * v;
    }
    case SKIN_FALL: { // falling water: paper, with threads of current
      let y = p.y - frame.time * 34.0;
      let x = p.x + 1.6 * sin(p.y * 0.031 + f32(seed)) + 0.7 * sin(p.y * 0.11 + p.x * 0.4);
      let g = cells(x, 2.3, seed);
      let h = cells(x, 9.0, seed + 5);
      ink = max(
        ln(x - g.y, f.x, 0.85) * ramp(0.46, 0.74, n2(vec2f(g.x * 3.7, y * 0.016), seed)) * 0.7 * holds(2.3, f.x),
        ln(x - h.y, f.x, 1.25) * ramp(0.38, 0.7, n2(vec2f(h.x * 2.3, y * 0.008), seed + 2)) * 0.8 * holds(9.0, f.x),
      );
      // ropes of water, each with a shaded flank, and long dark rents between them
      let k = (x - h.y) / (h.z - h.y);
      let q = n2(vec2f(h.x * 1.7 + k * 0.8, y * 0.011), seed + 3);
      let s = n2(vec2f(x * 0.17, y * 0.0085), seed + 4) * 0.5 + n2(vec2f(x * 0.53, y * 0.019), seed + 8) * 0.36
        + n2(vec2f(x * 1.9, y * 0.05), seed + 9) * 0.24 * holds(1.1, f.x);
      add = -0.2 + 0.26 * ramp(0.4, 0.0, k) * ramp(0.3, 0.7, q) + 0.98 * ramp(0.47, 0.86, s) + 0.34 * ramp(60.0, 2.0, p.y) * q;
    }
    case SKIN_STEPS: { // stairs, as many treads as the pencil can hold
      ink = max(rep(p.y, 0.62, f.y, 0.75) * 0.55, max(rep(p.y, 2.48, f.y, 0.8) * 0.55, rep(p.y, 9.92, f.y, 0.95) * 0.6));
      add = -0.08;
    }
    case SKIN_CLOTH: { // banners: a dark field, a pale border, the ring of the Gate
      let q = vec2f(p.x - 2.7, p.y - 18.5);
      let e = min(p.x, 5.4 - p.x);
      let k = f32(seed % 3);
      let r = length(q);
      var paper = ramp(-0.6, 0.6, (0.17 - abs(e - 0.62)) / fm);
      paper = max(paper, ramp(-0.6, 0.6, (0.24 - abs(r - 1.5)) / fm));
      paper = max(paper, ramp(-0.6, 0.6, (0.16 - abs(q.x)) / fm) * step(q.y, -2.6) * step(-9.0 + k * 2.0, q.y));
      if k > 0.5 {
        paper = max(paper, ramp(-0.6, 0.6, (0.5 - r) / fm));
      }
      if k > 1.5 {
        let bars = (0.2 - abs(fract((p.y - 22.4) / 0.9) - 0.5) * 0.9) / fm;
        paper = max(paper, ramp(-0.6, 0.6, bars) * step(22.2, p.y) * step(1.0, e));
      }
      add = mix(0.4, -0.75, paper) + 0.16 * (n2(vec2f(p.x * 1.7, p.y * 0.06), seed) - 0.5) * (1.0 - paper);
    }
    default: {}
  }

  // lit windows, only used at night: past the scale of real ones, one stands for many
  let inhabited = skin == SKIN_PANELS || skin == SKIN_WINDOWS || skin == SKIN_WAFFLE || skin == SKIN_FLOORS || skin == SKIN_SHARDS || skin == SKIN_HULL;
  if frame.night > 0.5 && win < 0.5 && inhabited {
    let l = max(0.0, ceil(log2(fm * 4.6 / 3.6)));
    let c = vec2f(3.6, 4.4) * exp2(l);
    let u = abs(fract(p / c) - 0.5) * c;
    let dark = select(select(0.7, 0.5, skin == SKIN_WINDOWS || skin == SKIN_WAFFLE || skin == SKIN_FLOORS), 0.84, skin == SKIN_SHARDS);
    if l > 0.0 && u.x < max(fm * 0.7, 0.7) && u.y < max(fm * 0.9, 0.9) && h2(vec2i(floor(p / c)), seed + i32(l) * 7) > dark {
      win = 1.0;
    }
  }
  // weather runs down every wall; close to, the shuttering shows
  if skin <= SKIN_FLOORS || skin == SKIN_SHARDS || skin == SKIN_WHITE || skin == SKIN_HULL {
    let v = holds(2.4, f.x);
    if v > 0.0 && skin != SKIN_PLAIN && skin != SKIN_WHITE {
      add += ramp(0.6, 0.95, n2(vec2f(p.x * 0.42, p.y * 0.017), seed + 11)) * 0.15 * v;
    }
    let c = holds(1.25, fm);
    if c > 0.0 && skin != SKIN_WINDOWS && skin != SKIN_WAFFLE {
      let s = vec2f(1.25, 1.2);
      let u = (fract(p / s) - 0.5) * s;
      let holes = (1.0 - ramp(0.05, 0.05 + fm, length(u))) * 0.5;
      ink = max(ink, max(holes, rep(p.y, 3.6, f.y, 0.7) * 0.34) * c * step(0.55, h2(vec2i(floor(p / vec2f(7.5, 3.6))), seed)));
    }
  }
  return vec3f(ink, add, win);
}
