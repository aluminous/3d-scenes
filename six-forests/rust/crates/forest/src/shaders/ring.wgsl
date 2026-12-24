// The mountains stand in a ring around the map. Maps of them run round the horizon in u, and outwards in v, with more
// detail close by.
const RING_START = 745.0;  // metres from the middle of the map
const RING_WIDTH = 5200.0;
const WIDENING = 1.6;
fn ring_radius(v: f32) -> f32 { return RING_START + pow(max(v, 0.0), WIDENING) * RING_WIDTH; }
fn ring_place(uv: vec2f) -> vec2f {
  let angle = uv.x * 2.0 * PI;
  return vec2f(cos(angle), sin(angle)) * ring_radius(uv.y);
}
fn ring_uv(p: vec2f) -> vec2f {
  return vec2f(atan2(p.y, p.x) / (2.0 * PI), pow(saturate((length(p) - RING_START) / RING_WIDTH), 1.0 / WIDENING));
}
