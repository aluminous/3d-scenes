// Glow around bright things: the picture halved again and again, then added back up from the smallest
#include common
#include screen
@group(1) @binding(0) var t: texture_2d<f32>;

fn tap(uv: vec2f, hold: f32) -> vec3f {
  let c = textureSampleLevel(t, s_lin, uv, 0.0).rgb;
  return c / (1.0 + max(c.r, max(c.g, c.b)) * hold);
}
fn halve(uv: vec2f, hold: f32) -> vec4f {
  let e = 1.0 / vec2f(textureDimensions(t));
  let f = vec2f(e.x, -e.y);
  let x = vec2f(e.x, 0.0) * 2.0;
  let y = vec2f(0.0, e.y) * 2.0;
  let corners = tap(uv - e * 2.0, hold) + tap(uv + f * 2.0, hold) + tap(uv - f * 2.0, hold) + tap(uv + e * 2.0, hold);
  let sides = tap(uv - y, hold) + tap(uv + y, hold) + tap(uv - x, hold) + tap(uv + x, hold);
  let inner = tap(uv - e, hold) + tap(uv + f, hold) + tap(uv - f, hold) + tap(uv + e, hold);
  return vec4f(tap(uv, hold) * 0.125 + corners * 0.03125 + sides * 0.0625 + inner * 0.125, 1.0);
}
// The first time, very bright pixels are held down, or they would sparkle
@fragment fn fs_first(v: Screen) -> @location(0) vec4f { return halve(v.uv, 0.02); }
@fragment fn fs_down(v: Screen) -> @location(0) vec4f { return halve(v.uv, 0.0); }

@group(1) @binding(1) var t_larger: texture_2d<f32>;
@fragment fn fs_up(v: Screen) -> @location(0) vec4f {
  let e = 1.0 / vec2f(textureDimensions(t));
  let f = vec2f(e.x, -e.y);
  let x = vec2f(e.x, 0.0);
  let y = vec2f(0.0, e.y);
  let uv = v.uv;
  let sides = tap(uv - x, 0.0) + tap(uv + x, 0.0) + tap(uv - y, 0.0) + tap(uv + y, 0.0);
  let corners = tap(uv - e, 0.0) + tap(uv + f, 0.0) + tap(uv - f, 0.0) + tap(uv + e, 0.0);
  let glow = (tap(uv, 0.0) * 4.0 + sides * 2.0 + corners) / 16.0;
  return vec4f(textureSampleLevel(t_larger, s_lin, uv, 0.0).rgb + glow * 0.85, 1.0);
}
