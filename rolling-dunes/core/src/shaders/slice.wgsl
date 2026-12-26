// How an upright slice of the air behind an edge lies in its picture (`plume.rs`): there is more room for what is close to
// the edge. `q`: meters from the edge along the wind, and up
const CLOSE = 0.8;
const LONG = 60.;
const LOW = vec2f(0.5, 0.42);  // so far it reaches down at the edge, and by so much more for each meter
const HIGH = vec2f(0.5, 0.28); // and up
const SLICES = 8.;
fn in_slice(q: vec2f) -> vec2f {
  let x = max(q.x, 0.);
  let low = LOW.x + LOW.y*x;
  return vec2f(log(1. + x/CLOSE)/log(1. + LONG/CLOSE), (q.y + low)/(low + HIGH.x + HIGH.y*x));
}
fn from_slice(at: vec2f) -> vec2f {
  let x = CLOSE*(exp(at.x*log(1. + LONG/CLOSE)) - 1.);
  let low = LOW.x + LOW.y*x;
  return vec2f(x, at.y*(low + HIGH.x + HIGH.y*x) - low);
}
