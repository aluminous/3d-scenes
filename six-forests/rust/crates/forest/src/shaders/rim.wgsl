// The land is grown smooth. Where it climbs to the rim of the map, too steep for trees, `fs_cut` cuts gullies into it, and
// `fs_lean` finds from that which way each spot faces. Heights are in metres, one texel every 1.5 m.
#include screen
#include gullies
@group(0) @binding(0) var t_land: texture_2d<f32>;   // heights: for `fs_cut` as they were grown, for `fs_lean` with gullies
@group(0) @binding(1) var t_grown: texture_2d<f32>;  // slope x and z as grown, nearness of the trail

const CELL = 1.5;
const RIM = 550.0;  // nothing changes this close to the middle of the map
fn land(at: vec2i) -> f32 { return textureLoad(t_land, clamp(at, vec2i(0), vec2i(1023)), 0).r; }
// Rise over run between two places `reach` texels to both sides
fn rise(at: vec2i, reach: i32) -> vec2f {
  return vec2f(land(at + vec2i(reach, 0)) - land(at - vec2i(reach, 0)), land(at + vec2i(0, reach)) - land(at - vec2i(0, reach)))
    / (2.0 * f32(reach) * CELL);
}
fn from_middle(at: vec2i) -> vec2f { return vec2f(at) * CELL - 768.0; }

// World::height_at knows these gullies too, so a change here needs one in rim.rs of the crate that grows the land
@fragment fn fs_cut(v: Screen) -> @location(0) vec4f {
  let at = vec2i(v.pos.xy);
  let p = from_middle(at);
  var height = land(at);
  var slope = rise(at, 4);
  let amount = smoothstep(0.85, 1.5, length(slope)) * smoothstep(RIM, 650.0, length(p));
  if (amount <= 0.0) { return vec4f(height); }
  var size = 110.0;
  for (var i = 0; i < 4; i++) {
    let steep = length(slope);
    let g = gullies(p / size + f32(i) * 17.0, vec2f(slope.y, -slope.x) / steep);
    let deep = 0.10 * amount * min(steep, 2.0);
    height += size * deep * g.x;
    slope += deep * g.yz;
    size *= 0.5;
  }
  return vec4f(height);
}

@fragment fn fs_lean(v: Screen) -> @location(0) vec4f {
  let at = vec2i(v.pos.xy);
  let grown = textureLoad(t_grown, at, 0);
  if (length(from_middle(at)) < RIM) { return grown; }
  // Averaged with the spots around it: crests that cross the grid at a slant would have teeth
  let slope = rise(at, 1) * 0.4 + 0.15 * (rise(at + vec2i(1, 0), 1) + rise(at - vec2i(1, 0), 1)
    + rise(at + vec2i(0, 1), 1) + rise(at - vec2i(0, 1), 1));
  return vec4f(normalize(vec3f(-slope.x, 1.0, -slope.y)).xz * 0.5 + 0.5, grown.zw);
}
