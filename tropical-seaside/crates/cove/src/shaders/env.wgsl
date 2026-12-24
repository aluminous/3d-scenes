// Low-resolution sky with clouds, for reflections.
@group(1) @binding(0) var t_sky: texture_2d<f32>;
@group(1) @binding(1) var t_pano: texture_2d<f32>;
@group(1) @binding(2) var out_env: texture_storage_2d_array<rgba16float, write>;

@compute @workgroup_size(8, 8, 1)
fn cs_env(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out_env).xy);
  var c = vec3f(0.0);
  for (var i = 0; i < 16; i++) {
    let o = (vec2f(f32(i & 3), f32(i >> 2u)) + 0.5) / 4.0;
    let uv = (vec2f(id.xy) + o) / n;
    let d = pano_dir(uv);
    let p = textureSampleLevel(t_pano, s_rep, vec2f(uv.x, clamp(uv.y, 0.004, 0.996)), 0.0);
    c += textureSampleLevel(t_sky, s_rep, sky_uv(d), 0.0).rgb * p.a + p.rgb;
  }
  textureStore(out_env, id.xy, 0, vec4f(c / 16.0, 1.0));
}
