// Group 1 for passes that light things: sky, ambient light, shadows.

@group(1) @binding(0) var t_sky: texture_2d<f32>;
@group(1) @binding(1) var t_env: texture_2d<f32>;
@group(1) @binding(2) var t_air: texture_3d<f32>;
@group(1) @binding(3) var<storage, read> sh: array<vec4f, 9>;
@group(1) @binding(4) var t_csm: texture_depth_2d_array;

fn ambient(n: vec3f) -> vec3f {
  return max(vec3f(0.0), sh[0].rgb * 0.282095
    + 0.488603 * (sh[1].rgb * n.y + sh[2].rgb * n.z + sh[3].rgb * n.x)
    + 1.092548 * (sh[4].rgb * (n.x * n.y) + sh[5].rgb * (n.y * n.z) + sh[7].rgb * (n.x * n.z))
    + sh[6].rgb * (0.315392 * (3.0 * n.z * n.z - 1.0)) + sh[8].rgb * (0.546274 * (n.x * n.x - n.y * n.y)));
}

// What polished metal shows of the land: pale track right below, sunlit grass farther out, dark trees along the horizon.
fn land_at(y: f32) -> vec3f {
  let e = F.sun_col.rgb * (max(F.sun.y, 0.0) / PI) + ambient(vec3f(0.0, 1.0, 0.0));
  let grass = mix(vec3f(0.045, 0.060, 0.022), vec3f(0.115, 0.125, 0.048), smoothstep(-0.02, -0.25, y));
  return e * mix(grass, vec3f(0.36, 0.32, 0.25), smoothstep(-0.45, -0.80, y));
}

// The sky, blurred by roughness.
fn env_at(d: vec3f, rough: f32) -> vec3f {
  let up = vec3f(d.x, max(d.y, 0.003), d.z);
  return textureSampleLevel(t_env, s_rep, env_uv(normalize(up)), rough * 5.0).rgb;
}

// What the air between adds, and takes away.
fn aerial(c: vec3f, uv: vec2f, dist_m: f32) -> vec3f {
  let w = sqrt(sat(dist_m * 0.001 / AIR_FAR));
  let a = textureSampleLevel(t_air, s_clamp, vec3f(uv, max(w - 0.5 / 32.0, 0.0)), 0.0);
  let f = sat(w * 32.0);
  return c * mix(1.0, a.a, f) + a.rgb * f;
}

struct Cascade { q: vec3f, i: i32 };
fn cascade(p: vec3f, margin: f32) -> Cascade {
  for (var i = 0; i < CASCADES; i++) {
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
// Returns the light that arrives and how wide the penumbra is, in metres (very wide in the open).
fn sun_shadow(p: vec3f, n: vec3f, rnd: f32, taps: f32) -> vec2f {
  let c0 = cascade(p, 0.03);
  if (c0.i < 0) { return vec2f(1.0, 1e3); }
  let info = F.csm_info[c0.i];
  let slope = sqrt(1.0 - sq(sat(dot(n, F.sun.xyz))));
  let h = F.csm[c0.i] * vec4f(p + n * info.x * (0.8 + 1.6 * slope), 1.0);
  let uv = ndc_uv(h.xy); let z = h.z + info.x * 0.6 / info.y;
  let rot = rnd * TAU;
  let width = info.x / info.z;                 // metres across the map
  // the finest map shows its texels right before the eye
  let least = select(1.1, 1.8, c0.i == 0) * info.z;
  let search = clamp(0.35 / width, least + 0.6 * info.z, 14.0 * info.z);
  // the first look goes straight up, so that nothing small right above is missed
  let over = textureLoad(t_csm, vec2i(uv / info.z), c0.i, 0);
  var hits = select(0.0, 2.0, over > z); var gap = hits * (over - z);
  // in the finest map a few looks stay close by, or thin shadows would lose their soft edges
  let near = select(0.0, 3.0, c0.i == 0);
  for (var i = 0.0; i < 6.0 + near; i += 1.0) {
    let a = rot + i * TAU / 3.0;
    let o = uv + select(vogel(i - near, 6.0, rot) * search, vec2f(cos(a), sin(a)) * least, i < near);
    let d = textureLoad(t_csm, vec2i(o / info.z), c0.i, 0);
    if (d > z) { gap += d - z; hits += 1.0; }
  }
  if (hits < 0.5) { return vec2f(1.0, 1e3); }
  let soft = gap / hits * info.y * 0.0065;
  let r = clamp(soft / width, least, search);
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

// How much of its surroundings a surface mirrors: rough ones little, even at a glancing angle (after Karis).
fn mirror(nv: f32, rough: f32, f0: f32) -> f32 {
  let r = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
  let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  return f0 * (r.z - 1.04 * a) + max(r.w + 1.04 * a, 0.0);
}

fn sky_view(d0: vec3f) -> vec3f {
  let d = normalize(vec3f(d0.x, max(d0.y, 0.0), d0.z));
  var c = textureSampleLevel(t_sky, s_rep, sky_uv(d), 0.0).rgb;
  c = clouded(c, d, F.up.w * 2.0 * F.res.w);
  // the sun's disc with a darkened rim
  let q = sqrt(max(0.0, 2.0 - 2.0 * dot(d0, F.sun.xyz))) / 0.0055;
  if (q < 1.0 && d0.y > -0.01) { c += F.sun_col.rgb * 420.0 * pow(1.0 - q * q, 0.28); }
  return c;
}
