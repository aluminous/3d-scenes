// Fireflies: each wanders round its own spot near the ground and blinks to its own beat
#include falling
@compute @workgroup_size(64) fn cs_fireflies(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let seed = seeds[id.x];
  let a = seed.w * 70.0;
  let t = F.time;
  let b = F.cam.xz + (fract(seed.xz - F.cam.xz / 70.0) - 0.5) * 70.0
    + vec2f(sin(t * 0.45 + a) + sin(t * 1.1 + a * 3.0) * 0.35, cos(t * 0.38 + a * 1.7) + cos(t * 0.9 + a) * 0.35) * 1.3;
  let A = biome_a(b);
  let B = biome_b(b);
  if (fract(seed.w * 37.0) > B.r * 1.1 + A.r * 0.45 + A.b * 0.35 + B.g * 0.35) { return; }
  let y = max(height_at(b), 0.0) + 0.35 + seed.y * 2.6 + sin(t * 0.7 + a) * 0.35;
  let p = vec3f(b.x, y, b.y) - F.cam;
  let d = length(p);
  let blink = pow(saturate(sin(t * (0.9 + fract(seed.w * 7.0) * 0.7) + a)), 5.0);
  let w = max(0.026, F.pix * d * 2.2) + blur(d);
  let alpha = blink * F.amt_fire * min(1.0, 0.05 / w) * ramp(35.0, 26.0, d);
  let f = p / d;
  let side = normalize(cross(f, vec3f(0.0, 1.0, 0.0)));
  let area = Patch(p, side * w, cross(side, f) * w);
  if (alpha <= 0.002 || !in_view(area)) { return; }
  show(area, vec3f(0.75, 1.0, 0.16) * 0.16, alpha, vec3f(0.0));
}
@fragment fn fs_fireflies(v: Sprite) -> @location(0) vec4f {
  if (hidden(v)) { discard; }
  let r = length(v.q);
  let light = cover(v.color.rgb, v.color.a * exp(-r * r * 5.0) * ramp(1.0, 0.7, r));
  return vec4f(light.rgb, 0.0); // adds light and hides nothing
}
