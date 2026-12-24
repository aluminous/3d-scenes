// The farthest thing within five squares of here.
@group(2) @binding(0) var squares: texture_2d<u32>;

@fragment
fn around(@builtin(position) at: vec4f) -> @location(0) vec4u {
  let here = vec2i(at.xy);
  let last = vec2i(textureDimensions(squares)) - 1;
  var far = 0u;
  for (var j = -5; j < 6; j++) {
    for (var i = -5; i < 6; i++) {
      far = max(far, textureLoad(squares, clamp(here + vec2i(i, j), vec2i(0), last), 0).x);
    }
  }
  return vec4u(far, 0u, 0u, 0u);
}
