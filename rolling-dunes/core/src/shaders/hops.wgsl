// Single grains that hop with the wind, low over the ground before us. Each flies so fast that one sees a streak.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) side: f32,
  @location(2) along: f32,
  @location(1) @interpolate(flat) color: vec4f,
}
@vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Out {
  let own = vec2i(i32(k), 7);
  let last = 0.10 + 0.12*hash(own, 1u);
  let t = f.wind.w/last + hash(own, 2u);
  let turn = vec2i(i32(k), i32(floor(t)) & 0xfff);
  let s = fract(t);
  let h = vec4f(hash(turn, 3u), hash(turn, 4u), hash(turn, 5u), hash(turn, 6u));
  // Each has its place on the ground, wherever we look, again and again after so many meters. Some come again sooner:
  // there are more of them close by
  let size = f32(1u << (k & 3u))*0.5;
  let middle = f.eye.xy/size + 0.42*normalize(f.ahead.xy + vec2f(1e-5, 0.));
  let start = (middle + fract(h.xy - middle) - 0.5)*size;
  let long = 0.05 + 0.13*h.z*(0.5 + f.wind.z);
  let high = 0.10*long + 0.30*long*h.w;
  // the ground, as a plane for each: near enough to where the grain starts
  let sp = spot(start, vec2f(0.), vec2f(0.));
  let z = height(start);
  let grain = 0.00018 + 0.00014*h.w;
  let blur = 0.006/last;
  let e = f32(i >> 1u) - 0.5;
  let q = clamp(s + e*blur, 0., 1.);
  let p = vec3f(start + f.wind.xy*long*q, z + dot(sp.slope, f.wind.xy)*long*q + 4.*high*q*(1. - q) + 0.002);
  let v = vec3f(f.wind.xy*long, 4.*high*(1. - 2.*q));
  let to = p - f.eye.xyz;
  let px = length(to)*f.eye.w;
  // out of focus it gets wide and faint
  let soft = select(0., f.sand.w*abs(f.size.w/length(to) - 1.)*px*0.5, f.size.w > 0.);
  let r = max(grain, 0.45*px) + soft;
  let side = f32(i & 1u)*2. - 1.;
  let at = p + normalize(cross(v, to) + 1e-9)*side*r;
  var o: Out;
  let there = step(hash(turn, 8u) + 0.1, f.wind.z*1.1)*(1. - smoothstep(0.3, 0.7, sp.still.x));
  o.at = f.clip*vec4f(at - f.eye.xyz, 1.);
  if there < 0.5 { o.at = vec4f(0., 0., -1., 1.); }
  o.side = side;
  o.along = f32(i >> 1u);
  let c = dot(normalize(to), f.lamp.xyz);
  let shine = 0.35 + 2.2*pow(sat(c), 6.);
  let light = f.sand.rgb*vec3f(1.2, 1.35, 1.5)*(l.sun.rgb*lit(sp.shade, 0.02, sp.cell, 0.012)*0.9*shine + l.glow.rgb*0.2 + l.sky[0].rgb*1.5);
  // it is over every point of its streak only for a moment: the longer the streak, the fainter
  let moment = min(8.*grain/max(length(v)*blur, 1e-5), 1.);
  o.color = vec4f(light, min(grain/r*1.6, 1.)*moment*0.85);
  return o;
}
@fragment fn fs(v: Out) -> @location(0) vec4f {
  // Along its edges a thin streak is worked out for points outside it, where these numbers would be far below 0: that
  // makes black dots, and the glare round them black patches
  let e = v.along*2. - 1.;
  return vec4f(v.color.rgb, v.color.a*sat(1. - v.side*v.side)*sat(1. - e*e));
}
