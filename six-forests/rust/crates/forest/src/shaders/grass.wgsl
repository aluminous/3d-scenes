// Grass and flowers. Blades grow in clumps that share height, lean and tint. Each is a bent curve with a rounded cross-
// section, a midrib and a dry tip, and light glows through it. Flowers are stalks with a head.
// With PLACE this is the compute shader that finds out where they grow, without it the one that draws them.
override FLOWER: bool = false;
override WIDTH: f32;  // half that of the widest blade, in metres
const STALK = 1u;   // a thin stem with an ear, drawn with the flags below as one small number
const STRAW = 2u;   // its colour turns to straw upwards
const PETALS = 4u;  // blossom from the trees is caught in its tip
const HEAD = 3u;    // from this bit up: which colour the flower has

#ifdef PLACE
#include scatter

struct Clump { middle: vec2f, r: vec3f }
fn clump(b: vec2f) -> Clump {
  const SIZE = 0.62;
  let cell = floor(b / SIZE);
  var best = Clump(b, vec3f(0.5));
  var id = cell;
  var nearest = 9.0;
  for (var k = 0; k < 9; k++) {
    let c = cell + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let middle = (c + 0.15 + 0.7 * hash32(c).xy) * SIZE;
    let d2 = dot(middle - b, middle - b);
    if (d2 < nearest) {
      nearest = d2;
      best.middle = middle;
      id = c;
    }
  }
  best.r = hash32(id + 91.7);
  return best;
}

const GREENS = array<vec3f, 6>(
  vec3f(0.075, 0.115, 0.028), vec3f(0.17, 0.155, 0.045), vec3f(0.135, 0.175, 0.042),
  vec3f(0.13, 0.14, 0.07), vec3f(0.085, 0.135, 0.035), vec3f(0.085, 0.165, 0.032));
fn green(A: vec4f, B: vec4f) -> vec3f {
  return GREENS[0] * A.r + GREENS[1] * A.g + GREENS[2] * A.b + GREENS[3] * A.a + GREENS[4] * B.r + GREENS[5] * B.g;
}

