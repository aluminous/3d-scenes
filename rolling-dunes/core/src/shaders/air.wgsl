// The color of the sky, for a sun or moon anywhere and any load of dust, in twelve wavelengths. After Hillaire 2020: one
// table of how much light gets through, one of light that has bounced more than once, and one picture of the whole sky.
struct Wave { a: vec4f, b: vec4f, c: vec4f }
struct Air {
  clean: Wave, ozone: Wave, dims: Wave, scatters: Wave, sand: Wave, // `dims` for dust at the ground
  red: Wave, green: Wave, blue: Wave,
  sun: vec4f,  // where it stands; how strong it is
  moon: vec4f,
  // how high it goes; the brightness of the picture against real light; how much of it is not in the way of the sun, as
  // optical depth
  dust: vec4f,
}
@group(0) @binding(0) var<uniform> air: Air;
@group(0) @binding(1) var smooth_: sampler;
@group(0) @binding(2) var through_t: texture_2d_array<f32>;
@group(0) @binding(3) var often_t: texture_2d_array<f32>;
@group(0) @binding(4) var sky_t: texture_2d_array<f32>;
@group(0) @binding(5) var short_t: texture_2d<f32>; // how much light dust sends which way
@group(1) @binding(0) var out_: texture_storage_2d_array<rgba16float, write>;
@group(1) @binding(1) var<storage, read_write> light: array<vec4f, 7>;

const PI = 3.14159265;
const EARTH = 6360e3;
const TOP = 6440e3;
const ABOVE = 30.;

fn look_up(t: texture_2d_array<f32>, at: vec2f) -> Wave {
  return Wave(textureSampleLevel(t, smooth_, at, 0, 0.), textureSampleLevel(t, smooth_, at, 1, 0.), textureSampleLevel(t, smooth_, at, 2, 0.));
}
fn all(v: f32) -> Wave { let a = vec4f(v); return Wave(a, a, a); }
fn mul(x: Wave, y: Wave) -> Wave { return Wave(x.a*y.a, x.b*y.b, x.c*y.c); }
fn by(x: Wave, y: f32) -> Wave { return Wave(x.a*y, x.b*y, x.c*y); }
fn sum(x: Wave, y: Wave) -> Wave { return Wave(x.a + y.a, x.b + y.b, x.c + y.c); }
fn div(x: Wave, y: Wave) -> Wave { return Wave(x.a/y.a, x.b/y.b, x.c/y.c); }
fn fade(x: Wave, far: f32) -> Wave { return Wave(exp(-x.a*far), exp(-x.b*far), exp(-x.c*far)); }
fn gone(x: Wave) -> Wave { return Wave(1. - x.a, 1. - x.b, 1. - x.c); }
fn total(x: Wave, y: Wave) -> f32 { return dot(x.a, y.a) + dot(x.b, y.b) + dot(x.c, y.c); }
fn color(x: Wave) -> vec3f { return vec3f(total(air.red, x), total(air.green, x), total(air.blue, x)); }

struct Here { clean: Wave, dust: Wave, dims: Wave } // what clean air and dust scatter here, and all that dims
fn here(z: f32) -> Here {
  let clean = by(air.clean, exp(-z/8000.));
  let dust = by(air.dims, exp(-z/air.dust.x));
  let ozone = by(air.ozone, max(0., 1. - abs(z - 25000.)/15000.));
  return Here(clean, mul(dust, air.scatters), sum(sum(clean, dust), ozone));
}
fn to_top(r: f32, mu: f32) -> f32 { return -r*mu + sqrt(max(0., r*r*(mu*mu - 1.) + TOP*TOP)); }
fn to_ground(r: f32, mu: f32) -> f32 { // -1: not at all
  let d = r*r*(mu*mu - 1.) + EARTH*EARTH;
  return select(-1., -r*mu - sqrt(max(d, 0.)), mu < 0. && d > 0.);
}

// height goes by its square root, the angle by its distance from the horizon
fn through_at(r: f32, mu: f32) -> vec2f {
  let z = max(r - EARTH, 0.);
  let low = -sqrt(max(0., 1. - (EARTH/r)*(EARTH/r)));
  return vec2f(sqrt(clamp((mu - low)/(1. - low), 0., 1.))*(127./128.) + 0.5/128., sqrt(z/(TOP - EARTH))*(47./48.) + 0.5/48.);
}
fn sunlight(r: f32, mu: f32) -> Wave {
  let low = -sqrt(max(0., 1. - (EARTH/r)*(EARTH/r)));
  let up = smoothstep(low - 0.004, low + 0.004, mu); // half of the sun may be up
  return by(look_up(through_t, through_at(r, mu)), up);
}

