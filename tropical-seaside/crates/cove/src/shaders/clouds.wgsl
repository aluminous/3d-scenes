// Cumulus field marched into a sky panorama a few tiles per frame. Lengths are in km.

struct CloudPass {
  origin: vec2u,   // first texel of this frame's tile
  time: f32,       // the instant being painted
  cover: f32,
  quality: f32,    // step count scale
  pad0: f32, pad1: f32, pad2: f32,
};
@group(1) @binding(0) var<uniform> C: CloudPass;
@group(1) @binding(1) var t_shape: texture_3d<f32>;
@group(1) @binding(2) var t_detail: texture_3d<f32>;
@group(1) @binding(3) var t_trans: texture_2d<f32>;
@group(1) @binding(4) var t_sky: texture_2d<f32>;
@group(1) @binding(5) var t_map: texture_2d<f32>;
@group(1) @binding(6) var out: texture_storage_2d<rgba16float, write>;
// cs_field, cs_slope
@group(1) @binding(1) var out_map: texture_storage_2d<rgba16float, write>;
@group(1) @binding(2) var t_raw: texture_2d<f32>;

const BASE = 0.95;
const TOP = 3.7;
const SIGMA = 40.0;        // extinction per km inside a dense cloud

// The field of heaps, repeating. x: height of the smooth hull above the base, yz: how it rises to the east and south,
// w: size of the heap it belongs to
const MAP_KM = 46.0;

struct Heap { h: f32, size: f32 };

// Every cell may hold one cloud: a cluster of domes on a common flat base.
fn heaps(p: vec2f, cells: i32, small: f32, large: f32, share: f32, seed: u32) -> Heap {
  let c = MAP_KM / f32(cells);
  let i = vec2i(floor(p / c));
  var o = Heap(0.0, small);
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let at = i + vec2i(x, y); let id = ((at % cells) + cells) % cells;
    let r = hash2i(id, seed); let r2 = hash2i(id, seed + 1u);
    let grow = smoothstep(r.z, r.z + 0.22, share);
    if (grow <= 0.0) { continue; }
    let size = mix(small, large, r2.x * r2.x) * mix(0.55, 1.0, grow);
    let d = p - (vec2f(at) + 0.12 + 0.76 * r.xy) * c;
    if (dot(d, d) > sq(size * 2.1)) { continue; }
    let ca = cos(r2.y * TAU); let sa = sin(r2.y * TAU);
    let q = vec2f(ca * d.x + sa * d.y, ca * d.y - sa * d.x) * vec2f(1.0 / mix(1.0, 1.6, r2.z), 1.0);
    // a low pedestal holds the domes together
    var h = size * 0.22 * sqrt(max(1.0 - dot(q, q) / sq(size * 0.95), 0.0));
    for (var k = 0u; k < 11u; k++) {
      let s = hash3(vec3u(bitcast<vec2u>(id) + k * 37u, seed + 7u)); let s2 = hash3(vec3u(bitcast<vec2u>(id) + k * 41u, seed + 9u));
      let t = f32(k) / 11.0;
      let off = size * 0.80 * sqrt(s.x) * step(0.5, f32(k)); let rad = size * mix(0.62, 0.26, t) * (0.8 + 0.4 * s.z);
      let w = q - off * vec2f(cos(s.y * TAU), sin(s.y * TAU));
      let e = 1.0 - dot(w, w) / (rad * rad);
      if (e <= 0.0) { continue; }
      let dome = rad * mix(0.95, 2.0, s2.x * s2.x) * (1.20 - 0.75 * off / size) * sqrt(e);
      let j = 0.09 * size; let m = max(j - abs(h - dome), 0.0) / j;
      h = max(h, dome) + m * m * j * 0.25;
    }
    if (h > o.h) { o = Heap(h, size); }
  } }
  return o;
}

