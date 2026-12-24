// The next smaller version of a cube
@group(0) @binding(0) var from_: texture_3d<f32>;
@group(0) @binding(1) var to: texture_storage_3d<rgba8unorm, write>;

@compute @workgroup_size(4, 4, 4)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  // the smallest ones are smaller than a group
  if any(id >= textureDimensions(to)) {
    return;
  }
  var s = vec4f(0.0);
  for (var i = 0u; i < 8u; i++) {
    s += textureLoad(from_, id*2u + vec3u(i & 1u, (i >> 1u) & 1u, i >> 2u), 0);
  }
  textureStore(to, id, s*0.125);
}
