// Tileable surface detail, painted once: height first, then normals packed with height and tint.
// The two entry points use different resources at the same binding.
@group(0) @binding(0) var out_h: texture_storage_2d_array<r32float, write>;
@group(0) @binding(0) var t_h: texture_2d_array<f32>;
@group(0) @binding(1) var out: texture_storage_2d_array<rgba8unorm, write>;

fn pcg(p: vec3u) -> vec3u {
  var v = p * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return v;
}
fn rnd(p: vec2i, s: i32) -> vec3f { return vec3f(pcg(bitcast<vec3u>(vec3i(p, s)))) * (1.0 / 4294967295.0); }
fn md(p: vec2i, n: vec2i) -> vec2i { return ((p % n) + n) % n; }

fn perlin(x: vec2f, per: vec2i, s: i32) -> f32 {
  let p = x * vec2f(per);
  let i = vec2i(floor(p)); let f = fract(p);
  let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var v: array<f32, 4>;
  for (var k = 0; k < 4; k++) {
    let o = vec2i(k & 1, k >> 1);
    let a = rnd(md(i + o, per), s).x * 6.2831853;
    v[k] = dot(vec2f(cos(a), sin(a)), f - vec2f(o));
  }
  return mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y) * 1.5;
}
fn fbm(x: vec2f, per0: vec2i, oct: i32, s: i32) -> f32 {
  var per = per0; var a = 0.5; var r = 0.0;
  for (var i = 0; i < oct; i++) { r += a * perlin(x, per, s + i); per *= 2; a *= 0.5; }
  return r;
}
fn ridge(x: vec2f, per0: vec2i, oct: i32, s: i32) -> f32 {
  var per = per0; var a = 0.5; var r = 0.0;
  for (var i = 0; i < oct; i++) { r += a * (1.0 - abs(perlin(x, per, s + i))); per *= 2; a *= 0.5; }
  return r;
}
// x: distance to the nearest point, y: to the border between two cells, z: the cell's id
fn voronoi(x: vec2f, per: vec2i, s: i32) -> vec3f {
  let p = x * vec2f(per);
  let i = vec2i(floor(p)); let f = fract(p);
  var a = 9.0; var b = 9.0; var id = 0.0;
  for (var y = -1; y <= 1; y++) { for (var k = -1; k <= 1; k++) {
    let o = vec2i(k, y);
    let h = rnd(md(i + o, per), s);
    let d = length(vec2f(o) + h.xy - f);
    if (d < a) { b = a; a = d; id = h.z; } else if (d < b) { b = d; }
  } }
  return vec3f(a, b - a, id);
}

// Broken stone: every cell is its own slightly tilted plane. x: height, y: distance to the border, z: id
fn facets(x: vec2f, per: vec2i, s: i32) -> vec3f {
  let p = x * vec2f(per);
  let i = vec2i(floor(p)); let f = fract(p);
  var a = 9.0; var b = 9.0; var at = vec2f(0.0); var id = vec3f(0.0);
  for (var y = -1; y <= 1; y++) { for (var k = -1; k <= 1; k++) {
    let o = vec2i(k, y);
    let h = rnd(md(i + o, per), s); let q = vec2f(o) + h.xy - f;
    let d = max(abs(q.x + q.y * 0.35), abs(q.y - q.x * 0.35)) * 0.6 + length(q) * 0.4;
    if (d < a) { b = a; a = d; at = q; id = rnd(md(i + o, per), s + 50); } else if (d < b) { b = d; }
  } }
  return vec3f(dot(id.xy - 0.5, -at) * 1.5 + (id.z - 0.5) * 0.7, b - a, id.z);
}

