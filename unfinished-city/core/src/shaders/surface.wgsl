// Surfaces: what every pixel is, plus the pencil strokes lying on it.
@group(2) @binding(0) var pencil: texture_2d<f32>;
@group(2) @binding(1) var signs: texture_2d<f32>;
@group(2) @binding(2) var tiled: sampler;
@group(2) @binding(3) var soft: sampler;
@group(2) @binding(4) var faces: texture_2d<u32>;
@group(2) @binding(5) var<storage, read> groups: array<u32>;

/// A place on a surface.
struct Point {
  @builtin(position) at: vec4f,
  /// Metres across and up the surface, its normal, and where it is, seen from the eye.
  @location(0) uv: vec2f,
  @location(1) n: vec3f,
  @location(2) p: vec3f,
  /// Skin, tone, a number of its own, variation.
  @location(3) @interpolate(flat) marks: vec4u,
}
@vertex
fn vehicle(@location(0) a: vec3f, @location(1) uv: vec2f, @location(2) n: vec4f, @location(3) marks: vec4u, place: Place) -> Point {
  let p = turned(a * place.scale, place.turn) + place.p;
  return Point(to_picture(frame.view * vec4f(p, 1.0)), uv, turned(n.xyz, place.turn), p, marks);
}

/// Strokes lie on the surface and follow its perspective. Spacing is kept constant on the page by moving between octaves; whole strokes
/// come and go. This looks up two octaves, each with two layers of strokes: strength and number.
struct Strokes {
  a: vec4f,
  b: vec4f,
  at: f32,
}
fn strokes(uv: vec2f, scale: vec2f, jitter: f32) -> Strokes {
  let mpp = scale * vec2f(0.62, 0.8) * select(1.0, pow(frame.grain, -0.5), frame.grain > 1.0);
  let lx = log2(max(mpp.x, 1e-5));
  let i = floor(lx);
  let column = h1(i32(floor(uv.x * exp2(-i) * 0.22)) * 3 + i32(i));
  let iy = floor(log2(max(mpp.y, 1e-5)) + 0.5 + (column - 0.5) * 0.8);
  let a = textureSampleLevel(pencil, tiled, uv * exp2(-vec2f(i + 1.0, iy + 1.0)) / 512.0 + jitter, 0.0);
  let b = textureSampleLevel(pencil, tiled, uv * exp2(-vec2f(i + 2.0, iy + 1.0)) / 512.0 + jitter + 0.37, 0.0);
  return Strokes(a, b, (lx - i) * 1.24 - 0.12);
}
fn kept(a: vec2f, b: vec2f, at: f32) -> f32 {
  return max(a.x * (1.0 - ramp(a.y - 0.12, a.y + 0.12, at)), b.x * ramp(b.y - 0.12, b.y + 0.12, at));
}

/// The hand never presses evenly: broad drifts of light and dark that lie on the surface, long down a wall, at whatever scale suits
/// the page.
fn drift(uv: vec2f, mpp: f32, seed: i32) -> f32 {
  let l = log2(mpp * 74.0);
  let i = floor(l);
  let f = l - i;
  let a = n2(uv * exp2(-i) * vec2f(1.0, 0.3), seed);
  let b = n2(uv * exp2(-i - 1.0) * vec2f(1.0, 0.3), seed);
  return mix(a, b, f * f * (3.0 - 2.0 * f)) - 0.5;
}