fn field(p: vec2f) -> Heap {
  let more = smoothstep(0.55, 1.0, C.cover);
  let a = heaps(p, 11, 0.62, 1.40 + 1.0 * more, C.cover * 1.55, 71u);
  let b = heaps(p + 3.1, 21, 0.24, 0.66 + 0.5 * more, C.cover * 1.35, 83u);
  var o = b; if (a.h > b.h) { o = a; }
  let deck = 0.42 * smoothstep(0.72, 1.0, C.cover);
  o.h = max(o.h, deck); o.size = max(o.size, deck * 2.0);
  return o;
}

@compute @workgroup_size(8, 8, 1)
fn cs_field(@builtin(global_invocation_id) id: vec3u) {
  let n = f32(textureDimensions(out_map).x);
  let o = field((vec2f(id.xy) + 0.5) / n * MAP_KM);
  textureStore(out_map, id.xy, vec4f(o.h, 0.0, 0.0, o.size));
}

// The same again with the rise of the hull.
@compute @workgroup_size(8, 8, 1)
fn cs_slope(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2i(textureDimensions(t_raw)); let p = vec2i(id.xy); let o = textureLoad(t_raw, p, 0);
  let e = 2.0 * MAP_KM / f32(n.x);
  let r = textureLoad(t_raw, (p + vec2i(1, 0)) % n, 0).x; let l = textureLoad(t_raw, (p + vec2i(n.x - 1, 0)) % n, 0).x;
  let d = textureLoad(t_raw, (p + vec2i(0, 1)) % n, 0).x; let u = textureLoad(t_raw, (p + vec2i(0, n.y - 1)) % n, 0).x;
  textureStore(out_map, id.xy, vec4f(min(o.x, TOP - BASE - 0.05), vec2f(r - l, d - u) / e, o.w));
}

fn weather(p: vec2f) -> vec4f {
  var w = textureSampleLevel(t_map, s_rep, (p - cloud_drift(C.time)) / MAP_KM, 0.0);
  // keep the cove itself in the sun unless the sky is mostly covered
  let hit = F.key.xz / max(F.key.y, 0.12) * 1.8;
  let el = max(F.key.y, 0.25);
  let hole = 1.0 - smoothstep(0.7 / el, 2.0 / el, length(p - hit));
  w.x -= hole * 2.2 * (1.0 - smoothstep(0.55, 0.85, C.cover));
  return w;
}

fn altitude(t: f32, mu: f32) -> f32 { return t * mu + t * t * (1.0 - mu * mu) / (2.0 * 6360.0); }

// Rounded lobes that push out from the hull, from cones around feature points.
fn lobes(c: vec3f) -> vec3f { let d = 1.0 - c; return sat3(d * d * 1.5); }

// How deep in the folds between billows the last sample lay, for shading.
var<private> fold: f32;

// Cumulus as a smooth hull worn down by billows of three sizes and then by finer ones.
fn density(p: vec3f, w: vec4f, fine: bool) -> f32 {
  let y = p.y - BASE;
  let nrm = normalize(vec3f(-w.y, 1.0, -w.z));
  let deep = (w.x - y) * nrm.y;
  if (y < 0.0 || deep <= 0.0) { return 0.0; }
  let q = p.xz - cloud_drift(C.time);
  // Looked up halfway to the hull, billows are drawn out towards the inside of the cloud. Without that a crease can
  // pass below one and leave it floating beside the cloud as a ball.
  let n = textureSampleLevel(t_shape, s_rep, (vec3f(q.x, p.y, q.y) + nrm * (0.5 * deep)) / 2.9, 0.0);
  let big = clamp(w.w / 1.15, 0.28, 1.0);
  let l = lobes(n.gba);
  let s = l.yz * (1.0 - 0.7 * l.yz); // shallow creases between the smaller ones keep them round
  var e = deep - (l.x * 0.36 * big + s.x * 0.29 * sqrt(big)) * smoothstep(-0.05, 0.25, y);
  if (!fine) { return smoothstep(0.0, 0.10, e); }
  e -= s.y * 0.14;
  if (e <= 0.0) { return 0.0; }
  let warp = (textureSampleLevel(t_detail, s_rep, vec3f(q.x, p.y, q.y) / 2.3, 0.0).rgb - 0.45) * 0.10;
  let d = textureSampleLevel(t_detail, s_rep, (vec3f(q.x, p.y - C.time * 0.0006, q.y) + warp) / 0.47, 0.0);
  let m = lobes(d.rgb);
  // cauliflower above, shreds at the base
  e -= mix((1.0 - m.x) * 0.10, m.x * 0.055 + m.y * 0.034 + m.z * 0.018, smoothstep(0.02, 0.14, y));
  fold = sat(l.x * 0.35 + l.y * 0.45 + l.z * 0.35 + m.x * 0.25 - 0.10);
  return smoothstep(0.0, 0.055, e) * smoothstep(0.0, 0.05 + 0.10 * n.r, y) * mix(0.55, 1.0, sat(y * 2.5));
}

