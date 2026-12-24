diagnostic(off, derivative_uniformity);
// Twigs, stones, mushrooms, cones, and clover.
// With PLACE this is the compute shader that finds out where they lie, without it the one that draws them.
override KIND: u32;
const TWIG = 0u;
const STONE = 1u;
const MUSHROOM = 2u;
const CONE = 3u;
const CLOVER = 4u;

#ifdef PLACE
#include scatter

struct Look {
  density: f32, size: f32,
  a: vec3f, b: vec3f,  // two colours; the mesh says which part has which
}
fn describe(s: Spot, r: vec3f) -> Look {
  let patches = noise(vec3f(s.b * 0.07 + 0.2, 0.45)).r;
  let canopy = s.B.b;
  switch (KIND) {
    case TWIG: {
      let c = mix(vec3f(0.10, 0.07, 0.05), vec3f(0.24, 0.19, 0.14), r.z);
      let density = (0.12 + canopy * 1.1) * (1.0 - smoothstep(0.7, 0.95, s.trail));
      return Look(density, 0.12 + 0.42 * r.x * r.x, c, vec3f(0.1));
    }
    case STONE: { // in patches, and along the shore
      let shore = 1.0 - smoothstep(0.4, 1.8, abs(s.y - 0.6));
      let density = (0.10 + smoothstep(0.52, 0.66, patches) * 0.8 + shore * 0.6) * (1.0 - s.B.r * 0.8);
      let c = mix(vec3f(0.55, 0.5, 0.44), vec3f(1.1, 1.05, 0.95), r.z);
      return Look(density, 0.012 + 0.075 * pow(r.x, 4.0) + 0.012 * r.y, c, vec3f(0.1));
    }
    case MUSHROOM: { // in small troops, all of one sort
      let troop = smoothstep(0.56, 0.66, patches) * smoothstep(0.5, 0.62, noise(vec3f(s.b * 0.31, 0.15)).r);
      let density = troop * (s.A.r + s.A.g + s.A.b * 0.6 + s.B.r * 0.5) * saturate(canopy * 1.6 + 0.2)
        * (1.0 - smoothstep(0.5, 0.8, s.trail));
      let sort = hash12(floor(s.b * 0.22));
      var cap = vec3f(0.55, 0.42, 0.24);
      if (sort < 0.7) { cap = vec3f(0.36, 0.19, 0.075); }
      if (sort < 0.35) { cap = vec3f(0.48, 0.05, 0.025); }
      return Look(density, 0.045 + 0.075 * r.x, vec3f(0.50, 0.44, 0.34), cap);
    }
    case CONE: {
      let density = (s.A.r * 0.7 + s.A.a * 0.9) * saturate(canopy * 1.4);
      return Look(density, 0.035 + 0.03 * r.x, vec3f(0.055, 0.03, 0.018), vec3f(0.26, 0.14, 0.07));
    }
    default: {
      let density = smoothstep(0.44, 0.58, patches) * (1.0 - smoothstep(0.45, 0.75, s.trail))
        * (s.A.r * 1.15 + s.A.b * 0.6 + s.B.r * 0.35 + s.A.g * 0.25 + s.B.g * 0.3);
      let c = mix(vec3f(0.045, 0.085, 0.018), vec3f(0.075, 0.125, 0.028), r.z);
      return Look(density, 0.045 + 0.055 * r.x, c, c * 1.45);
    }
  }
}

@compute @workgroup_size(64) fn cs_place(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&things)) { return; }
  let seed = SEEDS[id.x];
  let b = home(seed.xy);
  if (out_of_view(b)) { return; }
  let s = spot(b);
  if (s.rim < 0.02 || select(0.35, 0.8, KIND <= STONE) < s.snow) { return; }
  let r = hash32(seed.xy * 733.0);
  let look = describe(s, r);
  if (look.density * smoothstep(0.4, 0.8, s.y) * smoothstep(0.6, 0.82, s.up.y) < seed.z) { return; }

  let upright = KIND == MUSHROOM || KIND == CLOVER;
  let angle = hash32(seed.yx * 419.0 + 7.0).x * 6.283;
  var sway = 0.0;
  if (KIND == CLOVER) { sway = F.wind.z * (gust(b) * 0.35 + 0.06 * sin(F.time * 3.0 + r.x * 20.0)); }
  let y = select(s.y, s.y - 0.004, upright);
  add(Thing(vec4f(b.x, y, b.y, look.size * mix(0.3, 1.0, s.rim)), array<u32, 8>(
    pack2x16snorm(select(s.up.xz, vec2f(0.0), upright)),
    pack2x16snorm(vec2f(cos(angle), sin(angle))),
    pack2x16float(look.a.rg),
    pack2x16float(vec2f(look.a.b, sway)),
    pack2x16float(look.b.rg),
    pack2x16float(vec2f(look.b.b, mix(1.0, 0.5, saturate(s.B.b * 0.8)))),
    pack2x16unorm(r.xy),
    pack2x16unorm(vec2f(r.z, 0.0)))));
}