// Overlapping fallen leaves. x: height, y: id of the leaf on top
fn litter(x: vec2f) -> vec2f {
  var h = 0.0; var id = 0.0;
  for (var layer = 0; layer < 5; layer++) {
    let per = vec2i(5 + layer, 5 + layer);
    let p = x * vec2f(per) + vec2f(0.37, 0.71) * f32(layer);
    let i = vec2i(floor(p)); let f = fract(p);
    for (var y = -1; y <= 1; y++) { for (var k = -1; k <= 1; k++) {
      let o = vec2i(k, y);
      let r = rnd(md(i + o, per), 40 + layer);
      let r2 = rnd(md(i + o, per), 60 + layer);
      if (r2.z < 0.25) { continue; }
      let a = r.z * 6.2831853;
      var q = vec2f(o) + r.xy - f;
      q = vec2f(q.x * cos(a) - q.y * sin(a), q.x * sin(a) + q.y * cos(a));
      let len = 0.42 + 0.3 * r2.x; let v = q.y / len * 0.5 + 0.5;
      if (v <= 0.0 || v >= 1.0) { continue; }
      let w = len * (0.30 + 0.2 * r2.y) * pow(sin(3.14159 * pow(v, 0.8)), 0.8);
      let u = abs(q.x + 0.12 * sin(v * 3.0)) / max(w, 1e-3);
      if (u < 1.0) {
        h = f32(layer) * 0.16 + 0.14 * (0.5 + 0.7 * u * u) - 0.05 * smoothstep(0.10, 0.0, u) + 0.1 * r2.x * v;
        id = fract(r.x * 7.3 + r2.x * 3.1);
      }
    } }
  }
  return vec2f(h, id);
}

