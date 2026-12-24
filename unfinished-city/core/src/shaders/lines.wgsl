// Every edge as a drawn stroke: wobble, pressure, overshoot, taper. A stroke is a strip just wide enough for the widest swing of the
// hand, and the pencil's path within it is worked out for each pixel.
@group(2) @binding(0) var depth: texture_depth_2d;
@group(2) @binding(1) var haze: texture_2d<f32>;
@group(2) @binding(2) var squares: texture_2d<u32>;
@group(2) @binding(3) var around: texture_2d<u32>;

// kinds of line, as in builder.rs
const CORNER = 1u;
const GUIDE = 4u;
const CABLE = 8u;
const POLY = 16u;
/// Distances in `squares` and `around` are log2 of metres times this.
const CODE = 4095.9375;

struct Strip {
  @builtin(position) at: vec4f,
  /// One over the distance; metres along the stroke and height above the eye, over the distance.
  @location(0) near: f32,
  @location(1) along: vec2f,
  /// Pixels across and along the stroke.
  @location(2) x: f32,
  @location(3) y: f32,
  @location(4) @interpolate(flat) len: f32,
  @location(5) @interpolate(flat) across: vec2f,
  /// Feature size in metres.
  @location(6) @interpolate(flat) size: f32,
  /// Weight, chance, feature size, kind.
  @location(7) @interpolate(flat) marks: vec4u,
}
struct Stroke {
  a: vec3f,
  b: vec3f,
  marks: vec4u,
}
fn stroke(i: u32) -> Stroke {
  let p = table[i];
  let q = table[i + 1u];
  return Stroke(bitcast<vec3f>(p.xyz), bitcast<vec3f>(vec3u(p.w, q.xy)), bytes(q.z));
}
@vertex
fn city(@builtin(vertex_index) vertex: u32, @location(0) g: u32) -> Strip {
  let s = stroke(first_row(g) + (vertex >> 2u) * 2u);
  let at = tile_of(g, frame.eye);
  return strip(s.a + at, s.b + at, s.marks, card(vertex));
}
@vertex
fn vehicle(@builtin(vertex_index) vertex: u32, place: Place) -> Strip {
  let s = stroke((vertex >> 2u) * 2u);
  let a = turned(s.a * place.scale, place.turn) + place.p;
  let b = turned(s.b * place.scale, place.turn) + place.p;
  return strip(a, b, s.marks, card(vertex));
}

fn thickness(marks: vec4u, near: f32) -> f32 {
  let weight = f32(marks.x) / 255.0;
  return frame.px * select(mix(0.8, 2.15, near) * mix(0.75, 1.15, weight), 0.95, (marks.w & CABLE) != 0u);
}
/// How far the hand wobbles.
fn swing(marks: vec4u) -> f32 {
  return frame.px * select(1.0, 0.35, (marks.w & CABLE) != 0u);
}
/// Heavy lines close by are gone over twice.
fn twice(marks: vec4u, near: f32) -> bool {
  return (marks.w & CABLE) == 0u && marks.x > 158u && near > 0.12;
}
fn close_by(w: f32) -> f32 {
  return saturate(90.0 / w);
}
/// What is this much nearer than the surface behind it still counts as lying on it.
fn play(w: f32) -> f32 {
  return w * 0.004 + 0.12 + w * frame.fine * 1.5;
}

