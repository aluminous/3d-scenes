// Every edge as a drawn stroke: wobble, pressure, overshoot, taper. A stroke is a strip just wide enough for the widest swing of the
// hand, and the pencil's path within it is worked out for each pixel.
@group(2) @binding(0) var depth: texture_depth_2d;
@group(2) @binding(1) var haze: texture_2d<f32>;
/// The stretches of strokes that may show, and how many there are.
@group(2) @binding(2) var<storage, read> pieces: array<vec4u>;
@group(2) @binding(3) var<storage, read> tally: array<u32, 6>;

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
const NO_STRIP = Strip(NOWHERE, 0.0, vec2f(0.0), 0.0, 0.0, 0.0, vec2f(0.0), 0.0, vec4u(0u));

@vertex
fn city(@builtin(vertex_index) vertex: u32, @builtin(instance_index) lot: u32) -> Strip {
  let i = lot * 64u + (vertex >> 2u);
  if i >= tally[5] {
    return NO_STRIP;
  }
  let piece = pieces[i];
  let s = stroke(first_row(piece.x));
  let tile = tile_of(piece.x, frame.eye);
  return strip(s.a + tile, s.b + tile, s.marks, bitcast<vec2f>(piece.yz), card(vertex));
}
@vertex
fn vehicle(@builtin(vertex_index) vertex: u32, place: Place) -> Strip {
  let s = stroke((vertex >> 2u) * 2u);
  let a = turned(s.a * place.scale, place.turn) + place.p;
  let b = turned(s.b * place.scale, place.turn) + place.p;
  let shown = on_page(track(a, b, s.marks));
  if shown.x >= shown.y {
    return NO_STRIP;
  }
  return strip(a, b, s.marks, shown, card(vertex));
}
/// One corner of the strip for a stroke from a to b, of which this much is shown.
fn strip(a: vec3f, b: vec3f, marks: vec4u, shown: vec2f, corner: vec2f) -> Strip {
  let t = track(a, b, marks);
  if t.len == 0.0 {
    return NO_STRIP;
  }
  let along = select(shown.x, shown.y, corner.y > 0.5);
  let side = (corner.x * 2.0 - 1.0) * t.half;
  let across = vec2f(-t.way.y, t.way.x);
  // all of these, over the distance, change evenly along the page, past both ends too
  let u = along / t.len;
  let y = mix(vec2f(a.y), vec2f(b.y), t.s / max(length(b - a), 1e-3));
  return Strip(
    to_picture(vec4f((t.start + t.way * along + across * side) / frame.size * 2.0 - 1.0, 0.0, 1.0)),
    max(mix(t.near.x, t.near.y, u), 1e-6),
    vec2f(mix(t.s.x * t.near.x, t.s.y * t.near.y, u), mix(y.x * t.near.x, y.y * t.near.y, u)),
    side,
    along,
    t.len,
    across,
    feature(marks),
    marks,
  );
}

fn behind(p: vec2f) -> f32 {
  return metres(textureLoad(depth, vec2i(clamp(p, vec2f(0.0), frame.size - 1.0)), 0));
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

  // hidden-line removal; the test is made on the true edge, not on the wobbled one
  let c = v.at.xy - v.across * v.x;
  let bias = play(w);
  let beside = v.across * 1.3;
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
