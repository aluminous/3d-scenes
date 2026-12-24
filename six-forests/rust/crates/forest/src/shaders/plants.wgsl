// Pictures and colours of leaves and bark, for everything that grows
#include common
#include atlas
@group(1) @binding(0) var s_leaf: sampler;            // clamped, sharp at a slant
@group(1) @binding(1) var s_mat: sampler;             // repeating, sharp at a slant
@group(1) @binding(2) var t_leaf: texture_2d_array<f32>;    // colour (or shade, vein and wood masks), cut-out
@group(1) @binding(3) var t_leaf_n: texture_2d_array<f32>;  // slope, how much light shines through, twig
@group(1) @binding(4) var t_bark: texture_2d_array<f32>;    // colour, height
@group(1) @binding(5) var t_bark_n: texture_2d_array<f32>;  // slope, roughness, occlusion
// Three leaf colours per palette, two bark tints per kind
struct Palette { leaf: array<vec4f, 105>, tint: array<vec4f, 28> }
@group(1) @binding(6) var<uniform> PAL: Palette;

const SNOW = vec3f(0.8, 0.84, 0.9);

// Which of the smaller copies of a leaf picture is about as sharp as the screen; ux, uy: from one pixel to the next
fn leaf_lod(ux: vec2f, uy: vec2f) -> f32 {
  let size = f32(textureDimensions(t_leaf).x);
  let qx = ux * size;
  let qy = uy * size;
  return max(0.0, 0.5 * log2(max(dot(qx, qx), dot(qy, qy))));
}
// Light that gets into a hollow bounces about in it, and the paler the leaves are, the more of it comes out again
fn with_bounces(ao: f32, alb: vec3f) -> f32 { return ao / (1.0 - min(luminance(alb), 0.9) * (1.0 - ao)); }
// How much of a pixel a spray covers. Up close its leaves have crisp edges; with distance they become partial cover, a
// little `fuller` than their picture. slope: of alpha across a pixel
fn spray_cover(alpha: f32, slope: f32, fuller: f32, lod: f32) -> f32 {
  let crisp = saturate((alpha - 0.5) / max(slope, 0.0001) + 0.5);
  return mix(crisp, saturate(alpha * fuller), smoothstep(0.6, 2.4, lod));
}
// The same for a single leaf
fn single_leaf(uv: vec2f, layer: i32) -> f32 {
  let lod = leaf_lod(dpdx(uv) * F.sharp, dpdy(uv) * F.sharp);
  let alpha = textureSampleBias(t_leaf, s_leaf, uv, layer, F.bias).a * (1.0 + lod * 0.15);
  return saturate((alpha - 0.45) / max(fwidth(alpha), 0.0001) + 0.5);
}