@compute @workgroup_size(8, 8) fn cs_through(@builtin(global_invocation_id) id: vec3u) {
  let u = f32(id.x)/127.;
  let v = f32(id.y)/47.;
  let r = EARTH + v*v*(TOP - EARTH) + 1.;
  let low = -sqrt(max(0., 1. - (EARTH/r)*(EARTH/r)));
  let mu = low + u*u*(1. - low);
  let long = to_top(r, mu);
  var sum_ = all(0.);
  for (var i = 0; i < 40; i++) {
    let a = f32(i)/40.;
    let b = f32(i + 1)/40.;
    let s = long*0.5*(a*a + b*b);
    let z = sqrt(r*r + s*s + 2.*r*s*mu) - EARTH;
    sum_ = sum(sum_, by(here(max(z, 0.)).dims, long*(b*b - a*a)));
  }
  let t = fade(sum_, 1.);
  textureStore(out_, id.xy, 0, t.a);
  textureStore(out_, id.xy, 1, t.b);
  textureStore(out_, id.xy, 2, t.c);
}

// light that has bounced more than once, for each height and height of the sun
fn often_at(z: f32, mu: f32) -> vec2f {
  return vec2f(clamp((mu + 0.3)/1.3, 0., 1.), sqrt(z/60000.))*(31./32.) + 0.5/32.;
}
@compute @workgroup_size(4, 4) fn cs_often(@builtin(global_invocation_id) id: vec3u) {
  let mu = -0.3 + 1.3*f32(id.x)/31.;
  let v = f32(id.y)/31.;
  let r = EARTH + 60000.*v*v + 5.;
  let across = sqrt(max(0., 1. - mu*mu));
  var twice = all(0.);
  var kept = all(0.);
  for (var k = 0; k < 48; k++) {
    let c = -1. + (f32(k) + 0.5)/24.;
    let s = sqrt(1. - c*c);
    let turn = f32(k)*2.39996;
    let ground = to_ground(r, c);
    let long = select(to_top(r, c), ground, ground > 0.);
    var left = all(1.);
    for (var i = 0; i < 16; i++) {
      let a = f32(i)/16.;
      let b = f32(i + 1)/16.;
      let t = long*0.5*(a*a + b*b);
      let way = long*(b*b - a*a);
      let q = sqrt(r*r + t*t + 2.*r*t*c);
      let h = here(max(q - EARTH, 0.));
      let high = (r*mu + t*(c*mu + s*cos(turn)*across))/q;
      let fade_ = fade(h.dims, way);
      let w = mul(mul(left, div(gone(fade_), h.dims)), sum(h.clean, h.dust));
      kept = sum(kept, w);
      twice = sum(twice, by(mul(w, sunlight(q, high)), 1./(4.*PI)));
      left = mul(left, fade_);
    }
    if ground > 0. {
      let high = (r*mu + long*(c*mu + s*cos(turn)*across))/EARTH;
      twice = sum(twice, by(mul(mul(left, air.sand), sunlight(EARTH + 1., high)), max(high, 0.)/PI));
    }
  }
  let m = div(by(twice, 1./48.), gone(by(kept, 1./48.)));
  textureStore(out_, id.xy, 0, m.a);
  textureStore(out_, id.xy, 1, m.b);
  textureStore(out_, id.xy, 2, m.c);
}

// Layer 0: all but light that dust has thrown once. Layers 1 and 2: that light of the sun and of the moon, to be shared out
// by direction when it is looked at, because close to the sun it changes too fast for a picture this small.
fn one(d: vec3f, lamp: vec4f, plain: ptr<function, vec3f>) -> vec3f {
  if lamp.w <= 0. { return vec3f(0.); }
  let r = EARTH + ABOVE;
  let ground = to_ground(r, d.z);
  let long = select(to_top(r, d.z), ground, ground > 0.);
  let c = dot(d, lamp.xyz);
  let round_ = 3./(16.*PI)*(1. + c*c);
  var left = all(1.);
  var some = all(0.);
  var dusty = all(0.);
  for (var i = 0; i < 40; i++) {
    let a = f32(i)/40.;
    let b = f32(i + 1)/40.;
    let t = long*0.5*(a*a + b*b);
    let q = sqrt(r*r + t*t + 2.*r*t*d.z);
    let z = max(q - EARTH, 0.);
    let h = here(z);
    let high = (r*lamp.z + t*c)/q;
    let fade_ = fade(h.dims, long*(b*b - a*a));
    let w = mul(left, div(gone(fade_), h.dims));
    let s = sunlight(q, high);
    let m = look_up(often_t, often_at(min(z, 60000.), high));
    some = sum(some, mul(w, sum(by(mul(h.clean, s), round_), mul(sum(h.clean, h.dust), m))));
    dusty = sum(dusty, mul(w, mul(h.dust, s)));
    left = mul(left, fade_);
  }
  *plain += color(some)*lamp.w*air.dust.y;
  return max(color(dusty)*lamp.w*air.dust.y, vec3f(0.));
}
@compute @workgroup_size(8, 8) fn cs_sky(@builtin(global_invocation_id) id: vec3u) {
  let u = (f32(id.x) + 0.5)/192.;
  let v = (f32(id.y) + 0.5)/96.;
  let high = v*v*(PI/2. + 0.105) - 0.105;
  let turn = u*2.*PI;
  let d = vec3f(cos(turn)*cos(high), sin(turn)*cos(high), sin(high));
  var plain = vec3f(0.);
  let sun = one(d, air.sun, &plain);
  let moon = one(d, air.moon, &plain);
  textureStore(out_, id.xy, 0, vec4f(max(plain, vec3f(0.)), 1.));
  textureStore(out_, id.xy, 1, vec4f(sun, 1.));
  textureStore(out_, id.xy, 2, vec4f(moon, 1.));
}

