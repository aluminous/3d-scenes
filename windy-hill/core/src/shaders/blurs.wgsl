// How far out of focus something is, in pixels. Negative in front of the sharp distance
fn circ(z: f32) -> f32 {
  var c = 1.0 - F.lens.x/z;
  c = sign(c)*max(abs(c) - 0.34, 0.0)*F.lens.y;
  return select(max(c, -1.0), min(c, 1.0)*0.36, c > 0.0)*F.lens.z;
}
