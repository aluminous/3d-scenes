// For every spot on the map, the height below which the hills hide the sun. Next to it goes the height of the land, so
// that whoever can do with a rough one gets both at once
#include common
#include screen
@fragment fn fs_hills(v: Screen) -> @location(0) vec4f {
  let p = v.uv * HALF * 2.0 - HALF;
  let climb = max(F.l.y, 0.02) / max(length(F.l.xz), 0.02);
  let d = normalize(F.l.xz + 1e-5);
  var top = -50.0;
  var s = 6.0;
  for (var i = 0; i < 44; i++) {
    let q = p + d * s;
    if (max(abs(q.x), abs(q.y)) > HALF) { break; }
    top = max(top, height_at(q) - s * climb);
    s += 4.0 + s * 0.055;
  }
  return vec4f(top, height_at(p - 1.5), 0.0, 1.0); // `hills` looks 1.5 m beside the middle of a texel
}
