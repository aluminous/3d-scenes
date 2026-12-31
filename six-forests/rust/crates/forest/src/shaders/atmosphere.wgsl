// The air: light scattered once on its way through the atmosphere, and the afterglow of light scattered many times.
// ../sky.rs has the same model for the light that falls on the land. Lengths are in kilometres.
#include frame
// EARTH_RADIUS and AIR_RADIUS, of the earth and of its atmosphere, come from ../sky.rs, too
const RAYLEIGH = vec3f(5.802e-3, 13.558e-3, 33.1e-3);
const MIE = 3.996e-3;
const MIE_LOST = 4.44e-3;  // scattered or absorbed
const OZONE = vec3f(0.65e-3, 1.881e-3, 0.085e-3);

// How much air, haze and ozone there is at height h
fn layers(h: f32) -> vec3f { return vec3f(exp(-h / 8.0), exp(-h / 1.2), max(0.0, 1.0 - abs(h - 25.0) / 15.0)); }
fn extinction(q: vec3f) -> vec3f { return RAYLEIGH * q.x + MIE_LOST * q.y + OZONE * q.z; }
// How far it is from radius r to the edge of space; mu is the cosine of the angle from straight up
fn to_space(r: f32, mu: f32) -> f32 {
  let b = r * mu;
  return -b + sqrt(max(0.0, b * b - r * r + AIR_RADIUS * AIR_RADIUS));
}
// Where step i of n along a path begins and ends; steps lengthen with distance
fn stretch(i: i32, n: f32, far: f32) -> vec2f {
  let s = vec2f(f32(i), f32(i + 1)) / n;
  return s * (s * far);
}
// Share of the light from a source at mu that gets to radius r
fn transmittance(r: f32, mu: f32) -> vec3f {
  if (mu < 0.0 && r * r * (1.0 - mu * mu) < (EARTH_RADIUS - 3.0) * (EARTH_RADIUS - 3.0)) { return vec3f(0.0); } // behind the earth
  let far = to_space(r, mu);
  var depth = vec3f(0.0);
  for (var i = 0; i < 8; i++) {
    let s = stretch(i, 8.0, far);
    let t = (s.x + s.y) * 0.5;
    depth += layers(max(0.0, sqrt(r * r + t * t + 2.0 * r * t * mu) - EARTH_RADIUS)) * (s.y - s.x);
  }
  return exp(-extinction(depth));
}
// Light the air sends to the eye from direction d, when a source of strength E stands towards L
fn scatter(d: vec3f, L: vec3f, E: vec3f) -> vec3f {
  let r0 = EARTH_RADIUS + 0.05;
  var far = min(to_space(r0, d.y), 500.0);
  let disc = r0 * r0 * (d.y * d.y - 1.0) + EARTH_RADIUS * EARTH_RADIUS;
  if (d.y < 0.0 && disc > 0.0) { far = min(far, -r0 * d.y - sqrt(disc)); } // down to the ground
  let c = dot(d, L);
  let air = 0.0597 * (1.0 + c * c);
  let haze = 0.1194 * 0.36 * (1.0 + c * c) / (2.64 * pow(1.64 - 1.6 * c, 1.5));
  var light = vec3f(0.0);
  var lost = vec3f(0.0);
  for (var i = 0; i < 22; i++) {
    let s = stretch(i, 22.0, far);
    let dt = s.y - s.x;
    let p = vec3f(0.0, r0, 0.0) + d * ((s.x + s.y) * 0.5);
    let r = length(p);
    let q = layers(max(0.0, r - EARTH_RADIUS));
    lost += extinction(q) * dt;
    let T = transmittance(r, dot(p, L) / r);
    let once = T * (RAYLEIGH * q.x * air + MIE * q.y * haze);
    let again = (T + 0.015) * 0.028 * RAYLEIGH * q.x * 3.0;
    light += exp(-lost) * (once + again) * dt;
  }
  // ozone, and light bounced many times, keep a twilight sky blue rather than violet
  let dusk = saturate((0.04 - L.y) / 0.09) * saturate((d.y - 0.06) / 0.34);
  return light * E * 1.25 * mix(vec3f(1.0), vec3f(0.64, 1.04, 1.24), dusk);
}

// Moves a colour on to the next one between heights a and b
fn climb(c: vec3f, next: vec3f, e: f32, a: f32, b: f32) -> vec3f { return mix(c, next, saturate((e - a) / (b - a))); }
// The afterglow by height above the horizon: orange, yellow, teal and deep blue on the side of the sunset...
fn glow_west(e: f32) -> vec3f {
  var c = climb(vec3f(3.0, 0.98, 0.16), vec3f(2.5, 1.05, 0.24), e, 0.0, 0.11);
  c = climb(c, vec3f(1.45, 1.12, 0.56), e, 0.11, 0.20);
  c = climb(c, vec3f(0.50, 0.86, 0.80), e, 0.20, 0.33);
  c = climb(c, vec3f(0.17, 0.44, 0.80), e, 0.33, 0.58);
  return climb(c, vec3f(0.08, 0.21, 0.54), e, 0.58, 1.0);
}
// ...and on the side facing it
fn glow_east(e: f32) -> vec3f {
  var c = climb(vec3f(0.17, 0.30, 0.56), vec3f(0.30, 0.31, 0.50), e, 0.0, 0.10);
  c = climb(c, vec3f(0.22, 0.31, 0.58), e, 0.10, 0.20);
  c = climb(c, vec3f(0.12, 0.29, 0.64), e, 0.20, 0.45);
  return climb(c, vec3f(0.08, 0.21, 0.54), e, 0.45, 1.0);
}
// Light that has bounced more than once keeps the sky glowing long after the sun, at L, has set
fn afterglow(d: vec3f, L: vec3f) -> vec3f {
  let y = L.y;
  if (y > 0.06 || y < -0.37) { return vec3f(0.0); }
  let strength = 0.062 * exp(y * 14.0) * saturate((0.06 - y) / 0.11) * saturate((y + 0.37) / 0.07);
  let e = max(d.y, 0.0) * (1.0 - 1.2 * min(y, 0.0)); // it sinks as the sun does
  let c = dot(d.xz, L.xz) / (length(d.xz) * length(L.xz) + 1e-5);
  return strength * mix(glow_east(e), glow_west(e), pow(0.5 + 0.5 * c, 2.5));
}
