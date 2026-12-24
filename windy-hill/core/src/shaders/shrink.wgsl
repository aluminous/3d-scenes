// The next smaller version of a picture
@group(0) @binding(0) var from_: texture_2d<f32>;
@group(0) @binding(1) var to: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  // the smallest ones are smaller than a group
  if any(id.xy >= textureDimensions(to)) {
    return;
  }
  let p = id.xy*2u;
  let s = textureLoad(from_, p, 0) + textureLoad(from_, p + vec2u(1u, 0u), 0) + textureLoad(from_, p + vec2u(0u, 1u), 0) + textureLoad(from_, p + vec2u(1u, 1u), 0);
  textureStore(to, id.xy, s*0.25);
}
