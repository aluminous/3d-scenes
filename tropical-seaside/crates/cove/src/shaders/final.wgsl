// Bloom, exposure, filmic curve, grade, sharpening and a trace of grain.
@group(1) @binding(0) var t_img: texture_2d<f32>;
@group(1) @binding(1) var t_bloom: texture_2d<f32>;
@group(1) @binding(2) var<storage, read> exposure: f32;

// Photographic response: a soft toe and bright whites that keep their glow. A little crosstalk between
// the channels lets very bright colours burn out towards white without shifting the blues to purple.
fn film(x: vec3f) -> vec3f {
  let k = 0.10;
  let v = max(x * (1.0 - k) + k * dot(x, vec3f(0.25, 0.60, 0.15)), vec3f(0.0));
  let f = 1.0 - exp(-pow(v, vec3f(1.12)) * 1.25);
  return sat3((f - k * dot(f, vec3f(0.25, 0.60, 0.15))) / (1.0 - k));
}

fn load(p: vec2i) -> vec3f { return textureLoad(t_img, clamp(p, vec2i(0), vec2i(F.out_res.xy) - 1), 0).rgb; }

@fragment fn fs(i: Full) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let c0 = load(px);
  let n = load(px + vec2i(0, -1)); let s = load(px + vec2i(0, 1)); let w = load(px + vec2i(-1, 0)); let e = load(px + vec2i(1, 0));
  // sharpen by local contrast, in a compressed range so highlights do not ring
  let l0 = lum(c0); let ln = lum(n); let ls = lum(s); let lw = lum(w); let le = lum(e);
  let lo = min(l0, min(min(ln, ls), min(lw, le))); let hi = max(l0, max(max(ln, ls), max(lw, le)));
  let amt = sqrt(sat(min(lo, 1.0) / max(hi, 1e-4))) * SHARPEN;
  var c = max(c0 + (4.0 * c0 - n - s - w - e) * amt * 0.25, c0 * 0.5);
  c = mix(c, textureSampleLevel(t_bloom, s_clamp, i.uv, 0.0).rgb, 0.045);
  c *= exposure;
  let q = i.uv - 0.5;
  c *= 1.0 - dot(q, q) * 0.42;
  let by = above(c);
  var o = film(c / by);
  // grade: lift greens and turquoise a touch, warm the lights, cool the shadows
  let l = lum(o);
  o = mix(vec3f(l), o, 1.16);
  o = mix(o, o * vec3f(1.035, 1.005, 0.955), smoothstep(0.35, 1.0, l));
  o = mix(o, o * vec3f(0.955, 1.0, 1.06), smoothstep(0.35, 0.0, l));
  o = sat3(o);
  let srgb = select(1.055 * pow(o, vec3f(1.0 / 2.4)) - 0.055, o * 12.92, o <= vec3f(0.0031308));
  let g = hash2i(px, u32(F.misc.x)).x - 0.5;
  return vec4f(brighter(srgb, by) + g * (1.5 / 255.0), 1.0);
}
