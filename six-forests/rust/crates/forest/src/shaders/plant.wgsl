// One of the plants that the world generator put down: how it stands, how it moves, and in which colours
#include plants
#include tree
override TREES: f32;  // kinds below this number are trees, the others lie or stand on the ground

struct Plant {
  @location(4) place: vec4f,  // where it stands, and its size
  @location(5) look: vec4f,   // see tree.wgsl
}

struct Dress { layer: i32, a: vec3f, b: vec3f }
// The code holds a picture and a row of colours: layer + 32 * row for leaves, -(layer + 1 + 32 * row) for bark.
// Leaves blend two of the three colours in their row. Layers of bark come out as -1, -2 and so on.
fn dress(dat: vec4f, own: f32) -> Dress {
  let leaf = dat.x > -0.5;
  let code = select(-dat.x - 1.0, dat.x, leaf);
  let row = floor(code / 32.0 + 0.001);
  let layer = i32(code - 32.0 * row + 0.5);
  if (leaf) {
    let first = i32(row) * 3;
    let i = i32(own * 2.999);
    return Dress(layer, PAL.leaf[first + i].rgb, PAL.leaf[first + (i + 1) % 3].rgb);
  }
  let low = i32(row) * 2;
  let tint = mix(PAL.tint[low].rgb, PAL.tint[low + 1].rgb, dat.w);
  return Dress(-layer - 1, tint, tint);
}
// No two sprays are alike: each is a little brighter or darker, and closer to one or the other of its colours
fn tinted(look: Dress, phase: f32, own: f32) -> Dress {
  if (look.layer < 0) { return look; }
  let spray = select(phase, 0.0, look.layer == LEAF_FERN); // which has another phase at every corner
  let r = hash32(vec2f(spray * 3.17 + own * 57.0, own * 91.0));
  let tone = (0.8 + 0.4 * r.x) * (0.82 + 0.36 * fract(own * 7.0));
  let shift = (r.y - 0.5) * 0.9;
  return Dress(look.layer, mix(look.a, look.b, max(shift, 0.0)) * tone, mix(look.b, look.a, max(-shift, 0.0)) * tone);
}

fn turned(angle: f32) -> mat3x3f {
  let c = cos(angle);
  let s = sin(angle);
  return mat3x3f(c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c);
}
fn varied(p: vec3f, look: vec4f) -> vec3f {
  if (look.w >= TREES - 0.5) { return p; }
  let y = p.y * stretch(look.y);
  return vec3f(p.x + lean(look) * max(y, 0.0), y, p.z);
}

// How the wind and the rain move a vertex. p: where it is, seen from the foot of the plant. gpu/pieces.rs allows for all of it when
// it leaves out what is not in view (`slack`), and its test has a copy (`place`)
fn swayed(dat: vec4f, uv: vec2f, plant: Plant, p: vec3f, N: vec3f) -> vec3f {
  let leaf = dat.x > -0.5;
  let own = plant.look.y;
  let g = gust(plant.place.xz + p.xz);
  let st = sway_strength();
  let w = max(dat.y, 0.0);
  let ph = dat.z + own * 20.0;
  let sway = (sin(F.time * (0.9 + 0.4 * own) + ph * 0.3) * 0.35 + 0.65 * g) * st;
  let h = max(p.y, 0.0);
  let bend = F.wind.xy * sway * (h * h * 0.0013 / (1.0 + h * 0.03) + w * 0.17 * min(h, 6.0) * 0.35);
  var q = p + vec3f(bend.x, 0.0, bend.y);
  if (F.rain > 0.02 && leaf) { q.y -= w * F.rain * 0.06 * struck(ph); }
  let shiver = vec3f(sin(F.time * 2.1 + ph), sin(F.time * 2.7 + ph * 1.7) * 0.8, cos(F.time * 1.9 + ph * 1.3));
  q += w * st * 0.055 * shiver * (0.4 + g);
  if (leaf) { q += N * w * st * 0.03 * sin(F.time * 7.0 + ph * 5.0 + uv.y * 3.0 + uv.x * 2.0) * (0.3 + g); }
  return q;
}
// The nod of a spray that a raindrop has just hit
fn struck(ph: f32) -> f32 {
  let c = F.time * (0.7 + 0.6 * fract(ph * 0.37)) + ph * 3.1;
  let f = fract(c);
  return exp(-f * 7.0) * sin(f * 26.0) * step(fract(floor(c) * 0.618 + ph), 0.7);
}
