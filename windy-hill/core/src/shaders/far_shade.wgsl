struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) F: f32,
}

// half the width of each picture, its place in the atlas, its height: in heights of the tree
@group(2) @binding(0) var<uniform> boxes: array<vec4f, 12>;

struct A {
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
}

@vertex
fn vs(vert: A, @builtin(vertex_index) vi: u32) -> V {
  var out: V;
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  let wd = boxes[i32(vert.i1.x + 0.5) & 15].x*vert.i0.w;
  let L = min(2.6, length(F.sun.xz)/max(F.sun.y, 0.12))*vert.i0.w;
  let s = -normalize(F.sun.xz);
  let t = vec2f(-s.y, s.x);
  // it lies on the ground, so it is as long as the sun is low
  let c = vert.i0.xz + s*L*0.46;
  let o = t*q.x*wd*0.86 + s*q.y*(L*0.52 + wd*0.45);
  var P = vec3f(c.x + o.x, vert.i0.y + 0.35, c.y + o.y);
  P.y += dot(P.xz - vert.i0.xz, vert.i1.zw);
  out.U = q;
  let d = distance(P, F.cam.xyz);
  out.F = 1.0 - exp(-d*d/(d + 1300.0)/3000.0);
  // a little in front of the ground it lies on
  let c4 = F.vp*vec4f(P, 1.0);
  out.pos = clip(vec4f(c4.xy, c4.z - 0.00002*c4.w, c4.w));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let r = length(frag.U) + (textureSample(t_noise, s_noise, frag.U*0.7).x - 0.5)*0.35;
  let a = sstep(0.92, 0.80, r);
  if a < 0.02 {
    discard;
  }
  let k = clamp(F.c_shade.xyz/F.c_sun.xyz*1.25, vec3f(0.0), vec3f(1.0));
  out.c = vec4f(mix(vec3f(1.0), k, a*(1.0 - frag.F*0.75)*(1.0 - 0.7*F.sun.w)), 1.0);
  out.n = vec4f(1.0);
  return out;
}
