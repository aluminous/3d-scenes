// Picks the patches of rocks that a view shows: those that are in sight and not turned away from us. In a shadow map, that is from the
// light. They keep their order: where two of them lie in one plane, the later one is seen, and that must not change from frame to frame.
// So `look` only marks what is seen, `add` counts how much that is, and `put` writes the list

// up to 64 patches of one copy
struct Chunk {
  // which one; from the 17th bit on, `fold` (`strip.wgsl`)
  copy: u32,
  // the first corner and the first patch of its mesh
  corner: u32,
  first: u32,
  // which patch of the mesh comes first here
  start: u32,
  // which of them are seen, a bit for each, and how many are picked before them
  seen: vec2u,
  before: u32,
}
struct Draw {
  corners: u32,
  patches: u32,
  corner: u32,
  base: u32,
  first: u32,
}
struct Picked {
  draws: array<Draw, 4>,
  // see `boulder.wgsl`
  seen: array<vec2u>,
}
@group(1) @binding(0) var<storage, read_write> chunks: array<Chunk>;
@group(1) @binding(1) var<storage, read> copies: array<Copy>;
@group(1) @binding(2) var<storage, read> bounds: array<vec4u>;
@group(1) @binding(3) var<storage, read_write> picked: Picked;

// Does this view show patch k of a mesh whose patches begin at `first`? `copy` as in a chunk
fn shows(copy: u32, first: u32, k: u32) -> bool {
  if k >= 5u << (2u*(copy >> 16u)) {
    return false;
  }
  // a ball round it, which way it faces, and the sine of the angle by which its triangles differ from that (`bound.wgsl`)
  let b = bounds[first + k];
  let middle = vec3f(unpack2x16snorm(b.x), unpack2x16snorm(b.y).x);
  let r = unpack2x16snorm(b.y).y;
  if r < 0.0 {
    return false;
  }
  let axis = vec3f(unpack2x16snorm(b.z), unpack2x16snorm(b.w).x);
  let spread = unpack2x16snorm(b.w).y;

  let pose = copies[copy & 65535u].pose;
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
    return false;
  }

  // where it is seen from, in the rock's own units. The light is far away: only its direction counts
  let near = dot(w, w) > 0.0;
  let from_ = select(F.sun.xyz, F.cam.xyz - pose[3].xyz, near);
  let eye = vec3f(dot(from_, pose[0].xyz), dot(from_, pose[1].xyz), dot(from_, pose[2].xyz))/(long*unit);
  let way = select(-eye, middle - eye, near);
  return spread >= 1.0 || dot(way, axis) <= spread*length(way) + select(0.0, r, near);
}

var<workgroup> marks: array<atomic<u32>, 2>;

@compute @workgroup_size(64)
fn look(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) i: u32) {
  let c = F.rocks.y + id.x;
  if shows(chunks[c].copy, chunks[c].first, chunks[c].start + i) {
    atomicOr(&marks[i >> 5u], 1u << (i & 31u));
  }
  workgroupBarrier();
  if i == 0u {
    chunks[c].seen = vec2u(atomicLoad(&marks[0]), atomicLoad(&marks[1]));
  }
}

fn number(c: u32) -> u32 {
  let n = countOneBits(chunks[c].seen);
  return n.x + n.y;
}

var<workgroup> sums: array<u32, 64>;

// The list of chunks falls into 64 parts, which are added up side by side
@compute @workgroup_size(64)
fn add(@builtin(local_invocation_index) i: u32) {
  let part = (F.rocks.w + 63u)/64u;
  let begin = F.rocks.y + min(i*part, F.rocks.w);
  let end = F.rocks.y + min((i + 1u)*part, F.rocks.w);
  var n = 0u;
  for (var c = begin; c < end; c++) {
    n += number(c);
  }
  sums[i] = n;
  workgroupBarrier();
  n = 0u;
  for (var k = 0u; k < i; k++) {
    n += sums[k];
  }
  for (var c = begin; c < end; c++) {
    chunks[c].before = n;
    n += number(c);
  }
  if i == 63u {
    picked.draws[F.rocks.x].patches = n;
  }
}

@compute @workgroup_size(64)
fn put(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) i: u32) {
  let c = F.rocks.y + id.x;
  let seen = chunks[c].seen;
  let half = select(seen.x, seen.y, i > 31u);
  let bit = 1u << (i & 31u);
  if (half & bit) == 0u {
    return;
  }
  let n = chunks[c].before + countOneBits(half & (bit - 1u)) + select(0u, countOneBits(seen.x), i > 31u);
  picked.seen[F.rocks.z + n] = vec2u(chunks[c].corner, chunks[c].copy | ((chunks[c].start + i) << 19u));
}
