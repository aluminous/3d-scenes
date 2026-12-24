// How far away the scene is behind a pixel of the picture: whatever hangs in the air beyond that is hidden
@group(2) @binding(0) var t_water: texture_2d<f32>;  // alpha: distance, negative on water that rain beats
fn scene_distance(at: vec4f) -> f32 {
  // which of the places that were looked at is nearest, see taa.wgsl
  let size = vec2f(textureDimensions(t_water));
  let texel = clamp(floor(at.xy * F.px * size - F.jitter), vec2f(0.0), size - 1.0);
  return abs(textureLoad(t_water, vec2i(texel), 0).a);
}
