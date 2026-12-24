// Temporal anti-aliasing that also upscales from render to output resolution.
// Alpha of the history remembers how far each pixel's brightness has been swinging lately, or, below
// zero, that something flew past here a few frames ago.
@group(1) @binding(0) var t_cur: texture_2d<f32>;
@group(1) @binding(1) var t_vel: texture_2d<f32>;
@group(1) @binding(2) var g_depth: texture_depth_2d;
@group(1) @binding(3) var t_hist: texture_2d<f32>;
@group(1) @binding(4) var g_extra: texture_2d<f32>;
@group(1) @binding(5) var t_seen: texture_2d<f32>; // how far away the thing in front was

struct Out { @location(0) col: vec4f, @location(1) seen: f32 };

fn to_y(c: vec3f) -> vec3f { return vec3f(dot(c, vec3f(0.25, 0.5, 0.25)), dot(c, vec3f(0.5, 0.0, -0.5)), dot(c, vec3f(-0.25, 0.5, -0.25))); }
fn from_y(c: vec3f) -> vec3f { return vec3f(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z); }
fn squash(c: vec3f) -> vec3f { return c / (1.0 + lum(c)); }
fn unsquash(c: vec3f) -> vec3f { return c / max(1.0 - lum(c), 0.004); }

fn history(uv: vec2f) -> vec4f { // Catmull-Rom in five bilinear taps
  let n = F.out_res.xy; let p = uv * n; let c = floor(p - 0.5) + 0.5; let f = p - c;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f)); let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f)); let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2; let t0 = (c - 1.0) / n; let t3 = (c + 2.0) / n; let t12 = (c + w2 / w12) / n;
  var s = textureSampleLevel(t_hist, s_clamp, vec2f(t12.x, t0.y), 0.0).rgb * (w12.x * w0.y);
  s += textureSampleLevel(t_hist, s_clamp, vec2f(t0.x, t12.y), 0.0).rgb * (w0.x * w12.y);
  let mid = textureSampleLevel(t_hist, s_clamp, t12, 0.0);
  s += mid.rgb * (w12.x * w12.y);
  s += textureSampleLevel(t_hist, s_clamp, vec2f(t3.x, t12.y), 0.0).rgb * (w3.x * w12.y);
  s += textureSampleLevel(t_hist, s_clamp, vec2f(t12.x, t3.y), 0.0).rgb * (w12.x * w3.y);
  let w = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
  return vec4f(max(s / w, vec3f(0.0)), mid.a);
}

