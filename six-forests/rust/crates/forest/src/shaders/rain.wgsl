// Rain and its splashes. A drop is defined by the spot where it lands: its height falls at a steady speed, and the wind
// only tilts the line it comes down along. The splash comes from the same numbers, so it shows where and when the drop
// hits. With DRIP: drops that let go of a leaf, and keep coming after the rain has stopped
#include falling
override BOX = 44.0;  // side of the square of rain that travels with the camera
const COLUMN = 18.0;  // height between two drops from the same seed

struct Drop {
  p: vec3f, v: vec3f,
  lands: vec2f, ground: f32, canopy: f32,
  age: f32,  // since it landed
  big: f32, id: f32,
}
fn landing(seed: vec4f, h: vec3f) -> vec2f {
  return F.cam.xz + (fract(seed.xy + h.xy - F.cam.xz / BOX) - 0.5) * BOX;
}
#ifdef DRIP
fn drop(seed: vec4f, top: f32) -> Drop {
  let period = 2.6 + 4.0 * seed.w;
  let c = F.time / period + seed.z;
  let t = fract(c) * period;
  let h = hash32(vec2f(wrap(floor(c), 4096.0), seed.w * 977.0));
  let b = landing(seed, h);
  let ground = max(height_at(b), 0.0);
  // it picks up speed until the air holds it at 8.5 metres a second
  let height = 3.0 + 9.0 * fract(h.z * 57.0);
  let fall = 8.5 / 9.81 * acosh(exp(height * 9.81 / 72.25));
  let e = min(t, fall) * 9.81 / 8.5;
  let y = ground + height - 72.25 / 9.81 * log(cosh(e));
  let tilt = F.wind.xy * F.wind.z * 0.12;
  let p = b - tilt * (y - ground);
  let v = vec3f(tilt.x, -1.0, tilt.y) * 8.5 * tanh(e);
  return Drop(vec3f(p.x, y, p.y), v, b, ground, biome_b(b).b, t - fall, 1.0, h.z);
}
#else
// Each seed is an endless column of drops; `top` picks the one just below that height
fn drop(seed: vec4f, top: f32) -> Drop {
  let big = fract(seed.w * 61.0);
  let speed = 6.4 + 2.8 * big;
  let s = seed.z * COLUMN - speed * F.time;
  let n = floor((top - s) / COLUMN);
  let y = s + n * COLUMN;
  let h = hash32(vec2f(wrap(n, 4096.0), seed.w * 977.0));
  let b = landing(seed, h);
  let ground = max(height_at(b), 0.0);
  let tilt = F.wind.xy * F.wind.z * 1.25 / speed * (0.45 + 1.1 * gust(b));
  let p = b - tilt * (y - ground);
  let v = vec3f(tilt.x, -1.0, tilt.y) * speed;
  return Drop(vec3f(p.x, y, p.y), v, b, ground, biome_b(b).b, (ground - y) / speed, big, h.z);
}
#endif

@compute @workgroup_size(64) fn cs_rain(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let o = drop(seeds[id.x], F.cam.y + COLUMN * 0.5);
#ifdef DRIP
  let falls = o.id <= F.amt_drip * smoothstep(0.15, 0.7, o.canopy) && o.age <= 0.0;
  let size = 0.0050;
  let gain = 0.55;
#else
  let falls = o.id <= F.amt_rain * (1.0 - 0.6 * o.canopy) && o.p.y >= o.ground;
  let size = 0.0014 + 0.0024 * o.big;
  let gain = 0.62;
#endif
  if (!falls || cold(o.lands) > 0.35 + 0.3 * o.big) { return; }
  let d = distance(o.p, F.cam);
  let px = F.pix * d;
  let soft = blur(d);
  let w = sqrt(size * size * 0.25 + px * px * 0.5 + soft * soft); // never thinner than a pixel, only fainter
  let thin = gain * size * 0.5 / w;
  let alpha = thin / (1.0 + 2.2 * thin) * ramp(BOX * 0.5, BOX * 0.38, distance(o.p.xz, F.cam.xz))
    * smoothstep(0.45, 1.3, d) * ramp(COLUMN * 0.5, COLUMN * 0.4, abs(o.p.y - F.cam.y));
  let s = streak(o.p, o.v, w);
  if (alpha <= 0.002 || !in_view(s.area)) { return; }
  show(s.area, lit(o.p, o.canopy, 0.04, 2.6, 7.0), alpha, vec3f(s.long, 0.0, 0.0));
}

