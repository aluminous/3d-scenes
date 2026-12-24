// Particles: pollen in the shafts and fireflies over the lit image, rain over the
// finished one. They are drawn inside those passes and test depth by hand.
@group(1) @binding(0) var shadow_t: texture_depth_2d_array;
@group(1) @binding(1) var gi0: texture_3d<f32>;
@group(1) @binding(2) var gi1: texture_3d<f32>;
@group(1) @binding(3) var gi2: texture_3d<f32>;
@group(1) @binding(4) var scene_depth: texture_depth_2d;

//#include shadow_lib
//#include gi_lib

struct Vo { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) col: vec3f };
const QUAD = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));

fn billboard(p: vec3f, size: f32, vi: u32) -> vec4f {
  var q = QUAD;
  let c = q[vi];
  let z = dot(p - F.cam.xyz, F.fwd.xyz);
  let s = max(size, z * F.up.w * F.size.w * 1.1);
  return F.view_proj * vec4f(p + (F.right.xyz * c.x + F.up.xyz * c.y) * s, 1.0);
}

@vertex fn vs_mote(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Vo {
  var o: Vo;
  var q = QUAD;
  let k = f32(ii);
  let h = vec3f(hash11(k * 1.13 + 0.3), hash11(k * 2.71 + 5.1), hash11(k * 0.57 + 9.7));
  let box = vec3f(11.0, 5.5, 11.0);
  let t = F.time.x;
  let drift = vec3f(F.wind.x, 0.0, F.wind.y) * 0.16 * (0.4 * t + F.wind.w) + vec3f(sin(t * 0.31 + k), 0.55 * sin(t * 0.23 + k * 1.7) - t * 0.012, cos(t * 0.27 + k * 2.3)) * 0.22;
  let base = h * box + drift;
  let ctr = F.cam.xyz + F.fwd.xyz * 4.5;
  let p = ctr + (fract((base - ctr) / box) - 0.5) * box;
  let z = dot(p - F.cam.xyz, F.fwd.xyz);
  let size = mix(0.0011, 0.0032, hash11(k * 3.3) * hash11(k * 7.7));
  o.clip = billboard(p, size, vi);
  o.uv = q[vi];
  let s = shadow_fast(p, 0);
  let c = dot(normalize(p - F.cam.xyz), F.sun_dir.xyz);
  let ph = 0.10 + 0.9 * pow(sat(c * 0.5 + 0.5), 5.0);
  let px = z * F.up.w * F.size.w * 1.1;
  let cov = min(sq(size / px), 1.0); // keep energy when clamped to a pixel
  let edge = smoothstep(0.35, 1.0, z) * (1.0 - smoothstep(6.5, 9.5, z));
  let tw = 0.55 + 0.45 * sin(t * (1.5 + 3.0 * h.x) + k);
  o.col = (F.sun_col.rgb * s * ph + gi_mean(p) * 0.25) * edge * tw * mix(cov, sqrt(cov), 0.5) * 0.85 * (1.0 - F.env.y);
  if (p.y < 0.05) { o.col = vec3f(0.0); }
  return o;
}

@vertex fn vs_fly(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Vo {
  var o: Vo;
  var q = QUAD;
  let k = f32(ii) + 1.0;
  let t = F.time.x * 0.22;
  let home = vec3f(mix(-9.0, 9.0, hash11(k * 1.7)), mix(0.35, 2.6, hash11(k * 3.1)), mix(-24.0, 20.0, hash11(k * 5.3)));
  let p = home + vec3f(sin(t * 1.3 + k * 2.1) + 0.5 * sin(t * 3.1 + k), 0.45 * sin(t * 1.9 + k * 1.3), cos(t * 1.1 + k * 3.7) + 0.5 * cos(t * 2.7 + k)) * 0.95;
  o.clip = billboard(p, 0.020, vi);
  o.uv = q[vi];
  let b = pow(sat(sin(F.time.x * (0.7 + 0.5 * hash11(k)) + k * 4.1)), 3.0);
  o.col = vec3f(0.62, 1.0, 0.18) * b * 5.0 * sat(F.env.z * 1.4 - 0.3) * (1.0 - F.env.y);
  return o;
}

@fragment fn fs_dot(i: Vo) -> @location(0) vec4f {
  if (textureLoad(scene_depth, vec2i(i.clip.xy), 0) > i.clip.z) { discard; }
  let r = dot(i.uv, i.uv);
  return vec4f(i.col * sq(sat(1.0 - r)), 0.0);
}

// Rain goes over the finished picture: temporal filtering would average the
// streaks away.
struct Ro { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) a: f32, @location(2) z: f32 };

// Under the roof of the nearest walk-in container?
fn dry(p: vec3f) -> bool {
  let d = p.xz - F.roof[0].xy;
  let x = dot(d, F.roof[0].zw);
  let y = dot(d, vec2f(-F.roof[0].w, F.roof[0].z));
  return F.roof[1].w > 0.5 && abs(x) < F.roof[1].x && abs(y) < F.roof[1].y && p.y < F.roof[1].z;
}

@vertex fn vs_rain(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Ro {
  var o: Ro;
  var q = QUAD;
  let k = f32(ii);
  let h = vec3f(hash11(k * 1.31), hash11(k * 2.17 + 3.0), hash11(k * 0.73 + 7.0));
  let box = vec3f(15.0, 9.0, 15.0);
  let sp = 8.5 + 2.5 * h.x;
  let vel = normalize(vec3f(F.wind.x * F.wind.z * 0.16, -1.0, F.wind.y * F.wind.z * 0.16));
  let fallen = vec3f(F.wind.x * F.wind.w * 0.16, -F.time.x, F.wind.y * F.wind.w * 0.16) * sp;
  let ctr = F.cam.xyz + F.fwd.xyz * 5.5;
  let base = h * box + fallen;
  let p = ctr + (fract((base - ctr) / box) - 0.5) * box;
  let c = q[vi];
  let side = normalize(cross(vel, p - F.cam.xyz));
  let z0 = dot(p - F.cam.xyz, F.fwd.xyz);
  let px = max(z0, 0.1) * F.up.w * F.out_size.w;
  let w = max(0.0013, px * 0.8);
  let v = p + side * c.x * w + vel * c.y * 0.19;
  o.clip = F.view_proj_nj * vec4f(v, 1.0);
  o.z = o.clip.w;
  o.uv = c;
  o.a = step(hash11(k * 3.77 + 1.0), F.env.y) * smoothstep(0.5, 1.5, z0) * mix(0.10, 0.30, min(0.0013 / w, 1.0)) * (0.6 + 0.8 * h.z);
  if (dry(p)) { o.a = 0.0; }
  if (o.a <= 0.0) { o.clip = vec4f(2.0, 2.0, 0.0, 1.0); }
  return o;
}
// Little crowns where the drops land.
@vertex fn vs_splash(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Ro {
  var o: Ro;
  var q = QUAD;
  let k = f32(ii) + 1.0;
  let ph = F.time.x * (3.6 + 2.0 * hash11(k * 1.9)) + hash11(k * 5.7) * 13.0;
  let n = floor(ph) % 512.0;
  let a = fract(ph);
  let box = 12.0;
  let h = vec2f(hash21(vec2f(k * 1.37, n + 0.5)), hash21(vec2f(n * 1.71 + 3.1, k)));
  let ctr = F.cam.xz + F.fwd.xz * 5.5;
  let xz = ctr + (fract((h * box - ctr) / box) - 0.5) * box;
  let p = vec3f(xz.x, 0.030 + 0.018 * a, xz.y);
  let c = q[vi];
  let s = mix(0.010, 0.026, sqrt(a)) * (0.7 + 0.6 * h.x);
  let v = p + F.right.xyz * c.x * s + vec3f(0.0, 1.0, 0.0) * c.y * s * 0.6;
  o.clip = F.view_proj_nj * vec4f(v, 1.0);
  o.z = o.clip.w - 0.05;
  o.uv = c;
  o.a = step(hash11(k * 2.3), F.env.y) * (1.0 - a) * 0.42 * smoothstep(0.8, 1.6, o.z) * (1.0 - smoothstep(7.0, 11.0, o.z));
  if (dry(p) || F.cam.y > 8.0) { o.a = 0.0; }
  if (o.a <= 0.0) { o.clip = vec4f(2.0, 2.0, 0.0, 1.0); }
  return o;
}
fn drop(i: Ro, shape: f32) -> vec4f {
  let d = textureLoad(scene_depth, vec2i(i.clip.xy * F.out_size.zw * F.size.xy), 0);
  if (lin_depth(d) < i.z) { discard; }
  let a = i.a * shape;
  // after dark the drops catch the string lights
  let near = 1.0 - smoothstep(2.0, 11.0, i.z);
  return vec4f(mix(vec3f(0.72, 0.77, 0.82), mix(vec3f(0.34, 0.37, 0.44), vec3f(0.95, 0.74, 0.47), near * F.env.w), F.env.z) * a, a);
}
@fragment fn fs_streak(i: Ro) -> @location(0) vec4f { return drop(i, (1.0 - abs(i.uv.x)) * sat(1.0 - i.uv.y * i.uv.y)); }
@fragment fn fs_splash(i: Ro) -> @location(0) vec4f {
  let r = length(i.uv * vec2f(1.0, 0.8) + vec2f(0.0, 0.5));
  return drop(i, sat(1.0 - abs(r - 0.72) * 4.5) * step(-0.75, i.uv.y));
}
