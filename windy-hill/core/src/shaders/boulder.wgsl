// The corners of a rock (`rock.wgsl` paints it)
struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  // how far the stone was cut back here, in units of its corners; half of how open the sky is
  @location(2) own: vec2f,
  @location(3) @interpolate(flat) copy: u32,
}

struct A {
  // place, half of how open the sky is
  @location(0) P: vec4f,
  // normal, how far the stone stands out along it from where it was before it was cut
  @location(1) N: vec4f,
  @location(3) i0: vec4f,
  @location(4) i1: vec4f,
  @location(5) i2: vec4f,
  @location(6) i3: vec4f,
}

@vertex
fn vs(vert: A, @builtin(instance_index) copy: u32) -> V {
  let p = vert.P.xyz*vert.i3.w;
  let n = vert.N.xyz;
  var out: V;
  out.W = vert.i0.xyz*p.x + vert.i1.xyz*p.y + vert.i2.xyz*p.z + vert.i3.xyz;
  // the inverse of the sizes, as normals need it
  out.N = normalize(vert.i0.xyz*n.x/dot(vert.i0.xyz, vert.i0.xyz) + vert.i1.xyz*n.y/dot(vert.i1.xyz, vert.i1.xyz) + vert.i2.xyz*n.z/dot(vert.i2.xyz, vert.i2.xyz));
  out.own = vec2f(vert.N.w, vert.P.w);
  out.copy = copy;
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}
