// Distant trees: flat pictures that face the viewer, each kind photographed from eight sides (`bake` in flora.wgsl).
// With CULL this is the compute shader that picks the trees far enough away and in view, without it the one that draws
// them.
struct Kind {
  cell: vec4f,  // corner and size of the first of its eight pictures in the atlas; the others follow to the right
  size: vec4f,  // half its width, its height, its row in the palette, and how much its boughs shade each other
}

#ifdef CULL
#include common
#include tree
#include cull
struct Tree { place: vec4f, look: vec4f }  // as in plant.wgsl
@group(1) @binding(0) var<storage, read> TREES: array<Tree>;
@group(1) @binding(1) var<storage, read> KINDS: array<Kind>;
@group(1) @binding(2) var<uniform> FADE: vec4f;  // distances between which trees turn into pictures
@group(1) @binding(3) var<storage, read_write> seen: array<Tree>;
@group(1) @binding(4) var<storage, read_write> draw: Draw;

@compute @workgroup_size(64) fn cs_cull(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&TREES)) { return; }
  let tree = TREES[id.x];
  if (distance(tree.place.xyz, F.cam) <= FADE.x) { return; }
  // Room for the picture however it is tilted, leans, sways, and is brought forward
  let size = KINDS[u32(tree.look.w + 0.5)].size.xy * tree.place.w * vec2f(1.0, stretch(tree.look.y));
  let middle = tree.place.xyz + vec3f(0.0, size.y * 0.5, 0.0);
  let shift = 0.3 + lean(tree.look) + 0.012 * sway_strength();
  let r = length(vec2f(size.x, size.y * 0.5)) + size.x * 0.4 + size.y * shift;
  if (ball_in_view(middle, r)) { seen[atomicAdd(&draw.instances, 1u)] = tree; }
}

#else
#include plants
#include tree
@group(2) @binding(0) var s_tree: sampler;
@group(2) @binding(1) var t_tree: texture_2d<f32>;
@group(2) @binding(2) var t_tree_n: texture_2d<f32>;
@group(2) @binding(3) var<storage, read> KINDS: array<Kind>;
@group(2) @binding(4) var<uniform> FADE: vec4f;

struct Impostor {
  @builtin(position) @invariant pos: vec4f,
  @location(0) P: vec3f,
  @location(1) uv: vec2f,
  @location(2) @interpolate(flat) a: vec3f,         // two of its three leaf colours
  @location(3) @interpolate(flat) b: vec3f,
  @location(4) @interpolate(flat) cell: vec4f,
  @location(5) @interpolate(flat) own: vec4f,       // turn, random number, lying snow, how its boughs shade each other
  @location(6) @interpolate(flat) view: vec4f,      // which of the eight sides, how much from above, fade, ground level
}

@vertex fn vs_impostor(
  @builtin(vertex_index) corner: u32, @location(4) place: vec4f, @location(5) look: vec4f,
) -> Impostor {
  let at = vec2f(select(-1.0, 1.0, corner == 1u || corner == 2u), f32(corner >> 1u)); // across, up
  let kind = KINDS[u32(look.w + 0.5)];
  let size = kind.size.xy * place.w * vec2f(1.0, stretch(look.y));
  let to = F.cam - place.xyz;
  let d = length(to);
  // Upright, but leaning back when seen from above
  let f = normalize(to.xz + 1e-4);
  let side = vec3f(f.y, 0.0, -f.x);
  let tilt = clamp(to.y / d, 0.0, 0.8);
  let up = normalize(vec3f(-f.x * tilt * 0.75, 1.0, -f.y * tilt * 0.75));
  var P = place.xyz + side * at.x * size.x + up * (at.y * size.y - 0.4 * place.w);
  let shift = vec2f(cos(look.x), -sin(look.x)) * lean(look) * at.y * size.y
    + F.wind.xy * gust(place.xz) * sway_strength() * at.y * at.y * size.y * 0.012;
  P += vec3f(shift.x, 0.0, shift.y) + to / d * size.x * 0.4;
  let row = i32(kind.size.z + 0.5) * 3;
  let i = i32(look.y * 2.999);
  let around = atan2(f.y, f.x) + look.x;
  var out: Impostor;
  out.pos = F.view_proj * vec4f(P, 1.0);
  out.P = P;
  out.uv = vec2f(at.x * 0.5 + 0.5, at.y);
  out.a = PAL.leaf[row + i].rgb;
  out.b = PAL.leaf[row + (i + 1) % 3].rgb;
  out.cell = kind.cell;
  out.own = vec4f(look.xy, lying_snow(look), kind.size.w);
  out.view = vec4f(wrap(around / (2.0 * PI) * 8.0, 8.0), tilt, smoothstep(FADE.x, FADE.y, d), height_at(place.xz));
  return out;
}

