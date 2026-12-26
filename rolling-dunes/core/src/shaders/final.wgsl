// From light to a picture: smoke, sharpness, glare, and what film makes of it.
@group(1) @binding(0) var scene_t: texture_2d<f32>;
@group(1) @binding(1) var smoke_t: texture_2d<f32>;
@group(1) @binding(2) var glare_t: texture_2d<f32>;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), vec2f(p.x*0.5 + 0.5, 0.5 - p.y*0.5));
}
fn film(x_: vec3f) -> vec3f { // a soft toe and a long shoulder
  let much = max(x_.r, max(x_.g, x_.b));
  // the glow round the sun keeps its color for longer than the curve would let it
  let more = max(much, 1.1);
  let x = x_*(1.1 + 0.55*log(1. + (more - 1.1)/0.55))/more;
  let one = clamp(x*(2.51*x + 0.03)/(x*(2.43*x + 0.59) + 0.14), vec3f(0.), vec3f(1.));
  // each color by itself turns bright orange into yellow, all together keep it orange
  let m = max(max(x.r, x.g), max(x.b, 1e-6));
  let all_ = x/m*clamp(m*(2.51*m + 0.03)/(m*(2.43*m + 0.59) + 0.14), 0., 1.);
  // and what is far too bright becomes white
  return mix(mix(one, all_, 0.6), vec3f(1.), 0.95*smoothstep(1.2, 4., log(much + 1e-6)));
}
fn blur(near_: f32) -> f32 { // how wide a point gets, in pixels
  return min(f.sand.w*abs(near_*f.size.w - 1.), 0.022*f.size.y);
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
@fragment fn fs(v: Out) -> @location(0) vec4f {
  let raw = textureSampleLevel(scene_t, smooth_, v.uv, 0.);
  var c = raw.rgb;
  if f.size.w > 0. {
    let own = blur(raw.a);
    var sum = vec4f(c, 1.);
    let turn = hash(vec2i(v.at.xy), 3u)*6.283;
    let most = 0.022*f.size.y;
    for (var i = 1; i < 30; i++) {
      let r = sqrt(f32(i)/30.)*most;
      let a = turn + f32(i)*2.39996;
      let t = textureSampleLevel(scene_t, smooth_, v.uv + vec2f(cos(a), sin(a))*r/f.size.xy, 0.);
      // what is sharp does not run over what lies behind it
      let there = blur(t.a);
      let w = smoothstep(r - 1.5, r + 1.5, select(there, min(there, own), t.a < raw.a))/max(there*there, 1.)*max(own*own, 1.);
      sum += vec4f(t.rgb, 1.)*min(w, 4.);
    }
    c = sum.rgb/sum.w;
  }
  let blown = smoke(v.uv, raw.a);
  c = c*(1. - blown.a) + blown.rgb;
  let glare = textureSampleLevel(glare_t, smooth_, v.uv, 0.).rgb;
  c = mix(c, glare, 0.055 + 0.03*f.look.z);
  // brightness as the eye or the camera settles on it
  c *= f.white.rgb*f.look.x/l.sun.w;
  // after sunset the photos are pinker than the light was
  c *= mix(vec3f(1.), vec3f(1.22, 0.90, 1.02), f.touch.w*f.look.z);
  let grey = bright(c);
  let photo = f.look.z;
  c = max(mix(vec3f(grey), c, f.look.y), vec3f(0.));
  // by night eyes see little color, and most of that is blue
  let night = f.look.w;
  let dim = bright(c);
  c = mix(c, vec3f(0.50, 0.84, 1.36)*dim, 0.88*night*(1. - smoothstep(0.3, 1.5, dim)));
  // the edges of a lens get less light
  let e = (v.uv - 0.5)*vec2f(min(f.size.x/f.size.y, 1.), min(f.size.y/f.size.x, 1.));
  c *= 1. - photo*0.55*dot(e, e);
  // the photo look: shadows a little violet, bright parts like peach
  let deep = pow(c/0.2 + 1e-5, vec3f(1.22))*0.2;
  let graded = film(deep*vec3f(1.05, 0.975, 1.0)*1.15);
  let plain = film(c);
  c = mix(plain, graded, photo);
  let y = bright(c);
  c += photo*(1. - night)*(mix(vec3f(0.010, -0.002, 0.016), vec3f(0.012, 0.002, -0.004), smoothstep(0.05, 0.6, y)))*smoothstep(0., 0.1, y);
  c = pow(max(c, vec3f(0.)), vec3f(1./2.2));
  // noise against bands, and a trace of grain
  let r = hash(vec2i(v.at.xy), u32(f.wind.w*30.) & 1023u) + hash(vec2i(v.at.xy), (u32(f.wind.w*30.) & 1023u) + 5000u) - 1.;
  c += r*(1. + photo*0.8)/255.;
  return vec4f(c, 1.);
}
