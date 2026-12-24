// one direction at a time; the second pair of passes reaches farther
override DOWN: bool;
override REACH: f32;

@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  let d = select(vec2f(1.0, 0.0), vec2f(0.0, 1.0), DOWN)*REACH/vec2f(textureDimensions(t_src));
  var c = textureSampleLevel(t_src, s_clamp, frag.U, 0.0).xyz*0.2;
  for (var i = 1; i <= 5; i++) {
    let w = exp(-f32(i*i)/9.0)*0.2*0.78;
    c += (textureSampleLevel(t_src, s_clamp, frag.U + d*f32(i)*1.4, 0.0).xyz + textureSampleLevel(t_src, s_clamp, frag.U - d*f32(i)*1.4, 0.0).xyz)*w;
  }
  out = vec4f(c, 1.0);
  return out;
}
