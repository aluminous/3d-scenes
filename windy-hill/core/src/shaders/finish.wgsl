// smooths the ink lines, or, where nothing has smoothed the shapes yet, everything
override EVERYWHERE: bool;

// the page the right way up
@vertex
fn vs_out(@builtin(vertex_index) i: u32) -> V {
  let p = vec2f(vec2u((i << 1u) & 2u, i & 2u));
  return V(vec4f(p*2.0 - 1.0, 0.0, 1.0), p);
}

fn lm(c: vec3f) -> f32 {
  return dot(c, vec3f(0.299, 0.587, 0.114));
}

fn smoothed(u: vec2f) -> vec3f {
  let e = F.res.zw;
  let T = textureSampleLevel(t_src, s_clamp, u, 0.0);
  let t0 = textureSampleLevel(t_src, s_clamp, u + e*vec2f(-1, -1), 0.0);
  let t1 = textureSampleLevel(t_src, s_clamp, u + e*vec2f(1, -1), 0.0);
  let t2 = textureSampleLevel(t_src, s_clamp, u + e*vec2f(-1, 1), 0.0);
  let t3 = textureSampleLevel(t_src, s_clamp, u + e, 0.0);
  let m = T.xyz;
  let a = lm(t0.xyz);
  let b = lm(t1.xyz);
  let c = lm(t2.xyz);
  let d = lm(t3.xyz);
  let M = lm(m);
  let W = max(select(0.0, 1.0, EVERYWHERE), sat(max(T.w, max(max(t0.w, t1.w), max(t2.w, t3.w)))*2.0 - 0.3));
  if W < 0.02 {
    return m;
  }
  let lo = min(M, min(min(a, b), min(c, d)));
  let hi = max(M, max(max(a, b), max(c, d)));
  if hi - lo < max(0.04, hi*0.11) {
    return m;
  }
  var g = vec2f(-(a + b - (c + d)), a + c - (b + d));
  let r = max((a + b + c + d)*0.03, 0.0078);
  g = clamp(g/(min(abs(g.x), abs(g.y)) + r), vec2f(-6.0), vec2f(6.0))*e;
  let A = 0.5*(textureSampleLevel(t_src, s_clamp, u + g*(1.0/3.0 - 0.5), 0.0).xyz + textureSampleLevel(t_src, s_clamp, u + g*(2.0/3.0 - 0.5), 0.0).xyz);
  let B = A*0.5 + 0.25*(textureSampleLevel(t_src, s_clamp, u - g*0.5, 0.0).xyz + textureSampleLevel(t_src, s_clamp, u + g*0.5, 0.0).xyz);
  let lb = lm(B);
  return mix(m, select(B, A, lb < lo || lb > hi), W);
}

@fragment
fn fs(frag: V) -> @location(0) vec4f {
  var out: vec4f;
  out = vec4f(smoothed(frag.U), 1.0);
  if F.lens.w > 0.0 {
    let b = textureSampleLevel(t_soft, s_clamp, frag.U, 0.0);
    out = vec4f(mix(out.xyz, b.xyz, max(sstep(0.8, 3.2, abs(circ(lin(depth_at(frag.U))))), sat(b.w*2.2))*F.lens.w), out.w);
  }
  return out;
}
