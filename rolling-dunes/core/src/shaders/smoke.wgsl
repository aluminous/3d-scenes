// Sand that the wind blows off the edges of dunes. Behind each piece of an edge stands a wedge of air, and a look goes
// through it in steps. What it meets there is in the slices of `plume.rs`, put up side by side along the edge
@group(1) @binding(0) var scene_t: texture_2d<f32>;
@group(2) @binding(0) var fine_t: texture_2d<f32>;
@group(2) @binding(1) var rough_t: texture_2d<f32>;
@group(3) @binding(0) var streams_t: texture_2d<f32>;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) way: vec3f, // from the eye
  @location(1) @interpolate(flat) from_: vec4f, // the end of the edge on the right hand of the wind, from the eye; how much it smokes
  @location(2) @interpolate(flat) to: vec4f, // the same for the other end
  @location(3) @interpolate(flat) dark0: vec4f, // how high the shadow reaches at `BEHIND`, against the edge, at both ends
  @location(4) @interpolate(flat) dark1: vec4f,
  @location(5) @interpolate(flat) gust0: vec4f, // how much came over the edge `AGES` ago
  @location(6) @interpolate(flat) gust1: vec4f,
  @location(7) @interpolate(flat) thin: f32, // far away it must not be thinner than a pixel: it is so much wider then
  @location(8) @interpolate(flat) dusty: f32, // how much dust hangs low before it (`gust`)
}
const REACH = 2000.;
const LARGE = 1.3; // slices are used in many sizes, up to this
const NODE = 5.5; // meters across the wind from one slice to the next
const LAST = LARGE*LONG;
fn shadow(p: vec2f) -> f32 { // how high it reaches above the ground
  var sum = 0.;
  var left = 1.;
  for (var k = 3; k >= 0; k--) {
    var w = left;
    if k > 0 { w *= within(p, k); }
    if w > 0.001 {
      let at = (p - f.levels[k].xy)*f.levels[k].z;
      let turned = ((u32(f.middle.z) >> u32(k)) & 1u) == 1u;
      sum += w*dot(textureSampleLevel(shade_t, round_, select(at, at.yx, turned) + 0.5/1024., k, 0.).xy, vec2f(1., -DISC));
      left -= w;
    }
  }
  return sum;
}
fn shadows(p: vec2f, below: vec4f) -> vec4f {
  let w = f.wind.xy;
  return vec4f(shadow(p + w*1.5), shadow(p + w*6.), shadow(p + w*20.), shadow(p + w*55.)) - below;
}
fn fast(p: vec2f) -> f32 { // how fast the wind is that comes over the edge
  var sum = 0.;
  var left = 1.;
  for (var k = 3; k >= 0; k--) {
    var w = left;
    if k > 0 { w *= within(p, k); }
    if w > 0.001 {
      sum += w*textureSampleLevel(still_t, round_, (p - f.levels[k].xy)*f.levels[k].z + 0.5/512., k, 0.).y;
      left -= w;
    }
  }
  return sum;
}
fn gusts(p: vec2f, wide: f32) -> vec4f {
  let q = on_wind(p);
  let t = f.wind.w;
  let fast_ = fast(p - 1.5*f.wind.xy);
  return vec4f(lifts(fast_*gust(q, t, wide).x), lifts(fast_*gust(q, t - 1.5, wide).x), lifts(fast_*gust(q, t - 4., wide).x),
    lifts(fast_*gust(q, t - 9., wide).x));
}
@vertex fn vs(
  @builtin(vertex_index) i: u32, @location(0) from_: vec4f, @location(1) to: vec4f, @location(2) below: vec4f,
) -> Out {
  // the land goes round: the piece nearest to us
  let round_ = 1./f.levels[0].z;
  let off = round(((from_.xy + to.xy)*0.5 - f.eye.xy)/round_)*round_;
  let a = from_.xyz - vec3f(off, 0.) - f.eye.xyz;
  let b = to.xyz - vec3f(off, 0.) - f.eye.xyz;
  let far = length(a + b)*0.5;
  let bit = 1u << i;
  let which = vec3f(f32((0x287au & bit) != 0u), f32((0x02afu & bit) != 0u), f32((0x31e3u & bit) != 0u));
  var o: Out;
  o.thin = max(3.*f.eye.w*far - 0.3, 0.);
  let x = LAST*which.y;
  let y = select(-(LARGE*LOW.x + LOW.y*x + o.thin), LARGE*HIGH.x + HIGH.y*x + o.thin, which.z > 0.5);
  o.way = mix(a, b, which.x) + vec3f(f.wind.xy*x, y);
  let there = 1. - smoothstep(0.7*REACH, REACH, far);
  o.from_ = vec4f(a, from_.w*there);
  o.to = vec4f(b, to.w*there);
  o.dark0 = shadows(from_.xy - off, below);
  o.dark1 = shadows(to.xy - off, below);
  // of a whole piece it is the mean
  let long = distance(a.xy, b.xy);
  o.gust0 = gusts(from_.xy - off, long);
  o.gust1 = gusts(to.xy - off, long);
  o.dusty = dusty(on_wind(from_.xy - off), f.wind.w);
  o.at = f.clip*vec4f(o.way, 1.);
  if there <= 0. { o.at = vec4f(0., 0., -1., 1.); }
  return o;
}
// Where a + b t is more than 0, of what is left of the look
fn cut(t: vec2f, a: f32, b: f32) -> vec2f {
  if abs(b) < 1e-7 { return select(t, vec2f(1., 0.), a < 0.); }
  let k = -a/b;
  return select(vec2f(t.x, min(t.y, k)), vec2f(max(t.x, k), t.y), b > 0.);
}
// Sand, dust, and its age and how high it began, in the slice that stands at a place across the wind
fn carried(q_: vec2f, node: i32, rough: f32) -> vec4f {
  let own = three(vec2i(node, 5), 61u);
  let q = q_/mix(0.75, LARGE, own.y);
  if q.x > LONG { return vec4f(0.); }
  let at = in_slice(q);
  if at.y <= 0. || at.y >= 1. { return vec4f(0.); }
  let slice = floor(own.x*(SLICES - 0.01));
  // nothing ends at once at the sides of the picture
  let there = smoothstep(0., 0.12, at.y)*(1. - smoothstep(0.85, 1., at.y))*(1. - smoothstep(0.8, 1., at.x));
  if rough < 0.5 { return there*textureSampleLevel(fine_t, smooth_, vec2f(at.x, (slice + clamp(at.y, 0.008, 0.992))/SLICES), 0.); }
  return there*textureSampleLevel(rough_t, smooth_, vec2f(at.x, (slice + clamp(at.y, 0.032, 0.968))/SLICES), 0.);
}
// Large eddies that bend all others. From close by they need more care: between four points of a picture one sees corners
fn turmoil_at(at: vec2f, close: bool) -> vec2f {
  if !close { return textureSampleLevel(noise_t, round_, at, 3.).rg - 0.5; }
  let i = floor(at*32.);
  let t = at*32. - i;
  let w0 = 0.5*(1. - t)*(1. - t);
  let w2 = 0.5*t*t;
  let a = (i + 0.5 - w0/(1. - w2))/32.;
  let b = (i + 1.5)/32.;
  let above = mix(textureSampleLevel(noise_t, round_, a, 3.).rg, textureSampleLevel(noise_t, round_, vec2f(b.x, a.y), 3.).rg, w2.x);
  let below = mix(textureSampleLevel(noise_t, round_, vec2f(a.x, b.y), 3.).rg, textureSampleLevel(noise_t, round_, b, 3.).rg, w2.x);
  return mix(above, below, w2.y) - 0.5;
}
fn between(v: vec4f, at: vec4f, x: f32) -> f32 {
  let t = clamp((vec3f(x) - at.xyz)/(at.yzw - at.xyz), vec3f(0.), vec3f(1.));
  return v.x + dot(t, v.yzw - v.xyz);
}
// Only the far side of the wedge comes here, so that the eye may be in it
@fragment fn fs(v: Out) -> @location(0) vec4f {
  let far = length(v.way);
  let d = v.way/far;
  let wind = f.wind.xy;
  let side = vec2f(-wind.y, wind.x);
  // along the edge from 0 to 1, down the wind from it, and up: how they grow on the way of the look
  let a = v.from_.xyz;
  let edge = v.to.xyz - a;
  let wide = max(dot(edge.xy, side), 1e-3);
  let s = vec2f(-dot(a.xy, side), dot(d.xy, side))/wide;
  let x = vec2f(-dot(a.xy, wind), dot(d.xy, wind)) - s*dot(edge.xy, wind);
  let y = vec2f(-a.z, d.z) - s*edge.z;
  // a pixel here is four in the picture of the ground, and along a slope each of them lies at another distance. Those that
  // show something else than the last one do not count: `final.wgsl` goes by that one
  let end = vec2i(textureDimensions(scene_t)) - 1;
  let i = vec2i(v.at.xy)*2;
  let last = textureLoad(scene_t, min(i + 1, end), 0).a;
  let near_ = vec4f(textureLoad(scene_t, min(i, end), 0).a, textureLoad(scene_t, min(i + vec2i(1, 0), end), 0).a,
    textureLoad(scene_t, min(i + vec2i(0, 1), end), 0).a, last);
  let other = step(0.15*max(near_, vec4f(last)), abs(near_ - last));
  let ground = 1./max(mix(near_, vec4f(last), other), vec4f(1e-6));
  var t = vec2f(0.3, max(max(ground.x, ground.y), max(ground.z, ground.w)));
  t = cut(t, s.x, s.y);
  t = cut(t, 1. - s.x, -s.y);
  t = cut(t, x.x, x.y);
  t = cut(t, LAST - x.x, -x.y);
  t = cut(t, LARGE*HIGH.x + v.thin + HIGH.y*x.x - y.x, HIGH.y*x.y - y.y);
  t = cut(t, LARGE*LOW.x + v.thin + LOW.y*x.x + y.x, LOW.y*x.y + y.y);
  if t.y <= t.x { discard; }
  let long = t.y - t.x;
  // steps that grow with the way from the edge, as all does there
  let xa = max(x.x + x.y*t.x, 0.) + 0.5;
  let xb = max(x.x + x.y*t.y, 0.) + 0.5;
  let grows = log(xb/xa);
  let even = abs(xb - xa) < 0.02;
  let high = LARGE + 0.7*sqrt(xa*xb) + 2.*v.thin;
  let count = clamp(ceil(max(max(abs(grows)/0.9, abs(y.y)*long/(0.34*high)), abs(s.y)*wide*long/3.4)), 2., 6.);
  // each of 4 x 4 pixels begins a little later. `final.wgsl` takes the mean of so many
  let o = vec2u(v.at.xy) & vec2u(3u);
  let turns = ((((o.x ^ o.y) & 1u)*2u + (o.y & 1u))*4u) + (((o.x ^ o.y) >> 1u)*2u + (o.y >> 1u));
  let shift = (f32(turns) + 0.5)/16.;
  let across = dot(f.eye.xy, side);
  let ends = dot(f.eye.xy + a.xy, wind);
  let px = 2.*f.eye.w;
  var thick = 0.;
  var sunny = 0.;
  var where_ = 0.;
  for (var k = 0.; k < count; k += 1.) {
    let e = (k + shift)/count;
    let x_ = xa*exp(grows*e);
    let u = select((x_ - xa)/(xb - xa), e, even);
    let step_ = select(grows*x_/(xb - xa), 1., even)*long/count;
    let at = t.x + long*u;
    let p = vec3f(s.x + s.y*at, max(x.x + x.y*at, 0.), y.x + y.y*at);
    let free = dot(step(vec4f(at), ground), vec4f(0.25));
    let c = across + dot(d.xy, side)*at;
    // no eddy is as even as those in the slices: others all over it bend it, and go with the wind. They are as large upward
    // as they are across, or the dust would hang there like a curtain
    let goes = (p.y - 5.*f.wind.w)/320.;
    let turmoil = turmoil_at(vec2f(c/17. + 5.*goes, p.z/14. + 9.*goes), at*px < 0.05);
    let finer = textureSampleLevel(noise_t, round_, vec2f(c/4.1 - 23.*goes, p.z/4.5 + 31.*goes), 2.).rg - 0.5;
    // two slices at a time
    let node = (c + 6.*turmoil.y + 2.*finer.x)/NODE;
    let first = i32(floor(node));
    let w = smoothstep(0.12, 0.88, node - floor(node));
    // far away it is spread over more than there is
    let much_wider = 1. + 2.*v.thin/(LARGE + 0.7*p.y);
    let q = vec2f(p.y, p.z/much_wider) + (turmoil*0.42 + finer*0.16)*vec2f(1., 0.8)*min(p.y*0.8 + 0.1, 14.);
    let rough = step(1.2, at*px/(0.035 + 0.011*p.y));
    let r = mix(carried(q, first, rough), carried(q, first + 1, rough), w)/much_wider;
    if r.r + r.g < 0.0015 || free <= 0. { continue; }
    let age = r.b/max(r.g, 1e-4);
    let began = r.a/max(r.g, 1e-4);
    // what comes over the edge is what ran up to it on the ground, in streamers. On its way they mix
    let aside = turmoil.x*min(age, 5.)*1.8 + finer.y*min(age, 2.)*0.5;
    let from_ = moves_with(vec2f(ends + p.x*dot(edge.xy, wind) + 2.*began, c + aside), f.wind.w - age);
    let wide_ = max(at*px, 0.05 + 0.7*age);
    let runs = running(from_, bends(from_), wide_);
    let gust = mix(between(v.gust0, vec4f(0., 1.5, 4., 9.), age), between(v.gust1, vec4f(0., 1.5, 4., 9.), age), p.x);
    let smokes = mix(v.from_.w, v.to.w, p.x);
    // right at the edge most of it still is in the layer on the ground (`ground.wgsl`)
    let up_ = mix(0.25, 1., smoothstep(0., 1.8, p.y));
    let much = smokes*gust*carries(runs, wide_)*(2.2*r.r + r.g)*free*smoothstep(0.3, 3., at)*step_*up_;
    thick += much;
    where_ += much*at;
    let dark = mix(between(v.dark0, vec4f(1.5, 6., 20., 55.), p.y), between(v.dark1, vec4f(1.5, 6., 20., 55.), p.y), p.x);
    sunny += much*smoothstep(-0.10 - 0.04*p.y, 0.12 + 0.05*p.y, p.z - dark);
  }
  // right behind the edge that is 0.32 for all that lies above one point
  let alpha = 1. - exp(-thick*DENSE/0.32*f.touch.z);
  if alpha < 0.002 { discard; }
  let sun = sunny/thick;
  let at = where_/thick;
  let left = left_after(f.eye.xyz + d*at, at, v.dusty);
  let color = flying(d, sun)*left + air_color(d)*(1. - left);
  return vec4f(color, 1.)*alpha;
}
