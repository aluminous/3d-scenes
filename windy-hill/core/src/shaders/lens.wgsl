@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  let z = lin(depth_at(frag.U));
  let c0 = abs(circ(z));
  var r = 0.7;
  var n = 1.0;
  var near = 0.0;
  var s = textureSampleLevel(t_src, s_clamp, frag.U, 0.0).xyz;
  let e = F.res.zw;
  var a = textureSample(t_noise, s_noise, frag.pos.xy/256.0).w*6.28;
  for (var i = 0; i < 64; i++) {
    r = sqrt((f32(i) + 0.6)/64.0)*F.lens.z;
    a += 2.39996;
    let u = frag.U + vec2f(cos(a), sin(a))*r*e;
    let q = textureSampleLevel(t_src, s_clamp, u, 0.0).xyz;
    let zq = lin(depth_at(u));
    let c = circ(zq);
    var k = abs(c);
    if zq > z {
      k = min(k, c0*2.0);
    }
    let m = sstep(r - 1.5, r + 1.5, k);
    let l = 1.0 + 3.0*sstep(0.80, 1.0, dot(q, vec3f(0.3, 0.59, 0.11)));
    s += mix(s/n, q, m)*l;
    n += l;
    near += m*step(c, -1.0);
  }
  out = vec4f(s/n, near/64.0);
  return out;
}
