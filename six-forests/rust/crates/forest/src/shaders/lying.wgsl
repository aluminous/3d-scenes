// For things lying on the ground: axes along it and away from it. slope: x and z of its normal
fn ground_axes(slope: vec2f) -> mat3x3f {
  let up = vec3f(slope.x, sqrt(max(0.0, 1.0 - dot(slope, slope))), slope.y);
  let along = normalize(vec3f(up.y, -up.x, 0.0));
  return mat3x3f(along, up, cross(along, up));
}
// turn: cosine and sine of the angle
fn rotated(p: vec2f, turn: vec2f) -> vec2f { return vec2f(turn.x * p.x - turn.y * p.y, turn.y * p.x + turn.x * p.y); }
