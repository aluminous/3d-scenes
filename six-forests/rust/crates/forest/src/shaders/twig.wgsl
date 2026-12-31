diagnostic(off, derivative_uniformity);
// Leaves of their own for the twigs close by. From a few metres away a spray gives itself away as a picture, so as the
// camera comes closer, single leaves grow out of it. Each bends, turns, and catches the light in its own way.
// With PLACE this is the compute shader that grows them, without it the one that draws them.

#ifdef PLACE
#include plant
#include cull

struct Twig {              // as in mesh.rs
  foot: vec3f, code: f32,
  along: vec3f, phase: f32,
  across: vec3f, wind: f32,
  normal: u32, tilt_across: u32, tilt_along: u32, lift: u32,
}
struct Near {              // a plant close by
  place: vec4f, look: vec4f,
  first: u32, count: u32,  // its twigs
  reach: f32,              // how near the camera has to be, in metres
}
struct Leaf {              // read back as vertex attributes
  place: vec4f,
  look: array<u32, 11>,
}
@group(2) @binding(0) var<storage, read> TWIGS: array<Twig>;
@group(2) @binding(1) var<uniform> NEAR: Near;
@group(2) @binding(2) var<storage, read_write> leaves: array<Leaf>;
@group(2) @binding(3) var<storage, read_write> draw: Draw;

// A picture of a single leaf: its middle in the atlas, the way from there to its right edge and to its tip, half its
// length in metres, and its width as a share of that
struct Single { layer: u32, middle: vec2f, to: vec2f, size: f32, wide: f32 }
fn cell(layer: u32, number: i32, size: f32, wide: f32) -> Single {
  let to = vec2f(0.12, select(0.12, -0.12, layer == MIXED)); // the sheet with the oak leaves shows them hanging
  return Single(layer, on_sheet(number), to, size, wide);
}
const FROM_MAPLES = array<i32, 6>(3, 4, 6, 10, 11, 15);
const FROM_BIRCHES = array<i32, 5>(0, 1, 2, 5, 12);
const FLOWERS = array<vec3f, 6>(  // middle and half the width
  vec3f(0.3970, 0.2891, 0.021), vec3f(0.5562, 0.4561, 0.022), vec3f(0.8398, 0.5791, 0.023),
  vec3f(0.6499, 0.7153, 0.025), vec3f(0.2109, 0.5732, 0.031), vec3f(0.2744, 0.6133, 0.031));
// spray: the picture that the leaf stands out of; r: chance
fn single(spray: i32, r: f32) -> Single {
  switch (spray) {
    case 2: { return cell(MAPLES, FROM_MAPLES[i32(r * 5.99)], 0.072, 1.0); }
    case 3: { return cell(SMALL, FROM_BIRCHES[i32(r * 4.99)], 0.042, 1.15); }
    case LEAF_BLOSSOM: {
      let flower = FLOWERS[i32(r * 5.99)];
      return Single(LEAF_BLOSSOM, flower.xy, flower.zz, 0.021, 1.0);
    }
    case LEAF_SHRUB, 18, 20: { return cell(SMALL, select(13, 12, r < 0.3), 0.048, 1.0); } // and beech, aspen
    case 17: { return cell(MIXED, i32(r * 7.99), 0.066, 1.0); } // oak
    case LEAF_WILLOW: { return cell(SMALL, FROM_BIRCHES[i32(r * 4.99)], 0.052, 0.55); }
    default: { return cell(SMALL, FROM_BIRCHES[i32(r * 4.99)], 0.032, 1.0); } // rowan, whose leaves are feathered
  }
}

// The phase as the corners of the spray have it, in 16 bits with the digits beyond cut off (see maths.rs): their tone
// follows from it, and that of the leaves has to be the same
fn as_stored(phase: f32) -> f32 { return bitcast<f32>(bitcast<u32>(phase) & 0xffffe000u); }

