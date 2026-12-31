// What every shader knows about the frame. The struct matches `Frame` in ../frame.rs, field for field.
//
// Pictures: everything except the canvas is stored bottom row first. Clip-space y is turned over when drawing
// (`view_proj` has it built in, `vs_screen` does it by hand), so texture coordinates and `position.xy` have y pointing
// up.
#include hash

struct Frame {
  view_proj: mat4x4f,  // world to clip space, jittered, y turned over
  inv: mat4x4f,        // clip space (y up, depth 0 to 1) to a place relative to the camera
  vp: mat4x4f,         // a place relative to the camera to clip space (y up), jittered
  cur: mat4x4f,        // the same without jitter: now
  prev: mat4x4f,       // and one frame ago
  m0: mat4x4f,         // world to the near shadow map (texture coordinates and depth)
  m1: mat4x4f,         // world to the far shadow map
  star: mat3x3f,       // world directions to the fixed stars
  cam: vec3f, pix: f32,          // the eye; size of a pixel one metre away
  l: vec3f, time: f32,           // towards the key light, sun or moon
  sun: vec3f, wet: f32,          // colour of the key light
  flash_dir: vec3f, flash: f32,  // lightning
  wind: vec3f, pool: f32,        // direction in xy (the world's x and z), strength in z; puddles
  gust: vec3f, snow: f32,        // how far the gusts have travelled; lying snow
  s: vec3f, rain: f32,           // towards the sun
  m: vec3f, lamp_on: f32,        // towards the moon
  sun_e: vec3f, cover: f32,      // cover: how cloudy
  moon_e: vec3f, haze: f32,
  sun_disc: vec3f, spare: f32,
  cloud_l: vec3f, jit: f32,      // light on the clouds; which of 64 dither patterns
  cloud_sun: vec3f, shadow_on: f32,
  cirrus: vec3f, night: f32,
  fog_amb: vec3f, dark: f32,
  shift: vec3f, aurora: f32,     // how far the camera moved since the last frame
  fwd: vec3f, blow: f32,         // where the camera faces; snow streaming off the ground
  fog: vec4f,                    // density, height, mist
  amb: array<vec4f, 6>,          // light from +x, -x, +y, -y, +z, -z
  lamp: array<vec4f, 4>,         // place, brightness
  res: vec2f, px: vec2f,         // size of the picture in pixels, and one over it
  vol_max: f32, vol_steps: f32, parallax: f32, ao_on: f32,
  focus: f32, aperture: f32, max_coc: f32, bow: f32,
  reset: f32, age: f32, tone: f32, half_cot: f32,
  meter_k: f32, meter_hint: f32, key: f32, ev: f32,
  night_eye: f32, drops: f32, black: f32, grain: f32,
  sun_k: f32, aspect: f32, shut: f32, coc_k: f32,
  sun_px: vec3f, fly: f32,
  sun_c: vec3f, flown: f32,
  sun_full: vec3f, amt_leaf: f32,
  cam_v: vec3f, amt_rain: f32,
  drift: vec2f, amt_drip: f32, amt_snow: f32,
  amt_drift: f32, amt_fire: f32, bolt: f32,
  tile: f32,                     // side of the squares in which the lens blur is judged, in pixels
  // How far this frame looks past the middle of each pixel of the scene, in such pixels. Side of a pixel of the picture in
  // those, 1 or less, and what that means for the choice of mips, 0 or less
  jitter: vec2f, sharp: f32, bias: f32,
}
@group(0) @binding(0) var<uniform> F: Frame;

fn wrap(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }
fn p5(x: f32) -> f32 { let q = x * x; return q * q * x; }
// smoothstep that may also run downhill (a > b), which the built-in does not promise
fn ramp(a: f32, b: f32, x: f32) -> f32 {
  let t = saturate((x - a) / (b - a));
  return t * t * (3.0 - 2.0 * t);
}

// Dither that changes every frame, for the temporal pass to smooth out
fn ign_fixed(p: vec2f) -> f32 { return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))); }
fn ign(p: vec2f) -> f32 { return ign_fixed(p + 5.588238 * F.jit); }