fn strip(a: vec3f, b: vec3f, marks: vec4u, corner: vec2f) -> Strip {
  let size = exp2((f32(marks.z) - 32.0) / 16.0);
  let none = Strip(NOWHERE, 0.0, vec2f(0.0), 0.0, 0.0, 0.0, vec2f(0.0), size, marks);
  var ca = frame.view * vec4f(a, 1.0);
  var cb = frame.view * vec4f(b, 1.0);
  let near = NEAR * 1.02;
  let long = length(b - a);
  var s0 = 0.0;
  var s1 = long;
  if ca.w < near && cb.w < near {
    return none;
  }
  if ca.w < near {
    let t = (near - ca.w) / (cb.w - ca.w);
    ca = mix(ca, cb, t);
    s0 = long * t;
  } else if cb.w < near {
    let t = (near - cb.w) / (ca.w - cb.w);
    cb = mix(cb, ca, t);
    s1 = long * (1.0 - t);
  }
  let closest = min(ca.w, cb.w);
  if size < 5.0 * frame.spare * frame.fine * closest {
    return none;
  }
  let sa = (ca.xy / ca.w * 0.5 + 0.5) * frame.size;
  let sb = (cb.xy / cb.w * 0.5 + 0.5) * frame.size;
  let len = length(sb - sa);
  if len < 0.35 * frame.px {
    return none;
  }
  let d = (sb - sa) / len;
  let across = vec2f(-d.y, d.x);

  // true edges run past both their ends, by chance
  let weight = f32(marks.x) / 255.0;
  let luck = f32(marks.y) / 255.0;
  var over = vec2f(select(0.0, 0.6 * frame.px, (marks.w & POLY) != 0u));
  if (marks.w & CORNER) != 0u {
    over = min(frame.px * (2.0 + vec2f(10.0, 12.0) * fract(luck * vec2f(7.31, 3.77)) * weight), vec2f(len * 0.12));
  }
  let near_by = close_by(closest);
  let amp = swing(marks);
  let wide = 1.28 * thickness(marks, near_by);
  let half = max(1.425 * amp + wide * 0.5, select(0.0, 1.8 * amp + wide * 0.3, twice(marks, near_by))) + 0.57;

  // draw no more of it than shows: first the stretch that is on the page, then, looking at the coarse map every few steps, what may
  // not be behind something
  let ia = 1.0 / ca.w;
  let ib = 1.0 / cb.w;
  let k = (ib - ia) / len;
  let t0 = -over.x;
  let t1 = len + over.y;
  let v = select(d, vec2f(1e-6), abs(d) < vec2f(1e-6));
  let lo = (-half - 2.0 - sa) / v;
  let hi = (frame.size + half + 2.0 - sa) / v;
  var u0 = max(t0, max(min(lo.x, hi.x), min(lo.y, hi.y)));
  var u1 = min(t1, min(max(lo.x, hi.x), max(lo.y, hi.y)));
  let m = u1 - u0;
  if m <= 0.0 {
    return none;
  }
  let coarse = m > 216.0;
  let n = i32(ceil(m / select(27.0, 154.0, coarse)));
  if n <= 16 {
    let st = m / f32(n);
    var i0 = -1;
    var i1 = -1;
    for (var i = 0; i < n; i++) {
      let t = u0 + f32(i) * st;
      let w = 1.0 / max(max(ia + k * t, ia + k * (t + st)), 1e-6);
      let q = vec2i(clamp(sa + d * (t + st * 0.5), vec2f(0.0), frame.size - 1.0)) >> vec2u(4u);
      let z = textureLoad(around, q, 0);
      if log2(max(w - play(w), 1.0)) <= f32(select(z.x, z.y, coarse)) / CODE + 0.0005 {
        if i0 < 0 {
          i0 = i;
        }
        i1 = i;
      }
    }
    if i0 < 0 {
      return none;
    }
    if i1 < n - 1 {
      u1 = u0 + f32(i1 + 1) * st;
    }
    u0 += f32(i0) * st;
  }

  let t = select(u0, u1, corner.y > 0.5);
  let u = (t - t0) / (t1 - t0);
  let side = (corner.x * 2.0 - 1.0) * half;
  let ks = (s1 * ib - s0 * ia) / len;
  let y0 = mix(a.y, b.y, s0 / max(long, 1e-3));
  let y1 = mix(a.y, b.y, s1 / max(long, 1e-3));
  return Strip(
    to_picture(vec4f((sa + d * t + across * side) / frame.size * 2.0 - 1.0, 0.0, 1.0)),
    mix(max(ia - k * over.x, 1e-6), max(ib + k * over.y, 1e-6), u),
    mix(vec2f(s0 * ia - ks * over.x, y0 * ia), vec2f(s1 * ib + ks * over.y, y1 * ib), u),
    side,
    t,
    len,
    across,
    size,
    marks,
  );
}

