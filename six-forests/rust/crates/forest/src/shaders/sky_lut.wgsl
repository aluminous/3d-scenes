// The clear sky in every direction: azimuth across, elevation upwards, with most of the rows near the horizon
#include atmosphere
#include screen
@fragment fn fs_lut(v: Screen) -> @location(0) vec4f {
  let az = (v.uv.x - 0.5) * 2.0 * PI;
  let h = v.uv.y * 2.0 - 1.0;
  let el = sign(h) * h * h * PI * 0.5;
  let d = vec3f(cos(az) * cos(el), sin(el), sin(az) * cos(el));
  var c = scatter(d, F.s, F.sun_e) + afterglow(d, F.s);
  if (F.m.y > -0.1 && F.s.y < 0.1) { c += scatter(d, F.m, F.moon_e) * 0.55; }
  c += vec3f(0.0008, 0.0012, 0.0024) * (1.0 - 0.5 * abs(d.y)); // airglow
  if (d.y < 0.0) { c = mix(c, F.amb[3].rgb + c * 0.3, ramp(0.0, -0.25, d.y)); }
  return vec4f(min(c, vec3f(200.0)), 1.0);
}
