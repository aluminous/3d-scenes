// Rain too far off to draw drop by drop: thin streaks on five shells around the camera, hidden by whatever is nearer
#include common
#include view
#include screen
#include behind
// How much the streaks of one shell cover at P, R metres away. The shell stands D metres from the camera, `azimuth`
// runs round it from 0 to 1, and `tangent` points that way
fn shell(i: f32, P: vec3f, D: f32, R: f32, azimuth: f32, tangent: vec2f) -> f32 {
  let columns = floor(6.28318 * D / (0.10 + 0.011 * D));
  let width = 6.28318 * D / columns;
  let lean = dot(F.wind.xy * F.wind.z * 0.16 * (0.45 + 1.1 * gust(P.xz)), tangent);
  let u = azimuth * columns + lean * (P.y - F.cam.y) / width;
  let column = wrap(floor(u), columns);
  let h = hash32(vec2f(column, i * 7.3 + 1.7));
  let gap = 1.1 + 0.9 * h.y;
  let v = (P.y + 8.4 * (0.85 + 0.3 * h.x) * F.time) / gap + h.z * 17.0;
  let row = floor(v);
  let g = hash32(vec2f(column + wrap(row, 997.0) * 1.37, wrap(row, 991.0) * 0.73 + i * 3.1));
  let px = F.pix * R;
  let w = sqrt(0.0000022 + px * px * 0.55);
  let x = abs(fract(u) - 0.2 - 0.6 * g.x) * width / w;
  let long = min(0.34 / gap, 0.7);
  let y = (fract(v) - g.y * (1.0 - long)) / long;
  let streak = max(1.0 - x * x, 0.0) * saturate(y * 4.0) * saturate((1.0 - y) * 4.0);
  if (streak <= 0.0) { return 0.0; }
  let falls = step(g.z, F.amt_rain * (1.0 - 0.5 * biome_b(P.xz).b)) * step(biome_a(P.xz).a, 0.5);
  let sheet = 0.35 + 1.3 * smoothstep(0.38, 0.62, noise(vec3f(P.xz * 0.010 - F.gust.xz * 0.010, 0.13)).r);
  return streak * falls * sheet * 0.0030 / w * exp(-R * 0.006);
}
@fragment fn fs_veil(v: Screen) -> @location(0) vec4f {
  let d = look(v.uv);
  let level = length(d.xz);
  if (level < 0.12) { discard; }
  let azimuth = atan2(d.z, d.x) / 6.28318 + 0.5;
  let sight = scene_distance(v.pos);
  var a = 0.0;
  for (var i = 0; i < 5; i++) {
    let D = 13.0 * pow(1.62, f32(i));
    let R = D / level;
    let vis = smoothstep(0.0, D * 0.22, sight - R);
    if (vis <= 0.0) { break; }
    a += vis * shell(f32(i), F.cam + d * R, D, R, azimuth, vec2f(-d.z, d.x) / level);
  }
  a = min(a * smoothstep(0.12, 0.4, level) * 0.62, 0.6);
  if (a < 0.002) { discard; }
  let c = F.amb[2].rgb * 0.8 + (F.amb[0].rgb + F.amb[1].rgb + F.amb[4].rgb + F.amb[5].rgb) * 0.08
    + F.sun * (0.02 + 1.3 * pow(max(dot(d, F.l), 0.0), 7.0)) * (1.0 - 0.8 * F.cover)
    + F.flash * vec3f(0.8, 0.9, 1.2) * 0.7;
  return vec4f(c * a, a);
}
