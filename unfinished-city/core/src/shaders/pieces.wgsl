// Looks at every stroke once, before any is drawn, and keeps the stretches of it that may show.
@group(2) @binding(0) var squares: texture_2d<u32>;
@group(2) @binding(1) var around: texture_2d<u32>;
@group(2) @binding(2) var<storage, read> groups: array<u32>;
@group(2) @binding(3) var<storage, read_write> pieces: array<vec4u>;
@group(2) @binding(4) var<storage, read_write> tally: Tally;

/// What draws them, in lots of 64, and how many there are.
struct Tally {
  corners: u32,
  lots: atomic<u32>,
  first_corner: u32,
  first_vertex: u32,
  first_lot: u32,
  pieces: atomic<u32>,
}
/// Distances in `squares` and `around` are log2 of metres times this.
const CODE = 4095.9375;
/// Pixels begun one look to the next: so few that both ends lie in the same square or in two next to each other.
const STEP = 13.0;
/// A look at the wide map tells about so many steps at once.
const STRIDE = 12;

/// Can nothing at distance w or beyond be seen past the farthest thing there?
fn hidden(w: f32, far: u32) -> bool {
  return log2(max(w - play(w), 1.0)) > f32(far) / CODE;
}
fn square(p: vec2f) -> vec2i {
  return vec2i(clamp(p, vec2f(0.0), frame.size - 1.0)) >> vec2u(4u);
}
fn keep(at: u32, begin: f32, end: f32) {
  let i = atomicAdd(&tally.pieces, 1u);
  if i < arrayLength(&pieces) {
    pieces[i] = vec4u(at, bitcast<vec2u>(vec2f(begin, end)), 0u);
    if (i & 63u) == 0u {
      atomicAdd(&tally.lots, 1u);
    }
  }
}
@compute @workgroup_size(64)
fn sort_out(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) i: u32) {
  let at = groups[group.x] + i * 2u;
  let s = stroke(first_row(at));
  let tile = tile_of(at, frame.eye);
  let t = track(s.a + tile, s.b + tile, s.marks);
  let shown = on_page(t);
  let long = shown.y - shown.x;
  if t.len == 0.0 || long <= 0.0 {
    return;
  }
  let n = i32(ceil(long / STEP));
  let step = long / f32(n);
  // one over the distance changes evenly along the page
  let slope = (t.near.y - t.near.x) / t.len;
  let beside = abs(t.way.yx) * 1.3;
  var begun = -1;
  var k = 0;
  while k < n {
    let u = shown.x + f32(k) * step;
    let a = t.start + t.way * u;
    if k % STRIDE == 0 {
      let far = f32(STRIDE) * step;
      let w = 1.0 / max(t.near.x + max(slope * u, slope * (u + far)), 1e-6);
      if hidden(w, textureLoad(around, square(a + t.way * far * 0.5), 0).x) {
        if begun >= 0 {
          keep(at, shown.x + f32(begun) * step, u);
          begun = -1;
        }
        k += STRIDE;
        continue;
      }
    }
    let b = a + t.way * step;
    let w = 1.0 / max(t.near.x + max(slope * u, slope * (u + step)), 1e-6);
    let lo = square(min(a, b) - beside);
    let hi = square(max(a, b) + beside);
    let far = max(
      max(textureLoad(squares, lo, 0).x, textureLoad(squares, hi, 0).x),
      max(textureLoad(squares, vec2i(lo.x, hi.y), 0).x, textureLoad(squares, vec2i(hi.x, lo.y), 0).x),
    );
    if hidden(w, far) {
      if begun >= 0 {
        keep(at, shown.x + f32(begun) * step, u);
        begun = -1;
      }
    } else if begun < 0 {
      begun = k;
    }
    k++;
  }
  if begun >= 0 {
    keep(at, shown.x + f32(begun) * step, shown.y);
  }
}
