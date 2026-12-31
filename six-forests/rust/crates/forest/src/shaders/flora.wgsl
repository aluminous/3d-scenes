diagnostic(off, derivative_uniformity);
// Everything the world generator put down one by one: trees, bushes, ferns, stones, boards.
// The scene is drawn in two steps: first where everything is (`shape`), then the light on what is in front (`flora`).
// `shadow` draws the sun's view of it, and `bake` the pictures that stand in for distant trees.
//
// The check above can be off because `layer` is the same for a whole triangle: neighbouring pixels always take the
// same branch, so their derivatives and texture samples stay in step.
#include plant
#include bump
#include relief

@group(2) @binding(0) var<uniform> FADE: vec4f;  // distances: starts to appear, is all there, starts to go, is gone

struct Vertex {
  @location(0) position: vec3f,
  @location(1) normal: vec3f,
  @location(2) uv: vec2f,
  // Picture and colours, see `dress`; how far the wind moves it (negative on roots); phase; occlusion, or how far up
  // the bark's two tints it lies
  @location(3) dat: vec4f,
}

// ---------------------------------------------------------------- vertices

// Roots lie on the slope, and the trunk of a tree reaches down to it on the low side
fn rooted(v: Vertex, plant: Plant, p: vec3f) -> vec3f {
  if (v.dat.x > -0.5) { return p; }
  if (v.dat.y < 0.0) { return vec3f(p.x, p.y - (plant.place.y - height_at(p.xz)) * -v.dat.y, p.z); }
  if (v.position.y < -0.05 && plant.look.w < TREES - 0.5) {
    return vec3f(p.x, min(p.y, height_at(p.xz) - 0.25), p.z);
  }
  return p;
}
struct Standing { P: vec3f, N: vec3f }
fn stand(v: Vertex, plant: Plant) -> Standing {
  let turn = turned(plant.look.x);
  let N = turn * v.normal;
  let p = swayed(v.dat, v.uv, plant, turn * (varied(v.position, plant.look) * plant.place.w), N);
  return Standing(rooted(v, plant, p + plant.place.xyz), N);
}

// How a plant comes and goes with distance: it shows where the dither lies between these two, below x and not below y
fn shown(plant: Plant) -> vec2f {
  let d = distance(plant.place.xyz, F.cam);
  var fade = vec2f(1.0, 0.0);
  if (FADE.y > 0.0) { fade.x = smoothstep(FADE.x, FADE.y, d); }
  if (FADE.w > 0.0) { fade.y = smoothstep(FADE.z, FADE.w, d); }
  return fade;
}
const NOWHERE = vec4f(2.0, 2.0, 2.0, 0.0);
fn on_screen(P: vec3f, fade: vec2f) -> vec4f {
  if (fade.x <= 0.0 || fade.y >= 1.0) { return NOWHERE; }
  return F.view_proj * vec4f(P, 1.0);
}

struct Shape {
  @builtin(position) @invariant pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) P: vec3f,
  @location(2) @interpolate(flat) fade: vec2f,
  @location(3) @interpolate(flat) layer: i32,
}
@vertex fn vs_shape(v: Vertex, plant: Plant) -> Shape {
  let P = stand(v, plant).P;
  let fade = shown(plant);
  return Shape(on_screen(P, fade), v.uv, P, fade, dress(v.dat, plant.look.y).layer);
}

