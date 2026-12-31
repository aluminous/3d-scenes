// What every solid thing writes for the light: root of the colour and occlusion; normal, roughness and class; how much light
// shines through, wetness, a spare and how open the sky is; motion. Pictures of twigs say in place of wetness that sunlight
// gets in between them.
struct GOut { @location(0) albedo: vec4f, @location(1) nrm: vec4f, @location(2) extra: vec4f, @location(3) vel: vec2f };

fn g_out(alb: vec3f, ao: f32, n: vec3f, rough: f32, cls: u32, thin: f32, wet: f32, open: f32, vel: vec2f) -> GOut {
  return GOut(vec4f(sqrt(sat3(alb)), ao), vec4f(oct_enc(n), rough, f32(cls) / 3.0), vec4f(thin, wet, 0.0, open), vel);
}
