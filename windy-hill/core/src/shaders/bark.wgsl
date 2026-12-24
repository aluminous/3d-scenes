struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) T: vec2f,
}

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) T: vec2f,
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
  @location(5) i2: vec4f,
  @location(6) i3: vec4f,
  @location(7) iK: vec4f,
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  let M = mat4x4f(vert.i0, vert.i1, vert.i2, vert.i3);
  let w = M*vec4f(vert.P, 1.0);
  out.W = w.xyz;
  out.N = normalize(mat3x3f(M[0].xyz, M[1].xyz, M[2].xyz)*vert.N);
  out.T = vert.T;
  out.pos = clip(F.vp*w);
  return out;
}

// around the limb, along it in metres
@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let n = normalize(frag.N);
  let q = vec2f(frag.T.x*3.0 + frag.T.y*0.22, frag.T.y*0.16);
  let a = textureSample(t_noise, s_noise, q);
  let b = textureSample(t_noise, s_noise, q*vec2f(1.0, 2.2)*2.0 + 0.3);
  let v = dot(n, F.sun.xyz) + (a.z - 0.5)*0.7 + (b.x - 0.5)*0.3;
  var c = mix(mix(vec3f(0.33, 0.22, 0.19), vec3f(0.55, 0.37, 0.28), sstep(0.02, 0.06, v)), vec3f(0.80, 0.59, 0.42), sstep(0.46, 0.50, v));
  let fw = fwidth(a.z) + 0.004;
  let ln = sstep(0.016 + fw, 0.002, abs(a.z - 0.5))*sstep(0.16, 0.05, fw);
  c = mix(c, vec3f(0.40, 0.46, 0.19), sstep(0.60, 0.63, b.z + n.y*0.12)*0.7);
  // the crown lets some light through
  let col = light(c, sstep(0.0, 0.08, v)*mix(0.34, 1.0, shadow_at(frag.W + n*0.15)));
  out = put(fog_it(mix(col, F.c_ink.xyz*0.45 + col*0.12, ln*0.85), frag.W), n, 1.0);
  return out;
}