struct Flora {
  @builtin(position) @invariant pos: vec4f,
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) uv: vec2f,
  @location(3) a: vec3f,                       // leaves: one of their two colours; bark: its tint
  @location(4) at: vec3f,                      // phase, occlusion, height above the roots
  @location(5) @interpolate(flat) b: vec3f,    // leaves: the other colour
  @location(6) @interpolate(flat) own: vec3f,  // random number, lying snow, how closed the canopy is
  @location(7) @interpolate(flat) layer: i32,
}
@vertex fn vs_flora(v: Vertex, plant: Plant) -> Flora {
  let s = stand(v, plant);
  let look = tinted(dress(v.dat, plant.look.y), v.dat.z, plant.look.y);
  var out: Flora;
  out.pos = on_screen(s.P, shown(plant));
  out.P = s.P;
  out.N = s.N;
  out.uv = v.uv;
  out.a = look.a;
  out.b = look.b;
  out.at = vec3f(v.dat.z, select(1.0, v.dat.w, look.layer >= 0), s.P.y - plant.place.y);
  if (v.dat.y < 0.0) { out.at.z = v.position.y * plant.place.w; }
  out.own = vec3f(plant.look.y, lying_snow(plant.look), biome_b(plant.place.xz).b);
  out.layer = look.layer;
  return out;
}

struct Shadow {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) @interpolate(flat) layer: i32,
}
@vertex fn vs_shadow(v: Vertex, plant: Plant) -> Shadow {
  let P = stand(v, plant).P;
  return Shadow(F.view_proj * vec4f(P, 1.0), v.uv, dress(v.dat, plant.look.y).layer);
}

// For its picture a tree stands still and upright at the origin, with grey leaves: their colours are put on later
@vertex fn vs_bake(v: Vertex) -> Flora {
  let look = dress(v.dat, 0.0);
  let leaf = look.layer >= 0;
  let grey = 0.2 + 0.1 * hash32(vec2f(v.dat.z * 3.17, 0.0)).x;
  var out: Flora;
  out.pos = F.view_proj * vec4f(v.position, 1.0);
  out.P = v.position;
  out.N = v.normal;
  out.uv = v.uv;
  out.a = select(look.a, vec3f(grey), leaf);
  out.b = vec3f(grey);
  out.at = vec3f(v.dat.z, select(1.0, v.dat.w, leaf), v.position.y);
  out.own = vec3f(0.45, 0.0, 0.0);
  out.layer = look.layer;
  return out;
}

// ---------------------------------------------------------------- surfaces

// How place and texture coordinates run across the screen
struct Slopes { px: vec3f, py: vec3f, ux: vec2f, uy: vec2f }
fn slopes(v: Flora) -> Slopes {
  return Slopes(dpdx(v.P) * F.sharp, dpdy(v.P) * F.sharp, dpdx(v.uv) * F.sharp, dpdy(v.uv) * F.sharp);
}
// Which side of a spray we see: its top holds the snow
fn upper_side(s: Slopes, V: vec3f) -> f32 {
  let n = normalize(cross(s.px, s.py));
  return select(n.y, -n.y, dot(n, V) < 0.0);
}

// Blossom, and everything from moss to the fallen leaves: loose shapes that thin out in the smaller copies
fn loose(layer: i32) -> bool { return layer == LEAF_BLOSSOM || (layer >= LEAF_MOSS && layer < LEAF_PINE); }
fn leaf_picture(uv: vec2f, layer: i32) -> vec4f {
  return textureSampleBias(t_leaf, s_leaf, uv, layer, leaf_bias(layer) + F.bias);
}
fn leaf_bias(layer: i32) -> f32 { return select(-0.7, -1.1, layer == LEAF_PINE); }
fn leaf_cover(alpha: f32, slope: f32, layer: i32, lod: f32) -> f32 {
  return spray_cover(alpha, slope, select(1.35, 1.6, loose(layer)), lod);
}

// Flowers crowd into balls: the closer to the edge of one, the more they look outward
fn outward(uv: vec2f) -> vec2f {
  let blurred = log2(f32(textureDimensions(t_leaf).x)) - 5.3;
  let e = vec2f(0.022, 0.0);
  let x = textureSampleLevel(t_leaf, s_leaf, uv - e.xy, LEAF_BLOSSOM, blurred).a
    - textureSampleLevel(t_leaf, s_leaf, uv + e.xy, LEAF_BLOSSOM, blurred).a;
  let y = textureSampleLevel(t_leaf, s_leaf, uv - e.yx, LEAF_BLOSSOM, blurred).a
    - textureSampleLevel(t_leaf, s_leaf, uv + e.yx, LEAF_BLOSSOM, blurred).a;
  return vec2f(x, y) * 2.2;
}

