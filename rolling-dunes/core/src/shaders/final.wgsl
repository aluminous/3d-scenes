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
  let plain = textureSampleLevel(smoke_t, smooth_, uv, 0.);
  if plain.a < 0.004 { return plain; }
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
  let blown = smoke(uv, raw.a);
  c = c*(1. - blown.a) + blown.rgb;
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
