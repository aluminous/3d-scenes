// The color of the air in every direction of the picture (`haze.rs`), for `air_at` in `common.wgsl`
@group(1) @binding(0) var out_: texture_storage_2d_array<rgba16float, write>;
@compute @workgroup_size(8, 8) fn cs(@builtin(global_invocation_id) id: vec3u) {
  // its first and last points lie on the edges of the picture
  var at = vec2f(id.xy)/(SKY_SIZE - 1.);
  if f.size.y > f.size.x { at = at.yx; }
  let to = vec2f(at.x*2. - 1., 1. - at.y*2.);
  let d = normalize(f.ahead.xyz + f.right.xyz*to.x + f.up.xyz*to.y);
  textureStore(out_, id.xy, 0, vec4f(air_color(d), 1.));
}
