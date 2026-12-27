// Draws the grains that hop (`hop.wgsl`) over the finished picture (`final.wgsl`).
@group(2) @binding(0) var<storage, read> grains: array<Grain>;
struct Hop {
  @builtin(position) at: vec4f,
  @location(0) q: vec2f, // from its middle, in pixels
  @location(1) @interpolate(flat) own: vec2i,
  @location(2) @interpolate(flat) spin: vec4f,
  @location(3) @interpolate(flat) way: vec4f, // these as in `Grain`
  @location(4) @interpolate(flat) size: vec4f,
  @location(5) @interpolate(flat) body: vec4f,
  @location(6) @interpolate(flat) flash: vec3f,
}
@vertex fn vs_hop(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Hop {
  var o: Hop;
  o.at = vec4f(0., 0., -1., 1.);
  let reach = grains[k].flash.w;
  if reach == 0. { return o; }
  let g = grains[k];
  let far = length(g.way.xyz);
  let d = g.way.xyz/far;
  let q = (vec2f(f32(i & 1u), f32(i >> 1u))*2. - 1.)*reach;
  let right = normalize(vec3f(d.y, -d.x, 1e-5));
  o.at = f.clip*vec4f(g.way.xyz + (right*q.x + cross(right, d)*q.y)*far*f.eye.w, 1.);
  o.q = q;
  o.own = own_of(k);
  o.spin = g.spin;
  o.way = g.way;
  o.size = g.size;
  o.body = g.body;
  o.flash = g.flash.rgb;
  return o;
}
@fragment fn fs_hop(v: Hop) -> @location(0) vec4f {
  let radius = v.size.x;
  let soft = v.size.y;
  let far = length(v.way.xyz);
  let d = v.way.xyz/far;
  let uv = v.at.xy/f.size.xy;
  let off = length(v.q);
  // is there ground before it?
  let there = textureSampleLevel(scene_t, smooth_, uv, 0.).a;
  let free = select(1., sat((1./max(there, 1e-6) - far)/v.size.z*0.5 + 0.7), there > 0.);
  // far away or out of focus: a disc
  let wide = sqrt(radius*radius + soft*soft);
  let edge = min(radius, soft) + 0.75;
  let much = min(radius*radius/(wide*wide + 0.3), 1.);
  var cover = much*v.body.a*(1. - smoothstep(wide - edge, wide + edge, off));
  var body = v.body.rgb;
  var flash = v.flash;
  let sharp = smoothstep(1.2, 2.6, radius/(soft + 0.6))*smoothstep(1.5, 3., radius)*(1. - smoothstep(4., 9., soft));
  if sharp > 0. && off < radius + soft + 1.5 {
    var sum = vec4f(0.);
    var more = vec3f(0.);
    // so many that they lie about a pixel apart: the edge of a grain would show as stripes, once for each look. Where that
    // would be too many, each pixel has its own
    let looks = clamp(i32(2.4*(soft + 0.6)*(soft + 0.6)), 8, 64);
    let turned = select(0.5, 2.*PI*fract(52.98*fract(dot(floor(v.at.xy), vec2f(0.0671, 0.00584)))), looks == 64);
    for (var i = 0; i < looks; i++) {
      let c = look(v.own, v.spin, d, (v.q + spiral(i, looks, turned)*(soft + 0.6))/radius, v.way.w, v.size.z*2000.);
      sum += vec4f(c.body, 1.)*c.there;
      // a flash is so bright that one look of many would do for white, and its blurred edge would come in steps
      more += c.flash/(1. + bright(c.flash)*f.look.x/l.sun.w*(0.25 + 0.15*min(soft, 4.)));
    }
    let n = max(sum.a, 1.);
    body = mix(body, sum.rgb/n, sharp);
    flash = mix(flash, more/n, sharp);
    cover = mix(cover, sum.a/f32(looks)*v.size.w, sharp);
  }
  cover *= free;
  // the glare round a flash
  let all_ = v.flash*radius*radius*v.body.a*free;
  let halo = all_*0.010/(off*off + 6. + 2.*soft*soft)*sat(1. - off/(radius + soft + 1.5 + 0.02*f.size.y));
  // over a grain that covers the whole pixel this is its light, and else what it adds to the light from behind
  let own = develop(body + flash + halo, uv, v.at.xy);
  var more = vec3f(0.);
  if bright(flash*cover + halo)*f.look.x > 0.001*l.sun.w {
    let behind = picture(uv).rgb;
    more = develop(behind + flash*cover + halo, uv, v.at.xy) - develop(behind, uv, v.at.xy);
  }
  return vec4f(own*cover + max(more, vec3f(0.))*(1. - cover), cover);
}
