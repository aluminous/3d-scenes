// Shared by every pass. Bind group 0 is the same everywhere.
const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;

// material classes in the geometry buffer
const M_SOLID: f32 = 0.0;
const M_LEAF: f32 = 1.0;
const M_WATER: f32 = 2.0;
const M_METAL: f32 = 3.0;

struct Frame {
  view_proj: mat4x4f,       // jittered
  view_proj_nj: mat4x4f,    // no jitter
  prev_view_proj: mat4x4f,  // previous frame, no jitter
  cascades: array<mat4x4f, 3>,
  cascade_info: array<vec4f, 3>, // texel size (m), depth range (m), width (m), -
  cam: vec4f,        // position, near plane
  right: vec4f,      // camera basis, w = tan(half fov x)
  up: vec4f,         // w = tan(half fov y)
  fwd: vec4f,
  sun_dir: vec4f,    // toward the key light, w = 1 moon, 0 sun, 0.5 afterglow
  sun_col: vec4f,    // key light illuminance, w = penumbra slope
  sky_sun: vec4f,    // true sun direction, w = cloud cover
  wind: vec4f,       // dir x, dir z, strength, metres blown so far
  size: vec4f,       // render resolution, inverse
  out_size: vec4f,
  jitter: vec4f,     // this picture's shift in ndc, -
  time: vec4f,       // t, dt, frame index, previous t
  fog: vec4f,        // density, height falloff, base height, anisotropy
  env: vec4f,        // wetness, rain, night, lamps
  misc: vec4f,       // ambient scale, exposure bias, history valid, layers of rain rings
  gi_min: vec4f,     // volume origin, cell size
  gi_dim: vec4f,     // volume dimensions, last frame's fog valid
  player: vec4f,     // feet position, push radius
  touches: array<vec4f, 4>, // position, age in seconds (negative = idle)
  open: array<vec4f, 8>, // open containers near by, two entries each: centre xz, axis xz | half sizes, top, how much of its own light
};
// String lights: how many and a ball around them all | colour, that ball's radius | position, reach.
struct Lamps { info: vec4f, col: vec4f, pos: array<vec4f, 32> };
@group(0) @binding(0) var<uniform> F: Frame;
@group(0) @binding(1) var samp: sampler;          // linear clamp
@group(0) @binding(2) var samp_rep: sampler;      // linear repeat, mips
@group(0) @binding(3) var samp_cmp: sampler_comparison;
@group(0) @binding(4) var noise_tex: texture_2d<f32>; // fbm, cells, grain, cracks
@group(0) @binding(5) var grad_tex: texture_2d<f32>;  // d(fbm), d(grain)
@group(0) @binding(6) var samp_sky: sampler;      // linear, round the horizon but not over the zenith

const BOX_H = 2.591; // height of a container
// A place as seen from the middle of open container k: toward its doors, across.
fn in_box(p: vec3f, k: i32) -> vec2f {
  let a = F.open[2 * k];
  let d = p.xz - a.xy;
  return vec2f(dot(d, a.zw), dot(d, vec2f(-a.w, a.z)));
}
// The open container that p lies in, or -1.
fn box_of(p: vec3f) -> i32 {
  for (var k = 0; k < 4; k++) {
    let h = F.open[2 * k + 1];
    if (h.w <= 0.0) { break; }
    if (p.y < h.z && p.y > h.z - BOX_H && all(abs(in_box(p, k)) < h.xy)) { return k; }
  }
  return -1;
}
// From p away from the walls of container k: this far from the rear, no more than `side`
// off the middle line, between two heights. Not all the way for one that is far off.
fn off_walls(p: vec3f, k: i32, rear: f32, side: f32, low: f32, high: f32) -> vec3f {
  let a = F.open[2 * k];
  let h = F.open[2 * k + 1];
  let b = in_box(p, k);
  let xz = a.xy + a.zw * max(b.x, rear - h.x) + vec2f(-a.w, a.z) * clamp(b.y, -side, side);
  return mix(p, vec3f(xz.x, clamp(p.y, low, high), xz.y), h.w);
}

