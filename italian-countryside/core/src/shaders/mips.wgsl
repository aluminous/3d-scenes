@group(0) @binding(0) var src: texture_2d_array<f32>;
@group(0) @binding(1) var dst: texture_storage_2d_array<FORMAT, write>;

const AS_ROOT = ROOT;

fn load(p: vec2i, l: i32) -> vec4f {
  let c = textureLoad(src, min(p, vec2i(textureDimensions(src)) - 1), l, 0);
  if (AS_ROOT) { return vec4f(c.rgb * c.rgb, c.a); }
  return c;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  if (any(id.xy >= textureDimensions(dst))) { return; }
  let p = vec2i(id.xy) * 2; let l = i32(id.z);
  var c = (load(p, l) + load(p + vec2i(1, 0), l) + load(p + vec2i(0, 1), l) + load(p + vec2i(1, 1), l)) * 0.25;
  if (AS_ROOT) { c = vec4f(sqrt(c.rgb), c.a); }
  textureStore(dst, id.xy, l, c);
}
