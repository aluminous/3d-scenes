// Copies the first of every pixel's four depths into a picture that the later passes can read
#include screen
@group(1) @binding(0) var t_depth_ms: texture_depth_multisampled_2d;
@fragment fn fs_depth(v: Screen) -> @location(0) vec4f {
  return vec4f(textureLoad(t_depth_ms, vec2i(v.pos.xy), 0), 0.0, 0.0, 1.0);
}