// A place in the atlas, and how it changes across the picture on the screen
struct Spot { uv: vec2f, x: vec2f, y: vec2f }
// The nearest of the eight sides, with a dithered change-over
fn spot(v: Impostor) -> Spot {
  let pixel = floor(v.pos.xy) + 0.5;
  var side = floor(v.view.x);
  if (ign(pixel.yx + 7.0) < smoothstep(0.4, 0.6, v.view.x - side)) { side = wrap(side + 1.0, 8.0); }
  let uv = v.cell.xy + (clamp(v.uv, vec2f(0.01), vec2f(0.99)) + vec2f(side, 0.0)) * v.cell.zw;
  return Spot(uv, dpdx(v.uv) * v.cell.zw * F.sharp, dpdy(v.uv) * v.cell.zw * F.sharp);
}
@fragment fn fs_impostor_shape(v: Impostor) -> @location(0) vec4f {
  let at = spot(v);
  let dither = ign(v.pos.xy);
  let alpha = textureSampleGrad(t_tree, s_tree, at.uv, at.x, at.y).a;
  let cover = saturate(alpha * 1.18 + (fract(dither * 7.0 + v.own.y * 5.0) - 0.5) * 0.25);
  if (dither >= v.view.z || cover < 0.08) { discard; }
  return vec4f(cover);
}

@fragment fn fs_impostor(v: Impostor) -> @location(0) vec4f {
  let at = spot(v);
  let t = textureSampleGrad(t_tree, s_tree, at.uv, at.x, at.y);
  let own = v.own.y;
  let P = v.P;
  let part = max(t.a, 0.04);
  let color = t.rgb / part;
  let nt = textureSampleGrad(t_tree_n, s_tree, at.uv, at.x, at.y) / part;
  let n = nt.xyz * 2.0 - 1.0;
  let c = cos(v.own.x);
  let s = sin(v.own.x);
  var N = normalize(vec3f(c * n.x + s * n.z, n.y + 0.12, c * n.z - s * n.x));
  // Bark keeps the colour of its picture; leaves get this tree's own
  let leaf = smoothstep(0.12, 0.32, nt.a);
  let top = (nt.a - 0.7) / 0.3;
  let blend = saturate(0.35 + (fract(own * 2.999) - 0.5) * 0.7 + (noise(P * 0.12).g - 0.5) * 0.6);
  var alb = color * color * (0.82 + 0.36 * fract(own * 7.0));
  alb = mix(alb, alb * 4.0 * mix(v.a, v.b, blend), leaf);
  let snow = snow_leaf(P, N, mix(0.3, top, leaf) + v.view.y * 0.7, max(F.snow, v.own.z * 0.60), 1.0)
    * mix(0.6, 0.9, leaf);
  alb = mix(alb, SNOW, snow) * (1.0 - 0.2 * F.wet);
  // No shadow map reaches this far: the crown shades itself by the way each part faces, and more towards the ground
  let above = P.y - v.view.w;
  let shade_of_boughs = v.own.w;
  let vis = cloud_shadow(P) * terrain_shadow(P) * mix(0.45, 1.0, saturate(above / 12.0))
    * mix(1.0, crown_sun(N) * 0.88 * shade_of_boughs, leaf);
  // Snow lies on top of the boughs, open to the sky
  let lit = with_bounces(mix(1.0, 0.64 * shade_of_boughs, leaf), alb);
  let ao = mix(mix(0.35, 0.6, snow), 1.0, saturate(above / 11.0)) * mix(lit, sqrt(lit), snow);
  N = normalize(mix(N, vec3f(0.0, 1.0, 0.0), snow * 0.7));
  sheen = 1.0 - 0.62 * leaf;
  return vec4f(shade(P, N, alb, 0.9, leaf * 0.8, alb * vec3f(1.1, 1.1, 0.6), ao, vis), 1.0);
}
#endif
