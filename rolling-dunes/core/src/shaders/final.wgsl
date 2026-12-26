// From light to a picture: smoke, sharpness, glare, and what film makes of it.
@group(1) @binding(0) var scene_t: texture_2d<f32>;
@group(1) @binding(1) var smoke_t: texture_2d<f32>;
@group(1) @binding(2) var glare_t: texture_2d<f32>;
@group(1) @binding(3) var blur_t: texture_2d<f32>;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), vec2f(p.x*0.5 + 0.5, 0.5 - p.y*0.5));
}
// Smoke is drawn at half the size. Along the edge of a dune only those points of it count that lie as far away as what we see
fn smoke(uv: vec2f, own: f32) -> vec4f {
  let last = vec2i(textureDimensions(smoke_t)) - 1;
  let end = vec2i(textureDimensions(scene_t)) - 1;
  let at = uv*vec2f(textureDimensions(smoke_t)) - 0.5;
  let i = vec2i(floor(at));
  let t = fract(at);
  var sum = vec4f(0.);
  var all_ = 0.;
  for (var k = 0; k < 4; k++) {
    let o = vec2i(k & 1, k >> 1u);
    let c = clamp(i + o, vec2i(0), last);
    let there = textureLoad(scene_t, min(c*2 + 1, end), 0).a;
    let share = mix(1. - t, t, vec2f(o));
    let w = (share.x*share.y + 0.001)*select(0.001, 1., abs(there - own) <= 0.15*max(there, own));
    sum += w*textureLoad(smoke_t, c, 0);
    all_ += w;
  }
  return sum/all_;
}
// What is left of a color behind the smoke, and the smoke's own light. Along an edge a pixel shows part of what is near and part
// of what is far, and mostly only that lies behind smoke. So each part gets its own, from the neighbor that shows only that
fn behind_smoke(c: vec3f, uv: vec2f, own: f32) -> vec3f {
  if textureSampleLevel(smoke_t, smooth_, uv, 0.).a < 0.004 { return c; }
  let size = vec2i(textureDimensions(scene_t));
  let i = vec2i(uv*vec2f(size));
  let right = textureLoad(scene_t, min(i + vec2i(1, 0), size - 1), 0);
  let up = textureLoad(scene_t, max(i - vec2i(0, 1), vec2i(0)), 0);
  let down = textureLoad(scene_t, min(i + vec2i(0, 1), size - 1), 0);
  var near_ = textureLoad(scene_t, max(i - vec2i(1, 0), vec2i(0)), 0);
  var far_ = near_;
  var to_near = vec2f(-1., 0.);
  var to_far = to_near;
  if right.a > near_.a { near_ = right; to_near = vec2f(1., 0.); }
  if up.a > near_.a { near_ = up; to_near = vec2f(0., -1.); }
  if down.a > near_.a { near_ = down; to_near = vec2f(0., 1.); }
  if right.a < far_.a { far_ = right; to_far = vec2f(1., 0.); }
  if up.a < far_.a { far_ = up; to_far = vec2f(0., -1.); }
  if down.a < far_.a { far_ = down; to_far = vec2f(0., 1.); }
  if far_.a >= 0.8*near_.a || own >= 0.87*near_.a || 0.87*own <= far_.a {
    let all_ = smoke(uv, own);
    return c*(1. - all_.a) + all_.rgb;
  }
  let part = (own - far_.a)/(near_.a - far_.a);
  let a = smoke(uv + to_near/vec2f(size), near_.a);
  let b = smoke(uv + to_far/vec2f(size), far_.a);
  return max(c + part*(a.rgb - a.a*near_.rgb) + (1. - part)*(b.rgb - b.a*far_.rgb), vec3f(0.));
}
// The light that comes to a point of the picture, and 1 / how far away what we see there is
fn picture(uv: vec2f) -> vec4f {
  let raw = textureSampleLevel(scene_t, smooth_, uv, 0.);
  var c = raw.rgb;
  if f.size.w > 0. {
    // no lens is as sharp as single grains need it: their outlines would have teeth
    let o = 0.5/f.size.xy;
    c = 0.25*(textureSampleLevel(scene_t, smooth_, uv + o, 0.).rgb + textureSampleLevel(scene_t, smooth_, uv - o, 0.).rgb
      + textureSampleLevel(scene_t, smooth_, uv + vec2f(o.x, -o.y), 0.).rgb + textureSampleLevel(scene_t, smooth_, uv + vec2f(-o.x, o.y), 0.).rgb);
  }
  c = behind_smoke(c, uv, raw.a);
  if f.size.w > 0. {
    // discs, put together from few looks: a little smoother
    let o = 1.5/f.size.xy;
    let soft = 0.25*(textureSampleLevel(blur_t, smooth_, uv + o, 0.) + textureSampleLevel(blur_t, smooth_, uv - o, 0.)
      + textureSampleLevel(blur_t, smooth_, uv + vec2f(o.x, -o.y), 0.) + textureSampleLevel(blur_t, smooth_, uv + vec2f(-o.x, o.y), 0.));
    c = mix(c, soft.rgb, soft.a);
  }
  let glare = textureSampleLevel(glare_t, smooth_, uv, 0.).rgb;
  return vec4f(mix(c, glare, 0.055 + 0.03*f.look.z), raw.a);
}
@fragment fn fs(v: Out) -> @location(0) vec4f {
  return vec4f(develop(picture(v.uv).rgb, v.uv, v.at.xy), 1.);
}
