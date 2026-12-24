// Lookups into the sky tables for passes that shade things.

const AIR_FAR = 24.0; // km covered by the aerial perspective volume
const PANO_A = 0.55;

// Cloud panorama mapping: more texels towards the sea and near the horizon.
fn pano_uv(d: vec3f) -> vec2f {
  let az = atan2(d.x, -d.z);
  let e = max(asin(clamp(d.y, -1.0, 1.0)), 0.0) / (PI * 0.5);
  let v = (-PANO_A + sqrt(PANO_A * PANO_A + 4.0 * (1.0 - PANO_A) * e)) / (2.0 * (1.0 - PANO_A));
  return vec2f(0.5 + (az + 0.4 * sin(az)) / TAU, v);
}
fn pano_dir(uv: vec2f) -> vec3f {
  let m = (uv.x - 0.5) * TAU;
  var az = m / 1.4;
  for (var i = 0; i < 6; i++) { az -= (az + 0.4 * sin(az) - m) / (1.0 + 0.4 * cos(az)); }
  let e = (PANO_A * uv.y + (1.0 - PANO_A) * uv.y * uv.y) * PI * 0.5;
  return vec3f(sin(az) * cos(e), sin(e), -cos(az) * cos(e));
}

fn sky_uv(d: vec3f) -> vec2f {
  let az = atan2(d.x, -d.z) / TAU;
  let e = max(asin(clamp(d.y, -1.0, 1.0)), 0.0) / (PI * 0.5);
  return vec2f(fract(az + 1.0), sqrt(e) * (127.0 / 128.0) + 0.5 / 128.0);
}
const CLOUD_SHADOW_KM = 14.0;

// How far the clouds travel in a number of seconds.
fn cloud_drift(t: f32) -> vec2f { return F.wind.xy * 0.0075 * t; }

// Direction in which a cloud now seen along d stood when a panorama was painted at t0.
fn pano_dir_at(d: vec3f, t0: f32) -> vec3f {
  let s = 1.7 / max(d.y, 0.02);
  let m = cloud_drift(F.cam.w - t0);
  return normalize(vec3f(d.x * s - m.x, d.y * s, d.z * s - m.y));
}
