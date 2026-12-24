// Height with a smoothed normal, in a filterable format.
@group(0) @binding(0) var t_raw: texture_2d<f32>;
@group(0) @binding(1) var out: texture_storage_2d<rgba16float, write>;
fn h(p: vec2i) -> f32 { return textureLoad(t_raw, clamp(p, vec2i(0), vec2i(textureDimensions(t_raw)) - 1), 0).r; }
@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let gx = (h(p + vec2i(1, 0)) - h(p - vec2i(1, 0))) * 2.0 + h(p + vec2i(1, 1)) - h(p + vec2i(-1, 1)) + h(p + vec2i(1, -1)) - h(p + vec2i(-1, -1));
  let gz = (h(p + vec2i(0, 1)) - h(p - vec2i(0, 1))) * 2.0 + h(p + vec2i(1, 1)) - h(p + vec2i(1, -1)) + h(p + vec2i(-1, 1)) - h(p + vec2i(-1, -1));
  let n = normalize(vec3f(-gx, 8.0 * 0.25, -gz));
  let mean = (h(p + vec2i(4, 0)) + h(p - vec2i(4, 0)) + h(p + vec2i(0, 4)) + h(p - vec2i(0, 4))) * 0.25;
  textureStore(out, p, vec4f(h(p), n.x, n.z, mean - h(p)));
}
