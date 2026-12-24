// Bound where the world is drawn, not where the shadow maps are
@group(1) @binding(0) var s_shadow: sampler_comparison;
@group(1) @binding(1) var t_sh0: texture_depth_2d;
@group(1) @binding(2) var t_sh1: texture_depth_2d;

// 1 where the light reaches
fn shadow_at(w: vec3f) -> f32 {
  var a = (F.s0*vec4f(w, 1.0)).xyz*0.5 + 0.5;
  var e = abs(a.xy - 0.5);
  if max(e.x, e.y) < 0.485 {
    let o = 1.0/2048.0;
    let z = a.z - 0.0009;
    return (textureSampleCompareLevel(t_sh0, s_shadow, a.xy + vec2f(-o, -o), z) + textureSampleCompareLevel(t_sh0, s_shadow, a.xy + vec2f(o, -o), z)
      + textureSampleCompareLevel(t_sh0, s_shadow, a.xy + vec2f(-o, o), z) + textureSampleCompareLevel(t_sh0, s_shadow, a.xy + vec2f(o, o), z))*0.25;
  }
  a = (F.s1*vec4f(w, 1.0)).xyz*0.5 + 0.5;
  e = abs(a.xy - 0.5);
  if max(e.x, e.y) < 0.49 {
    return textureSampleCompareLevel(t_sh1, s_shadow, a.xy, a.z - 0.0022);
  }
  return 1.0;
}
