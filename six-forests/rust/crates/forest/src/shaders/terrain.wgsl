// The ground. Six scanned soils lie on it in patches that follow the biome, the canopy, the slope and the trail; where
// two meet, the higher one shows. Petals, puddles and snow come on top.
#include common
#include soil
#include relief

const LITTER = 0;
const GRASS = 1;
const MOSS = 2;
const ROCK = 3;
const EARTH = 4;
const DUFF = 5;
// Texture repeats per metre, by layer
const REPEAT = array<f32, 6>(0.5, 0.5, 0.6, 0.21, 0.4, 0.55);

struct Ground { @builtin(position) pos: vec4f, @location(0) P: vec3f }
// at: place in the chunk, 0 to 1, with 1 in y on the skirt that hides gaps between levels of detail.
// chunk: its corner on the map, and how far the skirt hangs down
@vertex fn vs_ground(@location(0) at: vec3f, @location(1) chunk: vec3f) -> Ground {
  let q = chunk.xy + at.xz * 96.0;
  let P = vec3f(q.x, height_at(q) - at.y * chunk.z * 2.5, q.y);
  return Ground(F.view_proj * vec4f(P, 1.0), P);
}

// Colours of grass and of fallen leaves in each biome
const GREENS = array<vec3f, 6>(
  vec3f(0.10, 0.115, 0.03), vec3f(0.19, 0.15, 0.035), vec3f(0.16, 0.18, 0.04),
  vec3f(0.12, 0.13, 0.06), vec3f(0.10, 0.13, 0.035), vec3f(0.12, 0.19, 0.035));
const LEAVES = array<vec3f, 6>(
  vec3f(0.17, 0.075, 0.035), vec3f(0.38, 0.13, 0.03), vec3f(0.32, 0.22, 0.06),
  vec3f(0.14, 0.09, 0.05), vec3f(0.10, 0.075, 0.04), vec3f(0.42, 0.22, 0.22));
fn blend(c: array<vec3f, 6>, A: vec4f, B: vec4f) -> vec3f {
  return c[0] * A.r + c[1] * A.g + c[2] * A.b + c[3] * A.a + c[4] * B.r + c[5] * B.g;
}
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.3, 0.59, 0.11)); }
fn linear(t: vec4f) -> vec4f { return vec4f(pow(t.rgb, vec3f(2.2)), t.a); }

// What this spot is like
struct Site {
  P: vec3f, N: vec3f, dist: f32,
  A: vec4f, B: vec4f, canopy: f32,   // biomes, and how closed the canopy is
  broad: f32, fine: f32,             // noise in large and in small patches
  slope: f32, rock: f32, mud: f32, trail: f32,
  litter: f32, moss: f32, duff: f32, // duff: needles rather than leaves
}
fn survey(P: vec3f) -> Site {
  var s: Site;
  let slope = textureSampleBias(t_nr, s_lin, normal_uv(P.xz), F.bias);
  s.P = P;
  s.N = unpack_slope(slope.xy, 0.02);
  s.dist = distance(P, F.cam);
  s.A = biome_a(P.xz);
  s.B = biome_b(P.xz);
  s.canopy = s.B.b;
  s.broad = noise(vec3f(P.xz * 0.011, 0.2)).r;
  s.fine = noise(vec3f(P.xz * 0.09, 0.6)).r;
  let n = s.fine - 0.5;
  s.slope = 1.0 - s.N.y;
  s.rock = smoothstep(0.25, 0.40, s.slope + n * 0.18);
  s.mud = 1.0 - smoothstep(0.45, 1.05, P.y + n * 0.7);
  s.trail = smoothstep(0.72, 0.86, slope.z + n * 0.22);
  s.litter = saturate(s.canopy * 1.5 + s.A.r * 0.6 + s.A.g * 0.3 - 0.25 + n * 0.9);
  s.moss = saturate((s.A.r * 0.8 + s.B.r * 0.6) * smoothstep(0.5, 0.72, s.broad + n * 0.4)) * 0.9;
  s.duff = saturate((s.A.r + s.A.a) * 1.3 - 0.1);
  return s;
}
fn earth_weight(s: Site) -> f32 { return max(s.mud * 3.0, s.trail * 2.6); }

