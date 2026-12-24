// Light and shade in the air itself, at half size: a walk along every line of sight through fog, mist, rain and blown
// snow. rgb is the light they add, alpha how much of what lies behind still shows
#include haze
#include view
#include screen
@group(1) @binding(0) var t_water: texture_2d<f32>;  // alpha: distance

// How thick the air is at P, over ground of the given height; A and B are the biomes there
fn density(P: vec3f, ground: f32, A: vec4f, B: vec4f) -> f32 {
  let y = max(P.y, 0.0);
  let above = max(P.y - max(ground, 0.0), 0.0);
  let clumps = smoothstep(0.28, 0.7, noise(vec3f(P.xz * 0.012 - F.gust.xz * 0.012, y * 0.03 + F.time * 0.006)).r);
  let damp = 0.35 + B.r * 1.3 + A.r * 1.15 + B.a * 0.8; // mist likes swamp, redwoods and the river
  var k = F.fog.x * exp(-y / F.fog.y)
    + F.fog.z * damp * (0.12 + 1.7 * clumps) * exp(-above / (5.0 + 7.0 * A.r)) * ramp(90.0, 30.0, ground)
    + F.haze * (A.r * 0.9 + 0.25) * exp(-above / 38.0);
  if (F.rain > 0.02) {
    let sheets = smoothstep(0.36, 0.66, noise(vec3f(P.xz * 0.010 - F.gust.xz * 0.010, 0.13 + P.y * 0.0005)).r);
    k += F.rain * F.rain * (0.0030 * sheets + 0.0055 * exp(-above * 1.5));
  }
  if (F.blow > 0.01) {
    let plumes = smoothstep(0.3, 0.75, noise(vec3f(P.xz * 0.035 - F.gust.xz * 0.05, y * 0.05)).r);
    k += max(F.snow, A.a) * F.blow * plumes * (0.004 + 0.05 * exp(-above * 1.3));
  }
  return k;
}
// Steps lengthen with distance: where the share f of them ends, as a share of the way
fn pace(f: f32) -> f32 { return f * f * 0.85 + f * 0.15; }
// Glow round the lamps, summed up exactly along the line of sight
fn lamp_glow(d: vec3f, dist: f32) -> vec3f {
  var sum = 0.0;
  for (var i = 0; i < 4; i++) {
    let q = F.cam - F.lamp[i].xyz;
    let b = dot(d, q);
    let s = 1.0 / sqrt(max(dot(q, q) - b * b, 0.004));
    sum += F.lamp[i].w * s * (atan((min(dist, 60.0) + b) * s) - atan(b * s));
  }
  return vec3f(1.0, 0.5, 0.18) * F.lamp_on * sum * (F.fog.x * 1.3 + F.fog.z * 0.6 + F.haze + 0.0012) * 0.13;
}
@fragment fn fs_air(v: Screen) -> @location(0) vec4f {
  let dist = abs(textureLoad(t_water, texel(v.uv, F.res), 0).a);
  let d = look(v.uv);
  let way = min(dist, F.vol_max);
  let n = F.vol_steps;
  let dither = ign(v.pos.xy);
  let ph = phase(dot(d, F.l));
  var light = vec3f(0.0);
  var clear = 1.0;
  for (var i = 0.0; i < n; i += 1.0) {
    let t = way * pace((i + dither) / n);
    let dt = max(way * pace(min((i + 1.0 + dither) / n, 1.0)) - t, 0.0);
    let P = F.cam + d * t;
    let land = hills(P.xz);
    let ground = land.y;
    let A = biome_a(P.xz);
    let B = biome_b(P.xz);
    var vis = cloud_shadow(P) * hill_shadow(P.y, land.x);
    if (vis > 0.01) { vis *= sun_tap(P); }
    let canopy = B.b * (1.0 - A.b * 0.3);
    let L = F.sun * vis * ph + F.fog_amb * (1.0 - 0.72 * canopy * ramp(26.0, 3.0, P.y - ground))
      + F.flash * vec3f(0.5, 0.6, 0.9) * 0.35;
    let e = exp(-density(P, ground, A, B) * dt);
    light += clear * (1.0 - e) * L;
    clear *= e;
  }
  if (F.lamp_on > 0.01) { light += lamp_glow(d, dist); }
  return vec4f(light, clear);
}