@compute @workgroup_size(64) fn cs_twigs(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= NEAR.count) { return; }
  let twig = TWIGS[NEAR.first + id.x];
  let plant = Plant(NEAR.place, NEAR.look);
  let turn = turned(plant.look.x);
  let size = plant.place.w;
  let own = plant.look.y;
  let middle = plant.place.xyz + turn * varied(twig.foot + twig.along * 0.5, plant.look) * size;
  let room = length(twig.along) * size;
  if (distance(middle, F.cam) > NEAR.reach + room || !ball_in_view(middle, room)) { return; }

  let lit = unpack4x8snorm(twig.normal);
  let normal = turn * normalize(lit.xyz);
  let ahead = turn * normalize(twig.along);
  let aside = turn * normalize(twig.across);
  var out = normalize(cross(twig.across, twig.along));
  out = select(out, -out, dot(out, lit.xyz) < 0.0);
  let wide = length(twig.across);
  let long = length(twig.along);
  let canopy = biome_b(plant.place.xz).b;
  let picture = dress(vec4f(twig.code), own).layer;
  let blossom = picture == LEAF_BLOSSOM;
  let number = select(20, 44, blossom);
  let whole_leaf = log2(f32(textureDimensions(t_leaf).x) / 32.0); // the smaller copy in which a texel is about as large
  for (var i = 0; i < number; i++) {
    let r = hash32(vec2f(twig.phase * 31.7 + f32(i) * 5.3, own * 83.0 + f32(i)));
    let r2 = hash32(r.xy * 517.0 + 3.0);
    let r3 = hash32(r.yz * 391.0 + 11.0);

    // A place on one of the four pieces of the spray, where there are leaves in its picture
    let at = vec2f(mix(0.05, 0.95, r.x), mix(0.05, 0.98, r.y));
    let far_side = step(vec2f(0.5), at);
    let piece = u32(far_side.x * 2.0 + far_side.y);
    let dat = vec4f(twig.code, twig.wind + 0.15 * at.y, as_stored(twig.phase + f32(piece) * 0.37), lit.w);
    if (textureSampleLevel(t_leaf, s_leaf, at, picture, whole_leaf).a < 0.3) { continue; }
    let off = at - 0.25 - 0.5 * far_side;
    let lift = unpack4x8snorm(twig.lift)[piece] * 0.25 * wide
      + unpack4x8snorm(twig.tilt_across)[piece] * 0.6 * off.x * wide
      + unpack4x8snorm(twig.tilt_along)[piece] * 0.6 * off.y * long;
    let grown = twig.foot + twig.along * at.y + twig.across * (at.x - 0.5) + out * lift;
    let foot = plant.place.xyz + swayed(dat, at, plant, turn * (varied(grown, plant.look) * size), normal);

    let d = distance(foot, F.cam);
    let open = smoothstep(0.0, 0.3, 1.0 - d / NEAR.reach - 0.35 * r2.x) * smoothstep(0.4, 1.2, d);
    let leaf = single(picture, r3.x);
    let half = leaf.size * (0.75 + 0.5 * r2.y) * open;
    if (half < 0.004 || !ball_in_view(foot, half * 2.0)) { continue; }

    // It leaves the twig to the side that it is on, rises out of the spray, and turns its face to the light
    let face = turn * out;
    let angle = (at.x - 0.5) * 2.4 + (r.z - 0.5) * 1.8;
    var tip = ahead * cos(angle) + aside * sin(angle) + face * (r2.z * 1.5 - 0.45);
    tip = normalize(tip - vec3f(0.0, 0.25, 0.0));
    var up = normal * 0.6 + vec3f(0.0, 0.6, 0.0) + (r3 - 0.5) * 1.3;
    up = normalize(up - tip * dot(up, tip));
    let flap = sin(F.time * (6.0 + 5.0 * r.x) + r.y * 40.0) * 0.6 * F.wind.z * gust(foot.xz);
    up = up * cos(flap) + cross(tip, up) * sin(flap);

    let look = tinted(dress(dat, own), dat.z, own);
    var tint = mix(look.a, look.b, saturate(0.35 + (fract(own * 2.999) - 0.5) * 0.7 + (r3.y - 0.5) * 0.5));
    if (blossom) {
      tint *= mix(0.8, 1.15, r3.z);
    } else { // as bright as the leaves in the spray, whatever its own picture is like
      let photo = textureSampleLevel(t_leaf, s_leaf, leaf.middle, leaf.layer, whole_leaf);
      tint *= mix(0.62, 1.3, r3.z) / max(luminance(pow(photo.rgb, vec3f(2.2))), 0.02);
      tint *= mix(vec3f(0.9, 1.0, 1.0), vec3f(1.12, 0.98, 0.9), r.z);
    }
    // Those on the far side of the spray are deeper inside the crown
    let shade = mix(1.0 - 0.55 * canopy, 1.0, saturate((foot.y - plant.place.y) / 16.0)) * mix(0.45, 1.0, r2.z);

    let start = foot - tip * select(0.0, half, blossom); // flowers sit on the twig by their middle

    let place = atomicAdd(&draw.instances, 1u);
    if (place >= arrayLength(&leaves)) { return; }
    leaves[place] = Leaf(vec4f(start, half), array<u32, 11>(
      pack2x16snorm(tip.xy), pack2x16snorm(vec2f(tip.z, 0.15 + 0.5 * r2.x)),
      pack2x16snorm(up.xy), pack2x16snorm(vec2f(up.z, 0.1 + 0.5 * r2.y)),
      pack2x16snorm(leaf.middle), pack2x16snorm(leaf.to),
      pack2x16float(tint.rg), pack2x16float(vec2f(tint.b, 0.0)),
      pack2x16unorm(vec2f(lit.w, shade)), pack2x16unorm(vec2f(leaf.wide * 0.5, lying_snow(plant.look))),
      leaf.layer));
  }
}
// There may have been more than there is room for
@compute @workgroup_size(1) fn cs_trim() { atomicMin(&draw.instances, arrayLength(&leaves)); }

