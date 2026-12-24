// The corners of a rock (`rock.wgsl` paints it)
@group(2) @binding(1) var<storage, read> copies: array<Copy>;
// place and half of how open the sky is; normal and how far the stone stands out along it from where it was before it was cut
@group(2) @binding(2) var<storage, read> corners: array<vec4u>;
struct Picked {
  // not read here: a draw for each view
  draws: array<u32, 20>,
  // the first corner of a patch, and which copy
  seen: array<vec2u>,
}
@group(2) @binding(3) var<storage, read> picked: Picked;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  // how far the stone was cut back here, in units of its corners; half of how open the sky is
  @location(2) own: vec2f,
  @location(3) @interpolate(flat) copy: u32,
}

// `i`: which corner of the patch, `n`: which of the patches that were picked
@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
  let s = picked.seen[F.rocks.z + n];
  let q = corners[s.x + corner_in(i, s.y >> 16u)];
  let copy = s.y & 65535u;
  let pose = copies[copy].pose;
  let P = vec4f(unpack2x16snorm(q.x), unpack2x16snorm(q.y));
  let N = vec4f(unpack2x16snorm(q.z), unpack2x16snorm(q.w));
  let p = P.xyz*pose[3].w;
  var out: V;
  out.W = pose[0].xyz*p.x + pose[1].xyz*p.y + pose[2].xyz*p.z + pose[3].xyz;
  // the inverse of the sizes, as normals need it
  out.N = normalize(pose[0].xyz*N.x/dot(pose[0].xyz, pose[0].xyz) + pose[1].xyz*N.y/dot(pose[1].xyz, pose[1].xyz) + pose[2].xyz*N.z/dot(pose[2].xyz, pose[2].xyz));
  out.own = vec2f(N.w, P.w);
  out.copy = copy;
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

// in a shadow map only the shape counts
@vertex
fn vs_shadow(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4f {
  let s = picked.seen[F.rocks.z + n];
  let q = corners[s.x + corner_in(i, s.y >> 16u)];
  let pose = copies[s.y & 65535u].pose;
  let p = vec3f(unpack2x16snorm(q.x), unpack2x16snorm(q.y).x)*pose[3].w;
  return clip(F.vp*vec4f(pose[0].xyz*p.x + pose[1].xyz*p.y + pose[2].xyz*p.z + pose[3].xyz, 1.0));
}