// Close by, leaves, stones and roots stand up from the soil: step into whichever scan dominates here
fn dig(s: Site, at: Spot) -> Relief {
  let earth = earth_weight(s);
  let is_earth = earth > 1.2;
  let is_litter = s.litter > 0.5;
  var strength = (1.0 - smoothstep(6.0, 13.0, s.dist)) * (1.0 - s.rock) * step(0.5, F.parallax);
  if (is_earth) {
    strength *= smoothstep(1.2, 1.9, earth);
  } else {
    strength *= smoothstep(0.02, 0.25, abs(s.litter - 0.5)) * (1.0 - smoothstep(0.6, 1.2, earth));
  }
  if (strength <= 0.01) { return Relief(at.uv, 1.0); }
  var layer = GRASS;
  var depth = 0.035;
  if (is_litter) {
    layer = select(LITTER, DUFF, s.duff > 0.5);
    depth = 0.06;
  }
  if (is_earth) {
    layer = EARTH;
    depth = 0.045;
  }
  let k = REPEAT[layer];
  let V = normalize(F.cam - s.P);
  // Seen from low down, so much depth would smear leaves into columns. Pebbles are round enough for it
  if (!is_earth) { strength *= mix(0.4, 1.0, smoothstep(0.15, 0.7, V.y)); }
  let into = -V.xz / max(V.y, 0.22) * depth * strength;
  let to_sun = F.l.xz / max(F.l.y, 0.25) * depth * strength;
  let r = relief(t_soil, s_soil,
    March(layer, at.uv * k, at.x * k, at.y * k, into * k, vec2f(6.0, 24.0), to_sun * k, vec3f(0.28, 1.0, 3.0), strength));
  return Relief(r.uv / k, r.sun);
}