@compute @workgroup_size(64) fn cs_place(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&things)) { return; }
  let seed = SEEDS[id.x];
  var b = home(seed.xy);
  if (out_of_view(b)) { return; }
  let c = clump(b);
  if (!FLOWER) { b = mix(b, c.middle, 0.30 * (0.4 + c.r.x)); }
  let d = distance(b, F.cam.xz);
  let grown = growth(thinning(d, 0.72), fract(seed.z * 61.0));
  if (grown < 0.02) { return; }

  // How densely it grows here
  let A = biome_a(b);
  let B = biome_b(b);
  let slope = textureSampleLevel(t_nr, s_lin, normal_uv(b), 0.0);
  let up = unpack_slope(slope.xy, 0.01);
  let y = height_at(b);
  let lush = noise(vec3f(b * 0.035, 0.5)).r;
  let dry = noise(vec3f(b * 0.019 + 0.3, 0.8)).r;
  var density: f32;
  if (FLOWER) {
    density = (A.b * 0.5 + B.g * 0.75 + A.g * 0.08) * smoothstep(0.45, 0.62, lush);
  } else {
    density = dot(A, vec4f(0.26, 0.42, 0.95, 0.22)) + B.r * 0.8 + B.g * 1.05;
    density *= mix(0.85, 1.3, smoothstep(0.3, 0.6, lush)) * (0.85 + 0.55 * c.r.y);
  }
  density *= 1.0 - 0.6 * B.b * (1.0 - B.g * 0.6);
  density *= (1.0 - smoothstep(0.6, 0.93, slope.z)) * smoothstep(0.35, 0.95, y);
  density *= smoothstep(0.76, 0.88, up.y) * (1.0 - smoothstep(60.0, 90.0, y));
  density *= 1.0 - smoothstep(0.80, 0.86, slope.z) * (1.0 - smoothstep(1.1, 1.6, y)); // the path is on planks there
  let snow = max(F.snow, smoothstep(0.3, 0.75, A.a) * 0.8);
  density *= 1.0 - 0.8 * smoothstep(0.3, 0.8, snow);
  density *= 1.0 - 0.85 * heath(b, A, slope.z);
  if (density < seed.z) { return; }
  let shelter = fract(seed.z * 37.0) * 0.55 + smoothstep(0.45, 0.62, noise(vec3f(b * 0.21, 0.7)).r) * 0.6;
  if (shelter < snow * 0.93) { return; } // buried

  // Its shape
  let r = hash32(seed.xy * 917.0);
  let r2 = hash32(seed.yx * 531.0 + 3.0);
  let dead = !FLOWER && r2.x >= 0.90 - 0.12 * dry;
  let stalk = FLOWER || (r2.y >= 0.955 && A.b + B.g + B.r + A.g >= 0.25);
  var height = A.r * 0.26 + A.g * 0.36 + A.b * 0.50 + A.a * 0.26 + B.r * 0.72 + B.g * mix(0.31, 0.17, B.b);
  height *= (0.45 + 0.55 * seed.w + 0.5 * c.r.z) * (0.6 + 0.8 * lush) * grown * (1.0 - 0.45 * snow);
  if (FLOWER) { height = (height * 0.8 + 0.12) * 1.05; }
  if (stalk) { height *= 1.5; }
  if (d <= 1.05 && height >= (F.cam.y - y) * 0.6) { return; } // no blade right in front of the lens
  let root = vec3f(b.x, y - 0.02, b.y);

  // Which way and how far it bends: away from its clump, and with the wind
  let angle = c.r.x * 6.283 + (r.x - 0.5) * 3.6;
  let dir = normalize(vec2f(cos(angle), sin(angle)) + normalize(b - c.middle + 1e-4) * 0.7);
  let g = gust(b);
  let bend = select(0.25 + 0.85 * r.y * r.y + 0.35 * c.r.y, 0.18, stalk) + select(0.0, 0.35, dead) + snow * 0.5;
  let flutter = sin(F.time * (2.6 + r.z * 2.8) + r.x * 20.0 + b.x * 1.7) * 0.10 * (0.3 + g);
  let blown = F.wind.xy * (g * 1.15 + 0.10) + (F.wind.xy + dir.yx * 0.4) * flutter * 1.4;
  let lean = dir * bend + blown * F.wind.z;
  let far = length(lean);
  let to = lean / max(far, 0.001);
  let tip = min(far, 1.45);

  // Its flat side: across the bend, and turned a little towards the viewer
  let view = normalize(F.cam - root);
  let facing = normalize(vec2f(view.z, -view.x));
  var side = normalize(vec2f(-to.y, to.x) + vec2f(-dir.y, dir.x) * 0.5);
  side = normalize(mix(side, facing * sign(dot(side, facing) + 0.001), 0.35));

  let straw = vec3f(0.24, 0.185, 0.085);
  let warm = saturate(c.r.z * 0.55 + r.z * 0.3 + (dry - 0.5) * 1.1 + 0.1);
  var color = green(A, B) * mix(vec3f(0.72, 0.86, 0.85), vec3f(1.32, 1.10, 0.82), warm);
  if (dead) { color = mix(color, straw, 0.85); }
  let dry_tip = 0.18 + 0.35 * r2.z * smoothstep(0.45, 0.7, dry);

  var flags = select(0u, STALK, stalk) | select(0u, STRAW, stalk && !dead);
  flags |= select(0u, PETALS, r2.z < 0.34 * B.g * smoothstep(0.06, 0.5, B.b));
  flags |= (u32(r.z >= 0.5) + u32(r.z >= 0.78)) << HEAD;
  add(Thing(vec4f(root, height), array<u32, 8>(
    pack2x16snorm(to),
    pack2x16snorm(side),
    pack2x16unorm(vec2f(min(far, 1.5) * 0.18, sin(tip))),
    pack2x16unorm(vec2f(max(cos(tip * 0.95), 0.12), r.y)),
    pack2x16float(color.rg),
    pack2x16float(vec2f(color.b, dry_tip)),
    pack2x16snorm(up.xz),
    pack4x8unorm(vec4f(snow, B.b, smoothstep(0.15, 0.75, density), f32(flags) / 255.0)))));
}

#else
#include common

struct Blade {
  @location(3) root: vec4f,   // its foot, its height
  @location(4) lean: vec4f,   // two directions on the ground: where it bends to, and across its flat side
  @location(5) curve: vec4f,  // in blade heights: how far out its middle and tip are, how high its tip; random number
  @location(6) color: vec4f,  // and how much straw is in the tip
  @location(7) slope: vec2f,  // of the ground
  @location(8) state: vec4f,  // snow, how closed the canopy is, how densely it grows here, flags
}
struct Grass {
  @builtin(position) pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) a: vec3f,                          // colour of the blade,
  @location(3) b: vec3f,                          // and of its tip
  @location(4) at: vec2f,                         // across the blade, -1 to 1, and up along it, 0 to 1
  @location(5) @interpolate(flat) side: vec2f,
  @location(6) @interpolate(flat) state: vec3f,   // as above
  @location(7) @interpolate(flat) head: f32,      // 1 on the head of a flower
}

// Half the width of a blade, or of a stalk with its ear, along its length
fn profile(t: f32, stalk: bool) -> f32 {
  if (FLOWER) { return 0.35; }
  if (stalk) { return 0.22 + 1.5 * smoothstep(0.68, 0.80, t) * (1.0 - smoothstep(0.9, 1.03, t)); }
  return (1.0 - pow(t, 2.2)) * (0.72 + 0.5 * t);
}
fn flower_color(kind: u32) -> vec3f {
  switch (kind) {
    case 0u: { return vec3f(0.85, 0.82, 0.75); }
    case 1u: { return vec3f(0.82, 0.48, 0.03); }
    default: { return vec3f(0.42, 0.18, 0.68); }
  }
}

