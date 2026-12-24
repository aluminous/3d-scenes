struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) W: vec3f,
  @location(2) N: vec3f,
  @location(3) @interpolate(flat) K: vec4f,
  @location(4) Q: vec2f,
}

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) Q: vec4f,
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
  @location(5) i2: vec4f,
  @location(6) i3: vec4f,
  @location(7) iK: vec4f,
}

// corner, size and chance of a cluster are in Q

// how far the wind has carried the middle of a cluster, and its corner, turned as it is turned
struct Blown {
  c: vec3f,
  q: vec2f,
}

fn blown(vert: A, M: mat4x4f) -> Blown {
  var c = (M*vec4f(vert.P, 1.0)).xyz;
  let w = wind_at(c.xz);
  let sc = length(vert.i1.xyz);
  let hgt = vert.P.y*sc;
  c += vec3f(w.x, 0.0, w.y)*0.035*hgt;
  c += vec3f(1.0, 0.5, 0.7)*sin(F.cam.w*(2.0 + vert.Q.w*2.0) + vert.Q.w*40.0 + c.x)*0.045*sc*(0.3 + w.z + F.wind.z*0.5);
  let a = (fract(vert.Q.w*7.31) - 0.5)*1.3 + sin(F.cam.w*1.7 + vert.Q.w*90.0)*0.10*(0.4 + w.z);
  return Blown(c, mat2x2f(cos(a), sin(a), -sin(a), cos(a))*vert.Q.xy*vert.Q.z*sc);
}

// one of the four clusters of the texture
fn cluster(Q: vec4f) -> vec2f {
  let cell = floor(fract(Q.w*13.7)*4.0);
  return (Q.xy*0.49 + 0.5 + vec2f(mod1(cell, 2.0), floor(cell*0.5)))*0.5;
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  let M = mat4x4f(vert.i0, vert.i1, vert.i2, vert.i3);
  let b = blown(vert, M);
  out.pos = clip(F.vp*vec4f(b.c + F.right.xyz*b.q.x + F.up.xyz*b.q.y, 1.0));
  out.U = cluster(vert.Q);
  out.Q = vert.Q.xy;
  out.W = b.c;
  out.N = normalize(mat3x3f(M[0].xyz, M[1].xyz, M[2].xyz)*vert.N);
  out.K = vec4f(vert.Q.w, vert.iK.xyz);
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let t = textureSample(t_leaf, s_leaf, frag.U);
  let al = sstep(0.30, 0.62, t.y);
  if al < 0.08 {
    discard;
  }
  let k = t.x/max(t.y, 0.01);
  let n = normalize(frag.N);
  let sh = mix(0.42, 1.0, shadow_at(frag.W + n*0.35 + F.sun.xyz*0.5))*mix(0.3, 1.0, cloud_shade(frag.W.xz));
  // crown first, then the cluster: lit on its shoulder, dark underneath, so clusters read as overlapping scallops
  var v = dot(n, F.sun.xyz)*0.38 + n.y*0.17 + 0.31 + frag.Q.y*0.13 + dot(frag.Q, vec2f(dot(F.right.xyz, F.sun.xyz), dot(F.up.xyz, F.sun.xyz)))*0.07 + (k - 0.60)*0.42 + (frag.K.x - 0.5)*0.15;
  let a0 = vec3f(0.22, 0.30, 0.13);
  let a1 = vec3f(0.30, 0.40, 0.14);
  let a2 = vec3f(0.44, 0.52, 0.17);
  let a3 = vec3f(0.65, 0.68, 0.27);
  var c = mix(mix(mix(a0, a1, sstep(0.27, 0.30, v)), a2, sstep(0.50, 0.53, v)), a3, sstep(0.74, 0.77, v));
  // a leaf with the sun behind it glows
  let bk = pow(sat(dot(normalize(frag.W - F.cam.xyz), normalize(F.sun.xyz*vec3f(1.0, 0.55, 1.0)))), 2.5)*(1.0 - F.sun.w)*sstep(0.42, 0.62, sh)*sstep(0.40, 0.60, k);
  c = mix(c, vec3f(0.66, 0.76, 0.20), bk*0.75);
  v += bk*0.3;
  c *= mix(vec3f(1.0), vec3f(0.88, 1.10, 0.85), frag.K.y);
  c *= mix(1.0, 0.45, sstep(0.34, 0.16, k));
  // in flower
  if fract(frag.K.x*57.3) < frag.K.w && frag.Q.y > -0.8 {
    c = mix(vec3f(0.86, 0.30, 0.14), vec3f(1.0, 0.70, 0.24), fract(frag.K.x*91.7))*mix(0.45, 1.0, sstep(0.30, 0.55, k));
  }
  let lit = sstep(0.20, 0.52, v)*sh;
  out = put(fog_it(light(c, lit), frag.W), n, 0.35);
  out.c.w = al;
  return out;
}

struct Shade {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
}

// the same for a shadow map: the clusters face the light
@vertex
fn vs_shadow(vert: A) -> Shade {
  let b = blown(vert, mat4x4f(vert.i0, vert.i1, vert.i2, vert.i3));
  return Shade(clip(F.vp*vec4f(b.c + F.right.xyz*b.q.x + F.up.xyz*b.q.y, 1.0)), cluster(vert.Q));
}

@fragment
fn fs_shadow(frag: Shade) {
  if textureSample(t_leaf, s_leaf, frag.U).y < 0.5 {
    discard;
  }
}
