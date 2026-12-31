// The pattern of falling water, tileable: across the fall, and along the time that the water has been falling.
// Clumps with a blunt front below and a tail that spreads behind them; the same, smaller; threads; soft clouds.
@group(0) @binding(0) var out2: texture_storage_2d_array<rgba8unorm, write>;

fn rnd(p: vec2i, n: vec2i, s: u32) -> vec4f {
  let q = ((p % n) + n) % n;
  var v = vec3u(u32(q.x), u32(q.y), s) * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  let w = v.x ^ (v.y * 7u);
  return vec4f(vec4u(v, w) >> vec4u(8u)) / 16777215.0;
}

fn value(x: vec2f, n: vec2i, s: u32) -> f32 {
  let p = x * vec2f(n); let i = vec2i(floor(p)); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  return mix(mix(rnd(i, n, s).x, rnd(i + vec2i(1, 0), n, s).x, u.x), mix(rnd(i + vec2i(0, 1), n, s).x, rnd(i + vec2i(1, 1), n, s).x, u.x), u.y);
}
fn cloud(x: vec2f, n0: vec2i, s: u32) -> f32 {
  var r = 0.0; var a = 0.5; var n = n0;
  for (var k = 0u; k < 5u; k++) { r += a * value(x, n, s + k); a *= 0.5; n *= 2; }
  return r / 0.97;
}

fn comets(x: vec2f, n: vec2i, s: u32, long: f32, wide: f32) -> f32 {
  let p = x * vec2f(n); let i = vec2i(floor(p)); let f = p - vec2f(i);
  var best = 0.0;
  for (var dy = -1; dy <= 2; dy++) { for (var dx = -2; dx <= 2; dx++) {
    let r = rnd(i + vec2i(dx, dy), n, s);
    let d = f - vec2f(f32(dx), f32(dy)) - r.xy;
    let size = 0.45 + 0.75 * r.z * r.z;
    // behind the front, which runs ahead downwards
    let back = -d.y / (long * size);
    let w = wide * size * sqrt(clamp(back * 1.6 + 0.03, 0.0, 1.4));
    let side = abs(d.x) / max(w, 1e-3);
    let body = smoothstep(1.0, 0.25, side) * smoothstep(-0.035, 0.05, back) * exp(-1.9 * max(back, 0.0));
    best = max(best, body * (0.55 + 0.45 * r.w));
  } }
  return best;
}

@compute @workgroup_size(8, 8) fn main(@builtin(global_invocation_id) id: vec3u) {
  let x = (vec2f(id.xy) + 0.5) / 512.0;
  // nothing falls quite straight
  let bent = x + vec2f(cloud(x, vec2i(5, 6), 40u) - 0.5, 0.0) * vec2f(0.09, 0.0) + vec2f(cloud(x, vec2i(18, 22), 50u) - 0.5, cloud(x, vec2i(20, 16), 60u) - 0.5) * vec2f(0.022, 0.030);
  let a = comets(bent, vec2i(9, 4), 1u, 0.95, 0.62);
  let b = comets(bent + 0.21, vec2i(24, 11), 2u, 1.0, 0.60);
  let c = comets(bent + 0.47, vec2i(61, 26), 3u, 1.3, 0.55);
  // long thin fibres and round froth, which the clumps come apart into
  let fibre = cloud(bent + vec2f(cloud(x, vec2i(9, 14), 70u) - 0.5, 0.0) * vec2f(0.05, 0.0), vec2i(58, 9), 4u);
  let froth = cloud(bent, vec2i(30, 26), 5u);
  let grain = fibre * 0.62 + froth * 0.38;
  let torn = (grain - 0.5) * 2.3;
  let big = smoothstep(0.16, 0.92, a + torn * (0.42 + 0.35 * (1.0 - a)));
  let small = smoothstep(0.20, 0.90, max(b, c * 0.8) + torn * 0.45);
  let thread = smoothstep(0.42, 0.86, fibre * 0.8 + max(c, b * 0.6) * 0.34 + (froth - 0.5) * 0.5);
  let d = cloud(x, vec2i(6, 6), 9u);
  textureStore(out2, vec2i(id.xy), 0, vec4f(big, small, thread, d));
}
