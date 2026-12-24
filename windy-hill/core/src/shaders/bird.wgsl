struct V {
  @builtin(position) pos: vec4f,
  @location(0) C: vec3f,
  @location(1) W: vec3f,
}

struct A {
  @location(0) P: vec3f,
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
}

// pos,size | heading,phase,flap,bank
@vertex
fn vs(vert: A) -> V {
  var out: V;
  let s = sign(vert.P.x);
  let r = abs(vert.P.x);
  let f = sin(vert.i1.y)*vert.i1.z;
  let a1 = f*0.75 + 0.18;
  let a2 = f*0.55*cos(0.7) - 0.30*vert.i1.z*cos(vert.i1.y) - 0.12;
  var p = vec3f(0.0, 0.0, vert.P.z);
  let in1 = min(r, 0.5);
  let o = max(0.0, r - 0.5);
  p.x = s*(in1*cos(a1) + o*cos(a1 + a2));
  p.y = in1*sin(a1) + o*sin(a1 + a2) + vert.P.y;
  let b = vert.i1.w;
  p = vec3f(mat2x2f(cos(b), sin(b), -sin(b), cos(b))*p.xy, p.z);
  let h = vert.i1.x;
  let t1 = mat2x2f(cos(h), sin(h), -sin(h), cos(h))*p.xz;
  p.x = t1.x;
  p.z = t1.y;
  out.W = vert.i0.xyz + p*vert.i0.w;
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  out.C = mix(vec3f(1.0, 0.99, 0.95), vec3f(0.22, 0.27, 0.34), sstep(0.80, 0.86, r));
  out.C = mix(out.C, out.C*vec3f(0.72, 0.82, 0.92), step(0.0, -f)*0.8);
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  out = put(fog_it(light(frag.C, 0.95), frag.W), vec3f(0, 1, 0), 0.0);
  return out;
}
