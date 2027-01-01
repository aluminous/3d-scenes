// Glow, exposure, the response of film, grain and sharpening.
@group(1) @binding(0) var t_img: texture_2d<f32>;
@group(1) @binding(1) var t_bloom: texture_2d<f32>;
@group(1) @binding(2) var<storage, read> exposure: f32;

// Photographic response: a toe that keeps shade deep, and bright whites that keep their glow. A little crosstalk
// between the layers lets very bright colours burn out towards white.
fn film(x: vec3f) -> vec3f {
  let k = 0.10; let w = vec3f(0.27, 0.58, 0.15);
  let v = max(x * (1.0 - k) + k * dot(x, w), vec3f(0.0));
  let f = 1.0 - exp(-pow(v, vec3f(1.22, 1.20, 1.18)) * vec3f(1.27, 1.25, 1.21));
  return sat3((f - k * dot(f, w)) / (1.0 - k));
}

fn load(p: vec2i) -> vec3f { return textureLoad(t_img, clamp(p, vec2i(0), vec2i(F.out_res.xy) - 1), 0).rgb; }

@fragment fn fs(i: Full) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let c0 = load(px);
  let n = load(px + vec2i(0, -1)); let s = load(px + vec2i(0, 1)); let w = load(px + vec2i(-1, 0)); let e = load(px + vec2i(1, 0));
  // sharpen by local contrast, in a compressed range so that bright spots get no rims; more while the picture moves
  let l0 = lum(c0); let ln = lum(n); let ls = lum(s); let lw = lum(w); let le = lum(e);
  let lo = min(l0, min(min(ln, ls), min(lw, le))); let hi = max(l0, max(max(ln, ls), max(lw, le)));
  let amt = sqrt(sat(min(lo, 1.0) / max(hi, 1e-4))) * mix(0.45, 0.80, F.look.x);
  var c = max(c0 + (4.0 * c0 - n - s - w - e) * amt * 0.25, c0 * 0.5);
  c = mix(c, textureSampleLevel(t_bloom, s_clamp, i.uv, 0.0).rgb, 0.05);
  c *= exposure * F.look.w * 1.28; // a sunny day
  let q = i.uv - 0.5;
  c *= 1.0 - dot(q, q) * 0.40;
  var o = film(c);
  let l = lum(o);
  o = mix(vec3f(l), o, 1.15);
  o = mix(o, o * vec3f(1.035, 1.005, 0.950), smoothstep(0.35, 1.0, l));
  o = mix(o, o * vec3f(0.955, 1.01, 1.04), smoothstep(0.35, 0.0, l));
  // a clear sky is deep on film, and leans a little towards teal
  let blue = sat((o.b - max(o.r, o.g)) * 2.5);
  let much = lum(o);
  o = mix(o, vec3f(much) + (o - vec3f(much)) * 1.35, blue) + vec3f(0.0, 0.040, 0.020) * blue;
  o = sat3(o);
  let srgb = select(1.055 * pow(o, vec3f(1.0 / 2.4)) - 0.055, o * 12.92, o <= vec3f(0.0031308));
  let g = hash2i(px, u32(F.misc.x)).x - 0.5;
  return vec4f(srgb + g * F.look.z, 1.0);
}