fn hg(c: f32, g: f32) -> f32 {
  let g2 = g * g;
  return (1.0 - g2) / (4.0 * PI * pow(max(1.0 + g2 - 2.0 * g * c, 1e-4), 1.5));
}

// Light reaching a point, with three scattering octaves standing in for many bounces.
fn sunlight(od: f32, c: f32) -> f32 {
  var a = 1.0; var b = 1.0; var g = 1.0; var s = 0.0;
  for (var i = 0; i < 4; i++) {
    let ph = mix(hg(c, 0.78 * g), hg(c, -0.22 * g), 0.32);
    s += a * ph * exp(-od * b);
    a *= 0.58; b *= 0.27; g *= 0.5;
  }
  return s;
}

fn trans_at(h: f32, mu: f32) -> vec3f {
  let r = RG + h;
  return textureSampleLevel(t_trans, s_clamp, trans_uv(r, mu), 0.0).rgb * clears_ground(r, mu);
}

fn sky_at(d: vec3f) -> vec3f { return textureSampleLevel(t_sky, s_rep, sky_uv(d), 0.0).rgb; }

@compute @workgroup_size(8, 8, 1)
fn cs_pano(@builtin(global_invocation_id) id: vec3u) {
  let px = id.xy + C.origin;
  let size = textureDimensions(out);
  if (any(px >= size)) { return; }
  let d = pano_dir((vec2f(px) + 0.5) / vec2f(size));
  let rn = hash3(vec3u(px, 5u)).x;
  let l = F.key.xyz;
  let c = dot(d, l);
  let sun_top = trans_at(TOP * 0.7, l.y) * F.top_col.rgb;
  let zen = sky_at(vec3f(0.0, 1.0, 0.0));
  let hor = 0.25 * (sky_at(vec3f(1.0, 0.12, 0.0)) + sky_at(vec3f(-1.0, 0.12, 0.0)) + sky_at(vec3f(0.0, 0.12, 1.0)) + sky_at(vec3f(0.0, 0.12, -1.0)));
  let amb = zen * 0.55 + hor * 0.45;
  let sea = (sun_top * max(l.y, 0.0) / PI + amb) * vec3f(0.10, 0.13, 0.14);

  let rmu = 6360.0 * d.y;
  let t_in = -rmu + sqrt(rmu * rmu + 2.0 * 6360.0 * BASE + BASE * BASE);
  let t_out = min(-rmu + sqrt(rmu * rmu + 2.0 * 6360.0 * TOP + TOP * TOP), 62.0);
  var tr = 1.0; var sum = vec3f(0.0); var depth_w = 0.0; var depth_s = 0.0;
  if (t_in < 62.0) {
    // overhead the layer is thin along the ray, so the steps can be finer there
    let unit = min(0.034 + t_in * 0.0052, max((t_out - t_in) * 0.0072, 0.014)) / C.quality;
    var t = t_in + unit * rn * 2.0;
    var coarse = true; var empty = 0;
    let steps = i32(240.0 * C.quality);
    for (var i = 0; i < steps; i++) {
      if (t > t_out || tr < 0.012) { break; }
      // thin edges are taken in small steps, the inside of a cloud in larger ones
      let st = unit * select(mix(1.0, 0.40, smoothstep(0.30, 0.80, tr)), 2.6, coarse);
      let p = vec3f(d.x * t, altitude(t, d.y), d.z * t);
      let w = weather(p.xz);
      let dn = density(p, w, !coarse);
      let hidden = fold;
      if (coarse) {
        if (dn > 0.0) { // go back a step, never all to the same height or the base would show terraces
          coarse = false; empty = 0; t = max(t - st, t_in + unit * rn); continue;
        }
        t += st; continue;
      }
      if (dn <= 0.0) { empty += 1; if (empty > 8) { coarse = true; } t += st; continue; }
      empty = 0;
      // optical depth towards the light, with growing strides
      var od = 0.0; var s = 0.045; var at = 0.0;
      for (var k = 0; k < 6; k++) {
        let q = p + l * (at + s * 0.5);
        od += density(q, weather(q.xz), k < 2) * s;
        at += s; s *= 1.75;
      }
      od *= SIGMA;
      let y = sat((p.y - BASE) / max(w.x, 0.3));
      let powder = mix(1.0 - 0.75 * exp(-od * 0.9 - 0.25), 1.0, sat(c * 0.5 + 0.5));
      let lit = sun_top * sunlight(od, c) * powder * mix(2.3, 1.45, hidden);
      let sky = (amb * (0.42 + 0.58 * y) * 0.8 + sea * (1.0 - 0.6 * y)) * mix(1.12, 0.62, hidden);
      let ext = dn * SIGMA;
      let a = 1.0 - exp(-ext * st);
      sum += tr * a * (lit + sky);
      depth_s += tr * a * t; depth_w += tr * a;
      tr *= 1.0 - a;
      t += st;
    }
  }
  tr = select(tr, 0.0, tr < 0.012);
  // haze between here and the cloud
  if (depth_w > 0.0) {
    let dist = depth_s / depth_w;
    let ta = exp(-(RAY * 0.92 + vec3f(MIE_S * 0.62)) * dist);
    sum = sum * ta + sky_at(d) * (1.0 - ta) * (1.0 - tr);
  }
  // thin high cloud, drawn out along the upper wind
  let tc = min(8.5 / max(d.y, 0.03), 120.0);
  let q = (d.xz * tc - cloud_drift(C.time) * 2.0) * mat2x2f(0.83, -0.55, 0.55, 0.83);
  let warp = textureSampleLevel(t_noise, s_rep, q / 90.0, 3.0).rb - 0.5;
  let f0 = textureSampleLevel(t_noise, s_rep, q / 85.0 + 0.4, 1.0).r;
  let f1 = textureSampleLevel(t_noise, s_rep, q * vec2f(1.0, 0.30) / 46.0 + warp * 0.34, 0.0).r;
  let f2 = textureSampleLevel(t_noise, s_rep, q * vec2f(1.0, 0.20) / 19.0 + warp * 0.70, 0.0).b;
  let ci = smoothstep(0.52, 1.05, f1 * 0.62 + f2 * 0.40 + (f0 - 0.5) * 1.1) * 0.26 * smoothstep(0.05, 0.25, d.y);
  let ci_lit = (trans_at(8.5, l.y) * F.top_col.rgb) * (hg(c, 0.6) * 0.7 + 0.05) * 1.5 + amb * 0.55;
  sum += tr * ci * ci_lit;
  tr *= 1.0 - ci;
  textureStore(out, px, vec4f(sum, tr));
}

// Transmittance of the cloud layer towards the light for points at sea level.
@compute @workgroup_size(8, 8, 1)
fn cs_shadow(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out));
  let g = ((vec2f(id.xy) + 0.5) / n - 0.5) * CLOUD_SHADOW_KM;
  let l = F.key.xyz;
  let s = 1.0 / max(l.y, 0.08);
  var od = 0.0;
  let steps = 9.0;
  for (var i = 0.5; i < steps; i += 1.0) {
    let h = mix(BASE, TOP * 0.9, i / steps);
    let p = vec3f(g.x + l.x * s * h, h, g.y + l.z * s * h);
    od += density(p, weather(p.xz), false);
  }
  let t = exp(-od * (TOP * 0.9 - BASE) / steps * min(s, 2.5) * SIGMA * 0.16);
  textureStore(out, id.xy, vec4f(t, 0.0, 0.0, 1.0));
}
