// Squeezes a picture into the compressed format of the graphics device: 4 by 4 texels become 16 bytes.
// Every block stores two colours, and for each texel how far it lies between them.
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> blocks: array<vec4u>;
@group(0) @binding(2) var<uniform> job: Job;
struct Job {
  first: u32,    // where this picture starts in `blocks`
  row: u32,      // blocks from one row to the next
  cutout: u32,   // 1 if alpha cuts the picture out, so that nobody sees the colours where it is low
}

// Colours run from 0 to 255 here
var<private> texels: array<vec4f, 16>;

struct Ends { a: vec4f, b: vec4f }

// The line through the colours along which they differ most
fn first_guess() -> Ends {
  var mean = vec4f(0.0);
  for (var i = 0; i < 16; i++) { mean += texels[i] / 16.0; }
  var spread = mat4x4f();
  for (var i = 0; i < 16; i++) {
    let d = texels[i] - mean;
    spread += mat4x4f(d * d.x, d * d.y, d * d.z, d * d.w);
  }
  var axis = vec4f(1.0, 1.1, 0.9, 1.05);
  for (var i = 0; i < 6; i++) {
    axis = spread * axis;
    let size = max(max(abs(axis.x), abs(axis.y)), max(abs(axis.z), abs(axis.w)));
    if (size < 1e-6) { return Ends(mean, mean); } // all the same colour
    axis /= size;
  }
  axis = normalize(axis);
  var low = 1e9;
  var high = -1e9;
  for (var i = 0; i < 16; i++) {
    let along = dot(texels[i] - mean, axis);
    low = min(low, along);
    high = max(high, along);
  }
  return Ends(clamp(mean + axis * low, vec4f(0.0), vec4f(255.0)), clamp(mean + axis * high, vec4f(0.0), vec4f(255.0)));
}

fn along(c: vec4f, e: Ends) -> f32 {
  let d = e.b - e.a;
  return saturate(dot(c - e.a, d) / max(dot(d, d), 1e-6));
}

// Given the steps the texels fall on, the two colours that suit them best
fn better(e: Ends, steps: f32) -> Ends {
  var aa = 0.0;
  var ab = 0.0;
  var bb = 0.0;
  var ca = vec4f(0.0);
  var cb = vec4f(0.0);
  for (var i = 0; i < 16; i++) {
    let b = round(along(texels[i], e) * steps) / steps;
    let a = 1.0 - b;
    aa += a * a;
    ab += a * b;
    bb += b * b;
    ca += a * texels[i];
    cb += b * texels[i];
  }
  let det = aa * bb - ab * ab;
  if (det < 1e-4) { return e; } // all on one step
  let low = vec4f(0.0);
  let high = vec4f(255.0);
  return Ends(clamp((ca * bb - cb * ab) / det, low, high), clamp((cb * aa - ca * ab) / det, low, high));
}

// The finished block, filled from its lowest bit upwards
var<private> block: array<u32, 4>;
var<private> filled: u32;
fn put(value: u32, bits: u32) {
  let word = filled / 32u;
  let shift = filled % 32u;
  block[word] |= value << shift;
  if (shift + bits > 32u) { block[word + 1u] |= value >> (32u - shift); }
  filled += bits;
}

#ifdef ASTC
const STEPS = 7.0;
// For 0 to 255: the nearest value the format can store, times 256, plus its code: a digit from 0 to 2 times 64, plus
// six bits. After those, five such digits packed into eight bits, by d0 + 3 d1 + 9 d2 + 27 d3 + 81 d4.
@group(0) @binding(3) var<uniform> TABLES: array<vec4u, 128>;
fn stored(value: f32) -> u32 {
  let i = u32(value + 0.5);
  return TABLES[i / 4u][i % 4u];
}
fn packed_digits(i: u32) -> u32 { return TABLES[64u + i / 4u][i % 4u]; }

