// Lookups into the sky tables for passes that shade things.

const AIR_FAR = 24.0; // km covered by the aerial perspective volume

fn sky_uv(d: vec3f) -> vec2f {
  let az = atan2(d.x, -d.z) / TAU;
  let e = max(asin(clamp(d.y, -1.0, 1.0)), 0.0) / (PI * 0.5);
  return vec2f(fract(az + 1.0), sqrt(e) * (127.0 / 128.0) + 0.5 / 128.0);
}

// Small panorama for reflections: more texels near the horizon.
fn env_uv(d: vec3f) -> vec2f {
  let e = max(asin(clamp(d.y, -1.0, 1.0)), 0.0) / (PI * 0.5);
  return vec2f(0.5 + atan2(d.x, -d.z) / TAU, sqrt(e));
}
fn env_dir(uv: vec2f) -> vec3f {
  let az = (uv.x - 0.5) * TAU; let e = uv.y * uv.y * PI * 0.5;
  return vec3f(sin(az) * cos(e), sin(e), -cos(az) * cos(e));
}
