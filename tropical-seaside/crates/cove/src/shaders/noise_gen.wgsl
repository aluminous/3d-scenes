// Builds the tileable noise used everywhere: one 2D texture and two volumes for clouds.
@group(0) @binding(0) var out2: texture_storage_2d_array<rgba8unorm, write>;
@group(1) @binding(0) var out3: texture_storage_3d<rgba8unorm, write>;

fn pcg(p: vec3u) -> vec3u {
  var v = p * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return v;
}
fn h3(p: vec3i, s: i32) -> vec3f { return vec3f(pcg(bitcast<vec3u>(p + s * 101))) * (1.0 / 4294967295.0); }
fn wrap(p: vec3i, n: i32) -> vec3i { return ((p % n) + n) % n; }

fn perlin(x: vec3f, per: i32, s: i32) -> f32 {
  let p = x * f32(per);
  let i = vec3i(floor(p)); let f = fract(p);
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var v: array<f32, 8>;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1) & 1, k >> 2);
    let g = h3(wrap(i + o, per), s) * 2.0 - 1.0;
    v[k] = dot(g, f - vec3f(o));
  }
  let a = mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y);
  let b = mix(mix(v[4], v[5], u.x), mix(v[6], v[7], u.x), u.y);
  return mix(a, b, u.z);
}

fn pfbm(x: vec3f, per0: i32, oct: i32, s: i32) -> f32 {
  var per = per0; var a = 0.5; var r = 0.0;
  for (var i = 0; i < oct; i++) { r += a * perlin(x, per, s + i * 7); per *= 2; a *= 0.5; }
  return r;
}

// 1 at feature points, falling to 0 between them.
fn cells(x: vec3f, per: i32, s: i32) -> f32 {
  let p = x * f32(per);
  let i = vec3i(floor(p)); let f = fract(p);
  var m = 1.0;
  for (var z = -1; z <= 1; z++) { for (var y = -1; y <= 1; y++) { for (var xx = -1; xx <= 1; xx++) {
    let o = vec3i(xx, y, z);
    let d = vec3f(o) + h3(wrap(i + o, per), s) - f;
    m = min(m, dot(d, d));
  } } }
  return 1.0 - sqrt(m);
}

fn cells2(x: vec2f, per: i32, s: i32) -> f32 {
  let p = x * f32(per);
  let i = vec2i(floor(p)); let f = fract(p);
  var m = 1.0;
  for (var y = -1; y <= 1; y++) { for (var xx = -1; xx <= 1; xx++) {
    let o = vec2i(xx, y);
    let d = vec2f(o) + h3(wrap(vec3i(i + o, 0), per), s).xy - f;
    m = min(m, dot(d, d));
  } }
  return 1.0 - sqrt(m);
}

// Walls between bubbles: 1 on the wall, falling to 0 in the middle of a hole.
fn walls(x: vec2f, per: i32, s: i32) -> f32 {
  let p = x * f32(per);
  let i = vec2i(floor(p)); let f = fract(p);
  var a = 8.0; var b = 8.0;
  for (var y = -2; y <= 2; y++) { for (var xx = -2; xx <= 2; xx++) {
    let o = vec2i(xx, y);
    let d = length(vec2f(o) + h3(wrap(vec3i(i + o, 0), per), s).xy - f);
    if (d < a) { b = a; a = d; } else { b = min(b, d); }
  } }
  return 1.0 - clamp((b - a) * 1.55, 0.0, 1.0);
}

@compute @workgroup_size(8, 8, 1)
fn cs_2d(@builtin(global_invocation_id) id: vec3u) {
  let n = textureDimensions(out2).xy;
  let p = (vec2f(id.xy) + 0.5) / vec2f(n);
  let q = vec3f(p, 0.5);
  let soft = 0.5 + 1.1 * pfbm(q, 4, 6, 1);
  let cell = cells2(p, 8, 3) * 0.6 + cells2(p, 19, 4) * 0.28 + cells2(p, 41, 5) * 0.12;
  let fine = 0.5 + 1.1 * pfbm(q, 18, 5, 9);
  let bend = vec2f(pfbm(q, 6, 3, 51), pfbm(q, 6, 3, 52)) * 0.05;
  let net = walls(p + bend, 9, 41) * 0.62 + walls(p + bend * 1.6, 22, 42) * 0.38;
  textureStore(out2, id.xy, 0, vec4f(soft, cell, fine, net));
}

// r: billowy fbm, g b a: cells at rising frequency
@compute @workgroup_size(4, 4, 4)
fn cs_shape(@builtin(global_invocation_id) id: vec3u) {
  let p = (vec3f(id) + 0.5) / vec3f(textureDimensions(out3));
  let pf = sat1(0.5 + 1.15 * pfbm(p, 4, 5, 11));
  let a = cells(p, 6, 21); let b = cells(p, 12, 22); let c = cells(p, 24, 23);
  let w = a * 0.625 + b * 0.25 + c * 0.125;
  // perlin noise dilated by cells: connected, with rounded billows
  let pw = sat1((pf - (1.0 - w)) / max(w, 1e-3) * 0.55 + 0.45 * w);
  textureStore(out3, id, vec4f(pw, a, b, c));
}

@compute @workgroup_size(4, 4, 4)
fn cs_detail(@builtin(global_invocation_id) id: vec3u) {
  let p = (vec3f(id) + 0.5) / vec3f(textureDimensions(out3));
  let a = cells(p, 3, 31); let b = cells(p, 6, 32); let c = cells(p, 12, 33);
  textureStore(out3, id, vec4f(a, b, c, a * 0.55 + b * 0.3 + c * 0.15));
}

fn sat1(x: f32) -> f32 { return clamp(x, 0.0, 1.0); }
