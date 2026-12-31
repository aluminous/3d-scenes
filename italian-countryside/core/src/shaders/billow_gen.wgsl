// Billows of spray, tileable in all three directions: round heads crowded together, each beset with smaller ones.
@group(0) @binding(0) var out3: texture_storage_3d<rgba8unorm, write>;

fn rnd(p: vec3i, n: i32, s: u32) -> vec3f {
  let q = ((p % n) + n) % n;
  var v = (vec3u(q) + vec3u(s * 77u, s * 31u, s * 13u)) * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y; v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return vec3f(v >> vec3u(8u)) / 16777215.0;
}

// 1 in the middle of a head, falling to 0 between them.
fn heads(x: vec3f, n: i32, s: u32) -> f32 {
  let p = x * f32(n); let i = vec3i(floor(p)); let f = fract(p);
  var m = 1.0;
  for (var k = 0; k < 27; k++) {
    let o = vec3i(k % 3, (k / 3) % 3, k / 9) - 1;
    let d = vec3f(o) + rnd(i + o, n, s) - f;
    m = min(m, dot(d, d));
  }
  return 1.0 - sqrt(m);
}

fn soft(x: vec3f, n: i32, s: u32) -> f32 {
  let p = x * f32(n); let i = vec3i(floor(p)); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
  var r = 0.0;
  for (var k = 0; k < 8; k++) {
    let o = vec3i(k & 1, (k >> 1) & 1, k >> 2);
    let w = mix(1.0 - u, u, vec3f(o));
    r += rnd(i + o, n, s).x * w.x * w.y * w.z;
  }
  return r;
}

@compute @workgroup_size(4, 4, 4) fn main(@builtin(global_invocation_id) id: vec3u) {
  let x = (vec3f(id) + 0.5) / 64.0;
  let bent = x + (vec3f(soft(x, 5, 1u), soft(x, 5, 2u), soft(x, 5, 3u)) - 0.5) * 0.10;
  let a = heads(bent, 4, 4u) * 0.56 + heads(bent, 9, 5u) * 0.29 + heads(bent, 19, 6u) * 0.15;
  let b = soft(x, 3, 7u) * 0.5 + soft(x, 7, 8u) * 0.3 + soft(x, 15, 9u) * 0.2;
  textureStore(out3, id, vec4f(a, b, 0.0, 1.0));
}
