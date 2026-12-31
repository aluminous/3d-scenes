#include hash
// What water cuts into a slope: waves one cell long, lined up `across` it. Each cell has a phase of its own, so that they
// branch and end. Height from -1 to 1, and its slope. `gullies` in grow/src/world/rim.rs is the same for single places: what stands
// on the rim goes by that
fn gullies(p: vec2f, across: vec2f) -> vec3f {
  const REACH = 1.15;
  let cell = floor(p);
  var sum = vec3f(0.0);
  var total = 0.0;
  for (var k = 0; k < 9; k++) {
    let c = cell + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let away = p - c - 0.5 - (hash32(c + 7.3).xy - 0.5) * 0.7;
    let near = max(1.0 - dot(away, away) / (REACH * REACH), 0.0);
    let turn = dot(away, across) * 2.0 * PI;
    sum += near * near * vec3f(cos(turn), -sin(turn) * 2.0 * PI * across);
    total += near * near;
  }
  return sum / total;
}