struct Leaf {
  alb: vec3f, rough: f32,
  N: vec3f, ao: f32,
  through: vec3f, trans: f32,  // light that shines through: its colour, how much
  open: f32,                   // how little the leaves above keep the light away
}
// t: its picture, as sampled by `leaf_picture`
fn leaf(v: Flora, s: Slopes, V: vec3f, t: vec4f, lod: f32) -> Leaf {
  let L = v.layer;
  let own = v.own.x;
  let photo = L < LEAF_BLOSSOM || L == LEAF_FERN || L == LEAF_SHRUB || L >= LEAF_PINE;
  let detail = textureSampleBias(t_leaf_n, s_leaf, v.uv, L, F.bias);
  let k = fract(own * 2.999) - 0.5;
  var alb: vec3f;
  var light: f32; // how brightly this spot of the picture is lit
  if (photo) { // stored relative to its own average, then tinted to this plant; twigs keep their colour
    let plain = pow(t.rgb, vec3f(2.2));
    let c = plain * 2.5;
    light = saturate(dot(c, vec3f(0.3, 0.59, 0.11)) * 0.62);
    alb = mix(c * mix(v.a, v.b, saturate(0.35 + k * 0.7 + (c.r - c.g) * 0.5)), plain, step(0.5, detail.a));
  } else {
    light = t.r;
    alb = drawn_leaf(L, t, mix(v.a, v.b, saturate(t.b * 0.75 + k * 0.4)));
  }
  let N0 = normalize(v.N);
  let from_below = dot(N0, V) < 0.0;
  let bumpy = bump(N0, s.px, s.py, s.ux, s.uy, (detail.rg * 2.0 - 1.0) * 1.1);
  var N = normalize(mix(N0, bumpy, exp(-lod * 0.22)));
  // ...and what light there is among them comes from above
  if (L == LEAF_BLOSSOM) { N = normalize(bump(N, s.px, s.py, s.ux, s.uy, outward(v.uv)) + vec3f(0.0, 0.35, 0.0)); }
  // Light struggles to reach leaves low in the pile
  let gap = smoothstep(0.10, 0.55, light);
  let open = mix(0.12, 1.0, smoothstep(0.22, 0.62, light + detail.g * 0.5 - 0.25));
  let ao = v.at.y * mix(select(0.45, 0.75, L == LEAF_BLOSSOM), 1.0, gap);
  let vein = (1.0 - detail.b) * step(0.2, detail.b) * select(0.7, 0.0, photo || L == LEAF_BLOSSOM);
  alb = mix(alb, alb * vec3f(1.16, 1.05, 0.72) + vec3f(0.012, 0.012, 0.0), vein);
  if (L == LEAF_BLOSSOM) { alb *= vec3f(1.12, 1.02, 1.22); }
  if (from_below && L != LEAF_BLOSSOM) { alb = mix(alb, alb * 0.75 + dot(alb, vec3f(0.33)) * 0.35, 0.6); }
  let trans = leaf_trans(L) * mix(0.35, 1.12, detail.b) * mix(0.6, 1.0, gap);
  let through = pow(alb, vec3f(0.8)) * select(vec3f(1.05, 1.1, 0.55), vec3f(1.05, 0.84, 0.9), L == LEAF_BLOSSOM);
  // A crown seen from afar scatters light every way
  let rough = mix(leaf_rough(L, photo, fract(own * 13.0)), 0.95, smoothstep(0.5, 5.0, lod) * 0.75);
  if (dot(N, V) < 0.0) { N = normalize(N - 1.4 * dot(N, V) * V); }
  return Leaf(alb, rough, N, with_bounces(ao, alb), through, trans, open);
}
// Leaves that were drawn, not photographed: the picture holds shade, wood and veins in r, g and b
fn drawn_leaf(L: i32, t: vec4f, colour: vec3f) -> vec3f {
  let wood = step(0.75, t.g);
  var alb = colour * (0.42 + 1.05 * t.r);
  if (L != LEAF_FLOWER) { alb = mix(alb, vec3f(0.055, 0.038, 0.026), wood); }
  if (L == LEAF_FLOWER) { alb = mix(alb, vec3f(0.80, 0.54, 0.04), wood); }
  if (L == LEAF_BLOSSOM && t.g > 0.2 && t.g < 0.75) { alb = mix(alb, vec3f(0.5, 0.12, 0.16), 0.5); }
  if (L == LEAF_REED) { alb = mix(alb, vec3f(0.09, 0.04, 0.018), wood * step(0.5, t.b)); }
  return alb;
}
fn needles(L: i32) -> bool { return L <= LEAF_SPRUCE || L == LEAF_CYPRESS || L == LEAF_PINE; }
fn leaf_rough(L: i32, photo: bool, own: f32) -> f32 {
  if (L == LEAF_LILY) { return 0.32; }
  if (L == LEAF_BLOSSOM) { return 0.7; }
  if (needles(L)) { return 0.82; }
  return select(mix(0.42, 0.6, own), mix(0.62, 0.78, own), photo);
}
fn leaf_trans(L: i32) -> f32 {
  if (L == LEAF_SPRUCE || L == LEAF_PINE) { return 0.38; }
  if (L == LEAF_LILY) { return 0.15; }
  return select(0.9, 0.75, L == LEAF_BLOSSOM);
}

