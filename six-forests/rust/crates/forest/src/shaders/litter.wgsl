diagnostic(off, derivative_uniformity);
// Fallen leaves: curled, overlapping, a few afloat, some fluttering up in a gust.
// With PLACE this is the compute shader that finds out where they lie, without it the one that draws them.

#ifdef PLACE
#include scatter
#include atlas

struct Fallen {
  layer: i32,
  cell: i32,     // which of the 16 leaves in the picture, -1: all of it is one leaf
  size: f32,     // half its width, in metres
  density: f32,
  tint: vec3f,
}
// What falls here follows from the trees that grow here
fn fallen(s: Spot, r: vec3f, r2: vec3f) -> Fallen {
  const WHITE = vec3f(1.0);
  let any_cell = i32(r2.y * 15.99);
  let maple = s.A.g;
  let birch = maple + s.A.b;
  let conifers = birch + s.A.r + s.A.a;
  let swamp = conifers + s.B.r;
  if (r.x < maple) {
    return Fallen(select(select(MIXED, SMALL, r2.z < 0.8), MAPLES, r2.z < 0.62), any_cell, 0.085, 1.15, WHITE);
  }
  if (r.x < birch) {
    if (r2.z < 0.5) { return Fallen(NEEDLES, any_cell, 0.08, 0.7, WHITE); }
    let cell = i32(r2.y * select(12.99, 5.99, r2.z < 0.85));
    return Fallen(SMALL, cell, 0.046, 0.8, vec3f(0.95, 0.95, 1.0));
  }
  if (r.x < conifers) {
    return Fallen(NEEDLES, any_cell, 0.085, 0.62 * s.A.r / (s.A.r + s.A.a + 0.01) + 0.18, WHITE);
  }
  if (r.x < swamp) { return Fallen(SMALL, 6 + i32(r2.y * 5.99), 0.055, 0.5, WHITE); }
  return Fallen(PETAL, -1, 0.015, 1.5, mix(vec3f(0.72, 0.40, 0.47), vec3f(0.86, 0.66, 0.70), r.y));
}

@compute @workgroup_size(64) fn cs_place(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&things)) { return; }
  let seed = SEEDS[id.x];
  var b = home(seed.xy);
  if (out_of_view(b)) { return; }
  let s = spot(b);
  let r = hash32(seed.xy * 733.0);
  let r2 = hash32(seed.yx * 419.0 + 7.0);
  let grown = growth(s.rim, fract(seed.z * 61.0));
  if (grown < 0.02 || 0.55 + 0.2 * r.z < s.snow) { return; }

  let f = fallen(s, r, r2);
  let canopy = s.B.b;
  let patches = noise(vec3f(b * 0.11, 0.25)).r;
  let afloat = s.y <= 0.0;
  var density = f.density * smoothstep(0.02, 0.42, canopy + (patches - 0.45) * 0.55);
  density *= mix(1.0, 0.72, smoothstep(0.7, 0.9, s.trail)) * smoothstep(0.62, 0.8, s.up.y);
  density *= select(smoothstep(0.0, 0.35, s.y), 0.16 * smoothstep(-2.6, -0.4, s.y), afloat);
  if (density < seed.z) { return; }

  let size = f.size * (0.65 + 0.7 * r2.x) * select(1.0, 1.5, INNER > 0.0) * grown;
  let lift = 0.006 + 0.028 * r2.z * r2.z + size * 0.30 * (abs(r.y - 0.5) + abs(r2.z - 0.5));
  var curl = vec2f((r2.y - 0.25) * 0.95, (r2.x - 0.4) * 0.7);
  var slope = s.up.xz;
  var y = s.y + lift;
  if (afloat) { // flat on the water, drifting to and fro
    curl = vec2f(0.0);
    slope = vec2f(0.0);
    y = 0.012;
    b += F.wind.xy * sin(F.time * 0.2 + r.x * 30.0) * 0.25;
  }
  // One leaf in three is loose enough to flutter
  let gale = pow(max(gust(b) - 0.62, 0.0) * 2.6, 2.0) * F.wind.z;
  let flap = gale * size * 0.5 * step(0.7, r2.x) * (0.6 + 0.4 * sin(F.time * 13.0 + r.x * 40.0));
  var tint = f.tint * (0.6 + 0.6 * r2.x);
  if (f.cell >= 0) { tint *= select(vec3f(0.75), vec3f(0.34, 0.25, 0.2), r.y <= 0.38); }
  let ao = mix(1.0, 0.45, saturate(canopy * 0.8)) * mix(0.55, 1.0, saturate(lift * 28.0));
  let angle = r.z * 6.283;
  add(Thing(vec4f(b.x, y, b.y, size), array<u32, 8>(
    pack2x16snorm(slope),
    pack2x16snorm(vec2f(cos(angle), sin(angle))),
    pack2x16snorm(curl),
    pack2x16snorm((vec2f(r.y, r2.z) - 0.5) * 0.75),
    pack2x16float(tint.rg),
    pack2x16float(vec2f(tint.b, flap)),
    pack2x16unorm(vec2f(ao, 0.0)),
    u32(f.layer) | (u32(f.cell + 1) << 8u) | (select(0u, 1u, afloat) << 16u))));
}

