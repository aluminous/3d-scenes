// Shared by every pass: frame uniforms, samplers and small helpers.
// Depth is reversed with an infinite far plane: 1 at the near plane, 0 at infinity.

const PI = 3.14159265;
const TAU = 6.2831853;
const SWELLS = 6;
const LAP = 3900.0; // the clock may start over after so many seconds, see frame.rs

struct Frame {
  vp: mat4x4f,        // current, jittered
  vp_cur: mat4x4f,    // current, no jitter
  vp_prev: mat4x4f,   // previous, no jitter
  cam: vec4f,         // position, time
  cam_prev: vec4f,    // previous position, previous time
  right: vec4f,       // w: tan of half the horizontal field of view
  up: vec4f,          // w: tan of half the vertical field of view
  fwd: vec4f,         // w: near plane
  res: vec4f,         // render size, 1 / size
  out_res: vec4f,     // output size, 1 / size
  jitter: vec4f,      // xy: this frame's jitter in ndc
  sun: vec4f,         // towards the sun
  key: vec4f,         // towards the shadow-casting light (sun or moon), w: 1 sun, 0 moon
  key_col: vec4f,     // its irradiance at the ground, w: night factor
  top_col: vec4f,     // its irradiance above the atmosphere
  wind: vec4f,        // direction xz, speed m/s
  misc: vec4f,        // frame index, dt
  sim: vec4f,         // water grid: origin xz, size, 1 / size
  land: vec4f,        // terrain grid: origin xz, size, 1 / size
  sky: vec4f,         // x: blend between panoramas, yz: the moment each one shows
  sea: vec4f,         // x: still depth offshore
  gust: vec4f,        // how far the gusts have travelled: now, and a frame ago
  fire: vec4f,        // camp fire position, intensity
  lamp: vec4f,        // lantern position, intensity
  swell: array<vec4f, 12>, // per component: (kx, kz, omega, amplitude), (phase, dirx, dirz, 0)
  csm: array<mat4x4f, 4>,
  csm_info: array<vec4f, 4>, // texel size in metres, depth range in metres, 1 / map size
  scatter: array<vec4u, 64>, // blue noise, 32 by 32 texels of 8 bits
};

@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var s_rep: sampler;    // trilinear, repeat
@group(0) @binding(2) var s_clamp: sampler;  // trilinear, clamp
@group(0) @binding(3) var s_aniso: sampler;  // anisotropic, repeat
@group(0) @binding(4) var s_cmp: sampler_comparison;
@group(0) @binding(5) var t_noise: texture_2d<f32>; // tileable: soft fbm, cells, fine fbm, net of bubble walls

struct Full { @builtin(position) pos: vec4f, @location(0) uv: vec2f };

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> Full {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Full(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), p);
}

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn sat3(x: vec3f) -> vec3f { return clamp(x, vec3f(0.0), vec3f(1.0)); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn sq(x: f32) -> f32 { return x * x; }

// Places on the ground as texture coordinates of the two grids.
fn land_uv(p: vec2f) -> vec2f { return (p - F.land.xy) * F.land.w; }
fn sim_uv(p: vec2f) -> vec2f { return (p - F.sim.xy) * F.sim.w; }

// Metres across each of the three patches that wind waves repeat in.
fn tile(c: i32) -> f32 { return array<f32, 3>(9.0, 41.0, 211.0)[c]; }

// Foam texture rides on the water in two generations that take turns, each renewed while the other shows.
// How far along its life each one is, 0..1, at a time.
fn generations(t: f32) -> vec2f { return fract(vec2f(t / 1.3, t / 1.3 + 0.5)); }

// How a surface takes the light; kept in the G-buffer.
const CLS_SOLID = 0u;
const CLS_LEAF = 1u;
const CLS_SAND = 2u;
const CLS_CLOTH = 3u;
// In place of a glow: a small thing on the move, which the temporal filter must not smear over what it uncovers.
const FLIER = 1.0 / 255.0;

fn pcg3(p: vec3u) -> vec3u {
  var v = p * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return v;
}
fn hash3(p: vec3u) -> vec3f { return vec3f(pcg3(p)) * (1.0 / 4294967295.0); }
fn hash2i(p: vec2i, s: u32) -> vec3f { return hash3(vec3u(bitcast<u32>(p.x), bitcast<u32>(p.y), s)); }

// Blue noise. It moves on by the golden ratio every frame, so that temporal filtering can average it.
fn grain(p: vec2f) -> f32 {
  let q = vec2u(p) & vec2u(31u); let k = q.y * 32u + q.x;
  let word = F.scatter[k >> 4u][(k >> 2u) & 3u];
  return fract((f32((word >> ((k & 3u) * 8u)) & 255u) + 0.5) / 256.0 + 0.61803399 * (F.misc.x % 1024.0));
}

fn oct_enc(n: vec3f) -> vec2f {
  let p = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
  let s = select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
  return select((1.0 - abs(p.yx)) * s, p, n.z >= 0.0) * 0.5 + 0.5;
}
fn oct_dec(e: vec2f) -> vec3f {
  let f = e * 2.0 - 1.0;
  var n = vec3f(f, 1.0 - abs(f.x) - abs(f.y));
  let t = max(-n.z, 0.0);
  n = vec3f(n.xy - select(vec2f(-t), vec2f(t), n.xy >= vec2f(0.0)), n.z);
  return normalize(n);
}

fn uv_ndc(uv: vec2f) -> vec2f { return vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0); }
fn ndc_uv(n: vec2f) -> vec2f { return vec2f(n.x * 0.5 + 0.5, 0.5 - n.y * 0.5); }

