// Cuts an atlas into layers, or halves a picture. Layers are stored bottom row first; atlases are not.
#include screen
#ifdef HALVE
@group(0) @binding(0) var s: sampler;
@group(0) @binding(1) var t: texture_2d<f32>;
@fragment fn fs_halve(v: Screen) -> @location(0) vec4f { return textureSampleLevel(t, s, v.uv, 0.0); }
#else
@group(0) @binding(0) var s: sampler;
@group(0) @binding(1) var t_color: texture_2d<f32>;
@group(0) @binding(2) var t_normal: texture_2d<f32>;
@group(0) @binding(3) var t_mask: texture_2d<f32>;
@group(0) @binding(4) var<uniform> cell: vec4f;  // column, row, and how many there are of each

// The cell's own edge texels repeat outwards, so that neighbours never bleed in
fn cut(t: texture_2d<f32>, uv: vec2f) -> vec4f {
  let half_texel = 0.5 * cell.zw / vec2f(textureDimensions(t));
  let inside = clamp(vec2f(uv.x, 1.0 - uv.y), half_texel, 1.0 - half_texel);
  return textureSampleLevel(t, s, (cell.xy + inside) / cell.zw, 0.0);
}
@fragment fn fs_color(v: Screen) -> @location(0) vec4f { return vec4f(cut(t_color, v.uv).rgb, cut(t_mask, v.uv).r); }
@fragment fn fs_normal(v: Screen) -> @location(0) vec4f { return vec4f(cut(t_normal, v.uv).rgb, cut(t_mask, v.uv).g); }
#endif
