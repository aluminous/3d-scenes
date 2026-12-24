// Group 1 for passes that light things: sky, ambient, shadows.

@group(1) @binding(0) var t_sky: texture_2d<f32>;
@group(1) @binding(1) var t_env: texture_2d<f32>;
@group(1) @binding(2) var t_air: texture_3d<f32>;
@group(1) @binding(3) var<storage, read> sh: array<vec4f, 9>;
@group(1) @binding(4) var t_cshadow: texture_2d<f32>;
@group(1) @binding(5) var t_csm: texture_depth_2d_array;
@group(1) @binding(6) var t_pano_a: texture_2d<f32>;
@group(1) @binding(7) var t_pano_b: texture_2d<f32>;

// Clear lagoon water: light lost per metre.
const WATER_K = vec3f(0.40, 0.066, 0.040);
const WATER_SCATTER = vec3f(0.006, 0.040, 0.052);

fn ambient(n: vec3f) -> vec3f {
  return max(vec3f(0.0), sh[0].rgb * 0.282095
    + 0.488603 * (sh[1].rgb * n.y + sh[2].rgb * n.z + sh[3].rgb * n.x)
    + 1.092548 * (sh[4].rgb * (n.x * n.y) + sh[5].rgb * (n.y * n.z) + sh[7].rgb * (n.x * n.z))
    + sh[6].rgb * (0.315392 * (3.0 * n.z * n.z - 1.0)) + sh[8].rgb * (0.546274 * (n.x * n.x - n.y * n.y)));
}

// Sky with clouds, blurred by roughness.
fn env_at(d: vec3f, rough: f32) -> vec3f {
  let up = vec3f(d.x, max(d.y, 0.003), d.z);
  return textureSampleLevel(t_env, s_rep, pano_uv(normalize(up)), rough * 5.0).rgb;
}

fn cloud_shade(p: vec3f) -> f32 {
  let t = textureSampleLevel(t_cshadow, s_clamp, p.xz * 0.001 / CLOUD_SHADOW_KM + 0.5, 0.0).r;
  // passing clouds only dim the cove; out at sea they cast full shadows
  let near = 1.0 - smoothstep(80.0, 700.0, length(p.xz));
  return mix(t, mix(0.55, 1.0, t), near);
}

fn aerial(c: vec3f, uv: vec2f, dist_m: f32) -> vec3f {
  let w = sqrt(sat(dist_m * 0.001 / AIR_FAR));
  let a = textureSampleLevel(t_air, s_clamp, vec3f(uv, max(w - 0.5 / 32.0, 0.0)), 0.0);
  let f = sat(w * 32.0);
  return c * mix(1.0, a.a, f) + a.rgb * f;
}

struct Cascade { q: vec3f, i: i32 };
fn cascade(p: vec3f, margin: f32) -> Cascade {
  for (var i = 0; i < 4; i++) {
    let h = F.csm[i] * vec4f(p, 1.0);
    if (max(abs(h.x), abs(h.y)) < 1.0 - margin && h.z > 0.0 && h.z < 1.0) { return Cascade(vec3f(ndc_uv(h.xy), h.z), i); }
  }
  return Cascade(vec3f(0.0), -1);
}

// Points spread evenly over a disc; `rot` turns them and also shifts them between the rings.
fn vogel(i: f32, n: f32, rot: f32) -> vec2f {
  let r = sqrt((i + fract(rot * 1.2020569 + 0.5)) / n); let a = i * 2.39996323 + rot;
  return vec2f(cos(a), sin(a)) * r;
}