@fragment fn fs_ground(v: Ground) -> @location(0) vec4f {
  let P = v.P;
  let s = survey(P);
  let N = s.N;
  let A = s.A;
  let B = s.B;
  let n = s.fine - 0.5;
  let level = spot(P.xz);
  let r = dig(s, level);
  let near = Spot(r.uv, level.x, level.y);
  let blur = smoothstep(6.0, 38.0, s.dist);
  let wide = spot(mat2x2f(0.8, 0.6, -0.6, 0.8) * P.xz * 0.115);
  let facing_x = smoothstep(0.42, 0.58, abs(N.x) / max(abs(N.x) + abs(N.z), 1e-4));
  let far_rock = smoothstep(60.0, 220.0, s.dist); // seen from farther away it shows larger cracks
  let wall = Wall(spot(P.xy * REPEAT[ROCK]), spot(P.zy * REPEAT[ROCK]), facing_x, far_rock);

  // The soils: litter, grass, moss, rock; and earth. The highest ones show. Its scan lifts a soil by up to 0.55, and
  // only the topmost 0.28 are seen, so one that starts out 0.83 below another need not be looked at
  let base = vec4f(s.litter, 1.0 - s.litter, s.moss * 1.2 + 0.055, s.rock * 3.0);
  let base_e = earth_weight(s);
  let least = max(max(max(base.x, base.y), max(base.z, base.w)), base_e) - 0.83;
  var litter = vec4f(0.0);
  var grass = vec4f(0.0);
  var moss = vec4f(0.0);
  var rock = vec4f(0.0);
  var earth = vec4f(0.0);
  if (base.x > least) {
    if (s.duff < 1.0) { litter = soil(near, wide, blur * 0.6, LITTER) * (1.0 - s.duff); }
    if (s.duff > 0.0) { litter += soil(near, wide, blur * 0.6, DUFF) * s.duff; }
  }
  if (base.y > least) { grass = soil(near, wide, blur * 0.6, GRASS); }
  if (base.z > least) { moss = soil(near, wide, 0.0, MOSS); }
  if (base.w > least) { rock = rock_scan(wall); }
  if (base_e > least || s.trail > 0.0) { earth = soil(near, wide, blur * 0.5, EARTH); }
  var w = vec4f(litter.a, grass.a, moss.a, rock.a) * 0.55 + base;
  var e = earth.a * 0.55 + base_e;
  let low = max(max(max(w.x, w.y), max(w.z, w.w)), e) - 0.28;
  w = max(w - low, vec4f(0.0));
  e = max(e - low, 0.0);
  let sum = w.x + w.y + w.z + w.w + e;
  w /= sum;
  e /= sum;
  let height = litter.a * w.x + grass.a * w.y + moss.a * w.z + rock.a * w.w + earth.a * e;

  let relief = soil_relief(near, wall, w, e, s.duff);
  let speckle = noise(vec3f(P.xz * 0.7, 0.1)).g;
  var alb = w.x * litter_color(litter.rgb, s, speckle) + w.y * grass_color(grass, s) + w.z * moss_color(moss.rgb)
    + w.w * rock_color(rock.rgb, rock.a, s) + e * earth_color(earth.rgb, s);
  alb = petals(alb * (0.82 + 0.36 * s.broad), s);

  let tilt = (relief.xy * 2.0 - 1.0) * mix(1.0, 0.45, blur);
  var bumps = vec3f(tilt.x, 0.0, tilt.y);
  if (w.w > 0.5) { bumps = mix(vec3f(tilt, 0.0), vec3f(0.0, tilt.yx), facing_x); }
  var M = normalize(N + bumps * 1.05);
  var ao = mix(1.0, relief.a * (0.55 + 0.6 * height), 0.85 * (1.0 - blur * 0.5)) * (1.0 - 0.62 * saturate(s.canopy));
  var rough = mix(0.5, 1.0, relief.b);

  // Wet ground and standing puddles
  let wet = max(F.wet, 1.0 - smoothstep(0.15, 0.75, P.y));
  alb *= 1.0 - 0.5 * wet * (1.0 - w.w * 0.4);
  rough = mix(rough, 0.5, wet * 0.8);
  let filled = F.pool * 0.50 - 0.42 + (s.fine - 0.54) * 0.9 + (s.broad - 0.54) * 0.7 + (0.5 - height) * 0.2
    - s.slope * 7.0 + s.trail * 0.06;
  var puddle = smoothstep(0.0, 0.07, filled) * (1.0 - w.w) * step(0.06, P.y);
  if (puddle > 0.01) {
    var ripple = vec2f(0.0);
    if (F.rain > 0.02 && s.dist < 40.0) { ripple = rings(P.xz, F.rain).xy * 0.5; }
    M = normalize(mix(M, vec3f(-ripple.x, 1.0, -ripple.y), puddle));
    alb *= 1.0 - 0.5 * puddle;
    rough = mix(rough, 0.07, puddle);
    ao *= 1.0 - 0.68 * puddle;
  }

  // Snow: always some in the boreal forest and on the heights
  let boreal = smoothstep(0.3, 0.75, A.a + (s.broad - 0.5) * 0.4)
    * smoothstep(0.45, 1.35, P.y + n * 1.7 + (speckle - 0.5) * 0.9);
  let always = max(boreal, smoothstep(70.0, 115.0, P.y + s.broad * 30.0));
  var snow = snow_mask(P, normalize(N + vec3f(tilt.x, 1.4, tilt.y)), always) * (1.0 - s.mud * 0.8)
    * (1.0 - s.trail * 0.4 * (1.0 - earth.a)) * (1.0 - smoothstep(0.2, 0.5, s.slope));
  let crisp = max(s.rock, max(far_rock, smoothstep(0.12, 0.30, s.slope)) * smoothstep(40.0, 70.0, P.y));
  if (crisp > 0.0) { // on rock its edge follows ledges and cracks
    let rough_edge = (height - 0.5) * 0.35 + n * 0.45 + (speckle - 0.5) * 0.25;
    let lies = max(F.snow, max(boreal, smoothstep(-0.18, 0.18, (P.y + s.broad * 30.0 - 95.0) / 100.0 + rough_edge)));
    let holds = lies * (1.0 - smoothstep(0.30, 0.40, s.slope + rough_edge * 0.35));
    snow = mix(snow, holds, crisp);
  }
  if (snow > 0.0) {
    // Where it is thin it lies in the hollows, and whatever stands higher looks out of it
    snow = smoothstep(0.3, 0.7, snow + ((0.5 - height) * 2.6 + (speckle - 0.5) * 1.4) * snow * (1.0 - snow));
    puddle *= 1.0 - smoothstep(0.1, 0.6, snow);
    let sparkle = pow(noise(P * 4.1).g, 6.0);
    alb = mix(alb, vec3f(0.82, 0.86, 0.93), snow);
    rough = mix(rough, 0.62 - sparkle * 0.3, snow);
    let drifts = vec3f(n, 0.0, noise(vec3f(P.xz * 0.09, 0.1)).r - 0.5);
    M = normalize(mix(M, normalize(N + drifts * 0.35), snow));
    ao = mix(ao, 1.0 - 0.4 * saturate(s.canopy), snow);
  }

  var vis = sun_vis(P, N, ign(v.pos.xy)) * mix(r.sun, 1.0, snow);
  // Past the shadow maps the canopy itself darkens the ground
  if (s.dist > 150.0) { vis *= mix(1.0, 1.0 - 0.75 * saturate(s.canopy), smoothstep(150.0, 190.0, s.dist)); }
  if (P.y < 0.0) {
    vis *= caustics(P);
    alb *= 0.7;
  }
  let seen = in_scene(shade(P, M, alb, rough, 0.0, alb, ao, vis), 0.9);
  return vec4f(seen.rgb, select(seen.a, 1.0 + puddle, puddle > 0.0)); // alpha tells the water pass about puddles
}

