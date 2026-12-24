// Light on things that float in the air: fog, cloud, drops and flakes
#include common
// How much light goes on at an angle of cosine c (Henyey and Greenstein); g is -1 for thrown back, 1 for straight on
fn hg(c: f32, g: f32) -> f32 { return (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5)); }
fn phase(c: f32) -> f32 { return mix(hg(c, 0.71), hg(c, -0.15), 0.42); }
// How much sun gets past the trees to P: a single look at the shadow maps
fn sun_tap(P: vec3f) -> f32 {
  if (F.shadow_on < 0.5) { return 1.0; }
  let c = (F.m0 * vec4f(P, 1.0)).xyz;
  if (edge(c.xy, c.z) < 0.49) { return shadow_tap(t_s0, c); }
  let f = (F.m1 * vec4f(P, 1.0)).xyz;
  if (edge(f.xy, f.z) < 0.49) { return shadow_tap(t_s1, f); }
  return 0.6;
}
