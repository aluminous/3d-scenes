// The sky behind everything: air, stars, aurora, moon, sun, and the clouds in front of them
#include night
#include view
#include screen
fn aurora(d: vec3f, dither: f32) -> vec3f {
  var c = vec3f(0.0);
  for (var i = 0; i < 22; i++) {
    let t = (1.0 + f32(i) * 0.055 + dither * 0.055) / (d.y + 0.08);
    let p = d.xz * t * 0.30;
    let w = noise(vec3f(p * 0.55 + F.time * 0.0016, F.time * 0.004)).r;
    let rays = 0.35 + 0.65 * pow(noise(vec3f(p * 5.5, F.time * 0.02)).r, 1.5) * 1.7;
    let z = f32(i) / 22.0;
    c += pow(saturate(1.0 - abs(w - 0.5) * 10.0), 3.0) * rays
      * mix(vec3f(0.12, 1.0, 0.45), vec3f(0.55, 0.18, 0.95), z * z) * (1.0 - z) * exp(-z * 1.6);
  }
  return c * 0.016 * F.aurora * smoothstep(0.04, 0.3, d.y);
}
fn moon(d: vec3f) -> vec3f {
  if (dot(d, F.m) <= 0.99985 || F.m.y <= -0.05) { return vec3f(0.0); }
  let t = normalize(cross(F.m, vec3f(0.0, 1.0, 0.0)));
  let q = vec2f(dot(d, t), dot(d, cross(t, F.m))) / 0.0172;
  let r = dot(q, q);
  if (r >= 1.0) { return vec3f(0.0); }
  let n = vec3f(q, sqrt(1.0 - r));
  let light = saturate(dot(n, normalize(vec3f(0.35, 0.2, 0.9))));
  let seas = 0.55 + 0.75 * smoothstep(0.35, 0.65, noise(n * 0.55 + 0.2).r);
  let shown = ramp(1.0, 0.93, r) * smoothstep(-0.02, 0.08, F.m.y) * (0.25 + F.night);
  return vec3f(1.0, 0.96, 0.88) * light * seas * 0.42 * shown;
}
fn sun(d: vec3f) -> vec3f {
  let a = acos(clamp(dot(d, F.s), -1.0, 1.0)) / 0.0088;
  if (a >= 1.0) { return vec3f(0.0); }
  return F.sun_disc * (420.0 * pow(1.0 - a * a * 0.8, 0.45)) * smoothstep(-0.02, 0.0, d.y);
}
// The cloud dome in direction d. It is a small picture, so finer noise frays the edges of the clouds here
fn clouds(d: vec3f) -> vec4f {
  let p = F.cam.xz + d.xz / max(d.y, 0.05) * 1080.0 - F.gust.xz * 6.0;
  let e1 = vec3f(
    noise(oblique(p * 0.0031)).r,
    noise(oblique(p.yx * 0.0033) + 0.37).r,
    noise(oblique(p * 0.0083) + 0.61).r) - 0.5;
  let e2 = noise(oblique(p * 0.0131 + e1.xy * 0.3) + F.time * 0.002).r;
  let k = cloud_dome(normalize(d + vec3f(e1.x, 0.0, e1.y) * 0.045 * min(d.y * 3.0, 1.0)));
  let clear = saturate(k.a + (e2 * 0.5 + e1.z * 0.55 + 0.25 - 0.52) * 4.0 * k.a * (1.0 - k.a) * 0.95);
  var light = k.rgb * (1.0 - clear) / max(1.0 - k.a, 0.02);
  if (F.flash > 0.004) {
    let q = max(dot(d, normalize(vec3f(F.flash_dir.x, 0.42, F.flash_dir.z))), 0.0);
    let w = noise(vec3f(d.xz / (d.y + 0.25) * 0.22, 0.4)).r;
    light += (1.0 - clear) * F.flash * vec3f(1.5, 1.75, 2.5) * (0.10 + 1.5 * pow(q, 9.0)) * smoothstep(0.25, 0.75, w);
  }
  return vec4f(light, clear);
}
@fragment fn fs_sky(v: Screen) -> @location(0) vec4f {
  let d = normalize(place(v.uv, 1.0));
  var c = sky_lut(d);
  if (F.dark > 0.01 && d.y > -0.05) {
    c += night_sky(d, 1.0);
    if (F.aurora > 0.01 && d.y > 0.04) { c += aurora(d, ign(v.pos.xy)); }
  }
  c += moon(d) + sun(d);
  if (d.y > 0.0) {
    let k = clouds(d);
    let f = smoothstep(0.0, 0.035, d.y);
    c = c * mix(1.0, k.a, f) + k.rgb * f;
  } else {
    c = mix(c, F.amb[2].rgb * 0.35, 0.2);
  }
  return vec4f(min(c, vec3f(600.0)), 1.0);
}