// A place on the land or in a picture, and how it changes across a pixel
struct Spot { uv: vec2f, x: vec2f, y: vec2f }
fn spot(uv: vec2f) -> Spot { return Spot(uv, dpdx(uv) * F.sharp, dpdy(uv) * F.sharp); }
fn larger(at: Spot, k: f32) -> Spot { return Spot(at.uv * k + 0.3, at.x * k, at.y * k); }
fn scan(at: Spot, layer: i32) -> vec4f { return linear(textureSampleGrad(t_soil, s_soil, at.uv, layer, at.x, at.y)); }
fn relief_scan(at: Spot, layer: i32) -> vec4f { return textureSampleGrad(t_soil_n, s_soil, at.uv, layer, at.x, at.y); }
// The scan as it lies on the land. From afar a share of a second copy, turned and larger, hides the repeat
fn soil(at: Spot, wide: Spot, share: f32, layer: i32) -> vec4f {
  let k = REPEAT[layer];
  let near = scan(Spot(at.uv * k, at.x * k, at.y * k), layer);
  if (share <= 0.0) { return near; }
  return mix(near, scan(wide, layer), share);
}
// Rock is steep: its scan lies on two upright planes, each where the land faces it
struct Wall { xy: Spot, zy: Spot, facing_x: f32, far: f32 }
fn rock_scan(at: Wall) -> vec4f {
  var t = vec4f(0.0);
  if (at.facing_x < 1.0) { t += rock_on(at.xy, at.far) * (1.0 - at.facing_x); }
  if (at.facing_x > 0.0) { t += rock_on(at.zy, at.far) * at.facing_x; }
  return t;
}
fn rock_on(at: Spot, far: f32) -> vec4f {
  var t = vec4f(0.0);
  if (far < 1.0) { t = mix(scan(at, ROCK), scan(larger(at, 0.31), ROCK), 0.4); }
  if (far > 0.0) { t = mix(t, mix(scan(larger(at, 0.1), ROCK), scan(larger(at, 0.03), ROCK), 0.5), far); }
  return t;
}
fn rock_relief(at: Spot, far: f32) -> vec4f {
  var t = vec4f(0.0);
  if (far < 1.0) {
    let small = relief_scan(at, ROCK);
    let large = relief_scan(larger(at, 0.31), ROCK);
    t = vec4f(small.xy * 1.4 + large.xy * 1.6 - 1.0, small.z, small.a * large.a);
  }
  if (far > 0.0) { t = mix(t, relief_scan(larger(at, 0.1), ROCK), far); }
  return t;
}
// Slope, roughness and occlusion, blended by weight; soils that hardly show are left out
fn soil_relief(at: Spot, wall: Wall, w: vec4f, e: f32, duff: f32) -> vec4f {
  let layers = array<i32, 5>(select(LITTER, DUFF, duff > 0.5), GRASS, MOSS, ROCK, EARTH);
  let weights = array<f32, 5>(w.x, w.y, w.z, w.w, e);
  var sum = vec4f(0.0);
  var total = 0.0;
  for (var i = 0; i < 5; i++) {
    let share = weights[i];
    if (share < 0.02) { continue; }
    let layer = layers[i];
    let k = REPEAT[layer];
    if (layer == ROCK) {
      if (wall.facing_x < 1.0) { sum += share * (1.0 - wall.facing_x) * rock_relief(wall.xy, wall.far); }
      if (wall.facing_x > 0.0) { sum += share * wall.facing_x * rock_relief(wall.zy, wall.far); }
    } else {
      sum += share * relief_scan(Spot(at.uv * k, at.x * k, at.y * k), layer);
    }
    total += share;
  }
  return sum / max(total, 0.01);
}

