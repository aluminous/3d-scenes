diagnostic(off, derivative_uniformity);
// Ferns, whose fronds leave one root steeply and arch over, in patches where it is shady and damp; and bilberries,
// knee-high thickets of upright twigs.
// With PLACE this is the compute shader that finds out where they grow, without it the one that draws them.
override BERRY: bool; // whether these are bilberries
override NEAR: bool;  // whether these are the finer ones for close by. Both kinds try the same seeds, so that a plant
const CLOSE = 14.0;   // stays the same as it changes from one to the other, at this distance in metres

#ifdef PLACE
#include scatter

@compute @workgroup_size(64) fn cs_place(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&things)) { return; }
  let seed = SEEDS[id.x];
  let b = home(seed.xy);
  if ((distance(b, F.cam.xz) < CLOSE) != NEAR || out_of_view(b)) { return; }
  let s = spot(b);
  let r = hash32(seed.xy * 617.0);

  var density: f32;
  var size: f32;
  var color: vec3f;
  var deepest: f32; // snow that still lets something of them show
  if (BERRY) {
    let thicket = heath(b, s.A, s.trail);
    density = thicket * 1.3;
    size = (0.32 + 0.20 * seed.w) * mix(0.7, 1.0, thicket);
    // In autumn some thickets turn red, more of them among the maples
    let red = smoothstep(0.48, 0.60, noise(vec3f(b * 0.07, 0.75)).r * 0.7 + r.y * 0.3) * saturate(s.A.g + s.A.b * 0.7);
    color = mix(vec3f(0.042, 0.095, 0.020), vec3f(0.085, 0.150, 0.028), r.z);
    color = mix(color, mix(vec3f(0.26, 0.035, 0.018), vec3f(0.27, 0.11, 0.022), r.z), red * 0.85);
    deepest = 0.3 + 0.9 * r.y;
  } else {
    let patches = smoothstep(0.38, 0.55, noise(vec3f(b * 0.045, 0.35)).r);
    density = (s.A.r * 1.1 + s.B.r * 0.45 + s.A.g * 0.22 + s.A.b * 0.16) * mix(0.25, 1.6, patches);
    density *= saturate(s.B.b * 1.5 + 0.15) * (1.0 - smoothstep(0.30, 0.62, s.trail));
    size = (0.55 + 0.5 * seed.w) * mix(0.8, 1.15, patches);
    color = mix(vec3f(0.055, 0.130, 0.023), vec3f(0.095, 0.172, 0.028), r.z);
    color = mix(color, vec3f(0.23, 0.16, 0.035), s.A.g * r.x * 0.7); // they turn yellow along with the maples
    deepest = 0.35 + 0.3 * r.y;
  }
  density *= smoothstep(0.35, 0.9, s.y) * smoothstep(0.62, 0.80, s.up.y);
  if (s.rim < 0.02 || density < seed.z || deepest < s.snow) { return; }

  size *= s.rim;
  let angle = r.x * 6.283;
  add(Thing(vec4f(b.x, s.y - 0.02, b.y, size), array<u32, 8>(
    pack2x16snorm(s.up.xz),
    pack2x16snorm(vec2f(cos(angle), sin(angle))),
    pack2x16float(color.rg),
    pack2x16float(vec2f(color.b, mix(1.0, 0.5, saturate(s.B.b * 0.8)))),
    pack2x16unorm(r.xy),
    pack2x16unorm(vec2f(r.z, s.snow)),
    pack2x16unorm(vec2f(gust(b), 0.0)),
    0u)));
}

#else
#include plants
#include bump
#include lying

// Pictures in the leaf atlas. One shows five fronds, the other three twigs: their left and right edge, foot and tip
const FRONDS = array<vec4f, 5>(
  vec4f(0.089, 0.233, 0.053, 0.889), vec4f(0.313, 0.454, 0.238, 0.976), vec4f(0.714, 0.836, 0.105, 0.891),
  vec4f(0.543, 0.657, 0.501, 0.973), vec4f(0.513, 0.627, 0.036, 0.489));
const SHOOTS = array<vec4f, 3>(
  vec4f(0.165, 0.352, 0.0, 0.955), vec4f(0.378, 0.575, 0.0, 1.0), vec4f(0.590, 0.850, 0.0, 0.935));
fn sheet() -> i32 { return select(LEAF_FERN, LEAF_WILLOW, BERRY); }

