// h, wd: height and half width. lean: how far the tip bends over, for each metre of height. n: how the ground lies. sd: which way
// the blade is broad. Its colour runs from low to high
fn blade(root: vec3f, h: f32, wd: f32, lean: vec2f, n: vec3f, sd: vec3f, low: vec3f, high: vec3f) -> Grown {
  let ways = pack4x8snorm(vec4f(n.xz, sd.xz));
  return Grown(
    vec4u(bitcast<vec3u>(root), pack2x16float(vec2f(h, wd))),
    vec4u(pack2x16float(lean), ways, pack_color(low), pack_color(high))
  );
}
