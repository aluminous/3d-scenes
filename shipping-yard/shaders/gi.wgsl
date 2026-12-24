// Irradiance probes: rays against container boxes, soft foliage blobs and the
// ground; sunlit hits sample the far shadow cascade, so light really bounces.
struct Box { c: vec4f, x: vec4f, y: vec4f, z: vec4f, col: vec4f };
struct Blob { c: vec4f, col: vec4f }; // centre, radius; colour, density
struct Info { counts: vec4u, stride: vec4u }; // boxes, blobs, probes, rays; stride, offset, history, start
@group(1) @binding(0) var<storage, read_write> probes: array<vec4f>;
@group(1) @binding(1) var<storage, read> boxes: array<Box>;
@group(1) @binding(2) var<storage, read> blobs: array<Blob>;
@group(1) @binding(3) var<uniform> info: Info;
@group(1) @binding(4) var shadow_t: texture_depth_2d_array;
@group(1) @binding(5) var pano: texture_2d<f32>;
@group(1) @binding(6) var gi0: texture_3d<f32>;
@group(1) @binding(7) var gi1: texture_3d<f32>;
@group(1) @binding(8) var gi2: texture_3d<f32>;

//#include shadow_lib
//#include gi_lib

struct Hit { t: f32, n: vec3f, col: vec3f, soft: f32 };

fn trace(o: vec3f, d: vec3f, rnd: f32) -> Hit {
  var h: Hit;
  h.t = 200.0;
  h.soft = 0.0;
  if (d.y < -1e-3) {
    let t = -o.y / d.y;
    if (t > 0.0) { h.t = t; h.n = vec3f(0.0, 1.0, 0.0); h.col = GROUND_ALB; }
  }
  for (var i = 0u; i < info.counts.x; i++) {
    let b = boxes[i];
    let q = o - b.c.xyz;
    let ro = vec3f(dot(q, b.x.xyz), dot(q, b.y.xyz), dot(q, b.z.xyz));
    let rd = vec3f(dot(d, b.x.xyz), dot(d, b.y.xyz), dot(d, b.z.xyz));
    let e = vec3f(b.x.w, b.y.w, b.z.w);
    let inv = 1.0 / select(rd, vec3f(1e-6), abs(rd) < vec3f(1e-6));
    let a = -ro * inv;
    let k = abs(inv) * e;
    let t0 = a - k;
    let t1 = a + k;
    let tn = max(max(t0.x, t0.y), t0.z);
    let tf = min(min(t1.x, t1.y), t1.z);
    if (tn < tf && tn > 0.0 && tn < h.t) {
      h.t = tn;
      let m = step(vec3f(tn), t0);
      h.n = -normalize(b.x.xyz * sign(rd.x) * m.x + b.y.xyz * sign(rd.y) * m.y + b.z.xyz * sign(rd.z) * m.z);
      h.col = b.col.rgb;
    }
  }
  // foliage blobs absorb along the chord; pick a scatter point stochastically
  var r = rnd;
  for (var i = 0u; i < info.counts.y; i++) {
    let b = blobs[i];
    let q = b.c.xyz - o;
    let m = dot(q, d);
    let e2 = dot(q, q) - m * m;
    let r2 = b.c.w * b.c.w;
    if (e2 >= r2) { continue; }
    let hc = sqrt(r2 - e2);
    let ta = max(m - hc, 0.0);
    let tb = min(m + hc, h.t);
    if (tb <= ta) { continue; }
    let T = exp(-(tb - ta) * b.col.w);
    if (r > T) {
      let s = -log(max(1.0 - fract(r * 7.31) * (1.0 - T), 1e-4)) / b.col.w;
      h.t = min(ta + s, tb);
      h.n = normalize(o + d * h.t - b.c.xyz + vec3f(0.0, b.c.w * 0.4, 0.0));
      h.col = b.col.rgb;
      h.soft = 1.0;
    } else { r = r / T; }
  }
  return h;
}

fn sphere_dir(i: f32, n: f32, rot: vec2f) -> vec3f {
  let y = 1.0 - 2.0 * fract((i + 0.5) / n + rot.x);
  let a = i * 2.39996323 + rot.y * TAU;
  let s = sqrt(max(1.0 - y * y, 0.0));
  return vec3f(cos(a) * s, y, sin(a) * s);
}

@compute @workgroup_size(16)
fn cs_trace(@builtin(global_invocation_id) id: vec3u) {
  let idx = id.x * info.stride.x + info.stride.y;
  if (idx >= info.counts.z) { return; }
  let dim = vec3u(F.gi_dim.xyz);
  let c = vec3u(idx % dim.x, (idx / dim.x) % dim.y, idx / (dim.x * dim.y));
  let p = F.gi_min.xyz + (vec3f(c) + 0.5) * F.gi_min.w;
  let o = idx * 4u;
  let old = probes[o + 3u];
  var valid = 1.0;
  if (p.y < 0.02) { valid = 0.0; }
  for (var i = 0u; i < info.counts.x; i++) {
    let b = boxes[i];
    let q = p - b.c.xyz;
    let l = abs(vec3f(dot(q, b.x.xyz), dot(q, b.y.xyz), dot(q, b.z.xyz)));
    if (all(l < vec3f(b.x.w, b.y.w, b.z.w) + 0.04)) { valid = 0.0; break; }
  }
  let start = f32(info.stride.w);
  let turns = select(0.0, old.y, old.z == start && old.x == valid); // since the light last jumped, or a door let it in
  var r = vec4f(0.0);
  var g = vec4f(0.0);
  var b = vec4f(0.0);
  if (valid > 0.5) {
    let n = info.counts.w;
    let rot = hash22(vec2f(f32(idx) * 0.137, F.time.z * 1.71 + f32(info.stride.z)));
    for (var k = 0u; k < n; k++) {
      let d = sphere_dir(f32(k), f32(n), rot);
      let h = trace(p, d, hash21(vec2f(f32(k) + rot.x * 91.0, f32(idx) * 0.31)));
      var L: vec3f;
      if (h.t >= 200.0) {
        L = min(textureSampleLevel(pano, samp_sky, pano_uv(d), 3.0).rgb, vec3f(30.0));
      } else {
        let q = p + d * h.t + h.n * 0.12;
        let ndl = mix(sat(dot(h.n, F.sun_dir.xyz)), 0.5, h.soft * 0.6);
        let s = shadow_fast(q, 2);
        L = h.col * (F.sun_col.rgb * (s * ndl / PI) + gi_diffuse(q + h.n * 0.3, h.n) * min(turns, 1.0));
      }
      let w = 4.0 * PI / f32(n);
      let y = vec4f(0.282095, 0.488603 * d) * w;
      r += y * L.r;
      g += y * L.g;
      b += y * L.b;
    }
  }
  let cnt = min(turns + 1.0, f32(info.stride.z));
  let a = 1.0 / cnt;
  probes[o] = mix(probes[o], r, a);
  probes[o + 1u] = mix(probes[o + 1u], g, a);
  probes[o + 2u] = mix(probes[o + 2u], b, a);
  probes[o + 3u] = vec4f(valid, cnt, start, 0.0);
}
