// Lighting shared by every material: one sun (or moon), sky light, lamps, shadows, clouds, wind.
#include frame
// The map reaches HALF metres from its middle, and is CELL metres fine: see `numbers` in ../gpu/shader.rs

@group(0) @binding(1) var s_lin: sampler;             // smooth, clamped
@group(0) @binding(2) var s_rep: sampler;             // smooth, repeating
@group(0) @binding(3) var s_sky: sampler;             // smooth, repeating round the horizon only
@group(0) @binding(4) var s_cmp: sampler_comparison;  // for the shadow maps
@group(0) @binding(5) var t_h: texture_2d<f32>;       // height of the land, one texel every 1.5 m (cannot be filtered)
@group(0) @binding(6) var t_nr: texture_2d<f32>;      // slope x and z, nearness of the trail; has mips
@group(0) @binding(7) var t_ba: texture_2d<f32>;      // redwood, maple, birch, boreal
@group(0) @binding(8) var t_bb: texture_2d<f32>;      // swamp, blossom, canopy, nearness of the river
@group(0) @binding(9) var t_hills: texture_2d<f32>;    // height below which the hills hide the sun; height of the land
@group(0) @binding(10) var t_sky: texture_2d<f32>;
@group(0) @binding(11) var t_cloud: texture_2d<f32>;
@group(0) @binding(12) var t_noise: texture_3d<f32>;
@group(0) @binding(13) var t_s0: texture_depth_2d;
@group(0) @binding(14) var t_s1: texture_depth_2d;