@fragment fn fs(i: Full) -> Out {
  let rp = i.uv * F.res.xy;
  let jit = F.jitter.xy * vec2f(0.5, -0.5) * F.res.xy;
  let base = vec2i(floor(rp + jit));
  let hi = vec2i(F.res.xy) - 1;
  let ratio = F.out_res.x / F.res.x;
  var sum = vec3f(0.0); var wsum = 0.0; var wmax = 0.0;
  var m1 = vec3f(0.0); var m2 = vec3f(0.0); var lo = vec3f(1e9); var up = vec3f(-1e9);
  var near = 0.0; var at = base; var mark = 1.0; var front = 0.0;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let k = clamp(base + vec2i(x, y), vec2i(0), hi);
    let raw = textureLoad(t_cur, k, 0); mark = min(mark, raw.a);
    let c = to_y(squash(clamp(raw.rgb, vec3f(0.0), vec3f(3e4))));
    let d = vec2f(base + vec2i(x, y)) + 0.5 - jit - rp;
    let w = exp(-2.2 * dot(d, d) * ratio);
    sum += c * w; wsum += w; wmax = max(wmax, w);
    m1 += c; m2 += c * c; lo = min(lo, c); up = max(up, c);
    let z = textureLoad(g_depth, k, 0);
    if (z > near) { near = z; at = k; }
    if (dot(d, d) < 0.56) { front = max(front, z); } // its colour counts here
  } }
  var cur = sum / wsum;
  var vel = textureLoad(t_vel, clamp(at, vec2i(0), hi), 0).rg;
  if (near <= 0.0) {
    let d = F.fwd.xyz + F.right.xyz * ((i.uv.x * 2.0 - 1.0) * F.right.w) + F.up.xyz * ((1.0 - i.uv.y * 2.0) * F.up.w);
    let q = F.vp_prev * vec4f(d, 0.0);
    vel = i.uv - ndc_uv(q.xy / q.w);
  }
  let prev = i.uv - vel;
  let here = min(lin_z(front), 6e4);
  if (any(prev < vec2f(0.0)) || any(prev >= vec2f(1.0)) || F.misc.x < 1.0) { return Out(vec4f(unsquash(from_y(cur)), 0.0), here); }
  // When a leaf or a stem close to the eye has swayed out of the way, its colour in the history has to go with
  // it. Farther off, things finer than a pixel come and go in every frame, and that must not count.
  var seen = 1e5;
  let sp = prev * F.out_res.xy - 0.5; let sf = fract(sp);
  for (var k = 0; k < 4; k++) {
    let o = vec2i(k & 1, k >> 1); let w = mix(1.0 - sf, sf, vec2f(o));
    if (w.x * w.y > 0.12) { seen = min(seen, textureLoad(t_seen, clamp(vec2i(floor(sp)) + o, vec2i(0), vec2i(F.out_res.xy) - 1), 0).x); }
  }
  let close = seen * F.up.w * 2.0 * F.out_res.w < 0.003;
  let gone = close && lin_z(near) > seen * 1.10 + 0.04;
  if (gone || !close || here < seen * 1.08 + 0.02) { seen = here; }
  let mean = m1 / 9.0; let dev = sqrt(max(m2 / 9.0 - mean * mean, vec3f(0.0)));
  let past = history(prev);
  var h = to_y(squash(past.rgb));
  let speed = length(vel * F.out_res.xy);
  // Leaves and grass finer than a pixel look different in every frame. Where a pixel keeps swinging
  // about a mean, give the history room, so that it settles on that mean and does not flicker.
  let flier = abs(textureLoad(g_extra, clamp(at, vec2i(0), hi), 0).b * 255.0 - 1.0) < 0.5;
  let spark = mark < -0.005;
  var calm = sat(2.0 - speed * 378.0 / F.out_res.y);
  if (F.fire.w > 0.0) { // flames have a shape of their own in every frame
    let o = F.fire.xyz + vec3f(0.0, 0.8, 0.0) - F.cam.xyz;
    let d = normalize(F.fwd.xyz + F.right.xyz * ((i.uv.x * 2.0 - 1.0) * F.right.w) + F.up.xyz * ((1.0 - i.uv.y * 2.0) * F.up.w));
    calm *= smoothstep(0.6, 1.1, length(o - d * dot(o, d)));
  }
  let room = max(past.a, 0.0) * 2.0 * calm;
  var tag = mix(past.a, abs(cur.x - h.x), 0.08) * calm;
  // pull history towards the neighbourhood's colours
  let ext = dev * 1.25 + 0.0015;
  let a = max(lo, mean - ext) - room; let b = min(up, mean + ext) + room;
  let c0 = 0.5 * (a + b); let e0 = 0.5 * (b - a) + 1e-5;
  let v = h - c0; let u = abs(v / e0); let m = max(u.x, max(u.y, u.z));
  h = select(h, c0 + v / m, m > 1.0);
  var blend = mix(0.075, 0.16, sat(speed / 24.0)) * mix(1.0, sat(wmax * 1.3), sat(ratio - 1.0));
  if (spark) { tag = -1.0; blend = max(blend, 0.4); }
  else if (flier) { tag = -1.0; }
  else if (gone || past.a < -0.01) { // just uncovered: gather afresh
    let known = select(1.0 + past.a, 0.0, gone);
    blend = max(blend, 1.0 / (1.0 + 8.0 * known));
    cur = mix(mean, cur, sat(known * 1.6)); // soft at first rather than grainy
    tag = min(known - 0.875, 0.0);
  }
  return Out(vec4f(unsquash(max(from_y(mix(h, cur, blend)), vec3f(0.0))), tag), seen);
}