// Whole scanned objects, whose pictures already hold their shading
fn scanned(kind: i32) -> bool { return (kind > BARK_MAPLE && kind < BARK_PINE) || kind == BARK_ROCK || kind == BARK_BOULDER; }
fn stone(kind: i32) -> bool { return scanned(kind) && kind != BARK_LOG; }
fn bark_layer(kind: i32) -> i32 { return select(kind, kind - 1, kind > BARK_GLOW); }

struct Bark { alb: vec3f, rough: f32, N: vec3f, ao: f32, height: f32 }
fn bark(kind: i32, uv: vec2f, v: Flora, s: Slopes) -> Bark {
  let layer = bark_layer(kind);
  let t = textureSampleGrad(t_bark, s_mat, uv, layer, s.ux, s.uy);
  let detail = textureSampleGrad(t_bark_n, s_mat, uv, layer, s.ux, s.uy);
  var cavity = 1.0;
  if (!scanned(kind)) { cavity = smoothstep(-0.34, 0.14, t.a - textureSampleLevel(t_bark, s_mat, uv, layer, 5.0).a); }
  let far = 1.0 - exp(-max(distance(v.P, F.cam) - 3.0, 0.0) * 0.07);
  cavity = mix(cavity, 0.8, far * 0.6);
  var gain = 0.8 + 0.4 * v.own.x;
  if (kind == BARK_STUMP) { gain *= 1.35; }
  if (kind == BARK_LOG) { gain *= 2.3; }
  let N = bump(normalize(v.N), s.px, s.py, s.ux, s.uy, (detail.rg * 2.0 - 1.0) * select(1.3, 1.0, kind == BARK_WOOD));
  let ao = v.at.y * mix(0.4, 1.0, cavity) * mix(1.0, detail.a, 0.8);
  return Bark(pow(t.rgb, vec3f(2.2)) * v.a * mix(0.5, 1.12, cavity) * gain, mix(0.45, 1.0, detail.b), N, ao, t.a);
}

