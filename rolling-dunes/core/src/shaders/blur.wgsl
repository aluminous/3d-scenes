// What a lens does to things that are out of focus: every point becomes a disc. All of this at half the size.
@group(1) @binding(0) var from_t: texture_2d<f32>;
@group(1) @binding(1) var smoke_t: texture_2d<f32>;
struct Out { @builtin(position) at: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), vec2f(p.x*0.5 + 0.5, 0.5 - p.y*0.5));
}
// Four points become one: only those that belong to the nearest thing, or the colors before and behind it would mix
fn four(at: vec4f) -> vec4f {
  let last = vec2i(textureDimensions(from_t)) - 1;
  let i = vec2i(at.xy)*2;
  let a = textureLoad(from_t, min(i, last), 0);
  let b = textureLoad(from_t, min(i + vec2i(1, 0), last), 0);
  let c = textureLoad(from_t, min(i + vec2i(0, 1), last), 0);
  let d = textureLoad(from_t, min(i + vec2i(1, 1), last), 0);
  let near_ = max(max(a.a, b.a), max(c.a, d.a));
  let same = step(vec4f(0.85*near_), vec4f(a.a, b.a, c.a, d.a));
  return vec4f((a.rgb*same.x + b.rgb*same.y + c.rgb*same.z + d.rgb*same.w)/dot(same, vec4f(1.)), near_);
}
// first with the smoke, which is as small already
@fragment fn fs_first(v: Out) -> @location(0) vec4f {
  let c = four(v.at);
  let blown = textureLoad(smoke_t, vec2i(v.at.xy), 0);
  return vec4f(c.rgb*(1. - blown.a) + blown.rgb, c.a);
}
@fragment fn fs_half(v: Out) -> @location(0) vec4f { return four(v.at); }
// Points spread evenly over a disc lie on a spiral, each turned by the golden angle against the one before
fn turned(d: vec2f) -> vec2f { return vec2f(-0.737369*d.x - 0.675490*d.y, 0.675490*d.x - 0.737369*d.y); }
// The discs that cover a point, and in alpha how much of this picture to take there
@fragment fn fs_disc(v: Out) -> @location(0) vec4f {
  let own = textureSampleLevel(from_t, smooth_, v.uv, 0.);
  let mine = blurred(own.a);
  // something nearer may be so blurred that it reaches over here
  let most = 0.022*f.size.y;
  var wide = mine;
  var to = vec2f(1., 0.);
  for (var i = 0; i < 12; i++) {
    let o = sqrt((f32(i) + 0.5)/12.)*most*to;
    to = turned(to);
    let there = textureSampleLevel(from_t, smooth_, v.uv + o/f.size.xy, 0.).a;
    if there > own.a && blurred(there) > length(o) { wide = max(wide, blurred(there)); }
  }
  if wide < 0.6 { return vec4f(own.rgb, 0.); }
  // each tap stands for all that lies between it and the next: a smaller picture, where they are far apart
  // and no more of them than the disc has pixels
  let taps = i32(clamp(0.9*wide*wide, 10., 44.));
  let level = log2(max(wide*0.5*1.7725/sqrt(f32(taps))*0.9, 1.));
  // in a wide disc the point itself is one of many, or a bright one would show in the middle of its own
  var sum = vec4f(own.rgb, 1.)*mix(0.5, 0.01, smoothstep(2., 6., wide));
  var over = 0.;
  to = vec2f(1., 0.);
  for (var i = 0; i < taps; i++) {
    let o = sqrt((f32(i) + 0.5)/f32(taps))*wide*to;
    to = turned(to);
    let r = length(o);
    let t = textureSampleLevel(from_t, smooth_, v.uv + o/f.size.xy, level);
    // what is sharp does not run over what lies behind it
    let there = blurred(t.a);
    let nearer = t.a > own.a*1.05;
    let reach = select(min(there, mine), there, nearer);
    let w = smoothstep(r - 1.5, r + 1.5, reach)/max(there*there, 1.)*max(mine*mine, 1.);
    sum += vec4f(t.rgb, 1.)*min(w, 4.);
    if nearer && there > mine + 1. { over += smoothstep(r - 1.5, r + 1.5, there)*wide*wide/max(there*there, 1.); }
  }
  return vec4f(sum.rgb/sum.w, max(smoothstep(0.7, 2.6, mine), sat(over/f32(taps)*1.6)));
}

// The smoke is drawn in steps that begin a little later in each of 4 x 4 pixels (`smoke.wgsl`): their mean is as good as
// 16 times as many steps. Only what is seen before the same thing counts, or crests would get a rim
@fragment fn fs_smoke(@builtin(position) at_: vec4f) -> @location(0) vec4f {
  let last = vec2i(textureDimensions(smoke_t)) - 1;
  let end = vec2i(textureDimensions(from_t)) - 1;
  let at = vec2i(at_.xy);
  let own = textureLoad(from_t, min(at*2 + 1, end), 0).a;
  var sum = vec4f(0.);
  var all_ = 0.;
  for (var k = 0; k < 16; k++) {
    let c = clamp(at + vec2i((k & 3) - 1, (k >> 2u) - 1), vec2i(0), last);
    let there = textureLoad(from_t, min(c*2 + 1, end), 0).a;
    let w = select(0.001, 1., abs(there - own) <= 0.15*max(there, own));
    sum += w*textureLoad(smoke_t, c, 0);
    all_ += w;
  }
  return sum/all_;
}
