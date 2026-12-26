// How fast the air is behind an edge that the wind blows over, and what it carries (`plume.rs`). The slices lie one above
// the other.
struct Plume { dt: f32, lands: f32, slices: f32, none: f32 }
@group(0) @binding(0) var<uniform> p: Plume;
@group(0) @binding(1) var eddies_t: texture_2d_array<f32>;
@group(0) @binding(1) var smooth_: sampler;
@group(0) @binding(2) var air_t: texture_2d<f32>;
@group(0) @binding(3) var dust_t: texture_2d<f32>;
const AIR = vec2f(96., 32.); // of one slice, in pixels
const DUST = vec2f(192., 64.);
const TURN = 6.2831853;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1., 0., 1.);
}
@fragment fn fs_air(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let slice = floor(at.y/AIR.y);
  let q = from_slice(at.xy/AIR - vec2f(0., slice));
  let row = i32(slice);
  let first = textureLoad(eddies_t, vec2i(0, row), 0, 0);
  let wind = first.y;
  // the wind above, and the sheet of eddies that lies on the ground before the edge and behind where the wind lands
  let angle = atan2(q.y, q.x + 1e-4) - atan2(q.y, q.x - p.lands);
  let close = dot(q, q) + 0.04;
  let there = (q.x - p.lands)*(q.x - p.lands) + q.y*q.y + 0.5;
  var speed = vec2f(wind*(0.5 + angle/TURN) + select(-0.5, 0.5, q.y >= 0.)*wind, wind/TURN*0.5*log(close/there));
  let count = i32(first.x);
  for (var i = 1; i <= count; i++) {
    let e = textureLoad(eddies_t, vec2i(i, row), 0, 0);
    let to = q - e.xy;
    speed += e.z/(TURN*(dot(to, to) + e.w))*vec2f(to.y, -to.x);
  }
  return vec4f(speed, 0., 1.);
}

fn speed_at(q: vec2f, slice: f32) -> vec2f {
  let at = in_slice(q);
  let y = clamp(at.y, 0.5/AIR.y, 1. - 0.5/AIR.y);
  return textureSampleLevel(air_t, smooth_, vec2f(at.x, (slice + y)/p.slices), 0.).xy;
}
// What was at `q`: sand, dust, and of that its age and how high above the edge it began, each times the dust
fn before(q: vec2f, slice: f32, fast: f32) -> vec4f {
  if q.x < 0. {
    // it has just come over the edge: the lower, the more
    if q.y < -0.03 { return vec4f(0.); }
    let y = max(q.y, 0.);
    let dust = exp(-y/0.12) + 0.16*exp(-y/0.45);
    return vec4f(exp(-y/0.06), dust, dust*clamp(-q.x/max(fast, 0.5), 0., p.dt), dust*min(y, 1.));
  }
  let at = in_slice(q);
  if at.y <= 0. || at.y >= 1. { return vec4f(0.); }
  let y = clamp(at.y, 0.5/DUST.y, 1. - 0.5/DUST.y);
  return textureSampleLevel(dust_t, smooth_, vec2f(at.x, (slice + y)/p.slices), 0.);
}
const FALLS = vec2f(1.5, 0.14); // how fast sand and dust sink, in meters a second
@fragment fn fs_carry(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let slice = floor(at.y/DUST.y);
  let q = from_slice(at.xy/DUST - vec2f(0., slice));
  // the slope behind the edge
  if q.y < -0.66*q.x - 0.08 { return vec4f(0.); }
  let first = speed_at(q, slice);
  let speed = speed_at(q - first*p.dt*0.5, slice);
  let sand = before(q - (speed - vec2f(0., FALLS.x))*p.dt, slice, speed.x).r;
  let dust = before(q - (speed - vec2f(0., FALLS.y))*p.dt, slice, speed.x);
  // it spreads to the sides, too
  let left = exp(-p.dt/11.);
  return vec4f(sand*exp(-p.dt/6.), dust.g*left, (dust.b + dust.g*p.dt)*left, dust.a*left);
}
@fragment fn fs_rough(@builtin(position) at: vec4f) -> @location(0) vec4f {
  // the mean of 4 x 4
  let all_ = DUST*vec2f(1., p.slices);
  let m = at.xy*4.;
  var sum = textureSampleLevel(dust_t, smooth_, (m + vec2f(-1., -1.))/all_, 0.);
  sum += textureSampleLevel(dust_t, smooth_, (m + vec2f(1., -1.))/all_, 0.);
  sum += textureSampleLevel(dust_t, smooth_, (m + vec2f(-1., 1.))/all_, 0.);
  sum += textureSampleLevel(dust_t, smooth_, (m + vec2f(1., 1.))/all_, 0.);
  return sum*0.25;
}