#else
#include plants
#include bump
#include lying

struct Leaf {
  @location(3) place: vec4f,  // its middle, half its size
  @location(4) lie: vec4f,    // slope of the ground, cosine and sine of its turn
  @location(5) form: vec4f,   // how far it curls and how far it tilts, along and across
  @location(6) tint: vec4f,   // and how high it flutters
  @location(7) ao: vec2f,
  @location(8) kind: vec4u,   // picture, leaf in the picture (from 1, 0: all of it), whether it floats
}
struct Litter {
  @builtin(position) @invariant pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) uv: vec2f,
  @location(3) @interpolate(flat) tint: vec3f,
  @location(4) @interpolate(flat) ao: f32,
  @location(5) @interpolate(flat) layer: i32,
}
@vertex fn vs_litter(@location(0) at: vec3f, leaf: Leaf) -> Litter {
  let q = at.xz;
  let curl = leaf.form.xy;
  let tilt = leaf.form.zw;
  let ground = ground_axes(leaf.lie.xy);
  var h = dot(curl * q * q, vec2f(0.55, 0.4));
  if (leaf.kind.z == 0u) { h += dot(q, tilt); }
  let across = rotated(q, leaf.lie.zw);
  let n = normalize(vec3f(-(curl.x * 1.1 * q.x + tilt.x), 1.0, -(curl.y * 0.8 * q.y + tilt.y)));
  let n2 = rotated(n.xz, leaf.lie.zw);
  let flutter = (ground[1] * 0.6 + vec3f(F.wind.x, 0.0, F.wind.y)) * leaf.tint.w * (q.y + 1.0);

  var out: Litter;
  out.P = leaf.place.xyz + ground * vec3f(across.x, h, across.y) * leaf.place.w + flutter;
  out.pos = F.view_proj * vec4f(out.P, 1.0);
  out.N = normalize(ground * vec3f(n2.x, n.y, n2.y));
  if (leaf.kind.y == 0u) {
    out.uv = q * 0.5 + 0.5;
  } else {
    out.uv = on_sheet(i32(leaf.kind.y) - 1) + q * 0.12;
  }
  out.tint = leaf.tint.rgb;
  out.ao = leaf.ao.x;
  out.layer = i32(leaf.kind.x);
  return out;
}

@fragment fn fs_litter_shape(v: Litter) -> @location(0) vec4f {
  let cover = single_leaf(v.uv, v.layer);
  if (cover < 0.08) { discard; }
  return vec4f(cover);
}

@fragment fn fs_litter(v: Litter) -> @location(0) vec4f {
  let P = v.P;
  let px = dpdx(P) * F.sharp;
  let py = dpdy(P) * F.sharp;
  let ux = dpdx(v.uv) * F.sharp;
  let uy = dpdy(v.uv) * F.sharp;
  let t = textureSampleBias(t_leaf, s_leaf, v.uv, v.layer, F.bias);
  let lod = leaf_lod(ux, uy);
  let relief = textureSampleBias(t_leaf_n, s_leaf, v.uv, v.layer, F.bias);
  let N0 = normalize(v.N);
  let V = normalize(F.cam - P);
  let bumpy = bump(N0, px, py, ux, uy, (relief.rg * 2.0 - 1.0) * 1.2);
  var N = normalize(mix(N0, bumpy, exp(-lod * 0.2)));
  if (dot(N, V) < 0.0) { N = normalize(N - 1.2 * dot(N, V) * V); }
  var alb = v.tint * select(pow(t.rgb, vec3f(2.2)), vec3f(mix(0.45, 1.45, t.r)), v.layer == PETAL);
  alb = mix(alb, vec3f(0.10, 0.06, 0.03), smoothstep(0.55, 0.75, noise(P * 2.3).r) * 0.45);
  alb *= 1.0 - 0.45 * F.wet;
  let vis = sun_vis(P, vec3f(0.0, 1.0, 0.0), ign(v.pos.xy));
  sheen = mix(0.25, 1.0, F.wet);
  let rough = mix(0.55, 0.38, F.wet);
  return in_scene(shade(P, N, alb, rough, 0.45 * relief.b, alb * vec3f(1.3, 1.0, 0.6), v.ao, vis), 0.9);
}
#endif
