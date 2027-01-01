// The shape of the land and its fields, as `land.rs` has them for the plants. Group 1 has the maps.

const LAND_N = 1024.0;
const NEAR_STEP = 2.0;
const FAR_STEP = 16.0;
const FIELD = vec2f(190.0, 118.0);

@group(1) @binding(0) var t_near: texture_2d<f32>;       // heights
@group(1) @binding(1) var t_far: texture_2d<f32>;
@group(1) @binding(2) var t_lie: texture_2d<f32>;        // normal x and z, distance from the track, how open the sky is
@group(1) @binding(3) var t_far_lie: texture_2d<f32>;    // the same far off, but how much of it is wood instead of the track
@group(1) @binding(4) var t_cover: texture_2d_array<f32>;
@group(1) @binding(5) var t_mat_c: texture_2d_array<f32>; // root of the colour, height
@group(1) @binding(6) var t_mat_n: texture_2d_array<f32>; // normal x and y, roughness, occlusion

fn hash2(x: i32, y: i32, s: u32) -> u32 {
  var h = (bitcast<u32>(x) * 0x8da6b343u) ^ (bitcast<u32>(y) * 0xd8163841u) ^ (s * 0xcb1ab31fu);
  h ^= h >> 15u; h *= 0x2c1b3c6du;
  h ^= h >> 12u; h *= 0x297a2d39u;
  return h ^ (h >> 15u);
}

fn lumps(p: vec2f, s: u32) -> f32 {
  let i = floor(p); let f = p - i; let u = f * f * (3.0 - 2.0 * f);
  let c = vec2i(i);
  let a = f32(hash2(c.x, c.y, s) >> 16u); let b = f32(hash2(c.x + 1, c.y, s) >> 16u);
  let d = f32(hash2(c.x, c.y + 1, s) >> 16u); let e = f32(hash2(c.x + 1, c.y + 1, s) >> 16u);
  return mix(mix(a, b, u.x), mix(d, e, u.x), u.y) / 32767.5 - 1.0;
}

fn bell(x: f32, w: f32) -> f32 { return exp(-sq(x / w)); }

fn relief(p: vec2f, lane: f32) -> f32 {
  let d = abs(lane);
  let wild = smoothstep(1.2, 3.0, d);
  let rut = -0.045 * bell(d - 0.80, 0.24) + 0.028 * bell(d, 0.36) + 0.050 * bell(d - 1.75, 0.40);
  let ditch = -0.16 * bell(d - 3.6, 0.8);
  return rut + ditch + lumps(p * 0.62, 5u) * 0.045 * (0.25 + 0.75 * wild) + lumps(p * 0.17, 6u) * 0.14 * wild + lumps(p * 2.1, 7u) * 0.012;
}

// Distance from the middle of the farm's drive.
fn drive(p: vec2f) -> f32 {
  let q = p - vec2f(-261.64, -106.67); let way = vec2f(0.92916, 0.36967);
  let u = dot(q, way); let v = dot(q, vec2f(-way.y, way.x));
  if (u < -20.0 || u > 240.0 || v > 20.0 || v < -64.0) { return 99.0; }
  if (u < 156.0) { return length(vec2f(min(u, 0.0), v)) * select(-1.0, 1.0, v > 0.0); }
  let w = vec2f(u - 156.0, v + 65.82);
  let off = length(w) - 65.82;
  if (atan2(w.x, w.y) < 1.1817) { return off; }
  return distance(w, vec2f(0.92525, 0.37935) * 65.82) * select(-1.0, 1.0, off > 0.0);
}

// Two distances from the middle of roads as one, the same as in `land.rs`.
fn joined(a: f32, b: f32) -> f32 {
  let x = abs(a); let y = abs(b); let k = max(1.0 - abs(x - y) / 3.0, 0.0);
  return max(min(x, y) - k * k * 0.75, k * 0.8) * select(1.0, -1.0, select(b, a, x < y) < 0.0);
}

// Distance from the middle of the track, of the farm's drive, or from the trampled place at the end, `Land::lane` in `land.rs`.
fn lane_at(p: vec2f) -> f32 {
  let uv = near_uv(p); let v = textureGather(2, t_lie, s_clamp, uv); let size = abs(v);
  let jump = max(max(v.x, v.y), max(v.z, v.w)) - min(min(v.x, v.y), min(v.z, v.w)) > 8.0;
  let track = select(textureSampleLevel(t_lie, s_clamp, uv, 0.0).z, min(min(size.x, size.y), min(size.z, size.w)), jump);
  return joined(joined(track, drive(p)), max(distance(p, vec2f(122.6, -829.2)) - 3.4, 0.9));
}

// How high the water stands beside the pool and the stream; elsewhere deep below the ground.
fn level_at(p: vec2f) -> f32 {
  let q = near_uv(p) * LAND_N - 0.5; let i = floor(q); let f = q - i; let uv = (i + 1.0) / LAND_N;
  let v = textureGather(0, t_cover, s_clamp, uv, 2) * 255.0 + textureGather(1, t_cover, s_clamp, uv, 2) * (255.0 / 256.0) - 64.0;
  return mix(mix(v.w, v.z, f.x), mix(v.x, v.y, f.x), f.y);
}

