// Picks the patches of rocks that a view shows: those that are in sight and not turned away from us. In a shadow map, that is from the
// light

// up to 64 patches of one copy
struct Chunk {
  // which one; from the 17th bit on, how many patches lie side by side in its strips
  copy: u32,
  // the first corner and the first patch of its mesh
  corner: u32,
  first: u32,
  // which patch of the mesh comes first here
  start: u32,
}
struct Draw {
  corners: u32,
  patches: atomic<u32>,
  corner: u32,
  base: u32,
  first: u32,
}
struct Picked {
  draws: array<Draw, 4>,
  // the first corner, and which copy
  seen: array<vec2u>,
}
@group(1) @binding(0) var<storage, read> chunks: array<Chunk>;
@group(1) @binding(1) var<storage, read> copies: array<Copy>;
@group(1) @binding(2) var<storage, read> bounds: array<vec4u>;
@group(1) @binding(3) var<storage, read_write> picked: Picked;

@compute @workgroup_size(64)
fn cs(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) i: u32) {
  let c = chunks[F.rocks.y + id.x];
  let a = c.copy >> 16u;
  let k = c.start + i;
  if k >= 5u*a*a {
    return;
  }
  // a ball round it, which way it faces, and the sine of the angle by which its triangles differ from that (`bound.wgsl`)
  let b = bounds[c.first + k];
  let middle = vec3f(unpack2x16snorm(b.x), unpack2x16snorm(b.y).x);
  let r = unpack2x16snorm(b.y).y;
  if r < 0.0 {
    return;
  }
  let axis = vec3f(unpack2x16snorm(b.z), unpack2x16snorm(b.w).x);
  let spread = unpack2x16snorm(b.w).y;

  let pose = copies[c.copy & 65535u].pose;
  let long = vec3f(dot(pose[0].xyz, pose[0].xyz), dot(pose[1].xyz, pose[1].xyz), dot(pose[2].xyz, pose[2].xyz));
  let unit = pose[3].w;
  let q = middle*unit;
  let at = F.vp*vec4f(pose[0].xyz*q.x + pose[1].xyz*q.y + pose[2].xyz*q.z + pose[3].xyz, 1.0);
  let reach = r*unit*sqrt(max(long.x, max(long.y, long.z)));
  // how much a metre is on the page, to the right, up and ahead
  let x = vec3f(F.vp[0].x, F.vp[1].x, F.vp[2].x);
  let y = vec3f(F.vp[0].y, F.vp[1].y, F.vp[2].y);
  let w = vec3f(F.vp[0].w, F.vp[1].w, F.vp[2].w);
  if at.w + at.x < -reach*length(w + x) || at.w - at.x < -reach*length(w - x) || at.w + at.y < -reach*length(w + y) || at.w - at.y < -reach*length(w - y) {
    return;
  }

  // where it is seen from, in the rock's own units. The light is far away: only its direction counts
  let near = dot(w, w) > 0.0;
  let from_ = select(F.sun.xyz, F.cam.xyz - pose[3].xyz, near);
  let eye = vec3f(dot(from_, pose[0].xyz), dot(from_, pose[1].xyz), dot(from_, pose[2].xyz))/(long*unit);
  let way = select(-eye, middle - eye, near);
  if spread < 1.0 && dot(way, axis) > spread*length(way) + select(0.0, r, near) {
    return;
  }
  let n = atomicAdd(&picked.draws[F.rocks.x].patches, 1u);
  picked.seen[F.rocks.z + n] = vec2u(c.corner + patch_corner(k, a), c.copy);
}
