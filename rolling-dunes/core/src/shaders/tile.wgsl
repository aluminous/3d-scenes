// A small heap of sand (`tile.rs`), seen from above. The ground repeats it. In r and g: which way the faces look; in b:
// how high they lie; in a: which grain it is, up to 8 where it is dark.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) p: vec2f, // from the middle of the grain
  @location(1) @interpolate(flat) ball: vec2f, // how high its middle lies, from 0 to 1; its size against that range
  @location(2) @interpolate(flat) own: i32,
}
// `ball`: where its middle is, as parts of the picture and of the height; and how large it is, against the picture
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) ball: vec4f, @location(1) own: vec2f) -> Out {
  let p = vec2f(f32(i & 1u), f32(i >> 1u))*2. - 1.;
  return Out(vec4f((ball.xy + p*ball.w)*2. - 1., 0.5, 1.), p, vec2f(ball.z, own.y), i32(own.x));
}
struct Point { @location(0) color: vec4f, @builtin(frag_depth) high: f32 }
@fragment fn fs(v: Out) -> Point {
  let own = vec2i(v.own & 32767, 77);
  let wide = v.ball.y*2.*GRAIN_MM*HEAP_DEEP/1.2; // in millimeters, `tile.rs`
  let sides = sides(own, wide);
  let q = any_turn(three(own, 3u));
  let s = strike(own, turn_back(q, vec3f(v.p, 2.))/sides, turn_back(q, vec3f(0., 0., -1.))/sides, worn(own, wide));
  if s.far <= s.near { discard; }
  // where two faces meet the edge is a little round
  let n = normalize(turn(q, s.face/sides));
  let m = normalize(turn(q, s.next.xyz/sides));
  let e = normalize(mix(n, m, 0.5*(1. - smoothstep(0., 0.09, s.next.w))));
  let high = v.ball.x + (2. - s.near)*v.ball.y;
  let which = hash(own, 5u);
  let name = select(9. + floor(which*246.), 1. + floor(which*7.99), v.own > 32767);
  return Point(vec4f(e.xy*0.5 + 0.5, high, name/255.), clamp(high*0.3 + 0.6, 0., 1.));
}

// The same at half the size
@group(0) @binding(0) var larger_t: texture_2d<f32>;
@vertex fn vs_half(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1., 0., 1.);
}
@fragment fn fs_half(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let i = vec2i(at.xy)*2;
  return 0.25*(textureLoad(larger_t, i, 0) + textureLoad(larger_t, i + vec2i(1, 0), 0) + textureLoad(larger_t, i + vec2i(0, 1), 0)
    + textureLoad(larger_t, i + vec2i(1, 1), 0));
}
