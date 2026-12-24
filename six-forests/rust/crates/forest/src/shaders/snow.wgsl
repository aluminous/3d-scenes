// Snowflakes, and loose snow that streams along the ground in a strong wind
#include falling
override WIDE = 56.0;  // the box of air that travels with the camera
override HIGH = 24.0;

@compute @workgroup_size(64) fn cs_flakes(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let seed = seeds[id.x];
  let k = fract(seed.w * 61.0);
  let k2 = fract(seed.w * 13.7);
  let a = seed.w * 60.0;
  let fall = 0.75 + 0.75 * k;
  let c = 0.8 + 0.4 * k2; // how readily it goes with the wind
  let tumble = min(F.fly * 0.07, 0.7);
  let box = vec3f(WIDE, HIGH, WIDE);
  let gone = vec3f(F.wind.x * F.flown * c, -fall * F.time, F.wind.y * F.flown * c);
  let q = vec2f(F.time * (0.9 + 0.6 * k2) + a, F.time * (0.7 + 0.5 * k) + a * 1.7);
  var p = F.cam + (fract(seed.xyz + (gone - F.cam) / box) - 0.5) * box;
  p += vec3f(sin(q.x) * 0.22, sin(q.y * 1.6) * 0.07 + tumble * sin(q.y * 1.9), cos(q.y) * 0.22);
  let pushed = F.wind.xy * F.wind.z * gust(p.xz) * 1.6;
  p += vec3f(pushed.x, 0.0, pushed.y);
  let canopy = biome_b(p.xz).b;
  let amount = max(F.amt_snow, F.rain * smoothstep(0.35, 0.7, cold(p.xz))) * (1.0 - 0.45 * canopy);
  if (fract(seed.w * 7.77) > amount || p.y < max(height_at(p.xz), 0.0)) { return; }

  let r = (0.0024 + 0.0056 * k2 * k2) * mix(1.4, 0.8, smoothstep(0.2, 1.0, F.wind.z));
  let d = distance(p, F.cam);
  let px = F.pix * d;
  let soft = blur(d);
  let w = sqrt(r * r + px * px * 0.45 + soft * soft);
  let v = vec3f(
    F.wind.x * F.fly * c + cos(q.x) * 0.2,
    -fall + tumble * 1.9 * (0.7 + 0.5 * k) * cos(q.y * 1.9),
    F.wind.y * F.fly * c - sin(q.y) * 0.2);
  let s = streak(p, v, w);
  let near = min(1.0, 1.15 * r * r / (w * w) + 0.25 * r / w) * ramp(WIDE * 0.5, WIDE * 0.36, distance(p.xz, F.cam.xz))
    * ramp(HIGH * 0.5, HIGH * 0.38, abs(p.y - F.cam.y)) * smoothstep(0.3, 0.9, d);
  let alpha = near / (1.0 + 0.34 * s.long);
  if (alpha <= 0.002 || !in_view(s.area)) { return; }
  show(s.area, lit(p, canopy, 0.13, 0.45, 5.0) * 1.4, alpha, vec3f(s.long, r / w, k * 6.0));
}
// shape: `Streak.long`, how sharp the flake is, a random number
@fragment fn fs_flakes(v: Sprite) -> @location(0) vec4f {
  if (hidden(v)) { discard; }
  let long = v.shape.x;
  let y = v.q.y * (long + 1.0);
  let q = vec2f(v.q.x, sign(y) * max(abs(y) - long, 0.0));
  let a = atan2(q.y, q.x + 1e-7); // not both zero, for which there is no angle
  let ragged = v.shape.y / (1.0 + long * 0.7);
  let rough = 0.20 * sin(a * 3.0 + v.shape.z) + 0.13 * sin(a * 7.0 + v.shape.z * 2.7) + 0.08;
  let r = length(q) * (1.0 + ragged * rough);
  let end = abs(v.q.y);
  // a fast flake is a soft smear that fades at both ends, a slow one keeps its ragged edge
  let shown = mix(ramp(1.0, 0.0, r), ramp(1.0, 0.5, r) * 0.9, ragged);
  return cover(v.color.rgb, v.color.a * shown * (1.0 - saturate(long * 0.5) * end * end * end * 0.85));
}

@compute @workgroup_size(64) fn cs_drift(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let seed = seeds[id.x];
  let k = 0.55 + 0.35 * fract(seed.w * 61.0);
  let b = F.cam.xz + (fract(seed.xy + (F.wind.xy * F.flown * k - F.cam.xz) / 30.0) - 0.5) * 30.0
    + vec2f(-F.wind.y, F.wind.x) * sin(F.time * 1.3 + seed.w * 50.0) * 0.25;
  let ground = height_at(b);
  let g = gust(b * 1.7);
  if (fract(seed.w * 7.77) > F.amt_drift * (0.25 + 1.3 * g) || ground < 0.05 || max(F.snow, cold(b)) < 0.35) { return; }
  let p = vec3f(b.x, max(ground, 0.0) + 0.02 + 0.5 * seed.z * seed.z * (0.4 + g), b.y);
  let climb = (height_at(b + F.wind.xy * 0.5) - ground) * 2.0;
  let v = vec3f(F.wind.x, climb, F.wind.y) * F.fly * k;
  let d = distance(p, F.cam);
  let px = F.pix * d;
  let soft = blur(d);
  let w = sqrt(0.000025 + px * px * 0.5 + soft * soft);
  let alpha = 0.32 * min(1.0, 0.006 / w) * ramp(15.0, 9.0, d) * smoothstep(0.3, 0.9, d);
  let s = streak(p, v, w);
  if (alpha <= 0.002 || !in_view(s.area)) { return; }
  show(s.area, lit(p, biome_b(b).b, 0.13, 0.35, 5.0), alpha, vec3f(s.long, 0.0, 0.0));
}
