// The night sky in one direction: stars, and the Milky Way with its warm core and torn dust lanes.
// soft spreads the light out, for reflections in moving water
#include common
fn star_layer(s: vec3f, n: f32, p: f32, soft: f32, k: f32) -> vec3f {
  let q = s * n;
  let i = floor(q);
  let r = hash32(i.xy + i.z * 71.7);
  if (r.x > p) { return vec3f(0.0); }
  var f = fract(q) - 0.5 - (r.zxy - 0.5) * 0.6;
  f -= s * dot(f, s);
  let u = fract(r.y * 7.13 + r.z * 3.7) + 0.0025;
  // One star in ten is ten times brighter
  let a = max(F.pix * 0.60, 0.00050) * (1.0 + 0.55 * (1.0 - smoothstep(0.004, 0.07, u))) * soft * n;
  let twinkle = 0.8 + 0.2 * sin(F.time * (3.0 + r.z * 5.0) + r.y * 60.0);
  let tint = mix(vec3f(1.0, 0.72, 0.5), vec3f(0.66, 0.8, 1.25), smoothstep(0.1, 0.75, r.z));
  return exp(-dot(f, f) / (a * a)) * k * pow(u, -0.95) * twinkle * tint;
}
fn night_sky(d: vec3f, soft: f32) -> vec3f {
  let s = F.star * d;
  const G = vec3f(-0.2927, 0.8582, -0.4217); // pole of the galaxy
  const K = vec3f(0.9475, 0.3196, -0.0073);  // its heart
  let b = dot(s, G); // height above the disc
  let k = dot(s, K) / sqrt(max(1.0 - b * b, 1e-4));
  let core = exp((k - 1.0) * 3.2);
  let n1 = noise(s * 0.83 + 0.17).r;
  let n2 = noise(s * 2.3 + n1 * 0.3).r;
  let n3 = noise(s.zxy * 5.3 + n2 * 0.25).r;
  let n4 = noise(s.yzx * 12.7 + n3 * 0.3).r;
  let n5 = noise(s.xzy * 31.0 + n4 * 0.35).r;
  var n6 = 0.5;
  if (soft <= 1.5) { n6 = noise(s.zyx * 79.0).r; }
  let f1 = n2 * 0.34 + n3 * 0.28 + n4 * 0.20 + n5 * 0.12 + n6 * 0.06;
  let f2 = n3 * 0.36 + n4 * 0.30 + n5 * 0.22 + n6 * 0.12;
  let bw = b + (n1 - 0.5) * 0.09;
  let w = mix(0.105, 0.20, core);
  let disc = exp(-pow(abs(bw) / w, 1.6));                   // the thin disc
  let bulge = exp(-b * b * 22.0 - (1.0 - k) * 5.5);         // and the bright bulge at its centre
  // Dust hangs in veins that branch away from the mid-plane
  let vein = 1.0 - abs(n3 * 0.55 + n4 * 0.45 - 0.5) * 3.6 - abs(n5 - 0.5) * 0.5;
  let r1 = (bw + 0.010 + (n2 - 0.5) * 0.20) / mix(0.020, 0.036, core);
  let r2 = (bw - 0.056 - (n1 - 0.5) * 0.22) / 0.018;
  let rift = exp(-r1 * r1) * smoothstep(0.22, 0.55, n1 * 0.5 + n3 * 0.5) + 0.75 * exp(-r2 * r2) * core;
  let dust = saturate(rift * (0.45 + 0.9 * smoothstep(0.30, 0.66, f2))) * 0.9
    + disc * saturate(vein) * (0.22 + 0.65 * core) * (1.0 - saturate(abs(b) * 3.4));
  let lum = (disc * (0.22 + 0.55 * core) + bulge * 1.5) * (0.45 + 1.1 * smoothstep(0.28, 0.70, f1));
  let glow = lum * exp(-dust * 2.3);
  var tint = mix(vec3f(0.50, 0.72, 1.22), vec3f(1.52, 0.84, 0.36), saturate(core * 1.15 + bulge * 0.6 - abs(b) * 1.4));
  tint = mix(tint, vec3f(1.75, 0.46, 0.20), saturate(dust * 0.6) * core); // light through dust turns rusty
  tint = mix(tint, vec3f(1.9, 0.34, 0.66), smoothstep(0.60, 0.70, n4 * 0.55 + n5 * 0.30 + n3 * 0.15) * disc * 0.7);
  var c = tint * glow * (0.55 + 0.45 * glow) * 0.0155 * F.dark * F.dark;
  var st = star_layer(s, 96.0, 0.16, soft, 0.0024);
  if (soft < 1.5) {
    st += star_layer(s, 210.0, 0.10 + 0.30 * glow, soft, 0.0011);
    st += star_layer(s, 430.0, 0.04 + 0.60 * glow, soft, 0.0010);
  }
  c += st * pow(F.dark, 1.5);
  return c * smoothstep(-0.02, 0.24, d.y);
}
