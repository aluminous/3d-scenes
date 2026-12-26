// The glare round bright things: the picture made small, step by step, and spread out again.
@group(1) @binding(0) var from_t: texture_2d<f32>;
@group(1) @binding(1) var own_t: texture_2d<f32>;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), vec2f(p.x*0.5 + 0.5, 0.5 - p.y*0.5));
}
@fragment fn fs_down(v: Out) -> @location(0) vec4f {
  let s = 1./vec2f(textureDimensions(from_t));
  var c = vec4f(0.);
  for (var i = 0; i < 4; i++) {
    let o = vec2f(f32(i & 1)*2. - 1., f32(i >> 1u)*2. - 1.);
    // not more than film can hold, or single pixels flicker, and never below 0: it would spread
    c += clamp(textureSampleLevel(from_t, smooth_, v.uv + o*s, 0.), vec4f(0.), vec4f(40.*l.sun.w))*0.25;
  }
  return c;
}
@fragment fn fs_up(v: Out) -> @location(0) vec4f {
  let s = 1.2/vec2f(textureDimensions(from_t));
  var c = textureSampleLevel(from_t, smooth_, v.uv, 0.)*0.25;
  for (var i = 0; i < 4; i++) {
    let o = vec2f(f32(i & 1)*2. - 1., f32(i >> 1u)*2. - 1.);
    c += textureSampleLevel(from_t, smooth_, v.uv + o*s, 0.)*0.1;
    c += textureSampleLevel(from_t, smooth_, v.uv + select(vec2f(o.x, 0.), vec2f(0., o.x), i > 1)*s*1.4, 0.)*0.0875;
  }
  return mix(textureSampleLevel(own_t, smooth_, v.uv, 0.), c, 0.62);
}