fn behind(p: vec2f) -> f32 {
  return metres(textureLoad(depth, vec2i(clamp(p, vec2f(0.0), frame.size - 1.0)), 0));
}
/// The farthest thing anywhere in this square.
fn farthest(p: vec2f) -> u32 {
  return textureLoad(squares, vec2i(clamp(p, vec2f(0.0), frame.size - 1.0)) >> vec2u(4u), 0).x;
}
@fragment
fn pencil(v: Strip) -> @location(0) vec4f {
  let w = 1.0 / v.near;
  let mpp = w * frame.fine;
  let poly = (v.marks.w & POLY) != 0u;
  let guide = (v.marks.w & GUIDE) != 0u;
  let cable = (v.marks.w & CABLE) != 0u;
  let shows = ramp(5.0, 14.0, v.size / (mpp * frame.spare));
  if shows <= 0.0 {
    return vec4f(0.0);
  }
  // most hidden strokes can be told from the coarse map alone; the test is made on the true edge, not on the wobbled one
  let c = v.at.xy - v.across * v.x;
  let bias = play(w);
  let beside = v.across * 1.3;
  if log2(max(w - bias, 1.0)) > f32(max(farthest(c + beside), farthest(c - beside))) / CODE {
    return vec4f(0.0);
  }

  // the hand: slow drift, a faster tremor, and in the flip-book a little boil
  let lg = log2(mpp * 80.0);
  let i = floor(lg);
  let luck = f32(v.marks.y) / 255.0;
  var sd = luck * 511.0;
  var s = v.along.x * w * exp2(-i);
  var slow = 0.0;
  if poly {
    sd = 3.0;
    s = dot(v.at.xy, vec2f(0.011, 0.0137)) / frame.px;
    slow = n1(s + sd);
  } else {
    slow = mix(n1(s + sd), n1(s * 0.5 + sd + 9.0), lg - i);
  }
  let fast = n1(s * 4.3 + sd * 1.7 + frame.leaf * 13.7);
  let amp = swing(v.marks);
  let off = ((slow - 0.5) * 2.1 + (fast - 0.5) * 0.75) * amp;
  let near = close_by(w);
  let wide = thickness(v.marks, near);
  let again = twice(v.marks, near);
  if !again && abs(v.x - off) > wide * 0.64 + 0.55 {
    return vec4f(0.0);
  }
  let press = n1(s * 1.7 + sd * 2.3 + 4.0) * 0.6 + n1(s * 7.0 + sd + frame.leaf * 3.1) * 0.4;
  let thick = wide * (0.72 + 0.56 * press);
  let blur = 0.55;
  var cover = 1.0 - ramp(thick * 0.5 - blur, thick * 0.5 + blur, abs(v.x - off));
  if again { // restate the big contours with a second, lighter pass
    let off2 = (n1(s * 1.31 + sd * 3.0 + 31.0) - 0.5) * 3.6 * amp;
    cover = max(cover, (1.0 - ramp(thick * 0.3 - blur, thick * 0.3 + blur, abs(v.x - off2))) * 0.42);
  }
  let weight = f32(v.marks.x) / 255.0;
  var ink = weight * mix(0.62, 1.08, press);
  if !poly {
    let px = frame.px;
    ink *= mix(0.35, 1.0, ramp(-6.0 * px, 5.0 * px, v.y)) * mix(0.2, 1.0, 1.0 - ramp(v.len - 9.0 * px, v.len + 8.0 * px, v.y));
  }
  if cover * ink < 0.004 {
    return vec4f(0.0);
  }

  // hidden-line removal
  let most = max(behind(c), max(behind(c + beside), behind(c - beside)));
  if w > most + bias {
    return vec4f(0.0);
  }
  // leave a breath of paper where a line passes behind something nearer
  if !guide {
    let r = v.across * 3.6 * frame.px;
    let q = vec2f(r.y, -r.x);
    let nearest = min(min(behind(c + r), behind(c - r)), min(behind(c + q), behind(c - q)));
    ink *= 1.0 - 0.85 * ramp(0.05, 0.16, (w - nearest) / w - 6.0 * mpp / w);
  }
  let mist = textureLoad(haze, vec2i(v.at.xy / frame.size * frame.haze_size), 0).r;
  let part = min(w / max(most, 1.0), 1.0);
  ink *= shows * pow(air(w, frame.eye.y + v.along.y * w), select(0.8, 1.5, cable)) * (1.0 - mist * part * part * 0.92) * edge_of_world(w);
  if guide {
    ink *= 0.5;
  }
  // the drawing appears stroke by stroke
  let size = f32(v.marks.z) / 255.0;
  let chance = h1(i32(v.marks.y) * 97 + i32(v.marks.z) * 13);
  let start = (0.06 + turn_of(w) * 0.5 + chance * 0.2 + (1.0 - saturate(size * 1.25)) * 0.22) * select(1.0, 0.25, guide);
  ink *= ramp(0.0, 0.015, frame.drawn - start - saturate(v.y / max(v.len, 1.0)) * 0.09);
  let q = cover * ink;
  return vec4f(q, 0.0, 0.0, q);
}