// What the sky sheds on the ground
fn seen(d: vec3f, k: i32) -> vec3f {
  let high = asin(clamp(d.z, -1., 1.));
  let at = vec2f(fract(atan2(d.y, d.x)/(2.*PI)), sqrt(clamp((high + 0.105)/(PI/2. + 0.105), 0., 1.)));
  return textureSampleLevel(sky_t, smooth_, at, k, 0.).rgb;
}
fn into(c: f32) -> vec3f {
  return textureSampleLevel(short_t, smooth_, vec2f(sqrt(acos(clamp(c, -1., 1.))/PI), 0.5), 0.).rgb;
}
@compute @workgroup_size(1) fn cs_light() {
  let moonlit = air.moon.w > air.sun.w*0.5 || air.sun.z < -0.02;
  let lamp = select(air.sun, air.moon, moonlit);
  // straight from the sun or the moon
  let t = sunlight(EARTH + ABOVE, lamp.z);
  // Pictures of dunes have both, thick peachy air and crisp shadows. Air as thick as that would leave none, so the sun gets
  // through better than it should, in the color that it should have.
  let slant = 1./(max(lamp.z, 0.) + 0.025*exp(-11.*max(lamp.z, 0.)) + 0.02);
  let helped = min(max(color(t), vec3f(0.))*exp(min(air.dust.z*slant, 5.)), vec3f(1.));
  let straight = helped*lamp.w*air.dust.y*smoothstep(-0.01, 0.01, lamp.z);
  // the bright air close to it
  let side = normalize(cross(lamp.xyz, vec3f(0.3, 0.1, 0.9)));
  let over = cross(side, lamp.xyz);
  var glow = vec3f(0.);
  for (var i = 0; i < 64; i++) {
    let a = 0.42*(f32(i) + 0.5)/64.;
    let turn = f32(i)*2.39996;
    let d = lamp.xyz*cos(a) + (side*cos(turn) + over*sin(turn))*sin(a);
    if d.z > 0. { glow += seen(d, select(1, 2, moonlit))*into(cos(a))*sin(a)*2.*PI*0.42/64.; }
  }
  // the rest
  var sky = vec3f(0.);
  var x = vec3f(0.);
  var y = vec3f(0.);
  var z = vec3f(0.);
  var rim = vec3f(0.);
  let n = 256;
  for (var i = 0; i < n; i++) {
    let c = (f32(i) + 0.5)/f32(n);
    let s = sqrt(1. - c*c);
    let turn = f32(i)*2.39996;
    let d = vec3f(cos(turn)*s, sin(turn)*s, c);
    var v = seen(d, 0);
    let to = dot(d, lamp.xyz);
    if to < cos(0.42) { v += seen(d, select(1, 2, moonlit))*into(to); }
    let w = 2.*PI/f32(n);
    sky += v*w;
    x += v*d.x*w;
    y += v*d.y*w;
    z += v*d.z*w;
    let flat_ = normalize(vec3f(d.xy, 0.05*s));
    rim += seen(flat_, 0)/f32(n);
  }
  // Sand and sky as one sees them, for the exposure
  let sand = color(air.sand);
  let ground = sand*(straight*max(lamp.z, 0.12) + glow*0.3 + z)/PI;
  let bright = vec3f(0.2126, 0.7152, 0.0722);
  let key = exp(mix(log(max(dot(ground, bright), 1e-9)), log(max(dot(rim, bright), 1e-9)), 0.45));
  light[0] = vec4f(straight, key);
  light[1] = vec4f(glow, 0.);
  light[2] = vec4f(sky/(4.*PI), 0.);
  light[3] = vec4f(x*3./(4.*PI), 0.);
  light[4] = vec4f(y*3./(4.*PI), 0.);
  light[5] = vec4f(z*3./(4.*PI), 0.);
  light[6] = vec4f(rim, 0.);
}
