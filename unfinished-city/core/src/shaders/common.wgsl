// What every pass knows, and the small change of the trade: chance, noise, air and distance.
//
// Pictures between passes are kept with their bottom row first, so `position.xy` counts pixels from the bottom left corner of the page
// everywhere but in page.wgsl. "Reference pixels" are the pencil's own measure: `px` real ones make one.

// Every shader also gets what `numbers` in builder.rs lists, such as NEAR, FAR and PERIOD, the side of the tile that repeats.

struct Frame {
  /// From metres around the eye to the page, and to both shadow maps.
  view: mat4x4f,
  light: array<mat4x4f, 2>,
  /// The eye, within the tile, and the time in seconds.
  eye: vec3f,
  time: f32,
  sun: vec3f,
  /// How much of the drawing is done, 0 to 1.6 and beyond.
  drawn: f32,
  /// The ray through the middle of the page, and half the page across and up.
  ahead: vec3f,
  px: f32,
  across: vec3f,
  /// Metres to a reference pixel, one metre away.
  fine: f32,
  up: vec3f,
  /// 1 when it is drawn in white on black.
  night: f32,
  /// The margins of the sheet in reference pixels: left, bottom, right, top.
  margin: vec4f,
  /// Where anything is drawn at all, in pixels: the border and what runs past it, or the whole page.
  room: vec4f,
  /// Sizes of the page and of the haze, in pixels.
  size: vec2f,
  haze_size: vec2f,
  /// Where the canyon runs to, in reference pixels.
  vanish: vec2f,
  /// How far the border has been ruled, 0 to 1.
  ruled: f32,
  /// Above 1 leaves out more small things.
  spare: f32,
  /// Which drawing of the flip-book this is.
  leaf: f32,
  /// The pixels to a reference pixel that grain and hatching are made for, even while fewer are drawn.
  grain: f32,
  puffs: array<vec4f, PUFFS>,
  puff_strength: array<vec4f, PUFFS / 4>,
}
@group(0) @binding(0) var<uniform> frame: Frame;

fn pcg(v: u32) -> u32 {
  let s = v * 747796405u + 2891336453u;
  let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
  return (w >> 22u) ^ w;
}
fn pcg4(v: vec4u) -> vec4u {
  let s = v * 747796405u + 2891336453u;
  let w = ((s >> ((s >> vec4u(28u)) + 4u)) ^ s) * 277803737u;
  return (w >> vec4u(22u)) ^ w;
}
const UNIT = 2.3283064e-10;
/// A number from 0 to 1 for every whole number, and for every square of a plane.
fn h1(a: i32) -> f32 {
  return f32(pcg(u32(a))) * UNIT;
}
fn h2(c: vec2i, s: i32) -> f32 {
  return f32(pcg(u32(c.x) + pcg(u32(c.y) + pcg(u32(s))))) * UNIT;
}
/// Smooth noise from 0 to 1 along a line, and over a plane.
fn n1(x: f32) -> f32 {
  let i = floor(x);
  let f = x - i;
  let k = i32(i);
  return mix(h1(k), h1(k + 1), f * f * (3.0 - 2.0 * f));
}
fn n2(p: vec2f, s: i32) -> f32 {
  let i = floor(p);
  let t = p - i;
  let f = t * t * (3.0 - 2.0 * t);
  // h2 at four corners at once: they share most of the sum
  let c = vec2u(vec2i(i));
  let k = c.y + pcg(u32(s));
  let rows = vec4u(vec2u(pcg(k)), vec2u(pcg(k + 1u)));
  let h = vec4f(pcg4(vec4u(c.x, c.x + 1u, c.x, c.x + 1u) + rows)) * UNIT;
  let m = mix(h.xz, h.yw, f.x);
  return mix(m.x, m.y, f.y);
}
/// From 0 at a to 1 at b, with soft ends; a may lie above b.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
  let t = saturate((x - a) / (b - a));
  return t * t * (3.0 - 2.0 * t);
}

/// Haze pools low between the towers and thins with height. This is what survives of something so far away at height y.
fn air(w: f32, y: f32) -> f32 {
  let a = exp(-max(frame.eye.y, 0.0) / 430.0);
  let b = exp(-max(y, 0.0) / 430.0);
  let d = (y - frame.eye.y) / 430.0;
  let level = abs(d) < 0.02;
  let low = select((a - b) / select(d, 1.0, level), 0.5 * (a + b), level);
  return exp(-w * w / (w + 170.0) * (low / 430.0 + 1.0 / 5200.0));
}
/// Metres along the view, from a number in the depth buffer.
fn metres(d: f32) -> f32 {
  return NEAR * FAR / (FAR - d * (FAR - NEAR));
}
/// The last stretch before the edge of the world, where towers would otherwise pop up.
fn edge_of_world(w: f32) -> f32 {
  return ramp(FAR, FAR * 0.92, w);
}
/// When, in the making of the drawing, something this far away gets drawn.
fn turn_of(w: f32) -> f32 {
  return saturate(log2(max(w, 24.0) / 24.0) / 7.2);
}

/// From the matrices' own space, where up is up and depth runs from -1 to 1, to a picture that is kept bottom row first.
fn to_picture(p: vec4f) -> vec4f {
  return vec4f(p.x, -p.y, (p.z + p.w) * 0.5, p.w);
}
/// Is there nothing to draw at this pixel, nor within so many pixels of it?
fn bare(at: vec2f, reach: f32) -> bool {
  return any(at < frame.room.xy - reach) || any(at > frame.room.zw + reach);
}
/// Only what crosses the border may run on past it. Does what reaches from here to there lie wholly beyond?
fn outside(lo: vec2f, hi: vec2f) -> bool {
  let least = frame.margin.xy * frame.px;
  let most = frame.size - frame.margin.zw * frame.px;
  return frame.margin.x > 0.0 && (any(hi < least) || any(lo > most));
}
/// Where something that `frame.view` has turned lies on the page, in pixels.
fn place_on_page(p: vec4f) -> vec2f {
  return (p.xy / p.w * 0.5 + 0.5) * frame.size;
}
/// Nowhere on the page.
const NOWHERE = vec4f(2.0, 2.0, 2.0, 1.0);