fn furrow_depth(kind: i32) -> f32 {
  switch (kind) {
    case 0: { return 0.055; }      // redwood
    case 14: { return 0.045; }     // oak
    case 6: { return 0.035; }      // cypress
    case 8: { return 0.03; }       // maple
    case 1, 13: { return 0.028; }  // spruce, pine
    default: { return 0.005; }
  }
}
// Close by, the furrows in the bark have real depth
fn furrows(kind: i32, v: Flora, s: Slopes, N: vec3f, V: vec3f) -> Relief {
  let near = 1.0 - smoothstep(7.0, 15.0, distance(v.P, F.cam));
  if (F.parallax < 0.5 || near <= 0.0 || kind == BARK_WOOD || scanned(kind)) { return Relief(v.uv, 1.0); }
  // How the texture coordinates change per metre along the surface
  let q = cross(s.py, N);
  let r = cross(N, s.px);
  var det = dot(s.px, q);
  if (abs(det) < 1e-12) { det = 1e-12; }
  let T = (q * s.ux.x + r * s.uy.x) / det;
  let B = (q * s.ux.y + r * s.uy.y) / det;
  let depth = furrow_depth(kind) * near;
  let into = -vec2f(dot(V, T), dot(V, B)) / max(dot(V, N), 0.28) * depth;
  let to_sun = vec2f(dot(F.l, T), dot(F.l, B)) * depth / max(dot(F.l, N), 0.3);
  return relief(t_bark, s_mat,
    March(bark_layer(kind), v.uv, s.ux, s.uy, into, vec2f(8.0, 20.0), to_sun, vec3f(0.25, 0.8, 3.5), near));
}

// What the years have done to it: runs of rain, moss, algae at the water's edge
fn weathered(clean: Bark, kind: i32, P: vec3f, above_root: f32) -> Bark {
  var b = clean;
  let patches = noise(P * 0.11).r;
  let fine = noise(P * 0.9).r;
  let rock = stone(kind);
  b.alb *= mix(vec3f(0.80, 0.84, 0.9), vec3f(1.2, 1.1, 0.98), noise(P * vec3f(0.35, 0.09, 0.35)).r);
  if (F.wet > 0.05 && !rock) {
    let streaks = noise(vec3f(P.xz * 2.4, P.y * 0.2 + F.time * 0.3 * step(0.02, F.rain))).g;
    let run = smoothstep(0.52, 0.74, streaks) * F.wet * saturate(1.3 - b.height);
    b.alb *= 1.0 - 0.4 * run;
    b.rough = mix(b.rough, 0.1, run * 0.8);
  }
  let A = biome_a(P.xz);
  let B = biome_b(P.xz);
  var up = 0.0;
  if (rock) {
    up = b.N.y * 0.9 + 0.05;
  } else if (kind != BARK_WOOD) {
    up = b.N.y * 0.5 + 0.35 * exp(-max(above_root, 0.0) * 0.7) + 0.12 * dot(b.N.xz, vec2f(-0.6, -0.8));
  }
  let damp = up + patches * 0.55 - 0.28 + A.r * 0.12 + B.r * 0.1 - A.a * 0.25;
  let moss = smoothstep(0.5, 0.72, damp) * smoothstep(-0.1, 0.5, fine + b.height * 0.6 - 0.35)
    * select(1.0, 0.5, kind == BARK_BIRCH) * select(0.85, 0.38, scanned(kind));
  if (moss > 0.0) {
    let green = mix(vec3f(0.03, 0.052, 0.01), vec3f(0.13, 0.175, 0.032), b.height * 0.5 + fine * 0.6);
    b.alb = mix(b.alb, green, moss * 0.9);
    b.rough = mix(b.rough, 1.0, moss);
    let fuzz = vec3f(fine, noise(P * 0.9 + 0.4).r, noise(P * 0.9 + 0.7).r) - 0.5;
    b.N = normalize(b.N + fuzz * moss * 0.9);
  }
  if (P.y < 0.4) { // a dark wet line at the water's edge, and algae below it
    let line = 1.0 - smoothstep(0.03, 0.20, P.y + (fine - 0.5) * 0.14);
    let under = 1.0 - smoothstep(-0.25, 0.02, P.y);
    b.alb *= 1.0 - 0.45 * line;
    b.rough = mix(b.rough, 0.34, line * (1.0 - under));
    let algae = mix(vec3f(0.026, 0.032, 0.015), vec3f(0.058, 0.062, 0.028), b.height * 0.6 + fine * 0.5);
    b.alb = mix(b.alb, algae, under * select(0.6, 0.85, rock));
  }
  return b;
}

