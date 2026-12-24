// Lays one picture over another of the same size
#include screen
@group(1) @binding(0) var t: texture_2d<f32>;
@fragment fn fs_copy(v: Screen) -> @location(0) vec4f { return textureLoad(t, vec2i(v.pos.xy), 0); }
