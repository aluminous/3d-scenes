// Leaves and petals on the wind, tumbling as they come down
#include falling
#include plants

@compute @workgroup_size(64) fn cs_leaves(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= list.seeds) { return; }
  let seed = seeds[id.x];
  let k = fract(seed.w * 17.0);
  let k2 = fract(seed.w * 53.0);
  let a = seed.w * 80.0;
  let box = vec3f(38.0, 15.0, 38.0);
  let blown = F.drift * (1.5 + 0.9 * k2) + F.wind.xy * 0.15 * F.time;
  let gone = vec3f(blown.x, -(0.7 + 0.55 * k) * F.time, blown.y);
  var p = F.cam + (fract(seed.xyz + (gone - F.cam) / box) - 0.5) * box;
  let ground = max(height_at(p.xz), 0.0);
  let sway = vec2f(sin(F.time * 1.4 + a), cos(F.time * 1.1 + a * 1.3)) * (0.35 + 0.4 * k)
    + F.wind.xy * gust(p.xz) * F.wind.z * 2.2;
  p += vec3f(sway.x, 0.0, sway.y);
  p.y += sin(F.time * 2.2 + a * 2.0) * 0.12 + F.wind.z * F.wind.z * gust(p.xz * 1.7) * 1.1 * step(0.6, k2);

  // the woods around decide how many leaves there are, and of which kind
  let A = biome_a(p.xz);
  let B = biome_b(p.xz);
  let amount = (A.g * 0.75 + A.b * 0.45 + B.g * 1.4) * (0.02 + F.wind.z * 0.82);
  if (k2 > amount || p.y < ground + 0.02) { return; }
  let pick = fract(seed.w * 911.0) * (A.g + A.b + B.g + 0.0001);
  let maple = pick < A.g;
  let petal = pick >= A.g + A.b;

  let t1 = F.time * (2.0 + k * 3.5) + a;
  let t2 = F.time * (1.3 + k2) + a * 2.0;
  let X = vec3f(cos(t1), sin(t1) * sin(t2), sin(t1) * cos(t2));
  let Y = normalize(cross(X, vec3f(sin(t2), cos(t2), 0.3)));
  var N = cross(X, Y);
  let d = distance(p, F.cam);
  let size = select(select(0.032, 0.052, maple), 0.015, petal) * (0.75 + 0.5 * k);
  let shown = max(size, F.pix * d * 1.5);
  let alpha = ramp(19.0, 13.0, d) * smoothstep(0.5, 1.2, d) * min(1.0, 0.25 + 0.9 * size / shown);
  let area = Patch(p - F.cam + N * 0.15 * shown, X * shown, Y * shown);
  if (alpha <= 0.002 || !in_view(area)) { return; }

  if (dot(N, F.cam - p) < 0.0) { N = -N; } // the side that faces the camera
  let nl = dot(N, F.l);
  let through = max(-nl, 0.0) * select(0.22, 0.34, petal)
    + pow(max(dot(normalize(p - F.cam), F.l), 0.0), 4.0) * select(0.30, 0.55, petal);
  var color = select(vec3f(0.7 + 0.5 * k), mix(vec3f(0.72, 0.40, 0.47), vec3f(0.86, 0.66, 0.70), k), petal);
  color *= ambient(N) * (1.0 - 0.4 * B.b) * select(1.0, 1.25, petal) + F.flash * vec3f(0.75, 0.85, 1.2) * 0.5
    + F.sun * sun_tap(p) * cloud_shadow(p) * terrain_shadow(p) * (max(nl, 0.0) * 0.32 + through);
  let cell = i32(fract(seed.w * 331.0) * select(5.99, 15.99, maple));
  let layer = select(select(SMALL, MAPLES, maple), PETAL, petal);
  show(area, color, alpha, vec3f(on_sheet(cell), f32(layer)));
}
// shape: place of the leaf on its sheet, and the layer
@fragment fn fs_leaves(v: Sprite) -> @location(0) vec4f {
  let layer = i32(v.shape.z + 0.5);
  let petal = layer == PETAL;
  let t = textureSample(t_leaf, s_leaf, select(v.shape.xy + v.q * 0.12, v.q * 0.5 + 0.5, petal), layer);
  if (hidden(v)) { discard; }
  let tint = select(pow(t.rgb, vec3f(2.2)), vec3f(mix(0.45, 1.45, t.r)), petal);
  return cover(v.color.rgb * tint, v.color.a * smoothstep(0.35, 0.6, t.a));
}