// ---------------------------------------------------------------- the scene

@fragment fn fs_bark_shape(v: Shape) {
  let dither = ign(v.pos.xy);
  if (dither >= v.fade.x || dither < v.fade.y) { discard; }
}
// Leaves right in front of the lens give way
fn gives_way(v: Shape) -> bool {
  let dither = ign(v.pos.xy);
  return dither >= min(v.fade.x, smoothstep(0.45, 1.5, distance(v.P, F.cam))) || dither < v.fade.y;
}
// Seen from the side, a flat spray of leaves or pine needles would give itself away. Other boughs really are flat
fn seen_flat(layer: i32, P: vec3f) -> f32 {
  let n = cross(dpdx(P), dpdy(P));
  let V = F.cam - P;
  let facing = abs(dot(n, V)) / sqrt(max(dot(n, n) * dot(V, V), 1e-20));
  let flat = layer < 2 || layer == LEAF_CYPRESS || layer == LEAF_FERN || (layer >= LEAF_MOSS && layer < LEAF_PINE);
  return select(smoothstep(0.06, 0.32, facing), 1.0, flat);
}
@fragment fn fs_leaf_shape(v: Shape) -> @location(0) vec4f {
  let alpha = leaf_picture(v.uv, v.layer).a;
  let lod = leaf_lod(dpdx(v.uv) * F.sharp, dpdy(v.uv) * F.sharp);
  let cover = leaf_cover(alpha, fwidth(alpha), v.layer, lod) * seen_flat(v.layer, v.P);
  if (gives_way(v) || cover < 0.06) { discard; }
  return vec4f(cover);
}

// Little sky reaches the foot of a plant in a closed wood
fn under_canopy(v: Flora) -> f32 { return mix(1.0 - 0.55 * v.own.z, 1.0, saturate(v.at.z / 16.0)); }
// Snow that lies in this place whatever the weather
fn old_snow(v: Flora) -> f32 { return smoothstep(0.3, 0.95, v.own.y); }

@fragment fn fs_leaf(v: Flora) -> @location(0) vec4f {
  let s = slopes(v);
  let V = normalize(F.cam - v.P);
  let lod = leaf_lod(s.ux, s.uy);
  var m = leaf(v, s, V, leaf_picture(v.uv, v.layer), lod);
  let wet = F.wet * select(1.0, 0.5, v.layer == LEAF_MOSS);
  m.alb *= 1.0 - 0.38 * wet * 0.6;
  m.rough = mix(m.rough, 0.47, wet * 0.75);
  var sky = under_canopy(v);
  let old = old_snow(v);
  if (max(F.snow, old) >= 0.02 && v.layer != LEAF_MOSS && v.layer != LEAF_LILY) {
    let far = smoothstep(0.8, 3.0, lod);
    let snow = snow_leaf(v.P, normalize(v.N), upper_side(s, V), max(F.snow, old * 0.60), far) * mix(0.35, 1.0, m.open);
    m.alb = mix(m.alb, SNOW, snow);
    m.through = mix(m.through, vec3f(0.6, 0.7, 0.8), snow);
    m.trans *= 1.0 - 0.7 * snow;
    m.rough = mix(m.rough, 0.7, snow);
    // It lies on top, open to the sky, and highest along the middle of the spray
    let arch = vec2f(v.uv.x - 0.5, 0.0) * select(1.0, 2.6, needles(v.layer));
    m.N = normalize(mix(m.N, bump(vec3f(0.0, 1.0, 0.0), s.px, s.py, s.ux, s.uy, arch), snow * 0.8));
    m.ao = mix(m.ao, mix(0.75, 1.0, v.at.y), snow);
    sky = mix(sky, sqrt(sky), snow);
  }
  let vis = sun_vis(v.P, F.l, ign(v.pos.xy)) * mix(0.30, 1.0, smoothstep(0.08, 0.55, v.at.y));
  sheen = mix(0.38, 1.0, F.wet);
  return in_scene(shade(v.P, m.N, m.alb, m.rough, m.trans, m.through, m.ao * sky, vis), 0.6);
}

