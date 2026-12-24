struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) W: vec3f,
  @location(2) @interpolate(flat) R: vec3f,
  @location(3) @interpolate(flat) T: vec3f,
  @location(4) @interpolate(flat) K: vec4f,
  @location(5) @interpolate(flat) Cs: f32,
}

// half the width of each picture, its place in the atlas, its height: in heights of the tree
@group(2) @binding(0) var<uniform> boxes: array<vec4f, 12>;
// the pictures: normals, then tone and height
@group(2) @binding(1) var t_trees: texture_2d<f32>;
@group(2) @binding(2) var t_tones: texture_2d<f32>;

struct A {
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
}

// foot, height | sprite + 16 if mirrored, tint*8 + seed, slope x, slope z
@vertex
fn vs(vert: A, @builtin(vertex_index) vi: u32) -> V {
  var out: V;
  let q = array<vec2f, 6>(vec2f(-1, 0), vec2f(1, 0), vec2f(1, 1), vec2f(-1, 0), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  let to = normalize(vec3f(F.cam.x - vert.i0.x, 0.0, F.cam.z - vert.i0.z));
  let r = vec3f(to.z, 0.0, -to.x);
  let sp = i32(vert.i1.x + 0.5);
  let mi = select(1.0, -1.0, sp > 15);
  let bx = boxes[sp & 15];
  let w = wind_at(vert.i0.xz*0.4).z;
  // from a little below the ground to the top of the tree. All are drawn a little lower than they were built
  let y = q.y*bx.w*0.937 - 0.04;
  var P = vert.i0.xyz + (r*q.x*bx.x + vec3f(0, 1, 0)*y + to*0.35)*vert.i0.w;
  let t1 = P.xz + F.wind.xy*w*y*vert.i0.w*0.025;
  P.x = t1.x;
  P.z = t1.y;
  out.U = bx.yz + vec2f(q.x*mi*0.5 + 0.5, q.y)*vec2f(1.0/6.0, 0.5);
  out.W = P;
  out.R = r*mi;
  out.T = to;
  out.K = vec4f(0.0, 0.0, fract(vert.i1.y), floor(vert.i1.y)/8.0);
  out.Cs = cloud_far(vert.i0.xz);
  out.pos = clip(F.vp*vec4f(P, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let a = textureSample(t_trees, s_atlas, frag.U);
  let al = sstep(0.26, 0.55, a.w);
  if al < 0.08 {
    discard;
  }
  var b = textureSample(t_tones, s_atlas, frag.U);
  let m = a.xyz/max(a.w, 0.05)*2.0 - 1.0;
  b /= max(b.w, 0.05);
  let n = normalize(frag.R*m.x + vec3f(0, 1, 0)*m.y + frag.T*m.z*0.8);
  let v = dot(n, F.sun.xyz)*0.40 + n.y*0.16 + 0.34 + (b.x - 0.60)*0.45 + (frag.K.z - 0.5)*0.12 + (b.z - 0.5)*0.10;
  let a0 = vec3f(0.13, 0.21, 0.12);
  let a1 = vec3f(0.22, 0.33, 0.14);
  let a2 = vec3f(0.39, 0.50, 0.18);
  let a3 = vec3f(0.60, 0.65, 0.27);
  var c = mix(mix(mix(a0, a1, sstep(0.27, 0.31, v)), a2, sstep(0.47, 0.51, v)), a3, sstep(0.69, 0.73, v));
  c *= mix(vec3f(0.90, 1.02, 0.92), vec3f(1.12, 1.0, 0.82), frag.K.w);
  c = mix(c, vec3f(0.36, 0.26, 0.20), b.y);
  c *= mix(0.72, 1.0, sstep(0.0, 0.25, b.z));
  out = put(fog_it(light(c, sstep(0.22, 0.54, v)*mix(0.42, 1.0, frag.Cs)), frag.W), n, 0.45);
  out.c.w = al;
  return out;
}
