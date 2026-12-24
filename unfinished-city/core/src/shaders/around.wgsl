// The farthest thing within one square of here, and within five.
@group(2) @binding(0) var squares: texture_2d<u32>;

@fragment
fn around(@builtin(position) at: vec4f) -> @location(0) vec4u {
  let here = vec2i(at.xy);
  let last = vec2i(textureDimensions(squares)) - 1;
  var close = 0u;
  var wide = 0u;
  for (var j = -5; j < 6; j++) {
    for (var i = -5; i < 6; i++) {
      let far = textureLoad(squares, clamp(here + vec2i(i, j), vec2i(0), last), 0).x;
      wide = max(wide, far);
      if abs(i) < 2 && abs(j) < 2 {
        close = max(close, far);
      }
    }
  }
  return vec4u(close, wide, 0u, 0u);
}
