struct VIn {
  @location(0) pos: vec3f,
  @location(1) nrm: vec4f,
  @location(2) uv: vec2f,
  @location(3) wind: vec4f,
  @location(4) tint: vec4u,
  @location(5) id: u32,
};
struct VOut {
  @builtin(position) clip: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) uv: vec2f,
  @location(3) tone: vec3f, // hue, ao, dryness
  @location(4) @interpolate(flat) mat: u32,
  @location(5) @interpolate(flat) seed: vec3f, // seed, brightness, hue shift
  @location(6) prev: vec3f,
};

@vertex fn vs_main(v: VIn) -> VOut {
  let i = insts[v.id];
  let rest = xf_point(i, v.pos);
  var o: VOut;
  o.n = normalize(xf_dir(i, v.nrm.xyz));
  o.p = rest + sway(rest, o.n, origin(i), v.wind, i.a.y, i.a.z, F.time.x) + nudge(rest, v.wind, 0.0);
  let was = rest + sway(rest, o.n, origin(i), v.wind, i.a.y, i.a.z, F.time.w) + nudge(rest, v.wind, F.time.y) - i.c.xyz;
  // trunks and stalks count metres along their length
  o.uv = v.uv * vec2f(1.0, select(1.0, STEM_UV, v.tint.z == LOOK_BARK || v.tint.z == LOOK_STEM || v.tint.z == LOOK_PALM_TRUNK));
  o.tone = vec3f(f32(v.tint.x) / 255.0, f32(v.tint.y) / 255.0, sat(f32(v.tint.w) / 255.0 + i.b.y));
  o.mat = v.tint.z;
  o.seed = vec3f(i.a.x, i.a.w, i.b.x);
  o.clip = F.view_proj * vec4f(o.p, 1.0);
  o.prev = was_at(was);
  return o;
}
@vertex fn vs_shadow(v: VIn) -> @builtin(position) vec4f {
  let i = insts[v.id];
  let p = xf_point(i, v.pos);
  let n = normalize(xf_dir(i, v.nrm.xyz));
  return view.vp * vec4f(p + sway(p, n, origin(i), v.wind, i.a.y, i.a.z, F.time.x) + nudge(p, v.wind, 0.0), 1.0);
}

struct Vein { line: f32, relief: f32 };

// Analytic venation, filtered by the pixel footprint so it never shimmers.
fn venation(style: i32, uv: vec2f, dens: f32, fw: vec2f) -> Vein {
  var r: Vein;
  let x = abs(uv.x - 0.5) * 2.0;
  let mid = 1.0 - smoothstep(0.03, 0.03 + max(fw.x * 2.5, 0.05), x);
  var s = 0.0;
  var fs = 1.0;
  switch style {
    case 1: { s = uv.y * dens - x * 1.25; fs = fw.y * dens + fw.x * 2.5; }
    case 2: { s = x * dens; fs = fw.x * 2.0 * dens; }
    case 3: { s = uv.y * dens - x * 0.6; fs = fw.y * dens + fw.x * 1.2; }
    case 4: { // palmate: veins fan from the leaf base
      let a = atan2((uv.x - 0.5) * 0.9, uv.y + 0.05);
      s = a * dens * 0.8 + 0.5; fs = (fw.x + fw.y) * dens / max(uv.y + 0.05, 0.15);
    }
    case 5: { // heart leaf: veins fan from the stalk joint
      let q = vec2f((uv.x - 0.5) * 1.43, uv.y * 1.7 - 0.68);
      let rad = max(length(q), 0.02);
      s = atan2(q.x, q.y) / PI * dens + 0.5;
      fs = (fw.x * 1.43 + fw.y * 1.7) / rad / PI * dens;
    }
    default: { r.line = 0.0; r.relief = 0.0; return r; }
  }
  let f = abs(fract(s) - 0.5) * 2.0; // 0 at the vein centre
  let fade = 1.0 - smoothstep(0.25, 0.9, fs);
  let w = select(0.10, 0.22, style == 3);
  let line = (1.0 - smoothstep(w, w + 0.12 + fs, f)) * fade;
  r.line = max(line * (1.0 - 0.45 * x), select(mid, 0.0, style == 5));
  r.relief = cos(fract(s) * TAU) * fade;
  return r;
}

// Cracks between tall plates of bark on a stem that measures `girth` metres around:
// the slope of its surface, and how far into a crack.
fn furrows(uv: vec2f, dux: vec2f, duy: vec2f, girth: f32) -> vec3f {
  let k = vec2f(select(2.0, 5.0, girth > 1.5), 0.40); // whole times around, or a seam shows
  let e = 1.5 / NOISE_SIZE;
  let at = uv * k;
  let c = textureSampleGrad(noise_tex, samp_rep, at, dux * k, duy * k).w;
  let x = textureSampleGrad(noise_tex, samp_rep, at + vec2f(e, 0.0), dux * k, duy * k).w;
  let y = textureSampleGrad(noise_tex, samp_rep, at + vec2f(0.0, e), dux * k, duy * k).w;
  return vec3f(vec2f(c - x, (c - y) * k.y / k.x) / e * girth * 0.019, c);
}