// View ray through a point of the picture, with length 1 along the view axis.
fn ray_to(ndc: vec2f) -> vec3f { return F.fwd.xyz + F.right.xyz * (ndc.x * F.right.w) + F.up.xyz * (ndc.y * F.up.w); }
// The same for a pixel of this frame, which is drawn a little off its place.
fn view_ray(uv: vec2f) -> vec3f { return ray_to(uv_ndc(uv) - F.jitter.xy); }
fn lin_z(depth: f32) -> f32 { return F.fwd.w / max(depth, 1e-7); }
fn world_at(uv: vec2f, depth: f32) -> vec3f { return F.cam.xyz + view_ray(uv) * lin_z(depth); }

// How far something moved across the picture since the last frame. `at` is its pixel now; `prev` is x, y and w of its
// clip position then.
fn velocity_of(at: vec2f, prev: vec3f) -> vec2f {
  return (uv_ndc(at * F.res.zw) - F.jitter.xy - prev.xy / prev.z) * vec2f(0.5, -0.5);
}

// Tangent frame around a normal.
fn basis(n: vec3f) -> mat3x3f {
  let s = select(-1.0, 1.0, n.z >= 0.0);
  let a = -1.0 / (s + n.z);
  let b = n.x * n.y * a;
  return mat3x3f(vec3f(1.0 + s * n.x * n.x * a, s * b, -s * n.x), vec3f(b, s + n.y * n.y * a, -n.y), n);
}

fn quat_rot(q: vec4f, v: vec3f) -> vec3f { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }

// Gust strength at a place, `gone` being how far the gusts have travelled: broad fronts that ride with the wind.
fn gust(p: vec2f, gone: vec2f) -> f32 {
  let q = p - gone;
  let a = textureSampleLevel(t_noise, s_rep, q * 0.011, 1.0).r;
  let b = textureSampleLevel(t_noise, s_rep, q * 0.043 + 0.37, 1.0).r;
  return sat((a * 0.7 + b * 0.45 - 0.32) * 1.9);
}

// Offshore swell: height in x, horizontal particle velocity factor in yz, slope returned separately.
struct Swell { h: f32, vel: vec2f, slope: vec2f };
fn swell_at(p: vec2f, t: f32) -> Swell {
  var o = Swell(0.0, vec2f(0.0), vec2f(0.0));
  for (var i = 0; i < SWELLS; i++) {
    let a = F.swell[i * 2]; let b = F.swell[i * 2 + 1];
    let ph = dot(a.xy, p) - a.z * t + b.x;
    let c = cos(ph) * a.w;
    o.h += c;
    o.vel += b.yz * c;
    o.slope -= a.xy * (sin(ph) * a.w);
  }
  return o;
}