// Soft sun shadow. The penumbra widens with the gap between blocker and receiver.
// `blur`: how far the light has been scattered on its way, in metres, on top of the size of the sun.
// Returns the light that arrives and how wide the penumbra is, in metres (very wide in the open).
fn sun_shadow(p: vec3f, n: vec3f, rnd: f32, taps: f32, blur: f32) -> vec2f {
  let l = F.key.xyz;
  let c0 = cascade(p, 0.03);
  if (c0.i < 0) { return vec2f(1.0, 1e3); }
  let info = F.csm_info[c0.i];
  let slope = sqrt(1.0 - sq(sat(dot(n, l))));
  let h = F.csm[c0.i] * vec4f(p + n * info.x * (0.8 + 1.6 * slope), 1.0);
  let uv = ndc_uv(h.xy); let z = h.z + info.x * 0.6 / info.y;
  let rot = rnd * TAU;
  let width = info.x / info.z;                 // metres across the map
  let search = min((0.30 + blur) / width, 14.0 * info.z);
  // the first look goes straight up, so that nothing small right above is missed
  let over = textureLoad(t_csm, vec2i(uv / info.z), c0.i, 0);
  var hits = select(0.0, 2.0, over > z); var gap = hits * (over - z);
  for (var i = 0.0; i < 7.0; i += 1.0) {
    let o = uv + vogel(i, 7.0, rot) * search;
    let d = textureLoad(t_csm, vec2i(o / info.z), c0.i, 0);
    if (d > z) { gap += d - z; hits += 1.0; }
  }
  if (hits < 0.5) { return vec2f(1.0, 1e3); }
  let soft = gap / hits * info.y * 0.013;      // a slightly generous sun
  let r = clamp((soft + blur) / width, 1.1 * info.z, search);
  var s = 0.0;
  for (var i = 0.0; i < taps; i += 1.0) {
    s += textureSampleCompareLevel(t_csm, s_cmp, uv + vogel(i, taps, rot + 1.7) * r, c0.i, z);
  }
  return vec2f(s / taps, r * width);
}

fn shadow_hard(p: vec3f) -> f32 {
  let c = cascade(p, 0.01);
  if (c.i < 0) { return 1.0; }
  return textureSampleCompareLevel(t_csm, s_cmp, c.q.xy, c.i, c.q.z + 0.0006);
}

fn ggx(n: vec3f, v: vec3f, l: vec3f, rough: f32, f0: f32) -> f32 {
  let h = normalize(v + l);
  let nl = sat(dot(n, l)); let nv = max(dot(n, v), 1e-3); let nh = sat(dot(n, h)); let vh = sat(dot(v, h));
  let a = rough * rough; let a2 = a * a;
  let d = a2 / (PI * sq(nh * nh * (a2 - 1.0) + 1.0) + 1e-7);
  let k = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2) + 1e-5);
  let f = f0 + (1.0 - f0) * pow(1.0 - vh, 5.0);
  return d * k * f * nl;
}

// Rounding can push the cosine a hair past 1, and the power of a negative number is undefined.
fn fresnel(c: f32, f0: f32) -> f32 { return f0 + (1.0 - f0) * pow(sat(1.0 - c), 5.0); }

// Fire and lantern light on a surface, over pi.
fn fire_at(p: vec3f, n: vec3f) -> vec3f {
  var c = vec3f(0.0);
  if (F.fire.w > 0.0) {
    let d = F.fire.xyz + vec3f(0.0, 0.45, 0.0) - p; let r2 = dot(d, d);
    let k = sat(dot(n, d) * inverseSqrt(r2) * 0.75 + 0.25) / (r2 + 0.35);
    // with the sun up its light hardly tells
    c += vec3f(1.0, 0.36, 0.085) * (F.fire.w * k * smoothstep(400.0, 80.0, r2) * mix(0.72, 0.24, smoothstep(0.06, 0.40, F.sun.y)));
  }
  if (F.lamp.w > 0.0) {
    let d = F.lamp.xyz - p; let r2 = dot(d, d);
    c += vec3f(1.0, 0.50, 0.17) * (F.lamp.w * 0.22 * sat(dot(n, d) * inverseSqrt(r2) * 0.8 + 0.2) / (r2 + 0.06) * smoothstep(90.0, 12.0, r2));
  }
  return c;
}
