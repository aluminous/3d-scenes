/// From the eye through a point of the page, 1 m along the view.
fn ray(t: vec2f) -> vec3f {
  let q = t * 2.0 - 1.0;
  return frame.ahead + frame.across * q.x + frame.up * q.y;
}
