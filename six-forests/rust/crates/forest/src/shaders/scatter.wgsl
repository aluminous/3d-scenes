// Things too many to put down one by one on the CPU: grass, ferns, bilberries, fallen leaves, twigs, stones.
//
// Each has a fixed random seed, which gives it a home in a square that repeats across the land. The camera is always in
// the middle of the square, so wherever it goes, the same spot grows the same blade. Once a frame a compute shader
// works out for every seed whether anything grows there, whether that is in view and what it looks like, and adds it to
// a list. The list is then drawn as instances, and the vertex shader only has to shape them.
#include common
#include cull

override LIST: u32;         // which of the indirect draws is ours
override RADIUS: f32;       // they grow as far as this from the camera,
override INNER: f32 = 0.0;  // and no nearer than this, where a finer kind takes over

struct Thing {              // read back as vertex attributes; each kind packs `look` in its own way
  place: vec4f,
  look: array<u32, 8>,
}
@group(1) @binding(0) var<storage, read> SEEDS: array<vec4f>;
@group(1) @binding(1) var<storage, read_write> things: array<Thing>;  // as much room as there are seeds to try
@group(1) @binding(2) var<storage, read_write> draws: array<Draw>;

fn add(t: Thing) { things[atomicAdd(&draws[LIST].instances, 1u)] = t; }

fn home(seed: vec2f) -> vec2f {
  return F.cam.xz + (fract(seed - F.cam.xz / (2.0 * RADIUS)) - 0.5) * 2.0 * RADIUS;
}
// Three quarters of all seeds are out of view and stop here, before any real work
fn out_of_view(b: vec2f) -> bool {
  const REACH = 1.4;  // of the tallest blade from its foot
  let q = F.view_proj * vec4f(b.x, height_at(b), b.y, 1.0);
  return q.w < -REACH || any(abs(q.xy) > q.w + spread() * REACH);
}
// 1 where they grow, falling to 0 at the outer radius and where the finer kind is; `soft`: where that begins
fn thinning(d: f32, soft: f32) -> f32 {
  let outer = 1.0 - smoothstep(RADIUS * soft, RADIUS, d);
  if (INNER > 0.0) { return outer * smoothstep(INNER * soft, INNER, d); }
  return outer;
}
// Where a finer and a coarser kind meet, they trade places one by one. If all of them shrank at once, the ground would
// show through. This is how far one with the random number `own` has grown
fn growth(rim: f32, own: f32) -> f32 { return smoothstep(0.0, 0.3, rim * 1.3 - own); }

// Share of the ground that bilberries cover: they form thickets where light gets through the pines and birches, and
// leave the grass little room
fn heath(b: vec2f, A: vec4f, trail: f32) -> f32 {
  let patches = smoothstep(0.45, 0.56, noise(vec3f(b * 0.031, 0.12)).g);
  return patches * saturate(A.b * 1.1 + A.a * 0.5 + A.g * 0.2) * (1.0 - smoothstep(0.55, 0.80, trail));
}

struct Spot {
  b: vec2f, y: f32, up: vec3f,         // the place on the map, its height, the normal of the ground
  A: vec4f, B: vec4f, trail: f32,      // the biomes and the canopy (see t_ba and t_bb), nearness of the trail
  rim: f32, snow: f32,
}
fn spot(b: vec2f) -> Spot {
  let slope = textureSampleLevel(t_nr, s_lin, normal_uv(b), 0.0);
  let A = biome_a(b);
  let rim = thinning(distance(b, F.cam.xz), 0.75);
  let snow = max(F.snow, smoothstep(0.3, 0.75, A.a) * 0.9);
  return Spot(b, height_at(b), unpack_slope(slope.xy, 0.01), A, biome_b(b), slope.z, rim, snow);
}