/// The two pictures that everything else is made from: both layers of strokes, ink and tone; normal, number, and skin with its flags.
struct Forms {
  @location(0) strokes: vec4f,
  @location(1) form: vec4f,
}
const GLOWS = 128;
/// dx and dy: how uv changes from pixel to pixel.
fn drawn(v: Point, dx: vec2f, dy: vec2f, flags: i32) -> Forms {
  // the second layer of strokes lies across the first
  let uv2 = vec2f(v.uv.x * 0.8 + v.uv.y * 0.6, v.uv.y * 0.8 - v.uv.x * 0.6);
  let dx2 = vec2f(dx.x * 0.8 + dx.y * 0.6, dx.y * 0.8 - dx.x * 0.6);
  let dy2 = vec2f(dy.x * 0.8 + dy.y * 0.6, dy.y * 0.8 - dy.x * 0.6);
  // metres to a reference pixel
  let mpp = vec2f(length(vec2f(dx.x, dy.x)), length(vec2f(dx.y, dy.y))) * frame.px + 1e-6;
  let mpp2 = vec2f(length(vec2f(dx2.x, dy2.x)), length(vec2f(dx2.y, dy2.y))) * frame.px + 1e-6;

  var n = normalize(v.n);
  if dot(n, v.p) > 0.0 {
    n = -n;
  }
  let marks = vec4i(v.marks);
  let skin = marks.x & 31;
  let seed = marks.w;
  let f = facade(skin, v.uv, seed, mpp);
  var tone = f32(marks.y) / 255.0 + f.y + drift(v.uv, max(mpp.x, mpp.y), seed) * 0.28;
  var glows = f.z > 0.5;
  if skin == SKIN_GLASS && n.y < -0.05 {
    tone -= 0.42;
    glows = false;
  }
  let jitter = f32(seed) * 0.0137;
  let s = strokes(v.uv, mpp, jitter);
  let s2 = strokes(uv2, mpp2, jitter + 0.5);
  let what = marks.x | flags | select(0, GLOWS, glows);
  return Forms(
    vec4f(kept(s.a.xy, s.b.xy, s.at), kept(s2.a.zw, s2.b.zw, s2.at), f.x, saturate(tone)),
    vec4f(fold(n), f32(marks.z) / 255.0, f32(what) / 255.0),
  );
}
/// The city: every pixel once, however much stands behind it. What its face says there follows from where the ray through the pixel meets
/// the face, and so does how fast that changes across the page.
@fragment
fn standing(@builtin(position) at: vec4f) -> Forms {
  let id = textureLoad(faces, vec2i(at.xy), 0).x;
  // at night light spreads 30 pixels
  if id == 0u || bare(at.xy, (8.0 + 28.0 * frame.night) * frame.px) {
    return Forms(vec4f(0.5, 0.5, 0.0, 0.5), vec4f(0.5, 0.5, 0.0, 0.0));
  }
  let g = groups[(id - 1u) >> 7u];
  let half = (id - 1u) & 127u;
  let face = first_row(g) + (half >> 1u) * 8u;
  let first = (half & 1u) * 2u;
  let i = face + vec3u(first, first + 1u, (first + 2u) & 3u) * 2u;
  let a = table[i.x];
  let b = table[i.y];
  let c = table[i.z];
  let marks = table[face + 1u].z;
  // two sides of this half, its normal, and for each side what tells how far along it something is
  let p0 = bitcast<vec3f>(a.xyz) + tile_of(g, frame.eye);
  let e1 = bitcast<vec3f>(b.xyz) - bitcast<vec3f>(a.xyz);
  let e2 = bitcast<vec3f>(c.xyz) - bitcast<vec3f>(a.xyz);
  let m = cross(e1, e2);
  let s1 = cross(e2, m) / dot(m, m);
  let s2 = cross(m, e1) / dot(m, m);
  let r = ray(at.xy / frame.size);
  let slant = 1.0 / dot(r, m);
  let w = dot(p0, m) * slant;
  let p = r * w;
  let k = vec2f(dot(p - p0, s1), dot(p - p0, s2));
  // and how far it is to the same face under the next pixel, across and up
  let px = (frame.across - r * (dot(frame.across, m) * slant)) * (w * 2.0 / frame.size.x);
  let py = (frame.up - r * (dot(frame.up, m) * slant)) * (w * 2.0 / frame.size.y);

  let uv = bitcast<vec2f>(table[i.x + 1u].xy);
  let u1 = bitcast<vec2f>(table[i.y + 1u].xy) - uv;
  let u2 = bitcast<vec2f>(table[i.z + 1u].xy) - uv;
  let dx = u1 * dot(px, s1) + u2 * dot(px, s2);
  let dy = u1 * dot(py, s1) + u2 * dot(py, s2);
  let n = unpack4x8snorm(a.w).xyz;
  let v = Point(at, uv + u1 * k.x + u2 * k.y, n + (unpack4x8snorm(b.w).xyz - n) * k.x + (unpack4x8snorm(c.w).xyz - n) * k.y, p, bytes(marks));
  return drawn(v, dx, dy, 0);
}
/// This one moves, so nothing should count on it to hide what is behind.
const MOVES = 32;
@fragment
fn moving(v: Point) -> Forms {
  return drawn(v, dpdx(v.uv), dpdy(v.uv), MOVES);
}
