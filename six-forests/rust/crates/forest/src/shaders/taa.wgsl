// Temporal anti-aliasing: each frame is offset by a fraction of a pixel and merged with the last ones, so that dithered
// shadows, fog and leaf edges settle into smooth gradients instead of shimmering. The picture may have more pixels than
// the scene: those fill up over time, as each frame looks at slightly other places
#include common
#include view
#include screen
@group(1) @binding(0) var t_now: texture_2d<f32>;   // alpha: distance, negative on water that rain beats
@group(1) @binding(1) var t_past: texture_2d<f32>;  // alpha: blur of the lens

// Merged once for falling things to be drawn over, and once for the next frame to look back on
struct Merged { @location(0) picture: vec4f, @location(1) history: vec4f }
fn merged(c: vec4f) -> Merged { return Merged(c, c); }

// Brightness, red to blue and green to magenta, with highlights held down so that single bright pixels cannot flicker
fn encode(color: vec3f) -> vec3f {
  let c = color / (1.0 + max(color.r, max(color.g, color.b)) * F.tone);
  return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), c.r - c.b, dot(c, vec3f(-0.5, 1.0, -0.5)));
}
fn decode(y: vec3f) -> vec3f {
  let t = y.x - y.z * 0.5;
  let c = vec3f(t + y.y * 0.5, y.x + y.z * 0.5, t - y.y * 0.5);
  return max(c, vec3f(0.0)) / max(1.0 - max(c.r, max(c.g, c.b)) * F.tone, 0.002);
}
fn past(u: vec2f) -> vec4f { return textureSampleLevel(t_past, s_lin, u, 0.0); }
// The last picture between its pixels, by a curve that keeps it sharp (Catmull and Rom, without the corners)
fn past_sharp(u: vec2f) -> vec4f {
  let p = u / F.px;
  let c = floor(p - 0.5) + 0.5;
  let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w = w1 + w2;
  let a = (c - 1.0) * F.px;
  let b = (c + w2 / w) * F.px;
  let d = (c + 2.0) * F.px;
  let sum = past(vec2f(b.x, a.y)) * w.x * w0.y + past(vec2f(a.x, b.y)) * w0.x * w.y + past(b) * w.x * w.y
    + past(vec2f(d.x, b.y)) * w3.x * w.y + past(vec2f(b.x, d.y)) * w.x * w3.y;
  return max(sum / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y), vec4f(0.0, 0.0, 0.0, -1.0));
}
// How far out of focus something is, from -1 (well in front of the focus) to 1 (well behind)
fn blur(distance: f32) -> f32 {
  let d = abs(distance);
  return clamp(F.aperture * (d - F.focus) / max(d, 0.05), -1.0, 1.0);
}
const NARROW = 4.0;  // how little a pixel cares for what was seen farther from its middle
const COARSE = 0.25; // where the scene has an even smaller share of the pixels, they care as if it had this one:
                     // else what was seen could be so far away that it counts for nothing at all, and 0 / 0 is no colour
@fragment fn fs_taa(v: Screen) -> Merged {
  // Which of the places that the scene was looked at is nearest, and how far past it the middle of this pixel lies
  let size = vec2f(textureDimensions(t_now));
  let last = vec2i(size) - 1;
  let p = v.uv * size - F.jitter;
  let at = vec2i(floor(p));
  let past_it = fract(p) - 0.5;
  let here = textureLoad(t_now, clamp(at, vec2i(0), last), 0);

  // The colour now; those around the pixel; and which of its neighbours is nearest, for an edge moves with whatever is
  // in front
  let fewer = F.sharp < 1.0;
  let share_seen = max(F.sharp, COARSE);
  var now = vec4f(0.0);
  var weights = 0.0;
  var mean = vec3f(0.0);
  var square = vec3f(0.0);
  var near = 1e9;
  var toward = vec2f(0.0);
  for (var i = 0; i < 9; i++) {
    let step = vec2i(i % 3, i / 3) - 1;
    let c = textureLoad(t_now, clamp(at + step, vec2i(0), last), 0);
    if (abs(c.a) < near) {
      near = abs(c.a);
      toward = vec2f(step) / size;
    }
    let q = encode(c.rgb);
    mean += q;
    square += q * q;
    if (fewer) {
      let d = (vec2f(step) - past_it) / share_seen;
      let w = exp(-NARROW * dot(d, d));
      now += vec4f(q, blur(c.a)) * w;
      weights += w;
    }
  }
  mean /= 9.0;
  let spread = sqrt(max(square / 9.0 - mean * mean, vec3f(0.0)));
  var alone = vec4f(here.rgb, blur(here.a));
  if (fewer) {
    now /= weights;
    alone = vec4f(decode(now.rgb), now.a);
  } else {
    now = vec4f(encode(here.rgb), alone.a);
  }
  if (F.reset > 0.5) { return merged(alone); }

  // where that was in the last picture
  let P = look(v.uv + toward) * near;
  let a = F.cur * vec4f(P, 1.0);
  let b = F.prev * vec4f(P + F.shift, 1.0);
  let moved = (a.xy / a.w - b.xy / b.w) * 0.5;
  let u = v.uv - moved;
  if (b.w <= 0.0 || any(u < vec2f(0.0)) || any(u > vec2f(1.0))) { return merged(alone); }
  let old = past_sharp(u);

  // pull the old colour back to what is around the pixel now, less so if that is seen with fewer pixels
  var c = encode(old.rgb);
  let off = c - mean;
  let r = abs(off / (spread * 1.45 / share_seen + 1e-6));
  let k = max(r.x, max(r.y, r.z));
  if (k > 1.0) { c = mean + off / k; }
  let speed = length(moved / F.px);
  let calm = max(mix(0.045, 0.2, saturate(speed * 0.07)), 0.22 * smoothstep(2.2, 5.5, k));
  var share = select(max(calm, 1.0 / (1.0 + F.age)), 0.28, here.a < 0.0);
  // a frame counts for more where it looked right at the pixel; on average, `weights` is PI / NARROW * share_seen^2
  if (fewer) { share = min(share * weights * NARROW / (PI * share_seen * share_seen), 0.8); }
  return merged(vec4f(decode(mix(c, now.rgb, share)), mix(old.a, now.a, 0.2)));
}
