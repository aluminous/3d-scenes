struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) T: vec4f,
}

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) T: vec4f,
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
  out.N = mat3x3f(M[0].xyz, M[1].xyz, M[2].xyz)*vert.N;
  out.T = vert.T;
  out.pos = clip(F.vp*w);
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  var n = normalize(frag.N);
  let V_ = normalize(F.cam.xyz - frag.W);
  if dot(n, V_) < 0.0 {
    n = -n;
  }
  let k = i32(frag.T.w + 0.5);
  let sd = frag.T.z;
  let px = distance(frag.W, F.cam.xyz)*F.right.w;
  let a = textureSample(t_noise, s_noise, vec2f(frag.T.x*0.33, frag.T.y*3.7) + sd*3.71);
  let b = textureSample(t_noise, s_noise, vec2f(frag.T.x*0.9, frag.T.y*9.0) + sd*1.37);
  var c0: vec3f;
  var c1: vec3f;
  var c2: vec3f;
  // warm wood
  if k == 1 {
    c0 = vec3f(0.44, 0.27, 0.17);
    c1 = vec3f(0.66, 0.43, 0.27);
    c2 = vec3f(0.84, 0.62, 0.40);
  } else if k == 2 {
    // rope
    c0 = vec3f(0.45, 0.36, 0.23);
    c1 = vec3f(0.68, 0.57, 0.37);
    c2 = vec3f(0.88, 0.78, 0.55);
  } else if k == 3 {
    // white paint
    c0 = vec3f(0.62, 0.66, 0.66);
    c1 = vec3f(0.84, 0.86, 0.82);
    c2 = vec3f(0.97, 0.97, 0.91);
  } else if k == 4 {
    // blue paint
    c0 = vec3f(0.10, 0.28, 0.38);
    c1 = vec3f(0.14, 0.42, 0.54);
    c2 = vec3f(0.27, 0.58, 0.67);
  } else {
    // wood gone grey in the weather
    c0 = vec3f(0.36, 0.32, 0.29);
    c1 = vec3f(0.56, 0.51, 0.45);
    c2 = vec3f(0.75, 0.71, 0.62);
  }
  let v = dot(n, F.sun.xyz) + (a.z - 0.5)*0.45 + (fract(sd*7.3) - 0.5)*0.25;
  var c = mix(mix(c0, c1, sstep(0.08, 0.12, v)), c2, sstep(0.50, 0.54, v));
  // worn through
  if k > 2 {
    c = mix(c, vec3f(0.52, 0.44, 0.35), sstep(0.70, 0.73, b.x*0.6 + a.z*0.4 + 0.06*step(0.5, fract(sd*3.1))));
  }
  let fw = fwidth(a.z)*1.1 + 0.003;
  var ln = cov(abs(a.z - 0.5), 0.007, fw)*sstep(0.12, 0.04, fw)*select(1.0, 0.35, k > 2);
  let f2 = fwidth(b.z)*1.1 + 0.003;
  ln = max(ln, cov(abs(b.z - 0.46), 0.006, f2)*sstep(0.12, 0.04, f2)*0.5*f32(k < 2));
  if k == 2 {
    let tw = (frag.T.x + frag.T.y*0.6)*34.0;
    let ft = fwidth(tw);
    ln = max(ln, sstep(0.16 + ft, 0.02, abs(fract(tw) - 0.5))*sstep(0.7, 0.25, ft));
  }
  let lit = sstep(0.0, 0.07, dot(n, F.sun.xyz) + 0.03)*shadow_at(frag.W + n*0.05)*mix(0.25, 1.0, cloud_shade(frag.W.xz));
  var col = light(c, lit);
  col = mix(col, F.c_ink.xyz*0.45 + col*0.15, ln*0.8);
  if k == 2 {
    col *= 1.3;
  }
  // ropes are too thin to be outlined
  out = put(fog_it(col, frag.W), n, select(0.85, 0.12, k == 2));
  return out;
}
