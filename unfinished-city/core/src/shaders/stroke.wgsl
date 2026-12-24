// A stroke of the pencil, from the table to the page.
// kinds of line, as in builder.rs
const CORNER = 1u;
const GUIDE = 4u;
const CABLE = 8u;
const POLY = 16u;

struct Stroke {
  a: vec3f,
  b: vec3f,
  /// Weight, chance, feature size, kind.
  marks: vec4u,
}
fn stroke(i: u32) -> Stroke {
  let p = table[i];
  let q = table[i + 1u];
  return Stroke(bitcast<vec3f>(p.xyz), bitcast<vec3f>(vec3u(p.w, q.xy)), bytes(q.z));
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

/// Where a stroke runs on the page. Pixels along it are counted from where it starts, or where it comes into view.
struct Track {
  start: vec2f,
  way: vec2f,
  len: f32,
  /// Metres along the stroke, and one over the distance, at both ends.
  s: vec2f,
  near: vec2f,
  /// True edges run past both their ends.
  over: vec2f,
  /// Half the width that the hand may swing over.
  half: f32,
}
const NO_TRACK = Track(vec2f(0.0), vec2f(0.0), 0.0, vec2f(0.0), vec2f(0.0), vec2f(0.0), 0.0);

fn feature(marks: vec4u) -> f32 {
  return exp2((f32(marks.z) - 32.0) / 16.0);
}
/// Its length is 0 if there is nothing to see.
fn track(a: vec3f, b: vec3f, marks: vec4u) -> Track {
  var ca = frame.view * vec4f(a, 1.0);
  var cb = frame.view * vec4f(b, 1.0);
  let near = NEAR * 1.02;
  let long = length(b - a);
  var s = vec2f(0.0, long);
  if ca.w < near && cb.w < near {
    return NO_TRACK;
  }
  if ca.w < near {
    let t = (near - ca.w) / (cb.w - ca.w);
    ca = mix(ca, cb, t);
    s.x = long * t;
  } else if cb.w < near {
    let t = (near - cb.w) / (ca.w - cb.w);
    cb = mix(cb, ca, t);
    s.y = long * (1.0 - t);
  }
  let closest = min(ca.w, cb.w);
  if feature(marks) < 5.0 * frame.spare * frame.fine * closest {
    return NO_TRACK;
  }
  let start = (ca.xy / ca.w * 0.5 + 0.5) * frame.size;
  let end = (cb.xy / cb.w * 0.5 + 0.5) * frame.size;
  let len = length(end - start);
  if len < 0.35 * frame.px {
    return NO_TRACK;
  }
  // only what crosses the border may run on past it
  let low = frame.margin.xy * frame.px;
  let high = frame.size - frame.margin.zw * frame.px;
  if frame.margin.x > 0.0 && (any(max(start, end) < low) || any(min(start, end) > high)) {
    return NO_TRACK;
  }

  // edges run past their ends by chance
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
  return Track(start, (end - start) / len, len, s, 1.0 / vec2f(ca.w, cb.w), over, half);
}
/// The stretch of it that can show, from where to where; nothing if it ends before it starts.
fn on_page(t: Track) -> vec2f {
  let way = select(t.way, vec2f(1e-6), abs(t.way) < vec2f(1e-6));
  let lo = (frame.room.xy - t.half - 2.0 - t.start) / way;
  let hi = (frame.room.zw + t.half + 2.0 - t.start) / way;
  let enters = max(min(lo.x, hi.x), min(lo.y, hi.y));
  let leaves = min(max(lo.x, hi.x), max(lo.y, hi.y));
  return vec2f(max(enters, -t.over.x), min(leaves, t.len + t.over.y));
}
