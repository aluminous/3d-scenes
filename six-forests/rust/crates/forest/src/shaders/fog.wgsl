// Lays the air over the picture: the half-size walk through it, plain fog beyond that, and the rainbow
#include haze
#include view
#include screen
@group(1) @binding(0) var t_water: texture_2d<f32>;  // alpha: distance, passed on as it is
@group(1) @binding(1) var t_air: texture_2d<f32>;

// The half-size picture of the air at uv, from those of its pixels that lie about as far away
fn air_at(uv: vec2f, dist: f32) -> vec4f {
  let size = vec2f(textureDimensions(t_air));
  let p = uv * size - 0.5;
  var sum = vec4f(0.0);
  var weight = 0.0;
  for (var y = -1; y <= 2; y++) {
    for (var x = -1; x <= 2; x++) {
      let q = floor(p) + vec2f(f32(x), f32(y));
      let u = (q + 0.5) / size;
      let far = abs(textureLoad(t_water, texel(u, F.res), 0).a);
      let near = max(vec2f(0.0), 2.0 - abs(q - p));
      let k = near.x * near.y / (0.04 + abs(far - dist) / (dist * 0.08 + 0.3));
      sum += textureLoad(t_air, texel(u, size), 0) * k;
      weight += k;
    }
  }
  return sum / weight;
}
// Fog from where the walk ended to the place seen
fn beyond(color: vec3f, d: vec3f, dist: f32) -> vec3f {
  let far = dist - F.vol_max;
  if (far <= 0.0) { return color; }
  let H = F.fog.y;
  let y = max(F.cam.y + d.y * F.vol_max, 0.0);
  var depth = far * exp(-y / H);
  if (abs(d.y) >= 1e-3) { depth = H * (exp(-y / H) - exp(-max(y + d.y * far, 0.0) / H)) / d.y; }
  let glow = F.sun * phase(dot(d, F.l)) * 0.75 * (1.0 - 0.7 * F.cover) * smoothstep(-0.05, 0.08, F.l.y);
  let c = mix(glow + F.fog_amb + F.flash * 0.12, color, exp(-max(depth, 0.0) * F.fog.x));
  if (dist >= 8000.0) { return c; }
  // clean air turns distant hills blue
  let sky = sky_lut(normalize(vec3f(d.x, max(d.y, 0.02) + 0.02, d.z)));
  let blue = mix(sky, F.fog_amb * 1.6, smoothstep(0.3, 0.9, F.cover));
  return mix(blue, c, exp(-far * vec3f(5.8, 12.0, 24.0) * 1.05e-5));
}
// Red, green and blue bands, one beside the other, across a bow in which x runs from 0 to 1
fn bands(x: f32, sharp: f32) -> vec3f {
  let q = (x - vec3f(0.92, 0.52, 0.14)) * sharp;
  return exp(-q * q);
}
fn rainbow(d: vec3f, dist: f32) -> vec3f {
  let a = degrees(acos(clamp(dot(d, -F.s), -1.0, 1.0)));
  let bow = bands((a - 40.4) / 2.1, 3.6) + 0.34 * bands((53.4 - a) / 3.2, 3.4) + 0.05 * ramp(41.0, 20.0, a);
  return bow * F.bow * F.sun * 0.05 * smoothstep(25.0, 220.0, dist) * smoothstep(-0.12, 0.03, d.y);
}
@fragment fn fs_fog(v: Screen) -> @location(0) vec4f {
  let seen = textureLoad(t_water, vec2i(v.pos.xy), 0);
  let dist = abs(seen.a);
  let d = look(v.uv);
  let air = air_at(v.uv, dist);
  var c = beyond(seen.rgb, d, dist) * air.a + air.rgb;
  if (F.bow > 0.001) { c += rainbow(d, dist); }
  return vec4f(clamp(c, vec3f(0.0), vec3f(400.0)), seen.a);
}
