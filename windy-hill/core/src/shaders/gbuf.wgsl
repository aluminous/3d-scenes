// What every surface leaves for the last passes: its colour, and its normal with how heavily its edges are inked
struct GBuf {
  @location(0) c: vec4f,
  @location(1) n: vec4f,
}

fn put(c: vec3f, n: vec3f, ink: f32) -> GBuf {
  return GBuf(vec4f(c, 1.0), vec4f(n*0.5 + 0.5, ink));
}
