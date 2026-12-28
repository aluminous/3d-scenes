
// For screens that can be brighter than a white page: how much brighter than this a place gets. The tone curve sees the light divided by that, which keeps its shape
// and its colors, and `brighter` puts it back once the values are those that a screen takes. It begins at twice the light of a white page and ends at four times.
fn above(light: vec3f) -> f32 {
  if !BRIGHTER { return 1.; }
  return 1. + 3.*smoothstep(1., 6., log2(max(dot(light, vec3f(1./3.)), 1e-6)));
}
fn brighter(shown: vec3f, by: f32) -> vec3f {
  if !BRIGHTER { return shown; }
  let c = max(shown, vec3f(0.));
  let light = by*select(pow((c + 0.055)/1.055, vec3f(2.4)), c/12.92, c <= vec3f(0.04045));
  return select(1.055*pow(max(light, vec3f(1e-6)), vec3f(1./2.4)) - 0.055, light*12.92, light <= vec3f(0.0031308));
}
