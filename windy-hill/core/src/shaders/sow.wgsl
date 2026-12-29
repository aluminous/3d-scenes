// Everything that grows does so in square tiles. The processor sends only the numbers of the tiles that may be in sight; where each
// plant stands and how it looks follows from its number. `grow` comes with each kind (`sow_*.wgsl`).
struct Tile {
  // which one, which ring of detail, which field
  tile: vec4i,
  // metres across, from and to what distance it is drawn, half width of a blade
  lod: vec4f,
  height: f32,
  // how many grow here
  count: u32,
  // 1: this ring goes on over the border of the detailed ground
  wide: u32,
}
const FIELDS = 11u;
@group(2) @binding(0) var<uniform> fields: array<Field, FIELDS>;
@group(2) @binding(1) var<storage, read> tiles: array<Tile>;
// 64 plants each: the number of their tile, and in the lowest eight bits, which 64 of it
@group(2) @binding(2) var<storage, read> chunks: array<u32>;
@group(2) @binding(3) var<storage, read_write> counts: array<atomic<u32>, FIELDS>;
@group(2) @binding(4) var<storage, read_write> grown: array<Grown>;

// The first field of this kind
override FIELD: u32;

// The k-th plant of this group. Every kind begins in a function of its own name: that is what the wallpaper app tells when the driver
// of a phone refuses a shader
fn sow(group: u32, k: u32) {
  let chunk = chunks[fields[FIELD].chunk + group];
  let U = tiles[chunk >> 8u];
  let i = (chunk & 255u)*64u + k;
  if i < U.count {
    grow(U, i32(i));
  }
}

// Leaves one to be drawn
fn keep(U: Tile, g: Grown) {
  let n = atomicAdd(&counts[U.tile.w], 1u);
  if n < fields[U.tile.w].most {
    grown[fields[U.tile.w].first + n] = g;
  }
}

// Can a ball be seen?
fn in_sight(c: vec3f, r: f32) -> bool {
  let p = F.vp*vec4f(c, 1.0);
  // a metre at that place, in clip space
  let x = length(vec3f(F.vp[0].x, F.vp[1].x, F.vp[2].x));
  let y = length(vec3f(F.vp[0].y, F.vp[1].y, F.vp[2].y));
  return p.w > -r && abs(p.x) < p.w + r*(x + 1.0) && abs(p.y) < p.w + r*(y + 1.0);
}
