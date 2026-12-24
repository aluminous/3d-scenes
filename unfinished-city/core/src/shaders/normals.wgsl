// Directions folded into two numbers from 0 to 1.
fn fold(v: vec3f) -> vec2f {
  let n = v / (abs(v.x) + abs(v.y) + abs(v.z));
  let turned = (1.0 - abs(n.zx)) * select(vec2f(-1.0), vec2f(1.0), n.xz >= vec2f(0.0));
  return select(turned, n.xz, n.y >= 0.0) * 0.5 + 0.5;
}
fn unfold(f: vec2f) -> vec3f {
  let e = f * 2.0 - 1.0;
  let y = 1.0 - abs(e.x) - abs(e.y);
  let turned = (1.0 - abs(e.yx)) * select(vec2f(-1.0), vec2f(1.0), e >= vec2f(0.0));
  let xz = select(turned, e, y >= 0.0);
  return normalize(vec3f(xz.x, y, xz.y));
}