@compute @workgroup_size(64) fn cs_splash(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let o = drop(seeds[id.x], height_at(F.cam.xz) + 3.0);
  let lake = step(height_at(o.lands), 0.0);
#ifdef DRIP
  let falls = o.id <= F.amt_drip * smoothstep(0.15, 0.7, o.canopy);
  let life = 0.34;
  let size = 0.095;
#else
  let falls = o.id <= F.amt_rain * (1.0 - 0.6 * o.canopy);
  let life = (0.17 + 0.12 * o.big) * (1.0 + 0.5 * lake);
  let size = 0.034 + 0.036 * o.big;
#endif
  let t = o.age / life;
  if (!falls || t < 0.0 || t > 1.0 || cold(o.lands) > 0.5) { return; }
  let p = vec3f(o.lands.x, o.ground + 0.004, o.lands.y);
  let d = distance(p, F.cam);
  let bead = max(0.055, 1.1 * F.pix * d / size);
  let alpha = 0.8 * min(1.0, 0.08 / bead) * ramp(BOX * 0.5, BOX * 0.3, distance(p.xz, F.cam.xz))
    * smoothstep(0.25, 0.6, d);
  let side = normalize(cross(p - F.cam, vec3f(0.0, 1.0, 0.0)));
  let up = vec3f(0.0, size, 0.0);
  let area = Patch(p - F.cam + up * (LOW - 0.03), side * size * WIDE, up * HIGH);
  if (alpha <= 0.002 || !in_view(area)) { return; }
  let random = (o.id * 9.0 + 0.1) * (1.0 - 2.0 * lake); // below zero on open water
  show(area, lit(p, o.canopy, 0.06, 2.0, 6.0), alpha, vec3f(bead, t, random));
}

// The picture of a splash reaches from -WIDE to WIDE and from LOW - HIGH to LOW + HIGH, in units of its size
const WIDE = 1.15;
const HIGH = 0.55;
const LOW = 0.5;
// A crown of droplets on short arcs, and the rim they were thrown from; on open water a jet springs back up.
// shape: size of a droplet, age from 0 to 1, a random number
@fragment fn fs_splash(v: Sprite) -> @location(0) vec4f {
  if (hidden(v)) { discard; }
  let bead = v.shape.x;
  let t = v.shape.y;
  let random = v.shape.z;
  let p = vec2f(v.q.x * WIDE, v.q.y * HIGH + LOW);
  var e = 0.0;
  for (var i = 0; i < 6; i++) {
    let h = fract(sin(random + f32(i) * 12.99) * 43758.5);
    let h2 = fract(h * 57.31 + random);
    let c = vec2f((f32(i) * 0.4 - 1.0) * (0.35 + 0.6 * h) * t, (1.5 + 1.3 * h2) * t - 2.4 * t * t);
    e = max(e, ramp(bead, bead * 0.35, length(p - c)));
  }
  if (random < 0.0) {
    let top = 0.95 * sin(3.14 * saturate((t - 0.15) / 0.85));
    e = max(e, ramp(bead * 1.2, bead * 0.3, abs(p.x)) * step(p.y, top));
  }
  let rim = ramp(0.13, 0.02, abs(abs(p.x) - 0.10 - 0.42 * t)) * ramp(0.42 * (1.0 - t) + 0.04, 0.0, p.y);
  return cover(v.color.rgb, v.color.a * max(e, rim * 0.8 * (1.0 - t)) * (1.0 - t * t));
}
