// Irradiance volume lookup. Expects gi0..gi3 as texture_3d.
fn gi_coord(p: vec3f) -> vec3f {
  let h = 0.5 / F.gi_dim.xyz;
  return clamp((p - F.gi_min.xyz) / (F.gi_min.w * F.gi_dim.xyz), h, 1.0 - h);
}
// Diffuse radiance leaving a white surface facing n.
fn gi_diffuse(p: vec3f, n: vec3f) -> vec3f {
  let c = gi_coord(p);
  let w = vec4f(0.282095, 0.325735 * n);
  let r = textureSampleLevel(gi0, samp, c, 0.0);
  let g = textureSampleLevel(gi1, samp, c, 0.0);
  let b = textureSampleLevel(gi2, samp, c, 0.0);
  return max(vec3f(dot(r, w), dot(g, w), dot(b, w)), vec3f(0.0));
}
// Mean radiance over the sphere, for fog and particles.
fn gi_mean(p: vec3f) -> vec3f {
  let c = gi_coord(p);
  return max(vec3f(textureSampleLevel(gi0, samp, c, 0.0).x, textureSampleLevel(gi1, samp, c, 0.0).x, textureSampleLevel(gi2, samp, c, 0.0).x), vec3f(0.0)) * 0.282095;
}