struct Tuft {
  @location(3) root: vec4f,   // its foot, how long its fronds are
  @location(4) lie: vec4f,    // slope of the ground, cosine and sine of its turn
  @location(5) color: vec4f,  // and how much light the canopy lets through
  @location(6) own: vec4f,    // three random numbers, snow
  @location(7) wind: vec2f,   // how hard it blows here
}
struct Frond {
  @builtin(position) @invariant pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) uv: vec2f,
  @location(3) color: vec3f,
  @location(4) at: vec3f,  // occlusion, light from the canopy, snow
}
@vertex fn vs_fern(@location(0) at: vec3f, tuft: Tuft) -> Frond {
  let t = at.y;
  let age = at.z / 11.0;  // 0 for the frond that came up last
  let r = hash32(vec2f(at.z + tuft.own.x * 71.0, tuft.own.y * 53.0));
  let r2 = fract(r * 37.0);
  let withered = !BERRY && age > 0.75 + 0.35 * tuft.own.z;

  // An arch that bends over evenly. The younger a frond, the steeper it rises; twigs all stand up
  var picture = FRONDS[u32(r.x * 4.99)];
  var rise = select(mix(1.40, 0.65, age) + (r.y - 0.5) * 0.3, 0.35, withered);
  var bend = mix(0.9, 1.6, r.z);
  if (BERRY) {
    picture = SHOOTS[u32(r.x * 2.99)];
    rise = 1.45 - 0.5 * r.y;
    bend = 0.1 + 0.4 * r.z;
  }
  let angle = rise - bend * t;
  let long = tuft.root.w * mix(0.7, 1.0, r2.x) * mix(0.75, 1.0, age);
  let out = (sin(rise) - sin(angle)) / bend * long;
  let up = (cos(angle) - cos(rise)) / bend * long;
  let half = long * select(0.6, 0.8, BERRY) * (picture.y - picture.x) / (picture.w - picture.z);

  let turn = at.z * 2.4 + r2.y * 0.9;
  let way = rotated(vec2f(cos(turn), sin(turn)), tuft.lie.zw);
  let side = vec3f(-way.y, (r2.z - 0.5) * 0.7, way.x);
  let top = vec3f(-sin(angle) * way.x, cos(angle), -sin(angle) * way.y);
  let nod = sin(F.time * (1.6 + r.y) + r.x * 20.0) * 0.06 + tuft.wind.x * 0.25;
  var p = vec3f(way.x * out, up, way.y * out) + side * at.x * half + top * abs(at.x) * half * 0.3;
  if (BERRY) { p += vec3f(way.x, 0.0, way.y) * age * tuft.root.w; } // a thicket has more than one root
  p += vec3f(F.wind.x, -0.3, F.wind.y) * F.wind.z * nod * t * t * long;
  p.y -= dot(tuft.lie.xy, p.xz) / sqrt(1.0 - dot(tuft.lie.xy, tuft.lie.xy)); // uphill the ground is higher

  var frond: Frond;
  frond.P = tuft.root.xyz + p;
  frond.pos = F.view_proj * vec4f(frond.P, 1.0);
  frond.N = normalize(top - side * at.x * 0.3 + vec3f(0.0, select(0.0, 0.8, BERRY), 0.0));
  frond.uv = vec2f(mix(picture.x, picture.y, at.x * 0.5 + 0.5), mix(picture.z, picture.w, t));
  frond.color = select(tuft.color.rgb * (0.75 + 0.5 * r2.z), vec3f(0.17, 0.095, 0.04), withered);
  frond.at = vec3f(mix(0.3, 1.0, smoothstep(0.0, 0.7, t)) * mix(1.0, 0.65, age), tuft.color.a, tuft.own.w);
  return frond;
}

@fragment fn fs_fern_shape(v: Frond) -> @location(0) vec4f {
  let lod = leaf_lod(dpdx(v.uv) * F.sharp, dpdy(v.uv) * F.sharp);
  let alpha = textureSampleBias(t_leaf, s_leaf, v.uv, sheet(), F.bias - 0.7).a;
  let cover = spray_cover(alpha, fwidth(alpha), 1.35, lod);
  // right in front of the lens they give way
  if (cover < 0.06 || ign(v.pos.xy) >= smoothstep(0.3, 1.2, distance(v.P, F.cam))) { discard; }
  return vec4f(cover);
}
@fragment fn fs_fern(v: Frond) -> @location(0) vec4f {
  let P = v.P;
  let ux = dpdx(v.uv) * F.sharp;
  let uy = dpdy(v.uv) * F.sharp;
  let detail = textureSampleBias(t_leaf_n, s_leaf, v.uv, sheet(), F.bias);
  let c = pow(textureSampleBias(t_leaf, s_leaf, v.uv, sheet(), F.bias - 0.7).rgb, vec3f(2.2)) * 2.5;
  let gap = smoothstep(0.10, 0.55, saturate(dot(c, vec3f(0.3, 0.59, 0.11)) * 0.62));
  let V = normalize(F.cam - P);
  let N0 = normalize(v.N);
  let bumpy = bump(N0, dpdx(P) * F.sharp, dpdy(P) * F.sharp, ux, uy, (detail.rg * 2.0 - 1.0) * 1.1);
  var N = normalize(mix(N0, bumpy, exp(-leaf_lod(ux, uy) * 0.22)));
  if (dot(N, V) < 0.0) { N = normalize(N - 1.4 * dot(N, V) * V); }
  let snow = smoothstep(0.03, 0.5, v.at.z) * smoothstep(0.3, 0.8, abs(N0.y));
  let alb = mix(c * v.color * (1.0 - 0.23 * F.wet), SNOW, snow);
  let through = pow(alb, vec3f(0.8)) * vec3f(1.05, 1.1, 0.55);
  let trans = 0.9 * mix(0.35, 1.12, detail.b) * mix(0.6, 1.0, gap) * (1.0 - snow);
  let vis = sun_vis(P, F.l, ign(v.pos.xy)) * mix(0.3, 1.0, smoothstep(0.2, 0.7, v.at.x));
  sheen = mix(0.38, 1.0, F.wet);
  let ao = v.at.x * v.at.y * mix(0.45, 1.0, gap);
  return in_scene(shade(P, N, alb, mix(0.7, 0.5, F.wet), trans, through, ao, vis), 0.6);
}
#endif
