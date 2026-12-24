struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) N: vec3f,
  @location(2) P: vec3f,
  @location(3) Q: vec2f,
}

// left and bottom of what is photographed, half its width, its height
@group(1) @binding(0) var<uniform> box: vec4f;

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  @location(2) Q: vec4f,
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  let a = (fract(vert.Q.w*7.31) - 0.5)*1.3;
  let q = mat2x2f(cos(a), sin(a), -sin(a), cos(a))*vert.Q.xy*vert.Q.z;
  let p = vert.P + vec3f(q, vert.Q.y*0.02);
  let cell = floor(fract(vert.Q.w*13.7)*4.0);
  out.U = (vert.Q.xy*0.49 + 0.5 + vec2f(mod1(cell, 2.0), floor(cell*0.5)))*0.5;
  out.N = vert.N;
  out.P = vert.P;
  out.Q = vert.Q.xy;
  out.pos = clip(vec4f((p.x - box.x)/box.z, (p.y - box.y)/box.w*2.0 - 1.0, -p.z*0.12, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let t = textureSample(t_leaf, s_leaf, frag.U);
  if t.y < 0.5 {
    discard;
  }
  let n = normalize(normalize(frag.N) + vec3f(frag.Q.x*0.35, frag.Q.y*0.45, 0.12));
  out.c = vec4f(n*0.5 + 0.5, 1.0);
  out.n = vec4f(t.x/max(t.y, 0.01), 0.0, clamp((frag.P.y - box.y)/box.w, 0.0, 1.0), 1.0);
  return out;
}
