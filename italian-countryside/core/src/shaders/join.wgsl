// Brings the three pictures of a scan together in two layers: root of the colour and height, or the cut-out; normal x and y,
// roughness and occlusion, or how much light shines through.
@group(0) @binding(0) var t_c: texture_2d<f32>;
@group(0) @binding(1) var t_n: texture_2d<f32>;
@group(0) @binding(2) var t_m: texture_2d<f32>;
@group(0) @binding(3) var out_c: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(4) var out_n: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(5) var<uniform> layer: vec4u;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let step = i32(textureDimensions(t_c).x / textureDimensions(out_c).x);
  var c = vec3f(0.0); var n = vec3f(0.0); var m = vec2f(0.0);
  for (var y = 0; y < step; y++) { for (var x = 0; x < step; x++) {
    let p = vec2i(id.xy) * step + vec2i(x, y);
    c += pow(textureLoad(t_c, p, 0).rgb, vec3f(2.2)); n += textureLoad(t_n, p, 0).rgb; m += textureLoad(t_m, p, 0).rg;
  } }
  let w = 1.0 / f32(step * step);
  textureStore(out_c, id.xy, layer.x, vec4f(sqrt(c * w), m.x * w));
  textureStore(out_n, id.xy, layer.x, vec4f(n * w, m.y * w));
}