#else
#include plants
#include bump

struct Leaf {
  @location(3) place: vec4f,    // the foot of its stem, half its length
  @location(4) tip: vec4f,      // the way to its tip, and how far that bends down
  @location(5) up: vec4f,       // the way it faces, and how far its halves are folded up
  @location(6) picture: vec4f,  // middle in the atlas, and from there to its right edge and its tip
  @location(7) tint: vec4f,
  @location(8) at: vec4f,       // open sky, how much of it the canopy lets through, half its width, lying snow
  @location(9) layer: u32,
}
struct Twig {
  @builtin(position) @invariant pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) uv: vec2f,
  @location(3) @interpolate(flat) tint: vec3f,
  @location(4) @interpolate(flat) at: vec3f,
  @location(5) @interpolate(flat) layer: i32,
}
@vertex fn vs_twig(@location(0) at: vec3f, leaf: Leaf) -> Twig {
  let q = at.xz;
  let aside = cross(leaf.tip.xyz, leaf.up.xyz);
  let t = q.y * 0.5 + 0.5;
  let wide = leaf.at.z * 2.0;
  let bent = leaf.up.xyz * (abs(q.x) * wide * leaf.up.w - t * t * leaf.tip.w * 2.0);
  var out: Twig;
  out.P = leaf.place.xyz + (leaf.tip.xyz * t * 2.0 + aside * q.x * wide + bent) * leaf.place.w;
  out.pos = F.view_proj * vec4f(out.P, 1.0);
  out.N = normalize(leaf.up.xyz + leaf.tip.xyz * (2.0 * t * leaf.tip.w) - aside * (q.x * leaf.up.w));
  out.uv = leaf.picture.xy + q * leaf.picture.zw;
  out.tint = leaf.tint.rgb;
  out.at = vec3f(leaf.at.xy, leaf.at.w);
  out.layer = i32(leaf.layer);
  return out;
}

@fragment fn fs_twig_shape(v: Twig) -> @location(0) vec4f {
  let cover = single_leaf(v.uv, v.layer);
  if (cover < 0.08) { discard; }
  return vec4f(cover);
}

@fragment fn fs_twig(v: Twig) -> @location(0) vec4f {
  let P = v.P;
  let ux = dpdx(v.uv) * F.sharp;
  let uy = dpdy(v.uv) * F.sharp;
  let t = textureSampleBias(t_leaf, s_leaf, v.uv, v.layer, F.bias);
  let relief = textureSampleBias(t_leaf_n, s_leaf, v.uv, v.layer, F.bias);
  let V = normalize(F.cam - P);
  let N0 = normalize(v.N);
  let from_below = dot(N0, V) < 0.0;
  var N = bump(N0, dpdx(P) * F.sharp, dpdy(P) * F.sharp, ux, uy, (relief.rg * 2.0 - 1.0) * 1.2);
  N = normalize(mix(N0, N, exp(-leaf_lod(ux, uy) * 0.2)));
  if (dot(N, V) < 0.0) { N = normalize(N - 1.4 * dot(N, V) * V); }

  let blossom = v.layer == LEAF_BLOSSOM;
  var alb = v.tint * luminance(pow(t.rgb, vec3f(2.2)));
  if (blossom) {
    alb = mix(v.tint * vec3f(1.12, 1.02, 1.22) * (0.42 + 1.05 * t.r), vec3f(0.5, 0.12, 0.16), 0.5 * step(0.2, t.g));
  }
  if (from_below && !blossom) { alb = mix(alb, alb * 0.75 + luminance(alb) * 0.35, 0.6); }
  alb *= 1.0 - 0.23 * F.wet;
  var trans = 0.9 * mix(0.35, 1.12, relief.b);
  let snow = snow_leaf(P, N0, abs(N0.y), max(F.snow, smoothstep(0.3, 0.95, v.at.z) * 0.6), 0.0);
  alb = mix(alb, SNOW, snow);
  trans *= 1.0 - 0.7 * snow;
  N = normalize(mix(N, vec3f(0.0, 1.0, 0.0), snow * 0.7));
  let through = pow(alb, vec3f(0.8)) * select(vec3f(1.05, 1.1, 0.55), vec3f(1.05, 0.84, 0.9), blossom);
  let vis = sun_vis(P, F.l, ign(v.pos.xy)) * mix(0.3, 1.0, smoothstep(0.08, 0.55, v.at.x));
  sheen = mix(0.5, 1.0, F.wet);
  let ao = with_bounces(v.at.x * v.at.y, alb);
  return in_scene(shade(P, N, alb, mix(0.52, 0.4, F.wet), trans, through, ao, vis), 0.8);
}
#endif
