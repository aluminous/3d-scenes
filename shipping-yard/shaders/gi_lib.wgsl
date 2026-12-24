// Irradiance volume lookup. Expects gi0, gi1 and gi2 as texture_3d.

// Where to look up the light at p. In open container k that is on its middle line, among the
// probes between floor and roof: those behind its thin walls stand in the open.
fn gi_place(p: vec3f, k: i32) -> vec3f {
  if (k < 0) { return p; }
  let roof = (F.open[2 * k + 1].z - F.gi_min.y) / F.gi_min.w - 0.5;
  let layers = vec2f(ceil(roof - BOX_H / F.gi_min.w), floor(roof));
  let y = F.gi_min.y + (layers + 0.5) * F.gi_min.w;
  // a whole step off the rear wall, or probes behind it still count
  return off_walls(p, k, F.gi_min.w + 0.15, 0.0, y.x, y.y);
}
struct Around { r: vec4f, g: vec4f, b: vec4f };
fn gi_coord(p: vec3f) -> vec3f {
  let h = 0.5 / F.gi_dim.xyz;
  var c = (p - F.gi_min.xyz) / (F.gi_min.w * F.gi_dim.xyz);
  // beyond the yard the sky opens up, as it does for the upper probes
  let out = abs(c.xz - 0.5) - 0.5;
  c.y += 3.0 * max(max(out.x, out.y), 0.0);
  return clamp(c, h, 1.0 - h);
}
fn gi_around(p: vec3f) -> Around {
  let c = gi_coord(p);
  return Around(textureSampleLevel(gi0, samp, c, 0.0), textureSampleLevel(gi1, samp, c, 0.0), textureSampleLevel(gi2, samp, c, 0.0));
}
// Diffuse radiance leaving a white surface facing n. Never less than a part of the mean:
// where light comes from one side only, the far side would drop below zero, colour by colour.
fn gi_facing(a: Around, n: vec3f) -> vec3f {
  let w = vec4f(0.282095, 0.325735 * n);
  return max(vec3f(dot(a.r, w), dot(a.g, w), dot(a.b, w)), vec3f(a.r.x, a.g.x, a.b.x) * 0.04);
}
fn gi_diffuse(p: vec3f, n: vec3f) -> vec3f { return gi_facing(gi_around(p), n); }
// Mean radiance over the sphere, for fog and particles.
fn gi_mean(p: vec3f) -> vec3f {
  let c = gi_coord(p);
  return max(vec3f(textureSampleLevel(gi0, samp, c, 0.0).x, textureSampleLevel(gi1, samp, c, 0.0).x, textureSampleLevel(gi2, samp, c, 0.0).x), vec3f(0.0)) * 0.282095;
}