@fragment fn fs_main(i: VOut) -> GOut {
  let dpx = dpdx(i.p);
  let dpy = dpdy(i.p);
  let dux = dpdx(i.uv);
  let duy = dpdy(i.uv);
  let fw = abs(dux) + abs(duy);
  let look = looks[min(i.mat, 23u)];
  let style = i32(look.dark.w);
  // no finer than the pixels, or the grain would sparkle in the distance
  let fine = log2(max(max(fw.x * 0.35, fw.y * 0.8) * NOISE_SIZE, 2.0));
  let nt = textureSampleLevel(noise_tex, samp_rep, i.uv * vec2f(0.35, 0.8) + i.seed.xy * 3.7, fine);
  let big = textureSampleLevel(noise_tex, samp_rep, i.p.xz * 0.045 + i.p.y * 0.03, 2.0).x;

  let v = venation(style, i.uv, look.light.w, fw);
  var hue = sat(i.tone.x + (nt.x - 0.5) * 0.55 + (big - 0.5) * 0.45 + i.seed.z);
  var alb = mix(look.dark.rgb, look.light.rgb, hue * hue * (3.0 - 2.0 * hue));

  // marbled or blotched leaves
  if (look.opt.w > 0.0) {
    let m = smoothstep(0.52, 0.66, nt.x * 0.6 + nt.z * 0.4 + (look.opt.w - 0.5) * 0.12);
    alb = mix(alb, look.vein.rgb, m * look.opt.w);
  }
  alb = mix(alb, look.vein.rgb, v.line * look.vein.w * 0.8);
  var relief = vec2f(0.0);

  var trans = look.opt.x * (1.0 - 0.45 * v.line);
  var rough = look.opt.y + (nt.z - 0.5) * 0.12;

  // drying starts at tips and margins
  let edge = max(abs(i.uv.x - 0.5) * 2.0, smoothstep(0.55, 1.0, i.uv.y));
  let dm = smoothstep(0.62, 0.95, i.tone.z * 1.15 + edge * (i.tone.z * 0.5 + look.opt.z * 0.35) + (nt.x - 0.5) * 0.5);
  if (style != 0) {
    let dry = mix(vec3f(0.30, 0.17, 0.055), vec3f(0.42, 0.30, 0.12), nt.z);
    alb = mix(alb, dry, dm * 0.92);
    trans *= 1.0 - 0.5 * dm;
    rough = mix(rough, 0.75, dm);
  } else if (i.mat == LOOK_BARK) { // furrows and lichen
    let k = vec2f(1.0, 0.14);
    let bk = textureSampleGrad(noise_tex, samp_rep, i.uv * k + i.seed.x, dux * k, duy * k);
    alb = mix(look.dark.rgb, look.light.rgb, sat(bk.x * 1.5 - 0.35)) * (0.7 + 0.5 * bk.z);
    let up = sat(i.n.y * 0.5 + 0.5);
    let moss = smoothstep(0.50, 0.72, big * 0.7 + bk.y * 0.35 + up * 0.18 - i.uv.y * 0.012);
    alb = mix(alb, vec3f(0.060, 0.098, 0.022), moss * 0.85);
    let f = furrows(i.uv + i.seed.xy, dux, duy, i.tone.x * 4.0);
    alb *= 1.12 - 0.62 * f.z;
    relief = f.xy;
  } else if (i.mat == LOOK_PALM_TRUNK) { // leaf-scar rings
    let k = vec2f(2.0, 0.6);
    let bk = textureSampleGrad(noise_tex, samp_rep, i.uv * k + i.seed.x, dux * k, duy * k);
    let ring = fract(i.uv.y * 7.0 + (bk.x - 0.5) * 0.9);
    let rfade = 1.0 - smoothstep(0.2, 0.7, fw.y * 7.0);
    let r = mix(0.7, smoothstep(0.0, 0.25, ring) * (1.0 - 0.35 * ring), rfade);
    alb = mix(look.dark.rgb, look.light.rgb, sat(r * (0.45 + 0.8 * bk.x))) * (0.8 + 0.35 * bk.z);
    let moss = smoothstep(0.56, 0.76, big * 0.55 + bk.y * 0.4 + 0.22 * sat(1.0 - i.uv.y * 0.35));
    alb = mix(alb, vec3f(0.085, 0.125, 0.045), moss * 0.7);
  } else {
    alb = mix(alb, vec3f(0.26, 0.17, 0.075), i.tone.z * smoothstep(0.35, 0.65, nt.x + i.tone.z * 0.3));
  }
  alb *= i.seed.y * (0.88 + 0.24 * hash11(i.seed.x * 91.7));

  var n = face_viewer(normalize(i.n), i.p, dpx, dpy);
  // quilted surface between veins
  if (style > 0) { relief = vec2f(sign(i.uv.x - 0.5) * 0.0035, 0.0) * v.relief * look.vein.w; }
  if (any(relief != vec2f(0.0))) { n = bump(n, dpx, dpy, dux, duy, relief); }
  let wet = F.env.x;
  rough = mix(rough, rough * 0.45, wet);
  alb *= 1.0 - 0.18 * wet;
  let cls = select(M_LEAF, M_SOLID, i.mat == LOOK_BARK || i.mat == LOOK_PALM_TRUNK);
  return pack(alb, i.tone.y, n, clamp(rough, 0.08, 1.0), cls, trans, 0.0, wet, i.clip, i.prev);
}