// at: across, up, and 2 on the heads of flowers, where the first two are a place on the flat of the head
@vertex fn vs_grass(@location(0) at: vec3f, blade: Blade) -> Grass {
  let flags = u32(blade.state.w * 255.0 + 0.5);
  let stalk = (flags & STALK) != 0u;
  let head = FLOWER && at.z > 1.5;
  let t = select(at.y, 1.0, head);
  let d = distance(blade.root.xz, F.cam.xz);
  let r = blade.curve.w;

  // A curve from the foot over a middle point to the tip
  let to = blade.lean.xy;
  let middle = vec3f(to.x * blade.curve.x, 0.62, to.y * blade.curve.x);
  let tip = vec3f(to.x * blade.curve.y, blade.curve.z, to.y * blade.curve.y);
  let bow = (2.0 * (1.0 - t) * t * middle + t * t * tip) * blade.root.w;
  let along = normalize(2.0 * (1.0 - t) * middle + 2.0 * t * (tip - middle) + vec3f(0.0, 0.001, 0.0));
  let side = vec3f(blade.lean.z, 0.0, blade.lean.w);
  // Never thinner than about a pixel, except at the very tip
  let width = max(WIDTH * profile(t, stalk) * (0.65 + 0.7 * r), select(0.0, d * F.pix * F.sharp * 0.55, t <= 0.97));
  var N = normalize(cross(side, along));
  if (N.y < 0.0) { N = -N; }
  let ground = vec3f(blade.slope.x, sqrt(1.0 - dot(blade.slope, blade.slope)), blade.slope.y);

  var out: Grass;
  out.P = blade.root.xyz + bow + side * at.x * width;
  out.N = normalize(mix(N, ground, smoothstep(10.0, 55.0, d) * 0.8 + 0.12)); // far away it reads as one surface
  out.a = blade.color.rgb;
  if ((flags & STRAW) != 0u) { out.a = mix(out.a, vec3f(0.24, 0.185, 0.085), 0.55 * t); }
  out.b = mix(out.a * vec3f(1.25, 1.2, 1.0), vec3f(0.30, 0.24, 0.10), blade.color.w);
  if ((flags & PETALS) != 0u) { out.b = vec3f(0.74, 0.50, 0.57); }
  out.at = vec2f(at.x, t);
  if (head) {
    let q = at.xy;
    let cup = vec3f(q.x, abs(q.x) * abs(q.y) * 0.3 + length(q) * 0.22, q.y);
    out.P = blade.root.xyz + bow + cup * 0.036 * (0.7 + r * 0.7);
    out.N = normalize(vec3f(q.x * 0.4, 1.0, q.y * 0.4));
    out.a = select(flower_color(flags >> HEAD), vec3f(0.75, 0.38, 0.02), length(q) < 0.1);
    out.b = out.a;
    out.at.x = 0.0;
  }
  out.pos = F.view_proj * vec4f(out.P, 1.0);
  out.side = blade.lean.zw;
  out.state = blade.state.xyz;
  out.head = select(0.0, 1.0, head);
  return out;
}

@fragment fn fs_grass(v: Grass) -> @location(0) vec4f {
  let P = v.P;
  let x = v.at.x;
  let t = v.at.y;
  let snow = v.state.x;
  let canopy = v.state.y;
  let dense = v.state.z;
  let blade = 1.0 - v.head;
  let near = 1.0 - smoothstep(5.0, 16.0, distance(P, F.cam));
  let V = normalize(F.cam - P);
  var N = normalize(v.N + vec3f(v.side.x, 0.0, v.side.y) * x * 0.75 * blade);
  if (dot(N, V) < -0.15) { N = normalize(N + V * 0.6); }

  let foot = mix(vec3f(0.16, 0.13, 0.07), v.a * vec3f(0.62, 0.60, 0.55), dense);
  var alb = mix(foot, mix(v.a, v.b, t), smoothstep(0.0, 0.55, t));
  alb = mix(alb, vec3f(0.30, 0.235, 0.12), smoothstep(0.82, 1.0, t) * 0.45 * blade);
  let rib = (1.0 - smoothstep(0.0, 0.22, abs(x))) * blade * near;
  alb *= (1.0 - 0.28 * rib) * (1.0 + 0.10 * near * sin(x * 16.0));
  alb = mix(alb, vec3f(0.78, 0.83, 0.9), snow * smoothstep(0.15, 0.9, t) * 0.85) * (1.0 - 0.25 * F.wet);

  // Little light finds its way down to the foot of a dense sward
  let deep = mix(0.55, 0.16, dense);
  let ao = mix(mix(deep, 1.0, smoothstep(0.0, 0.75, t)) * (1.0 - 0.5 * canopy), 1.0, v.head);
  let vis = sun_vis(P, F.l, ign(v.pos.xy)) * mix(deep + 0.14, 1.0, smoothstep(0.0, 0.65, t));
  sheen = mix(0.5, 1.0, F.wet);
  let rough = mix(mix(0.50, 0.62, canopy), 0.47, F.wet);
  return in_scene(shade(P, N, alb, rough, 0.95 * (1.0 - 0.35 * rib), alb * vec3f(1.25, 1.35, 0.48), ao, vis), 0.6);
}
#endif