fn near_uv(p: vec2f) -> vec2f { return p / (LAND_N * NEAR_STEP) + 0.5; }
fn far_uv(p: vec2f) -> vec2f { return p / (LAND_N * FAR_STEP) + 0.5; }

// Rounded surface over a grid of heights: cubic B-splines.
fn spline(t: texture_2d<f32>, uv: vec2f) -> f32 {
  let q = clamp(uv * LAND_N - 0.5, vec2f(2.0), vec2f(LAND_N - 4.0)); let i = floor(q); let f = q - i; let u = 1.0 - f;
  let a = u * u * u / 6.0; let b = (3.0 * f * f * f - 6.0 * f * f + 4.0) / 6.0;
  let c = (3.0 * u * u * u - 6.0 * u * u + 4.0) / 6.0; let d = f * f * f / 6.0;
  let wx = vec4f(a.x, b.x, c.x, d.x); let wy = vec4f(a.y, b.y, c.y, d.y);
  let o = vec2i(i) - 1;
  var s = 0.0;
  for (var y = 0; y < 4; y++) {
    let row = vec4f(textureLoad(t, o + vec2i(0, y), 0).r, textureLoad(t, o + vec2i(1, y), 0).r,
                    textureLoad(t, o + vec2i(2, y), 0).r, textureLoad(t, o + vec2i(3, y), 0).r);
    s += dot(row, wx) * wy[y];
  }
  return s;
}

// Where the near map ends and the far one takes over: 0 near, 1 far.
fn beyond(p: vec2f) -> f32 { return smoothstep(930.0, 1000.0, max(abs(p.x), abs(p.y))); }

// In some places of a wood the crowns are darker, in others yellower.
fn stand_tone(p: vec2f) -> vec3f {
  let a = textureSampleLevel(t_noise, s_rep, p * 0.0021, 2.0); let b = textureSampleLevel(t_noise, s_rep, p * 0.0083 + 0.3, 2.0);
  let k = sat((a.r * 0.6 + b.g * 0.4 - 0.5) * 2.6 + 0.5);
  return mix(vec3f(0.60, 0.74, 0.78), vec3f(1.22, 1.12, 0.92), k);
}

struct Field { id: u32, edge: f32 };
fn field(p0: vec2f) -> Field {
  let p = p0 + vec2f(lumps(p0 / 260.0, 21u), lumps(p0 / 260.0, 22u)) * 26.0;
  let q = vec2f(p.x * 0.92 + p.y * 0.39, -p.x * 0.39 + p.y * 0.92) / FIELD;
  let i = floor(q);
  var best = 1e9; var at = vec2f(0.0); var id = 0u;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let c = i + vec2f(f32(x), f32(y));
    let h = hash2(i32(c.x), i32(c.y), 77u);
    let o = c + vec2f(f32(h & 255u), f32((h >> 8u) & 255u)) / 255.0 * 0.64 + 0.18;
    let d = (o - q) * FIELD;
    if (dot(d, d) < best) { best = dot(d, d); at = o; id = h; }
  } }
  var edge = 1e9;
  for (var y = -2; y <= 2; y++) { for (var x = -2; x <= 2; x++) {
    let c = i + vec2f(f32(x), f32(y));
    let h = hash2(i32(c.x), i32(c.y), 77u);
    let o = c + vec2f(f32(h & 255u), f32((h >> 8u) & 255u)) / 255.0 * 0.64 + 0.18;
    let way = (o - at) * FIELD;
    if (h != id && dot(way, way) > 1.0) { edge = min(edge, dot((o + at) * 0.5 * FIELD - q * FIELD, normalize(way))); }
  } }
  return Field(id, edge);
}

struct Cover { tall: f32, wheat: f32, wood: f32, bare: f32, dry: f32, poppies: f32, daisies: f32, tone: f32 };

// What has been done with a field, by its random bits.
fn crop(id: u32) -> Cover {
  let tone = f32(id >> 24u) / 255.0;
  let k = ((id >> 16u) & 255u) * 100u / 256u;
  if (k < 30u) { return Cover(0.30, 1.0, 0.0, 0.0, 0.55 + 0.45 * tone, 0.0, 0.0, tone); }
  if (k < 42u) { return Cover(0.05, 0.0, 0.0, 0.95, 0.3, 0.0, 0.0, tone); }
  if (k < 68u) { return Cover(0.12, 0.0, 0.0, 0.0, 0.15, 0.0, 0.15, tone); }
  if (k < 84u) { return Cover(0.40, 0.0, 0.0, 0.0, 0.55, 0.12, 0.35, tone); }
  return Cover(0.25, 0.0, 0.0, 0.0, 0.30, 0.0, 0.2, tone);
}

