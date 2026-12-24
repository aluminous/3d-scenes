// The farthest and the nearest thing in every square of 16 pixels, as log2 of metres in 4096ths. Strokes look here before they look
// closer, and the next frames use it to leave out whatever stands behind something else.
@group(2) @binding(0) var depth: texture_depth_2d;
@group(2) @binding(1) var forms: texture_2d<f32>;

const FARTHEST = 65535.0;
fn code(d: f32) -> f32 {
  return log2(max(select(metres(d), FARTHEST, d >= 1.0), 1.0)) * 4095.9375;
}
@fragment
fn squares(@builtin(position) at: vec4f) -> @location(0) vec4u {
  let corner = vec2i(at.xy) * 16;
  let last = vec2i(frame.size) - 1;
  var far = 0.0;
  var near = 1.0;
  for (var j = 0; j < 16; j++) {
    for (var i = 0; i < 16; i++) {
      let p = min(corner + vec2i(i, j), last);
      let d = textureLoad(depth, p, 0);
      near = min(near, d);
      // what moves hides nothing for long
      let moves = (i32(textureLoad(forms, p, 0).a * 255.0 + 0.5) & 32) != 0;
      far = max(far, select(d, 1.0, moves));
    }
  }
  return vec4u(u32(ceil(code(far))), u32(code(near)), 0u, 0u);
}