fn noise(p: vec3f) -> vec2f { return textureSampleLevel(t_noise, s_rep, p, 0.0).rg; }
// A slanted slice through the noise block: it never lines up with itself, so the repeat cannot be seen
fn oblique(p: vec2f) -> vec3f {
  return vec3f(dot(p, vec2f(0.6247, 0.4691)), dot(p, vec2f(-0.5108, 0.7313)), dot(p, vec2f(0.5907, -0.4953)));
}
fn biome_uv(p: vec2f) -> vec2f { return (p + HALF) / (HALF * 2.0) + 0.5 / 512.0; }
fn normal_uv(p: vec2f) -> vec2f { return (p + HALF) / (HALF * 2.0) + 0.5 / 1024.0; }
fn biome_a(p: vec2f) -> vec4f { return textureSampleLevel(t_ba, s_lin, biome_uv(p), 0.0); }
fn biome_b(p: vec2f) -> vec4f { return textureSampleLevel(t_bb, s_lin, biome_uv(p), 0.0); }
fn height_at(p: vec2f) -> f32 {
  let g = clamp((p + HALF) / CELL, vec2f(0.0), vec2f(1022.99));
  let f = fract(g);
  let i = vec2i(g);
  let a = textureLoad(t_h, i, 0).r;
  let b = textureLoad(t_h, i + vec2i(1, 0), 0).r;
  let c = textureLoad(t_h, i + vec2i(0, 1), 0).r;
  let d = textureLoad(t_h, i + vec2i(1, 1), 0).r;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
fn unpack_slope(t: vec2f, least: f32) -> vec3f {
  let n = t * 2.0 - 1.0;
  return vec3f(n.x, sqrt(max(least, 1.0 - dot(n, n))), n.y);
}
fn normal_at(p: vec2f) -> vec3f { return unpack_slope(textureSampleLevel(t_nr, s_lin, normal_uv(p), 0.0).xy, 0.01); }

// ---- wind: a slow gust field travelling downwind
fn gust(p: vec2f) -> f32 {
  let q = p * 0.006 - F.gust.xz * 0.006;
  let a = noise(vec3f(q, 0.3)).r;
  let b = noise(vec3f(q * 3.7 + 0.4, 0.7)).r;
  return saturate((a * 0.65 + b * 0.35 - 0.28) * 2.2);
}
// Trees give a little in a breeze and a lot in a gale
fn sway_strength() -> f32 { return F.wind.z * (0.62 + 0.62 * F.wind.z); }

// ---- rings from raindrops on standing water: xy tilt of the surface, z the bright fleck at each impact
fn rings(p: vec2f, amt: f32) -> vec3f {
  var g = vec3f(0.0);
  for (var k = 0; k < 3; k++) {
    let fk = f32(k);
    let q = p * (1.9 + 1.35 * fk) + fk * 5.3;
    let id = floor(q);
    let h = hash12(id + fk * 17.0);
    let c = F.time * (0.95 + 0.5 * h) + h * 9.0;
    let n = floor(c);
    let ph = c - n;
    let r = hash32(id + wrap(n, 511.0) * 1.7 + fk * 31.0);
    if (r.z > amt) { continue; }
    let o = fract(q) - 0.32 - r.xy * 0.36;
    let l = length(o);
    let w = l - ph * 0.32;
    let wave = sin(w * 80.0) * exp(-w * w * select(900.0, 170.0, w < 0.0));
    let tilt = o / (l + 0.01) * wave * smoothstep(0.0, 0.06, ph) * (1.0 - ph) * (1.0 - ph);
    g += vec3f(tilt, (1.0 - smoothstep(0.0, 0.035, l)) * (1.0 - smoothstep(0.02, 0.16, ph)));
  }
  return g;
}

// ---- clouds: base and top of the layer
const CB = 900.0;
const CT = 1500.0;
fn cover_at(p: vec2f) -> f32 {
  let q = p - F.gust.xz * 6.0;
  let n = noise(vec3f(q * 0.00021, 0.37)).r * 0.68 + noise(vec3f(q * 0.00083, 0.81)).r * 0.32;
  return smoothstep(1.0 - F.cover, 1.0 - F.cover + 0.26, n * 1.05 + 0.02);
}
fn cloud_shadow(P: vec3f) -> f32 {
  let t = (CB - P.y) / max(F.l.y, 0.12);
  return 1.0 - 0.88 * cover_at(P.xz + F.l.xz * t) * smoothstep(0.0, 0.18, F.l.y);
}
// x: the height below which the hills hide the sun, y: that of the land, give or take some decimetres
fn hills(p: vec2f) -> vec2f { return textureSampleLevel(t_hills, s_lin, biome_uv(p), 0.0).xy; }
fn hill_shadow(y: f32, top: f32) -> f32 { return smoothstep(-1.5, 5.0, y - top); }
fn terrain_shadow(P: vec3f) -> f32 { return hill_shadow(P.y, hills(P.xz).x); }

// ---- sun shadow maps, near and far
fn shadow_tap(s: texture_depth_2d, c: vec3f) -> f32 { return textureSampleCompareLevel(s, s_cmp, c.xy, c.z); }
fn shadow_soft(s: texture_depth_2d, c: vec3f, r: f32, a: f32) -> f32 {
  var v = 0.0;
  var d = vec2f(cos(a), sin(a)) * r;
  const turn = mat2x2f(-0.7374, 0.6755, -0.6755, -0.7374);
  for (var i = 0; i < 6; i++) {
    v += shadow_tap(s, vec3f(c.xy + d, c.z));
    d = turn * d * 0.9;
  }
  return v / 6.0;
}
fn edge(c: vec2f, z: f32) -> f32 { let d = abs(vec3f(c, z) - 0.5); return max(d.x, max(d.y, d.z)); }
fn cascade(P: vec3f, r0: f32, r1: f32, a: f32) -> f32 {
  if (F.shadow_on < 0.5) { return 1.0; }
  let c = (F.m0 * vec4f(P, 1.0)).xyz;
  let e = edge(c.xy, c.z);
  var v = 1.0;
  if (e < 0.49) {
    v = shadow_soft(t_s0, c, r0, a);
    if (e < 0.42) { return v; }
  }
  let f = (F.m1 * vec4f(P, 1.0)).xyz;
  let g = edge(f.xy, f.z);
  var w = 0.72;
  if (g < 0.495) { w = mix(shadow_soft(t_s1, f, r1, a), 0.72, smoothstep(0.4, 0.495, g)); }
  return select(w, mix(v, w, smoothstep(0.42, 0.49, e)), e < 0.49);
}
fn sun_vis(P: vec3f, N: vec3f, rnd: f32) -> f32 {
  return cloud_shadow(P) * terrain_shadow(P) * cascade(P + N * 0.05 + F.l * 0.04, 0.0011, 0.0016, rnd * 6.283);
}
// How much sun gets past the rest of a crown to a leaf, judged by the way it faces. Near trees have this from the
// shadow map; the flat pictures of distant ones need it, or a tree would light up as it becomes a picture.
fn crown_sun(N: vec3f) -> f32 { return 0.10 + 0.80 * smoothstep(-0.35, 0.92, dot(N, F.l)); }

// ---- sky
fn sky_lut(d: vec3f) -> vec3f {
  let az = atan2(d.z, d.x) / (2.0 * PI) + 0.5;
  let el = asin(clamp(d.y, -1.0, 1.0)) / (PI * 0.5);
  return textureSampleLevel(t_sky, s_sky, vec2f(az, 0.5 + 0.5 * sign(el) * sqrt(abs(el))), 0.0).rgb;
}
fn cloud_dome(d: vec3f) -> vec4f {
  return textureSampleLevel(t_cloud, s_lin, d.xz / (1.0 + max(d.y, 0.0)) * 0.5 + 0.5, 0.0);
}
fn sky_mirrored(dir: vec3f) -> vec3f {
  let d = normalize(vec3f(dir.x, max(dir.y, 0.01), dir.z));
  let c = cloud_dome(d);
  return sky_lut(d) * c.a + c.rgb;
}
fn ambient(n: vec3f) -> vec3f {
  let q = n * n;
  return q.x * select(F.amb[1].rgb, F.amb[0].rgb, n.x > 0.0)
    + q.y * select(F.amb[3].rgb, F.amb[2].rgb, n.y > 0.0)
    + q.z * select(F.amb[5].rgb, F.amb[4].rgb, n.z > 0.0);
}

// ---- one surface, all lights
fn ggx(nh: f32, a: f32) -> f32 {
  let a2 = a * a;
  let d = nh * nh * (a2 - 1.0) + 1.0;
  return a2 / (PI * d * d);
}
var<private> sheen: f32 = 1.0; // leaves in a spray face every way, so dry ones never shine all together
var<private> sun_share: f32 = 0.0; // of the light that `shade` found last, how much comes straight from the sun
// trans: light passing through thin leaves, coloured by tcol. vis: how much of the sun arrives
fn shade(P: vec3f, N: vec3f, alb: vec3f, rough: f32, trans: f32, tcol: vec3f, ao: f32, vis: f32) -> vec3f {
  let V = normalize(F.cam - P);
  let H = normalize(V + F.l);
  let nl = dot(N, F.l);
  let nv = max(dot(N, V), 0.04);
  let nh = max(dot(N, H), 0.0);
  let vh = max(dot(V, H), 0.0);
  let thin = trans > 0.0;
  let fr = 0.04 + 0.96 * p5(1.0 - vh);
  let a = max(rough * rough, 0.004);
  let vs = 0.5 / (mix(2.0 * max(nl, 0.001) * nv, max(nl, 0.001) + nv, a) + 0.02);
  let dif = select(max(nl, 0.0), saturate((nl + 0.35) / 1.82), thin);
  var c = F.sun * vis * (alb / PI * dif + ggx(nh, a) * vs * fr * max(nl, 0.0) * 0.9 * sheen);
  if (thin) {
    let back = p5(saturate(dot(-V, F.l)));
    c += F.sun * vis * tcol * trans * (saturate(-nl) * 0.5 + 0.22 + back * 1.5) / PI;
  }
  let direct = luminance(c);
  let strike = select(0.95, 0.35, thin) * saturate(dot(N, F.flash_dir));
  c += alb * (ambient(N) + F.flash * vec3f(0.75, 0.85, 1.2) * (0.22 + 0.3 * saturate(N.y) + strike)) * ao;
  if (rough < 0.62) {
    let fa = 0.04 + (max(1.0 - rough, 0.04) - 0.04) * p5(1.0 - nv);
    let gloss = min((1.0 - rough) * (1.0 - rough) * 1.15, 1.0) * (1.0 - smoothstep(0.3, 0.62, rough));
    c += sky_mirrored(reflect(-V, N)) * fa * gloss * ao * ao;
  }
  if (F.lamp_on > 0.01) { c += lamp_light(P, N, V, alb, a, thin); }
  sun_share = direct / max(luminance(c), 1e-6);
  return c;
}
fn luminance(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// How a surface goes into the picture of the scene, right after `shade`. Alpha says how much of its light something
// small in front of the sun could still take away (see water.wgsl): it is that much less than 1, times 8. dense: how
// little light such things let through, 1 for none
fn in_scene(light: vec3f, dense: f32) -> vec4f { return vec4f(light, 1.0 - 0.125 * sun_share * dense); }
fn lamp_light(P: vec3f, N: vec3f, V: vec3f, alb: vec3f, a: f32, thin: bool) -> vec3f {
  var c = vec3f(0.0);
  for (var i = 0; i < 4; i++) {
    let v = F.lamp[i].xyz - P;
    let d2 = dot(v, v);
    if (d2 >= 260.0) { continue; }
    let l = v / sqrt(d2);
    let at = pow(saturate(1.0 - d2 / 260.0), 2.0) / (d2 + 0.25);
    let q = dot(N, l);
    let hh = normalize(V + l);
    let dif = max(select(q, abs(q) * 0.6 + 0.25, thin), 0.0);
    let shine = ggx(max(dot(N, hh), 0.0), max(a, 0.03)) * 0.08 * max(q, 0.0);
    c += vec3f(1.0, 0.52, 0.2) * F.lamp_on * F.lamp[i].w * at * (alb / PI * dif + shine);
  }
  return c;
}

// Snow on foliage settles on the upper side of each spray, in clumps; undersides stay dark
fn snow_leaf(P: vec3f, N: vec3f, top: f32, s: f32, far: f32) -> f32 {
  if (s <= 0.05) { return 0.0; }
  let n = noise(P * 0.16).r * 0.65 + noise(P * 0.7).g * 0.35;
  let lies = top * 0.62 + N.y * 0.34 + (n - 0.5) * mix(1.25, 0.8, far);
  return smoothstep(0.74 - 0.80 * s - far * 0.30, 1.12 - 0.58 * s + far * 0.34, lies)
    * smoothstep(0.05, 0.4, s) * 0.94;
}
fn snow_mask(P: vec3f, N: vec3f, loc: f32) -> f32 {
  let s = max(F.snow, loc * 0.92);
  if (s <= 0.12) { return 0.0; }
  let n = noise(P * 0.13).r;
  return smoothstep(0.98 - s * 0.98, 1.2 - s * 0.86, N.y * 0.72 + n * 0.42) * smoothstep(0.12, 0.45, s);
}
