// Snow too far off to draw flake by flake: five upright sheets lying along the wind, near to far on whichever side is
// in view. Everything on a sheet moves with the wind, so nothing shears; thicker curtains pass through, and streamers
// run along the ground
#include common
#include view
#include screen
#include behind
// One sheet at P, R metres away: x how much its flakes cover, y how much fine snow hangs between them. X is the same
// place measured along the wind and upwards, `gale` how far the flakes have gone over from idling to tearing past
fn sheet(i: f32, P: vec3f, X: vec2f, R: f32, gale: f32) -> vec2f {
  let cold = max(biome_a(P.xz).a, smoothstep(70.0, 105.0, P.y));
  let amount = max(F.amt_snow, F.rain * smoothstep(0.35, 0.7, cold));
  if (amount < 0.02) { return vec2f(0.0); }
  let folds = noise(vec3f((X.x - F.flown) * 0.011 + i * 0.37, X.y * 0.028, 0.13 + i * 0.17)).r;
  let curtain = smoothstep(0.34, 0.64, folds);

  // a grid with one flake in each cell, the rows shifted against each other
  let speed = length(vec2f(F.fly, 1.1));
  let way = vec2f(F.fly, -1.1) / speed;
  let trail = min(speed * F.shut, 0.55);
  let z = pow(1.62, i);
  let cell = vec2f(max(0.40 * z, trail * 1.7), 0.17 * z);
  let gone = vec2f(F.flown * (0.92 + 0.05 * i), -F.time * (1.0 + 0.07 * i));
  var u = (X - gone) / cell + i * vec2f(17.3, 5.1);
  u.x += hash12(vec2f(wrap(floor(u.y), 1777.0), i * 7.0 + 3.0)) * 9.0;
  let h = hash32(vec2f(wrap(floor(u.x), 1777.0), wrap(floor(u.y), 1777.0)) + i * 31.0);
  let h2 = fract(h.z * 91.7 + h.x * 13.3);

  let px = F.pix * R;
  let r = 0.0025 + 0.0035 * h.x;
  let w = sqrt(r * r + px * px * 0.5);
  let long = trail * (0.4 + 0.6 * h2);
  let margin = min((abs(way) * long * 0.5 + w * 1.5) / cell, vec2f(0.5));
  var o = (fract(u) - 0.5 - (h.xy - 0.5) * (1.0 - 2.0 * margin)) * cell;
  o.x += sin(F.time * (0.8 + h.z) + h.y * 6.3) * 0.06 * (1.0 - gale);
  let k = max(abs(dot(o, way)) - long * 0.5, 0.0);
  let n = dot(o, vec2f(-way.y, way.x));
  let flake = exp(-(k * k + n * n) / (w * w)) * step(h.z, amount * mix(0.55, 0.35 + 0.9 * curtain, gale))
    * min(1.0, r / w) * mix(0.85, 0.16 + 0.44 * h2 * h2, gale);
  let dust = smoothstep(0.42, 0.78, noise(vec3f((X.x - F.flown * 1.1) * 0.043, X.y * 0.19, i * 0.29 + 0.5)).g);
  return vec2f(flake, gale * amount * curtain * (0.03 + 0.13 * dust));
}
// Loose snow running over the ground at P, `dist` metres away
fn streamers(P: vec3f, along: vec2f, across: vec2f, dist: f32) -> f32 {
  let above = P.y - height_at(P.xz);
  if (above >= 1.6 || P.y <= 0.05) { return 0.0; }
  let g = vec2f(dot(P.xz, along), dot(P.xz, across) + above * 0.7);
  let n = noise(vec3f((g.x - F.flown * 0.75) * 0.045, g.y * 0.23, 0.3)).r * 0.62
    + noise(vec3f((g.x - F.flown * 0.9) * 0.16, g.y * 0.8, 0.7)).g * 0.38;
  return max(F.snow, biome_a(P.xz).a) * smoothstep(0.44, 0.70, n) * exp(-max(above, 0.0) * 2.2) * 0.5
    * ramp(75.0, 30.0, dist) * smoothstep(0.5, 2.5, dist);
}
@fragment fn fs_flurry(v: Screen) -> @location(0) vec4f {
  let d = look(v.uv);
  let sight = scene_distance(v.pos);
  let gale = smoothstep(2.5, 9.0, F.fly);
  let along = normalize(F.wind.xy);
  let across = vec2f(-along.y, along.x);
  var flakes = 0.0;
  var mist = 0.0;
  for (var i = 0; i < 5; i++) {
    let z = pow(1.62, f32(i));
    let R = 6.5 * z / max(abs(dot(d.xz, across)), 0.02);
    let vis = smoothstep(0.0, 1.0 + z, sight - R) * ramp(95.0, 55.0, R);
    if (vis <= 0.0) { break; }
    let P = F.cam + d * R;
    let s = sheet(f32(i), P, vec2f(dot(F.cam.xz, along) + dot(d.xz, along) * R, P.y), R, gale) * vis;
    flakes += s.x;
    mist += s.y;
  }
  if (gale > 0.01 && sight < 75.0) { mist += gale * streamers(F.cam + d * sight, along, across, sight); }
  let a = min(1.0 - (1.0 - min(flakes, 0.9)) * (1.0 - min(mist, 0.75)), 0.92);
  if (a < 0.003) { discard; }
  let c = F.amb[2].rgb * 0.85 + (F.amb[0].rgb + F.amb[1].rgb + F.amb[4].rgb + F.amb[5].rgb) * 0.08
    + F.sun * (0.10 + 0.4 * pow(max(dot(d, F.l), 0.0), 5.0)) * (1.0 - 0.8 * F.cover)
    + F.flash * vec3f(0.8, 0.9, 1.2) * 0.6;
  return vec4f(c * 1.25 * a, a);
}
