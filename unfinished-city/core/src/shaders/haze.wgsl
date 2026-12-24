// Marches through the haze; where the sun gets between towers it leaves shafts. A quarter of the page's size.
@group(2) @binding(0) var depth: texture_depth_2d;
@group(2) @binding(1) var bars: texture_2d<f32>;
@group(2) @binding(2) var noise: texture_3d<f32>;
@group(2) @binding(3) var tiled: sampler;

@fragment
fn march(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let t = at.xy / frame.haze_size;
  let d = textureLoad(depth, vec2i(t * frame.size), 0);
  let w = select(metres(d), 9000.0, d >= 1.0);
  let z = log2(w) / 16.0 * 255.0;
  if bare(t * frame.size, 8.0 * frame.px) {
    return vec4f(0.0, 0.0, floor(z) / 255.0, fract(z));
  }
  let r = ray(t);
  let long = length(r);
  let jitter = h2(vec2i(at.xy) & vec2i(7), 3);
  let steps = 20;
  var left = 1.0;
  var lit = 0.0;
  var whole = 0.0;
  var last = 0.0;
  for (var i = 0; i < steps; i++) {
    let k = (f32(i) + jitter) / f32(steps);
    let s = k * k * min(w, 7000.0);
    let ds = (s - last) * long;
    last = s;
    let q = frame.eye + r * s;
    let slow = vec3f(frame.time * 0.0016, -frame.time * 0.0009, 0.0);
    let fast = vec3f(frame.time * 0.004, -frame.time * 0.006, 0.0);
    let n = textureSampleLevel(noise, tiled, vec3f(q.x, q.y * 1.9, q.z) * (9.0 / PERIOD) + slow, 0.0).r;
    let m = textureSampleLevel(noise, tiled, vec3f(q.x, q.y * 2.4, q.z) * (34.0 / PERIOD) + fast, 0.0).r;
    let bank = ramp(0.52, 0.86, n * 0.72 + m * 0.28);
    let low = exp(-max(q.y - 20.0, 0.0) / 95.0) * (0.35 + 1.5 * bank) * 0.0031;
    let thick = (low + bank * 0.00042 * exp(-max(q.y - 420.0, 0.0) / 500.0));
    let sun = textureSampleLevel(bars, tiled, (q.xz - frame.sun.xz / frame.sun.y * q.y) / PERIOD, 0.0).r;
    let weight = ds * exp(-s * 0.0011) * ramp(900.0, 250.0, q.y);
    lit += sun * weight * left;
    whole += weight;
    left *= exp(-thick * ds);
  }

  // steam and spray: soft balls crossed analytically, then torn by noise
  let along = r / long;
  let end = w * long;
  for (var i = 0; i < 24; i++) {
    let strength = frame.puff_strength[i >> 2u][i & 3];
    if strength <= 0.0 {
      continue;
    }
    let b = frame.puffs[i];
    let s = dot(b.xyz, along);
    let q = b.xyz - along * s;
    let off = dot(q, q) / (b.w * b.w);
    if off > 5.0 || s < -b.w {
      continue;
    }
    let p = (frame.eye + along * min(s, end)) / PERIOD * 120.0;
    let n = textureSampleLevel(noise, tiled, p + vec3f(0.0, -frame.time * 0.05, frame.time * 0.01), 0.0).r;
    let thick = exp(-off * 1.5) * ramp(-b.w, b.w, end - s) * ramp(-b.w * 0.5, b.w, s);
    left *= 1.0 - saturate(strength * thick * (0.35 + 1.25 * n));
  }
  return vec4f(1.0 - left, select(0.0, lit / max(whole, 1e-9), whole > 0.0), floor(z) / 255.0, fract(z));
}
