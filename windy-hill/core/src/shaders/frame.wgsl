// One pass: where it looks from, the light, the colours of the hour. Every pass has its own (`camera.rs`).
struct Frame {
  // world to clip space, and back. In a shadow pass: the light's
  vp: mat4x4f,
  ivp: mat4x4f,
  // world to the near and to the far shadow map
  s0: mat4x4f,
  s1: mat4x4f,
  // place, time
  cam: vec4f,
  // to the right, angle of one pixel
  right: vec4f,
  // up, which layer is shown
  up: vec4f,
  // toward the light, night 0..1
  sun: vec4f,
  // toward the sun in the sky, strength of its disc
  disc: vec4f,
  // direction (two), strength, how far it has travelled
  wind: vec4f,
  // size, and one over it
  res: vec4f,
  // near, far, how far the panorama of clouds has turned, mix of its two pictures
  misc: vec4f,
  c_sun: vec4f,
  c_shade: vec4f,
  c_fog: vec4f,
  // the sky from top to horizon
  c_top: vec4f,
  c_mid: vec4f,
  c_hor: vec4f,
  // the clouds from light to dark
  c_c0: vec4f,
  c_c1: vec4f,
  c_c2: vec4f,
  c_c3: vec4f,
  c_c4: vec4f,
  c_ink: vec4f,
  c_air: vec4f,
  // whether grass or water is stirred, and the middle of the square where it may be (x, z)
  stir: vec4f,
  // a gust that was sent off: direction (two), strength, how far its front has come that way
  gust: vec4f,
  // where the sun stands on the page, strength of its shafts
  shaft: vec4f,
  // the lens: where it is sharp (m), how fast that is lost, the largest blur (pixels), how far it is open
  lens: vec4f,
  // how much mist there is, how much light fireflies give, how many times as many pixels along an edge the page has that
  // ink, specks and flowers are meant for
  mist: vec4f,
  // which view this is, where its parts of two lists begin, and how long the first of them is (`pick.wgsl`)
  rocks: vec4u,
}
@group(0) @binding(0) var<uniform> F: Frame;

// These are bound in every pass that draws the world or the page
@group(0) @binding(1) var s_noise: sampler;
@group(0) @binding(2) var s_leaf: sampler;
@group(0) @binding(3) var s_repeat: sampler;
@group(0) @binding(4) var s_atlas: sampler;
@group(0) @binding(5) var s_clamp: sampler;
@group(0) @binding(6) var t_noise: texture_2d<f32>;
@group(0) @binding(7) var t_height: texture_2d<f32>;
@group(0) @binding(8) var t_mask: texture_2d<f32>;
@group(0) @binding(9) var t_shore: texture_2d<f32>;
// grey, multiplied by the cover, and the cover
@group(0) @binding(10) var t_leaf: texture_2d<f32>;
@group(0) @binding(11) var t_stone: texture_3d<f32>;
// normals of the detailed ground: x and z
@group(0) @binding(12) var t_normal: texture_2d<f32>;
// grass and water round us, where something has moved through (`stir.wgsl`)
@group(0) @binding(13) var t_stirred: texture_2d<f32>;

// Pictures are kept with their bottom row first and matrices give a depth from -1 to 1. WebGPU wants the top row first and 0 to 1.
fn clip(p: vec4f) -> vec4f {
  return vec4f(p.x, -p.y, (p.z + p.w)*0.5, p.w);
}

// smoothstep, but `a` may be the larger one: then it falls
fn sstep(a: f32, b: f32, x: f32) -> f32 {
  let t = clamp((x - a)/(b - a), 0.0, 1.0);
  return t*t*(3.0 - 2.0*t);
}

fn sstep3v(a: vec3f, b: vec3f, x: vec3f) -> vec3f {
  let t = clamp((x - a)/(b - a), vec3f(0.0), vec3f(1.0));
  return t*t*(3.0 - 2.0*t);
}

// what is left over; never negative
fn mod1(x: f32, y: f32) -> f32 {
  return x - y*floor(x/y);
}

fn mod2v(x: vec2f, y: vec2f) -> vec2f {
  return x - y*floor(x/y);
}

// metres in front of the camera, from what a depth texture holds
fn lin(z: f32) -> f32 {
  return 2.0*F.misc.x*F.misc.y/(F.misc.y + F.misc.x - (z*2.0 - 1.0)*(F.misc.y - F.misc.x));
}
