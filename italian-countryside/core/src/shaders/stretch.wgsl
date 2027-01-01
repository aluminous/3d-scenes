// The history at another size, so that a change of resolution does not start with grain.
@group(1) @binding(0) var t_hist: texture_2d<f32>;
@group(1) @binding(1) var t_seen: texture_2d<f32>;

struct Out { @location(0) col: vec4f, @location(1) seen: f32 };

@fragment fn fs(i: Full) -> Out {
  let at = vec2i(i.uv * vec2f(textureDimensions(t_hist))); // tags and distances must not blend
  return Out(vec4f(textureSampleLevel(t_hist, s_clamp, i.uv, 0.0).rgb, textureLoad(t_hist, at, 0).a), textureLoad(t_seen, at, 0).x);
}
