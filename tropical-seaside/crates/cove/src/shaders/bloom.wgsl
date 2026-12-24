@group(1) @binding(0) var t_in: texture_2d<f32>;

@fragment fn fs_down(i: Full) -> @location(0) vec4f {
  let t = 1.0 / vec2f(textureDimensions(t_in));
  var c = textureSampleLevel(t_in, s_clamp, i.uv, 0.0).rgb * 0.125;
  for (var k = 0; k < 4; k++) {
    let s = vec2f(select(-1.0, 1.0, (k & 1) == 1), select(-1.0, 1.0, k > 1));
    c += textureSampleLevel(t_in, s_clamp, i.uv + s * t, 0.0).rgb * 0.125;
    c += textureSampleLevel(t_in, s_clamp, i.uv + s * t * 2.0, 0.0).rgb * 0.03125;
    c += textureSampleLevel(t_in, s_clamp, i.uv + select(vec2f(s.x, 0.0), vec2f(0.0, s.y), k > 1) * vec2f(1.0, select(-1.0, 1.0, k == 3)) * t * 2.0, 0.0).rgb * 0.0625;
  }
  return vec4f(min(c, vec3f(60.0)), 1.0);
}

@fragment fn fs_up(i: Full) -> @location(0) vec4f {
  let t = 1.0 / vec2f(textureDimensions(t_in));
  var c = textureSampleLevel(t_in, s_clamp, i.uv, 0.0).rgb * 4.0;
  for (var k = 0; k < 4; k++) {
    let s = vec2f(select(-1.0, 1.0, (k & 1) == 1), select(-1.0, 1.0, k > 1));
    c += textureSampleLevel(t_in, s_clamp, i.uv + s * t, 0.0).rgb;
    c += textureSampleLevel(t_in, s_clamp, i.uv + select(vec2f(s.x, 0.0), vec2f(0.0, s.x), k > 1) * t, 0.0).rgb * 2.0;
  }
  return vec4f(c / 16.0, 1.0);
}
