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

// Ice clouds nine kilometres up: thin strands drawn out by the wind, in loose groups with clear sky between them.
// All that is drawn depends on how far along the wind it is by steps of 1/200 km, so that it can go round after that.
// `fine`: the angle that a pixel covers. Returns how much of the sky behind is hidden.
fn cirrus(d: vec3f, fine: f32) -> f32 {
  let much = F.look.y;
  if (much <= 0.0 || d.y < 0.004) { return 0.0; }
  let far = 9.0 / (d.y + 0.035);
  let p = d.xz * far;
  let along = vec2f(0.94, 0.34);
  var q = vec2f(dot(p, along) - F.wind.w, dot(p, vec2f(-along.y, along.x)));
  // how fine it can be drawn there, in kilometres
  let foot = max(far * fine / (d.y + 0.20), 0.004);
  // broad waves bend the strands; the noise is too rough for that, and would curl them up like smoke
  let wave = sin(TAU * (q.x * vec4f(0.010, 0.015, 0.030, 0.055) + q.y * vec4f(0.006, -0.013, 0.021, -0.040)) + vec4f(0.0, 2.1, 4.0, 1.0));
  let broad = textureSampleLevel(t_noise, s_rep, q * vec2f(0.015, 0.021) + vec2f(0.13, 0.61), 3.0).r;
  let hook = textureSampleLevel(t_noise, s_rep, q * vec2f(0.050, 0.065) + vec2f(0.33, 0.08), 3.5).r;
  q.y += dot(wave, vec4f(3.4, 1.9, 1.2, 0.55)) + (hook - 0.5) * 1.4;
  let a = textureSampleLevel(t_noise, s_rep, q * vec2f(0.015, 0.070), max(log2(foot * 0.070 * 512.0), 1.5)).r;
  let b = textureSampleLevel(t_noise, s_rep, q * vec2f(0.030, 0.230) + 0.37, max(log2(foot * 0.230 * 512.0), 1.0)).r;
  let c = textureSampleLevel(t_noise, s_rep, q * vec2f(0.055, 0.710) + 0.11, max(log2(foot * 0.710 * 512.0), 0.5)).b;
  let group = smoothstep(0.70 - 0.42 * much, 1.02 - 0.42 * much, broad * 0.80 + a * 0.35);
  // thick heads fray into threads
  let body = a * 0.55 + b * 0.45;
  let threads = smoothstep(0.22, 0.85, body) * mix(1.0, smoothstep(0.15, 0.80, c), 0.65);
  return sat(group * (0.06 + 1.25 * threads)) * mix(0.50, 0.58, much) * smoothstep(0.004, 0.10, d.y);
}

// The sky `behind` with these clouds before it. They are white, and brighter around the sun.
fn clouded(behind: vec3f, d: vec3f, fine: f32) -> vec3f {
  let a = cirrus(d, fine);
  if (a <= 0.0) { return behind; }
  let mu = dot(d, F.sun.xyz);
  let glow = 0.075 + 0.030 * mu * mu + 0.030 * pow(max(1.5625 - 1.5 * mu, 0.14), -1.5);
  let light = mix(F.sun_col.rgb, vec3f(lum(F.sun_col.rgb)), 0.25) * glow;
  // low ones are seen through much air
  let clear = smoothstep(0.0, 0.30, d.y);
  return mix(behind, mix(behind * 1.12, light + behind * 0.30, 0.35 + 0.65 * clear), a);
}