#else
#include plants
#include lying

struct Piece {
  @location(3) place: vec4f,  // its foot, its size
  @location(4) lie: vec4f,    // slope of the ground, cosine and sine of its turn
  @location(5) a: vec4f,      // first colour, how far the wind bends it
  @location(6) b: vec4f,      // second colour, how much light the canopy lets through
  @location(7) r: vec4f,      // three random numbers
}
struct Debris {
  @builtin(position) pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) color: vec3f,
  @location(3) grain: vec3f,  // a place in its own block of noise
  @location(4) at: vec2f,     // which colour, occlusion
}
struct Corner {
  @location(0) position: vec3f,
  @location(1) normal: vec3f,
  @location(2) part: f32,     // 0 where it has its first colour, 1 where it has the second
}
@vertex fn vs_debris(v: Corner, piece: Piece) -> Debris {
  let r = piece.r.xyz;
  var q = v.position;
  var n = v.normal;
  var foot_shade = 1.8;
  switch (KIND) {
    case TWIG: {
      q.y *= 0.8 + 0.5 * r.y;
      foot_shade = 14.0;
    }
    case MUSHROOM: { q.x += q.y * q.y * (r.z - 0.5) * 0.35; }
    case CONE: { // on its side
      q = vec3f(q.y - 0.5, q.x + 0.3, q.z);
      n = vec3f(n.y, n.x, n.z);
    }
    case CLOVER: {
      q.y *= 0.8 + 0.6 * r.y;
      q += vec3f(F.wind.x, 0.0, F.wind.y) * q.y * piece.a.w;
      foot_shade = 1.1;
    }
    default: {}
  }
  let turned = rotated(q.xz, piece.lie.zw);
  let n2 = rotated(n.xz, piece.lie.zw);
  let ground = ground_axes(piece.lie.xy);
  var out: Debris;
  out.P = piece.place.xyz + ground * vec3f(turned.x, q.y, turned.y) * piece.place.w;
  out.N = normalize(ground * vec3f(n2.x, n.y, n2.y));
  out.pos = F.view_proj * vec4f(out.P, 1.0);
  out.color = mix(piece.a.rgb, piece.b.rgb, v.part);
  out.grain = v.position * select(3.0, 1.3, KIND == STONE) + r * 9.0;
  out.at = vec2f(v.part, piece.b.w * mix(0.35, 1.0, saturate(q.y * foot_shade + 0.15)));
  return out;
}

@fragment fn fs_debris(v: Debris) -> @location(0) vec4f {
  let P = v.P;
  let V = normalize(F.cam - P);
  var N = normalize(v.N);
  let grain = noise(v.grain * 0.7).r;
  var alb = v.color * (0.55 + 0.9 * grain);
  var rough = 0.85;
  var trans = 0.0;
  switch (KIND) {
    case STONE: {
      let a = textureSampleBias(t_bark, s_mat, v.grain.xz * 0.35 + v.grain.y * 0.3, 8, F.bias);
      let b = textureSampleBias(t_bark, s_mat, v.grain.xy * 0.3, 4, F.bias);
      alb = v.color * pow(mix(a, b, 0.5).rgb, vec3f(2.2)) * 1.15;
      let pits = vec3f(grain, noise(v.grain * 0.7 + 0.3).r, noise(v.grain * 0.7 + 0.6).r) - 0.5;
      N = normalize(N + pits * 0.9);
    }
    case MUSHROOM: {
      if (dot(N, V) < 0.0) { N = -N; }
      rough = mix(0.8, 0.35, v.at.x);
      trans = 0.15;
      if (v.at.x >= 0.8 && v.color.g <= 0.1) { // white flecks on red caps
        alb = mix(alb, vec3f(0.7, 0.66, 0.55), smoothstep(0.60, 0.66, noise(v.grain * 1.9).g) * 0.9);
      }
    }
    case CLOVER: {
      if (dot(N, V) < 0.0) { N = normalize(N - 1.4 * dot(N, V) * V); }
      rough = 0.5;
      trans = 0.85;
    }
    default: {}
  }
  alb *= 1.0 - 0.45 * F.wet;
  let vis = sun_vis(P, N, ign(v.pos.xy));
  return in_scene(shade(P, N, alb, mix(rough, 0.3, F.wet * 0.7), trans, alb * vec3f(1.2, 1.3, 0.5), v.at.y, vis), 1.0);
}
#endif