@fragment fn fs_bark(v: Flora) -> @location(0) vec4f {
  let s = slopes(v);
  let V = normalize(F.cam - v.P);
  let kind = -v.layer - 1;
  let N0 = normalize(v.N);
  if (kind == BARK_GLOW) { // the glass of a lamp
    return vec4f(vec3f(1.0, 0.5, 0.18) * F.lamp_on * 0.9 + vec3f(0.25, 0.2, 0.14) * ambient(N0), 1.0);
  }
  let f = furrows(kind, v, s, N0, V);
  var m = weathered(bark(kind, f.uv, v, s), kind, v.P, v.at.z);
  m.alb *= 1.0 - 0.38 * F.wet;
  m.rough = mix(m.rough, 0.28, F.wet * 0.75);
  let old = old_snow(v);
  if (max(F.snow, old) >= 0.02) {
    var N = m.N;
    if (scanned(kind)) { N = normalize(mix(N0, m.N, 0.3)); }
    let snow = snow_mask(v.P, N, old * 0.75) * smoothstep(0.06, 0.30, v.P.y);
    m.alb = mix(m.alb, SNOW, snow);
    m.rough = mix(m.rough, 0.7, snow);
  }
  let vis = sun_vis(v.P, m.N, ign(v.pos.xy)) * f.sun;
  return in_scene(shade(v.P, m.N, m.alb, m.rough, 0.0, vec3f(0.0), m.ao * under_canopy(v), vis), 1.0);
}

// ---------------------------------------------------------------- the sun's view

@fragment fn fs_shadow(v: Shadow) {
  let lod = leaf_lod(dpdx(v.uv), dpdy(v.uv));
  let alpha = textureSample(t_leaf, s_leaf, v.uv, v.layer).a;
  if (alpha * (1.0 + lod * select(0.05, 0.16, loose(v.layer))) < 0.45) { discard; }
}

// ---------------------------------------------------------------- pictures of distant trees

struct Picture {
  @location(0) color: vec4f,   // square root of the colour, cover
  @location(1) normal: vec4f,  // normal; 0 on bark, 0.4 to 1 on leaves: which side of the spray we see
}
@fragment fn fs_bake(v: Flora) -> Picture {
  let s = slopes(v);
  let dither = ign(v.pos.xy);
  let V = normalize(F.cam - v.P);
  if (v.layer < 0) {
    let b = bark(-v.layer - 1, v.uv, v, s);
    return Picture(vec4f(sqrt(b.alb * mix(0.5, 1.0, b.ao)), 1.0), vec4f(b.N * 0.5 + 0.5, 0.0));
  }
  let lod = leaf_lod(s.ux, s.uy);
  let t = leaf_picture(v.uv, v.layer);
  let cover = leaf_cover(t.a, fwidth(t.a), v.layer, lod) * seen_flat(v.layer, v.P);
  if (cover < 0.12 + 0.76 * fract(dither + v.at.x * 1.7 + v.own.x * 9.0)) { discard; }
  let m = leaf(v, s, V, t, lod);
  let N = normalize(normalize(v.N) + m.N * 0.6);
  let color = sqrt(m.alb * mix(0.30, 1.0, smoothstep(0.05, 0.55, m.ao)));
  return Picture(vec4f(color, 1.0), vec4f(N * 0.5 + 0.5, 0.7 + 0.3 * upper_side(s, V)));
}
