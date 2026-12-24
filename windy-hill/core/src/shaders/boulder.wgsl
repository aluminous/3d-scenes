// The corners of a rock (`rock.wgsl` paints it)
@group(2) @binding(1) var<storage, read> copies: array<Copy>;
// place and half of how open the sky is; normal and how far the stone stands out along it from where it was before it was cut
@group(2) @binding(2) var<storage, read> corners: array<vec4u>;
struct Picked {
  // not read here: a draw for each view
  draws: array<u32, 20>,
  // the first corner of the mesh; which copy (16 bits), `fold` (3) and which patch of the mesh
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

struct Corner {
  P: vec4f,
  N: vec4f,
}

fn corner(n: u32) -> Corner {
  let q = corners[n];
  return Corner(vec4f(unpack2x16snorm(q.x), unpack2x16snorm(q.y)), vec4f(unpack2x16snorm(q.z), unpack2x16snorm(q.w)));
}

// Corner i of a patch that was picked. The farther away its rock is, the more it takes the shape of the next coarser mesh, so that
// nobody sees one take the place of the other
fn shaped(s: vec2u, i: u32) -> Corner {
  let fold = (s.y >> 16u) & 7u;
  let at = corner_at(s.y >> 19u, i, fold);
  var c = corner(s.x + number_of(at, fold));
  let k = copies[s.y & 65535u].pose[1].w;
  if k > 0.0 {
    let next = s.x + number_of(vec3u(0u, 0u, 5u), fold);
    let a = corner(next + number_of(coarser(at, 0u), fold - 1u));
    let b = corner(next + number_of(coarser(at, 1u), fold - 1u));
    c = Corner(mix(c.P, (a.P + b.P)*0.5, k), mix(c.N, (a.N + b.N)*0.5, k));
  }
  return c;
}

// `i`: which corner of the patch, `n`: which of the patches that were picked
@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
  let s = picked.seen[F.rocks.z + n];
  let c = shaped(s, i);
  let copy = s.y & 65535u;
  let pose = copies[copy].pose;
  let N = c.N;
  let p = c.P.xyz*pose[3].w;
  var out: V;
  out.W = pose[0].xyz*p.x + pose[1].xyz*p.y + pose[2].xyz*p.z + pose[3].xyz;
  // the inverse of the sizes, as normals need it
  out.N = normalize(pose[0].xyz*N.x/dot(pose[0].xyz, pose[0].xyz) + pose[1].xyz*N.y/dot(pose[1].xyz, pose[1].xyz) + pose[2].xyz*N.z/dot(pose[2].xyz, pose[2].xyz));
  out.own = vec2f(N.w, c.P.w);
  out.copy = copy;
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

// in a shadow map only the shape counts
@vertex
fn vs_shadow(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4f {
  let s = picked.seen[F.rocks.z + n];
  let pose = copies[s.y & 65535u].pose;
  let p = shaped(s, i).P.xyz*pose[3].w;
  return clip(F.vp*vec4f(pose[0].xyz*p.x + pose[1].xyz*p.y + pose[2].xyz*p.z + pose[3].xyz, 1.0));
}
