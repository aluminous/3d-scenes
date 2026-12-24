struct V {
  @builtin(position) pos: vec4f,
  @location(0) N: vec3f,
}

// left and bottom of what is photographed, half its width, its height
@group(1) @binding(0) var<uniform> box: vec4f;

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  out.N = vert.N;
  out.pos = clip(vec4f((vert.P.x - box.x)/box.z, (vert.P.y - box.y)/box.w*2.0 - 1.0, -vert.P.z*0.12, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  out.c = vec4f(normalize(frag.N)*0.5 + 0.5, 1.0);
  out.n = vec4f(0.55, 1.0, 0.1, 1.0);
  return out;
}