fn sat(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
fn sat3(x: vec3f) -> vec3f { return clamp(x, vec3f(0.0), vec3f(1.0)); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn sq(x: f32) -> f32 { return x * x; }

fn hash11(p: f32) -> f32 {
  var q = fract(p * 0.1031);
  q *= q + 33.33;
  q *= q + q;
  return fract(q);
}
fn hash21(p: vec2f) -> f32 {
  var q = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
fn hash22(p: vec2f) -> vec2f {
  var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.xx + q.yz) * q.zy);
}
// interleaved gradient noise, rotated every frame for temporal filtering
fn ign(p: vec2f) -> f32 {
  let q = p + 5.588238 * (F.time.z % 64.0);
  return fract(52.9829189 * fract(dot(q, vec2f(0.06711056, 0.00583715))));
}

fn oct_enc(n: vec3f) -> vec2f {
  let v = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
  let w = (1.0 - abs(v.yx)) * select(vec2f(-1.0), vec2f(1.0), v >= vec2f(0.0));
  return select(v, w, n.z < 0.0) * 0.5 + 0.5;
}
fn oct_dec(e: vec2f) -> vec3f {
  let f = e * 2.0 - 1.0;
  var n = vec3f(f, 1.0 - abs(f.x) - abs(f.y));
  let t = sat(-n.z);
  n.x += select(t, -t, n.x >= 0.0);
  n.y += select(t, -t, n.y >= 0.0);
  return normalize(n);
}

// Metres out over the water, negative on land (see `sea` in scene.rs).
fn offshore(p: vec2f) -> f32 { return dot(p, vec2f(-0.644, -0.765)) - 34.0; }

// Falloff of a lamp at squared distance d2, softened close to the bulb.
fn lamp_fall(d2: f32, reach: f32, soft: f32) -> f32 { return sq(1.0 - sq(d2 / sq(reach))) / (d2 + soft); }

// Reverse-z infinite projection: depth = near / view distance.
fn lin_depth(d: f32) -> f32 { return F.cam.w / max(d, 1e-7); }
// The ray through a pixel, one metre deep: as the camera has it (z ahead), and in the world.
fn eye_ray(uv: vec2f) -> vec3f {
  let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - F.jitter.xy;
  return vec3f(ndc.x * F.right.w, ndc.y * F.up.w, 1.0);
}
fn view_ray(uv: vec2f) -> vec3f {
  let e = eye_ray(uv);
  return F.fwd.xyz + F.right.xyz * e.x + F.up.xyz * e.y;
}
fn to_uv(clip: vec4f) -> vec2f { return clip.xy / clip.w * vec2f(0.5, -0.5) + 0.5; }

// Fog slices grow with the distance: how far along the volume, and back.
fn fog_slice(z: f32) -> f32 { return log(max(z, FOG_NEAR) / FOG_NEAR) / log(FOG_FAR / FOG_NEAR); }
fn slice_z(k: f32) -> f32 { return FOG_NEAR * pow(FOG_FAR / FOG_NEAR, k); }

// The occlusion keeps its distance next to it, finer close by.
fn ao_near(z: f32) -> f32 { return sqrt(min(z, 200.0) / 200.0); }
fn ao_far(k: f32) -> f32 { return k * k * 200.0; }

// Sky panorama mapping: more texels near the horizon.
fn pano_uv(d: vec3f) -> vec2f {
  let u = atan2(d.x, -d.z) / TAU + 0.5;
  let el = asin(clamp(d.y, -1.0, 1.0)) / (PI * 0.5);
  let v = select(0.8 + 0.2 * sqrt(max(-el, 0.0)), 0.8 * (1.0 - sqrt(max(el, 0.0))), el >= 0.0);
  return vec2f(u, v);
}
fn pano_dir(uv: vec2f) -> vec3f {
  let a = (uv.x - 0.5) * TAU;
  var el = 0.0;
  if (uv.y < 0.8) { el = sq(1.0 - uv.y / 0.8); } else { el = -sq((uv.y - 0.8) / 0.2); }
  let e = el * PI * 0.5;
  return vec3f(sin(a) * cos(e), sin(e), -cos(a) * cos(e));
}

struct FsQuad { @builtin(position) pos: vec4f, @location(0) uv: vec2f };
@vertex fn vs_full(@builtin(vertex_index) i: u32) -> FsQuad {
  var o: FsQuad;
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  o.uv = p;
  o.pos = vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
  return o;
}