fn litter_color(t: vec3f, s: Site, speckle: f32) -> vec3f {
  let leaves = blend(LEAVES, s.A, s.B) * mix(vec3f(0.75, 0.8, 0.9), vec3f(1.2, 1.08, 0.8), speckle);
  let hue = clamp(leaves / (lum(leaves) + 0.005) / vec3f(1.5, 0.89, 0.32), vec3f(0.35), vec3f(2.2));
  return t * 0.72 * mix(vec3f(1.0), hue, 0.4);
}
fn grass_color(t: vec4f, s: Site) -> vec3f {
  let green = blend(GREENS, s.A, s.B) * (lum(t.rgb) * 4.0);
  let sward = mix(t.rgb * 0.36, green, 0.62) * mix(0.75, 1.4, smoothstep(12.0, 110.0, s.dist));
  // Close by, one sees last year's blades and shade between the living ones
  let between = (1.0 - smoothstep(0.18, 0.55, t.a)) * (1.0 - smoothstep(10.0, 40.0, s.dist));
  return mix(sward, vec3f(0.17, 0.125, 0.07) * (0.1 + lum(t.rgb) * 1.6), between * 0.85);
}
fn moss_color(t: vec3f) -> vec3f { return mix(t * 0.42, vec3f(0.075, 0.12, 0.022) * lum(t) * 5.0, 0.55); }
fn rock_color(t: vec3f, height: f32, s: Site) -> vec3f {
  let high = smoothstep(40.0, 80.0, s.P.y); // on the mountains it is bare and grey, and shows its layers
  let mossy = saturate(s.canopy * 0.7 + s.A.r * 0.6 + s.B.r * 0.4) * (1.0 - high);
  let layers = noise(vec3f(s.P.y * 0.023 + s.fine * 0.15, s.broad, 0.4)).r;
  // Water that runs down a face leaves dark stains, and pale lichen grows between them
  let run = noise(vec3f(s.P.xz * 0.17, s.P.y * 0.013)).g + (height - 0.5) * 0.12;
  let stain = smoothstep(0.50, 0.62, run) * smoothstep(0.25, 0.45, s.slope);
  let lichen = smoothstep(0.57, 0.64, noise(s.P * 0.55).g + (height - 0.5) * 0.1) * (1.0 - stain);
  var alb = mix(t, vec3f(lum(t)), mix(0.72, 0.85, high)) * mix(vec3f(1.05), vec3f(0.44, 0.48, 0.32), mossy);
  alb *= mix(1.0, mix(0.55, 1.35, smoothstep(0.35, 0.65, layers)), high) * (0.55 + 0.9 * height);
  alb = mix(alb, vec3f(0.27, 0.28, 0.21) * (0.6 + 0.8 * height), lichen * 0.5);
  return alb * mix(1.0, 0.42, stain);
}
fn earth_color(t: vec3f, s: Site) -> vec3f {
  let mud = mix(vec3f(0.10, 0.08, 0.055), vec3f(0.2, 0.17, 0.12), smoothstep(0.2, 1.0, s.P.y) * 0.6) * lum(t) * 4.0;
  return mix(mud, t * 0.62, s.trail * (1.0 - s.mud));
}
// A drift of petals under the cherries
fn petals(alb: vec3f, s: Site) -> vec3f {
  let fallen = s.B.g * smoothstep(0.06, 0.55, s.canopy + (s.fine - 0.5) * 0.5) * (1.0 - s.rock);
  if (fallen <= 0.02) { return alb; }
  let k = noise(vec3f(s.P.xz * 2.9, 0.3)).g * 0.45 + noise(vec3f(s.P.xz * 11.3, 0.6)).g * 0.55;
  let cover = smoothstep(0.60 - 0.24 * fallen, 0.74 - 0.22 * fallen, k) * 0.9;
  return mix(alb, vec3f(0.70, 0.44, 0.50) * (0.65 + 0.6 * k), cover);
}
// Sunlight gathered by the waves on the bed of the lake
fn caustics(P: vec3f) -> f32 {
  let q = P.xz * 0.55;
  let a = noise(vec3f(q * 0.23 + F.time * 0.012, F.time * 0.05)).g;
  let b = noise(vec3f(q * 0.31 - F.time * 0.01, F.time * 0.043 + 0.5)).g;
  return 0.55 + pow(saturate(1.0 - abs(a - b) * 4.5), 4.0) * 2.6 * exp(P.y * 0.35);
}