fn encode(best: Ends) {
  var a: array<u32, 4>;
  var b: array<u32, 4>;
  for (var i = 0; i < 4; i++) {
    a[i] = stored(best.a[i]);
    b[i] = stored(best.b[i]);
  }
  // The brighter colour comes second; the other way round means something else
  if ((a[0] >> 8u) + (a[1] >> 8u) + (a[2] >> 8u) > (b[0] >> 8u) + (b[1] >> 8u) + (b[2] >> 8u)) {
    let swap = a;
    a = b;
    b = swap;
  }
  let e = Ends(vec4f(vec4u(a[0], a[1], a[2], a[3]) >> vec4u(8u)), vec4f(vec4u(b[0], b[1], b[2], b[3]) >> vec4u(8u)));

  put(83u, 11u);  // 4 by 4 weights of three bits
  put(0u, 2u);    // one pair of colours
  put(12u, 4u);   // red, green, blue and alpha
  var v = array<u32, 10>(a[0], b[0], a[1], b[1], a[2], b[2], a[3], b[3], 0u, 0u);
  for (var g = 0u; g < 2u; g++) {
    var digits = 0u;
    var worth = 1u;
    for (var i = 0u; i < 5u; i++) {
      digits += ((v[g * 5u + i] & 255u) >> 6u) * worth;
      worth *= 3u;
    }
    let d = packed_digits(digits);
    put(v[g * 5u] & 63u, 6u);
    put(d & 3u, 2u);
    put(v[g * 5u + 1u] & 63u, 6u);
    put((d >> 2u) & 3u, 2u);
    put(v[g * 5u + 2u] & 63u, 6u);
    put((d >> 4u) & 1u, 1u);
    if (g == 1u) { break; } // the last two of ten do not exist
    put(v[g * 5u + 3u] & 63u, 6u);
    put((d >> 5u) & 3u, 2u);
    put(v[g * 5u + 4u] & 63u, 6u);
    put((d >> 7u) & 1u, 1u);
  }
  // Weights fill the block from the other end, all bits in reverse
  for (var i = 0u; i < 16u; i++) {
    let step = u32(along(texels[i], e) * STEPS + 0.5);
    for (var bit = 0u; bit < 3u; bit++) {
      let at = 127u - (i * 3u + bit);
      block[at / 32u] |= ((step >> bit) & 1u) << (at % 32u);
    }
  }
}
#else
// BC7, mode 6
const STEPS = 15.0;
// The nearest storable colour: seven bits for each channel, and one more that all four share. Returned times two plus
// that.
fn stored(c: vec4f) -> vec4u {
  let even = vec4u(clamp(round(c * 0.5), vec4f(0.0), vec4f(127.0))) * 2u;
  let odd = vec4u(clamp(round((c - 1.0) * 0.5), vec4f(0.0), vec4f(127.0))) * 2u + 1u;
  let de = vec4f(even) - c;
  let d_odd = vec4f(odd) - c;
  return select(odd, even, dot(de, de) <= dot(d_odd, d_odd));
}

fn encode(best: Ends) {
  var a = stored(best.a);
  var b = stored(best.b);
  var e = Ends(vec4f(a), vec4f(b));
  // The first texel has no room for its highest bit, so it must lie nearer to the first colour
  if (along(texels[0], e) * STEPS + 0.5 >= 8.0) {
    let swap = a;
    a = b;
    b = swap;
    e = Ends(e.b, e.a);
  }
  put(64u, 7u);
  for (var i = 0; i < 4; i++) {
    put(a[i] >> 1u, 7u);
    put(b[i] >> 1u, 7u);
  }
  put(a.x & 1u, 1u);
  put(b.x & 1u, 1u);
  for (var i = 0; i < 16; i++) {
    let step = u32(along(texels[i], e) * STEPS + 0.5);
    if (i == 0) { put(min(step, 7u), 3u); } else { put(step, 4u); }
  }
}
#endif

// Give the texels that nobody sees the average colour of the others: then they do not stand in the way
fn forget_unseen() {
  var sum = vec4f(1e-4);
  for (var i = 0; i < 16; i++) { sum += vec4f(texels[i].rgb, 1.0) * seen(texels[i].a); }
  for (var i = 0; i < 16; i++) {
    let c = texels[i];
    texels[i] = vec4f(mix(sum.rgb / sum.w, c.rgb, seen(c.a)), c.a);
  }
}
fn seen(alpha: f32) -> f32 { return mix(0.02, 1.0, smoothstep(40.0, 130.0, alpha)); }

@compute @workgroup_size(8, 8) fn squeeze(@builtin(global_invocation_id) id: vec3u) {
  let size = textureDimensions(t);
  if (any(id.xy >= (size + 3u) / 4u)) { return; }
  for (var i = 0u; i < 16u; i++) {
    let at = min(id.xy * 4u + vec2u(i % 4u, i / 4u), size - 1u);
    texels[i] = textureLoad(t, at, 0) * 255.0;
  }
  if (job.cutout == 1u) { forget_unseen(); }
  var ends = first_guess();
  ends = better(ends, STEPS);
  ends = better(ends, STEPS);
  encode(ends);
  blocks[job.first + id.y * job.row + id.x] = vec4u(block[0], block[1], block[2], block[3]);
}