struct Turf { c: Cover, turf: vec3f, n1: vec4f, n2: vec4f, rows: f32 };

// What grows at a place, and its colour from afar, where single blades are not seen. `foot`: metres to a pixel there.
fn turf_at(p: vec2f, foot: f32) -> Turf {
  let far = beyond(p);
  let n1 = textureSampleLevel(t_noise, s_rep, p * 0.021, max(log2(foot * 0.021 * 512.0), 0.0));
  let n2 = textureSampleLevel(t_noise, s_rep, p * 0.13 + 0.31, max(log2(foot * 0.13 * 512.0), 0.0));
  let n3 = textureSampleLevel(t_noise, s_rep, p * 0.0043 + 0.71, max(log2(foot * 0.0043 * 512.0), 0.0));
  let tufts = textureSampleLevel(t_noise, s_rep, p * 0.052 + 0.17, max(log2(foot * 0.052 * 512.0), 0.0)).g;

  // what grows here
  var c: Cover;
  if (far < 1.0) {
    let q = near_uv(p + (vec2f(n2.r, n2.b) - 0.5) * 2.6);
    let a = textureSampleLevel(t_cover, s_clamp, q, 0, 0.0); let b = textureSampleLevel(t_cover, s_clamp, q, 1, 0.0);
    c = Cover(a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w);
  }
  var rows = 0.0; var id = 0u;
  if (far > 0.0 || c.wheat > 0.05 || c.bare > 0.05) {
    let f = field(p); id = f.id;
    if (far > 0.0) {
      var g = crop(f.id); let edge = smoothstep(1.0, 6.0, f.edge);
      g.wheat *= edge; g.bare *= edge; g.tall = mix(0.6, g.tall, edge); g.dry = mix(0.35, g.dry, edge); g.wood = max(textureSampleLevel(t_far_lie, s_clamp, far_uv(p), 0.0).z, (1.0 - edge) * 0.8);
      let k = vec4f(far);
      let a = mix(vec4f(c.tall, c.wheat, c.wood, c.bare), vec4f(g.tall, g.wheat, g.wood, g.bare), k);
      let b = mix(vec4f(c.dry, c.poppies, c.daisies, c.tone), vec4f(g.dry, g.poppies, g.daisies, g.tone), k);
      c = Cover(a.x, a.y, a.z, a.w, b.x, b.y, b.z, b.w);
    }
    // sown in rows; every so often the wheels of the sprayer
    let turn = f32((id >> 4u) & 63u) / 64.0 * PI;
    let across = dot(p + (n1.rb - 0.5) * 3.0, vec2f(cos(turn), sin(turn)));
    let tram = abs(fract(across / 21.0) - 0.5) * 21.0;
    rows = (bell(tram - 0.9, 0.32) * smoothstep(1.6, 0.4, foot));
  }

  // turf and crops from afar, each blade lit from both sides
  let patchy = (n1.r - 0.5) * 1.1 + (n2.b - 0.5) * 0.7;
  let dry = sat(c.dry + patchy * 0.45 + (n3.r - 0.5) * 0.35);
  let green = mix(vec3f(0.058, 0.098, 0.018), vec3f(0.092, 0.128, 0.026), sat(c.tone * 0.7 + n1.b * 0.5 - 0.1));
  var turf = mix(green, vec3f(0.215, 0.172, 0.078), dry * 0.85);
  // flowers colour a field from afar, but not the ground below them
  let mingled = smoothstep(0.08, 0.50, foot);
  turf = mix(turf, vec3f(0.42, 0.030, 0.012), mingled * sat(c.poppies * smoothstep(0.42, 0.72, n1.r + (n2.r - 0.5) * 0.4) * 0.42));
  turf = mix(turf, vec3f(0.42, 0.42, 0.33), mingled * sat(c.daisies * smoothstep(0.45, 0.8, n1.b + (n2.b - 0.5) * 0.5) * 0.12));
  // what is left to grow stands in tussocks, with darker herbs between
  let wild = smoothstep(0.16, 0.36, c.tall) * (1.0 - c.wheat);
  turf = mix(turf, vec3f(0.030, 0.058, 0.015), wild * 0.62 * smoothstep(0.52, 0.66, n1.b * 0.62 + n2.r * 0.38));
  turf *= mix(1.0, 0.50 + 1.05 * tufts, wild);
  let wheat = mix(vec3f(0.095, 0.140, 0.036), vec3f(0.335, 0.245, 0.098), sat(c.dry * 1.15 + (n1.r - 0.5) * 0.25)) * (0.88 + 0.24 * n2.g) * (1.0 - 0.45 * rows);
  turf = mix(turf, wheat, c.wheat);
  let forest = mix(vec3f(0.030, 0.052, 0.014), vec3f(0.052, 0.082, 0.020), n2.g);
  turf = mix(turf, forest, sat(c.wood * 1.2));
  return Turf(c, turf, n1, n2, rows);
}