// Height in units of the tile's width, tint 0..1
fn surface(uv: vec2f, layer: i32) -> vec2f {
  let one = vec2i(1);
  switch (layer) {
    case 0: { // sand: grain, soft unevenness and a scatter of pits left by drops and crabs
      let g = perlin(uv, one * 256, 1) * 0.6 + perlin(uv, one * 128, 2) * 0.5;
      let v = voronoi(uv, one * 19, 3);
      let d = smoothstep(0.42, 0.0, v.x) * step(0.74, v.z);
      let soft = fbm(uv, one * 5, 6, 4);
      return vec2f(g * 0.0010 + soft * 0.016 - d * 0.004, 0.5 + 0.34 * g + 0.45 * fbm(uv, one * 9, 4, 8) - 0.12 * d);
    }
    case 1: { // sand ripples pushed up by the wind
      let w = fbm(uv, one * 3, 4, 11) * 0.10;
      let ph = (uv.y + w) * 13.0 + fbm(uv, one * 7, 3, 14) * 0.5;
      let s = fract(ph);
      let crest = select((1.0 - s) / 0.36, s / 0.64, s < 0.64);
      return vec2f(0.0075 * smoothstep(0.0, 1.0, crest) + perlin(uv, one * 200, 1) * 0.0007, crest);
    }
    case 2: { // sea-worn rock: split planes, a few open cracks, grain and pits
      let q = uv + vec2f(fbm(uv, one * 3, 4, 21), fbm(uv, one * 3, 4, 25)) * 0.09;
      let a = facets(q, vec2i(3, 4), 22); let b = facets(q, vec2i(8, 10), 23); let c = facets(q, vec2i(19, 23), 24);
      let open = smoothstep(0.07, 0.0, a.y) * step(0.35, a.z) * 0.8 + smoothstep(0.08, 0.0, b.y) * step(0.62, b.z) * 0.5;
      let g = fbm(uv, one * 14, 5, 31); let pit = smoothstep(0.30, 0.05, voronoi(uv, one * 38, 32).x);
      let h = a.x * 0.075 + b.x * 0.030 + c.x * 0.010 + g * 0.022 - open * 0.030 - pit * 0.004;
      return vec2f(h + 0.045, 0.50 + g * 0.8 + (a.z - 0.5) * 0.30 + (b.z - 0.5) * 0.24 - open * 0.45 - pit * 0.12);
    }
    case 3: { // bark: fissures run up the trunk, splitting and joining, with finer cracks between
      let q = uv + vec2f(fbm(uv, vec2i(4, 2), 4, 41) * 0.12, fbm(uv, vec2i(6, 3), 3, 45) * 0.06);
      let a = abs(perlin(q, vec2i(8, 2), 42)); let b = abs(perlin(q, vec2i(17, 5), 43)); let c = abs(perlin(q, vec2i(37, 15), 46));
      let f = smoothstep(0.0, 0.34, a) * 0.52 + smoothstep(0.0, 0.32, b) * 0.30 + smoothstep(0.0, 0.34, c) * 0.18;
      let g = perlin(uv, vec2i(100, 40), 44); let w = fbm(uv, vec2i(9, 6), 4, 48);
      return vec2f(f * 0.052 + w * 0.012 + g * 0.0032, 0.10 + 0.72 * f + 0.45 * w + 0.12 * g);
    }
    case 4: { // forest floor
      let l = litter(uv);
      let g = fbm(uv, one * 18, 4, 51);
      return vec2f(max(l.x, 0.10 + g * 0.12) * 0.055, select(0.12 + 0.1 * g, 0.25 + 0.75 * l.y, l.x > 0.10 + g * 0.12));
    }
    case 5: { // woven canvas with slubs
      let n = 64.0;
      let c = vec2f(sin(uv.x * n * 6.2831853), sin(uv.y * n * 6.2831853));
      let over = step(0.0, sin(uv.x * n * 3.14159265) * sin(uv.y * n * 3.14159265));
      let t = mix(abs(c.x), abs(c.y), over);
      return vec2f(t * 0.0016 + fbm(uv, vec2i(40, 6), 3, 61) * 0.0012, 0.5 + 0.5 * fbm(uv, one * 5, 5, 62) + 0.2 * (t - 0.5));
    }
    case 6: { // palm trunk: rings of old leaf bases
      let w = fbm(uv, vec2i(4, 2), 3, 71) * 0.03;
      let s = fract((uv.y + w) * 7.0);
      let ring = smoothstep(0.0, 0.08, s) * smoothstep(1.0, 0.55, s);
      let fib = ridge(uv, vec2i(40, 3), 3, 72);
      return vec2f(ring * 0.030 + fib * 0.016, 0.3 + 0.4 * ring + 0.35 * fib);
    }
    case 8: { // sand walked over and dried out: soft overlapping hollows with slumped rims
      var h = fbm(uv, one * 4, 5, 90) * 0.050;
      for (var k = 0; k < 3; k++) {
        let per = 7 + 4 * k; let p = uv * f32(per); let i = vec2i(floor(p)); let f = fract(p);
        for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
          let o = vec2i(x, y); let r = rnd(md(i + o, one * per), 92 + k);
          if (r.z < 0.35) { continue; }
          let a = r.z * 19.0; var d = vec2f(o) + r.xy - f;
          d = vec2f(d.x * cos(a) - d.y * sin(a), (d.x * sin(a) + d.y * cos(a)) * 0.66);
          let q = length(d) / (0.34 + 0.22 * fract(r.z * 7.0));
          h += (-smoothstep(1.0, 0.25, q) + 0.45 * smoothstep(0.7, 1.05, q) * smoothstep(1.7, 1.05, q)) * 0.105 / f32(per);
        } }
      }
      let g = perlin(uv, one * 200, 97);
      return vec2f(h + 0.035 + g * 0.0006, 0.5 + 6.0 * h + 0.2 * g);
    }
    default: { // reef: knobbly coral heads
      let a = voronoi(uv, one * 7, 81); let b = voronoi(uv, one * 19, 82);
      return vec2f((1.0 - a.x) * 0.07 + (1.0 - b.x) * 0.03 + fbm(uv, one * 40, 3, 83) * 0.01, a.z * 0.6 + b.z * 0.4);
    }
  }
}

@compute @workgroup_size(8, 8, 1)
fn cs_height(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out_h).xy);
  let s = surface((vec2f(id.xy) + 0.5) / n, i32(id.z));
  textureStore(out_h, id.xy, i32(id.z), vec4f(s.x, 0.0, 0.0, 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn cs_pack(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2i(textureDimensions(t_h).xy);
  let l = i32(id.z); let p = vec2i(id.xy);
  var lo = vec2f(0.0);
  let hx = textureLoad(t_h, (p + vec2i(1, 0)) % n, l, 0).r - textureLoad(t_h, (p + vec2i(n.x - 1, 0)) % n, l, 0).r;
  let hy = textureLoad(t_h, (p + vec2i(0, 1)) % n, l, 0).r - textureLoad(t_h, (p + vec2i(0, n.y - 1)) % n, l, 0).r;
  let g = vec2f(hx, hy) * f32(n.x) * 0.5;
  let nn = normalize(vec3f(-g, 1.0));
  let s = surface((vec2f(p) + 0.5) / vec2f(n), l);
  textureStore(out, p, l, vec4f(nn.xy * 0.5 + 0.5, clamp(s.x * 7.0 + 0.2, 0.0, 1.0), clamp(s.y, 0.0, 1.0)));
}
