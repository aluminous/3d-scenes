// The mountains past the edge of the map: forest at their feet, then meadows, scree and rock, and snow where it holds
#include common
#include soil
#include ring
@group(2) @binding(0) var t_rise: texture_2d<f32>;    // height in metres
@group(2) @binding(1) var t_carved: texture_2d<f32>;  // slope x and z, above 0.5 in hollows, share of the sky in view
override SECTORS: f32;  // the ring is drawn in so many pieces
const ROCK = 3;

struct Far { @builtin(position) pos: vec4f, @location(0) P: vec3f, @location(1) uv: vec2f }
// at: place in a sector, x round the horizon and z outwards, both from 0 to 1
@vertex fn vs_mountains(@location(0) at: vec3f, @builtin(instance_index) sector: u32) -> Far {
  let uv = vec2f((f32(sector) + at.x) / SECTORS, at.z);
  let p = ring_place(uv);
  let P = vec3f(p.x, textureSampleLevel(t_rise, s_sky, uv, 0.0).r, p.y);
  return Far(F.view_proj * vec4f(P, 1.0), P, uv);
}

// How much of the sun gets past the other mountains
fn ridge_shadow(P: vec3f) -> f32 {
  let flat = max(length(F.l.xz), 0.02);
  let climb = max(F.l.y, 0.0) / flat;
  var top = -1.0;
  var s = 35.0;
  for (var i = 0; i < 12; i++) {
    let y = textureSampleLevel(t_rise, s_sky, ring_uv(P.xz + F.l.xz / flat * s), 0.0).r;
    top = max(top, (y - P.y) / s);
    s *= 1.45;
  }
  return 1.0 - smoothstep(-0.03, 0.03, top - climb);
}

// The scan of rock on the plane that a slope faces most, so many times per metre: colour and height, slope
struct Stone { color: vec4f, slope: vec2f }
fn stone(uv: vec2f, x: vec2f, y: vec2f, k: f32) -> Stone {
  let c = textureSampleGrad(t_soil, s_soil, uv * k, ROCK, x * k, y * k);
  let n = textureSampleGrad(t_soil_n, s_soil, uv * k, ROCK, x * k, y * k);
  return Stone(vec4f(pow(c.rgb, vec3f(2.2)), c.a), n.xy * 2.0 - 1.0);
}

@fragment fn fs_mountains(v: Far) -> @location(0) vec4f {
  let P = v.P;
  let gx = dpdx(P) * F.sharp;
  let gy = dpdy(P) * F.sharp;
  let carved = textureSampleBias(t_carved, s_sky, v.uv, F.bias);
  let N0 = unpack_slope(carved.xy, 0.02);
  let hollow = carved.z * 2.0 - 1.0;
  let steep = 1.0 - N0.y;
  let broad = noise(oblique(P.xz * 0.0023)).r - 0.5;
  let fine = noise(oblique(P.xz * 0.021)).r - 0.5;

  // Rock, seen from the side that faces us most
  let facing_x = abs(N0.x) > abs(N0.z);
  let uv = select(P.xy, P.zy, facing_x);
  let ux = select(gx.xy, gx.zy, facing_x);
  let uy = select(gy.xy, gy.zy, facing_x);
  let large = stone(uv, ux, uy, 1.0 / 130.0);
  let small = stone(uv + 7.0, ux, uy, 1.0 / 31.0);
  let height = large.color.a * 0.6 + small.color.a * 0.4;
  let tilt = (large.slope + small.slope * 0.7) * smoothstep(0.12, 0.40, steep);
  let N1 = normalize(N0 + select(vec3f(tilt, 0.0), vec3f(0.0, tilt.yx), facing_x) * 0.9);
  let grain = luminance(large.color.rgb * 0.5 + small.color.rgb * 0.5);
  let layers = noise(vec3f(P.y * 0.011 + fine * 0.12, broad * 0.5, 0.4)).r;
  var alb = mix(vec3f(0.105, 0.100, 0.097), vec3f(0.215, 0.205, 0.195), smoothstep(0.35, 0.65, layers)) * (0.45 + grain * 3.0);

  // Scree below it, then grass, and trees at the foot
  let loose = 1.0 - smoothstep(0.20, 0.34, steep + (height - 0.5) * 0.22 - hollow * 0.06);
  alb = mix(alb, vec3f(0.19, 0.18, 0.165) * (0.8 + fine), loose);
  let meadow = loose * (1.0 - smoothstep(170.0, 230.0, P.y + broad * 130.0 + fine * 60.0));
  alb = mix(alb, mix(vec3f(0.085, 0.092, 0.032), vec3f(0.13, 0.115, 0.045), saturate(0.5 + broad * 2.0)), meadow * 0.9);
  let tops = smoothstep(0.30, 0.70, noise(P * vec3f(0.083, 0.031, 0.083)).g);
  let wood = (1.0 - smoothstep(0.32, 0.40, steep + fine * 0.15 + tops * 0.06))
    * (1.0 - smoothstep(160.0, 174.0, P.y + broad * 150.0 + fine * 70.0 - hollow * 30.0 + tops * 40.0));
  alb = mix(alb, mix(vec3f(0.012, 0.021, 0.011), vec3f(0.042, 0.062, 0.024), tops), wood);

  // Snow lies on what is not too steep and fills the hollows
  let line = 165.0 - 220.0 * F.snow;
  let holds = 1.0 - smoothstep(0.15, 0.27, steep + (height - 0.5) * 0.34 - hollow * 0.10);
  let snow = holds * smoothstep(-16.0, 16.0, P.y - line + hollow * 55.0 + broad * 110.0 + fine * 60.0)
    * (1.0 - wood * smoothstep(0.15, 0.55, tops));
  alb = mix(alb, vec3f(0.80, 0.84, 0.90), snow);
  let N = normalize(mix(N1, N0, max(snow, wood)));

  let ao = carved.a * mix(1.0, 0.55 + 0.45 * tops, wood) * mix(0.6 + 0.4 * height, 1.0, max(snow, loose));
  return vec4f(shade(P, N, alb, 1.0, 0.0, alb, ao, cloud_shadow(P) * ridge_shadow(P)), 1.0);
}
