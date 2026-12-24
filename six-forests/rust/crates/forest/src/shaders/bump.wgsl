// Tilts a normal by a tangent-space slope, finding the tangents from how the texture runs across the screen
fn bump(N: vec3f, dpx: vec3f, dpy: vec3f, dux: vec2f, duy: vec2f, slope: vec2f) -> vec3f {
  let q = cross(dpy, N);
  let r = cross(N, dpx);
  let T = q * dux.x + r * duy.x;
  let B = q * dux.y + r * duy.y;
  let m = inverseSqrt(max(max(dot(T, T), dot(B, B)), 1e-12));
  return normalize(N + (T * slope.x + B * slope.y) * m);
}
