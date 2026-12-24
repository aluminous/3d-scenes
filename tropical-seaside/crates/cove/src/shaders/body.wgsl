// Something afloat. The solver in floats.wgsl moves it; the vertex shader and the water read it.
struct Body {
  pos: vec4f,      // centre, density compared with water
  rot: vec4f,
  vel: vec4f,
  spin: vec4f,
  half: vec4f,     // half extents, 1 where it is round
  home: vec4f,     // anchor, rope length (0: free)
  was: vec4f,      // pose a frame ago
  was_rot: vec4f,
  level: vec4f,    // water level under its corners a frame ago
};
