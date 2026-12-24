// Yard surface: broken concrete, laterite dirt, moss, painted lines, puddles.
struct VIn { @location(0) pos: vec3f, @location(1) nrm: vec4f };
struct VOut {
  @builtin(position) clip: vec4f,
  @location(0) p: vec3f,
  @location(1) n: vec3f,
  @location(2) h: f32,
  @location(3) prev: vec3f,
};
// hollows fill up as it rains
const FLOOD: f32 = 0.026;
fn water_y() -> f32 { return WATER_Y + FLOOD * F.env.x; }

@vertex fn vs_main(v: VIn) -> VOut {
  var o: VOut;
  o.h = v.pos.y;
  o.p = vec3f(v.pos.x, max(v.pos.y, water_y()), v.pos.z);
  o.n = v.nrm.xyz;
  o.clip = F.view_proj * vec4f(o.p, 1.0);
  o.prev = was_at(o.p);
  return o;
}

// Expanding rings from rain drops on a jittered grid.
fn ripples(p: vec2f, t: f32, amount: f32) -> vec2f {
  var g = vec2f(0.0);
  for (var l = 0; l < i32(F.misc.w); l++) {
    let s = 3.1 + f32(l) * 1.7;
    let q = p * s + f32(l) * 13.7;
    let c = floor(q);
    for (var j = -1; j <= 1; j++) {
      for (var i = -1; i <= 1; i++) {
        let id = c + vec2f(f32(i), f32(j));
        let h = hash22(id + f32(l) * 7.0);
        let ph = t * (0.9 + 0.5 * h.x) + h.y * 9.0;
        let cyc = floor(ph);
        let r2 = hash22(id + cyc * 3.1);
        if (r2.x > amount) { continue; }
        let d = q - (id + 0.2 + 0.6 * r2);
        let r = length(d);
        let a = fract(ph);
        let k = r - a * 1.05;
        let w = exp(-k * k * 260.0) * (1.0 - a) * smoothstep(0.0, 0.1, a);
        g += d / max(r, 0.02) * sin(k * 46.0) * w;
      }
    }
  }
  return g;
}

// Slope of wind-ruffled water, a lattice of rings on it when it rains.
fn ruffle(w: vec2f, dx: vec2f, dy: vec2f, dist: f32, depth: f32) -> vec2f {
  let t = F.time.x;
  let wv = textureSampleGrad(grad_tex, samp_rep, w * 0.23 + F.wind.xy * t * 0.021, dx * 0.23, dy * 0.23).xy
         + textureSampleGrad(grad_tex, samp_rep, w * 0.61 - F.wind.yx * t * 0.034, dx * 0.61, dy * 0.61).xy * 0.6;
  var s = wv * 0.012 * (0.35 + F.wind.z) * smoothstep(0.0, 0.05, depth);
  if (F.env.y > 0.01 && dist < 26.0) { s += ripples(w, t, F.env.y) * 0.16 * (1.0 - smoothstep(12.0, 26.0, dist)); }
  return s;
}

// Open sea: wave faces lean toward the viewer and break up the mirror.
fn sea(i: VOut, w: vec2f, dx: vec2f, dy: vec2f, dist: f32, depth: f32) -> GOut {
  let t = F.time.x;
  let sw = textureSampleGrad(grad_tex, samp_rep, w * 0.021 + F.wind.xy * t * 0.006, dx * 0.021, dy * 0.021).xy
         + textureSampleGrad(grad_tex, samp_rep, w.yx * 0.083 - F.wind.xy * t * 0.012, dx.yx * 0.083, dy.yx * 0.083).xy;
  let to = normalize(F.cam.xyz - i.p);
  let s = ruffle(w, dx, dy, dist, depth) + sw * 0.05 * (0.5 + F.wind.z) - to.xz * 0.15 * smoothstep(8.0, 60.0, dist);
  let off = offshore(w) + (textureSampleGrad(noise_tex, samp_rep, w * 0.071, dx * 0.071, dy * 0.071).x - 0.5) * 26.0;
  let alb = mix(vec3f(0.075, 0.185, 0.150), mix(vec3f(0.020, 0.105, 0.115), vec3f(0.006, 0.040, 0.062), smoothstep(40.0, 190.0, off)), smoothstep(4.0, 44.0, off));
  return pack(alb, 1.0, normalize(vec3f(-s.x, 1.0, -s.y)), 0.20, M_WATER, 0.0, 0.0, 1.0, i.clip, i.prev);
}

@fragment fn fs_main(i: VOut) -> GOut {
  let w = i.p.xz;
  let dx = dpdx(w);
  let dy = dpdy(w);
  let dist = length(i.p - F.cam.xyz);
  let inside = step(abs(w.x - YARD_MIN.x - YARD_SIZE.x * 0.5), YARD_SIZE.x * 0.5) * step(abs(w.y - YARD_MIN.y - YARD_SIZE.y * 0.5), YARD_SIZE.y * 0.5);
  if (inside < 0.5 && i.h < water_y()) { return sea(i, w, dx, dy, dist, water_y() - i.h); }
  var gm = textureSampleLevel(ground_map, samp, (w - YARD_MIN) / YARD_SIZE, 0.0);

  // beyond the fence grass has won, with a strip of sand along the water
  let sand = (1.0 - inside) * (1.0 - smoothstep(0.02, 0.34, i.h));
  gm = mix(vec4f(gm.r, mix(0.80, 0.0, sand), mix(0.42, 1.0, sand), 1.0), gm, inside);

  let a = textureSampleGrad(noise_tex, samp_rep, w * 0.071, dx * 0.071, dy * 0.071);
  let b = textureSampleGrad(noise_tex, samp_rep, w.yx * 0.31 + 0.37, dx.yx * 0.31, dy.yx * 0.31);
  let c = textureSampleGrad(noise_tex, samp_rep, w * 1.37, dx * 1.37, dy * 1.37);
  let d = textureSampleGrad(noise_tex, samp_rep, w.yx * 5.1 + 0.11, dx.yx * 5.1, dy.yx * 5.1);
  let gc = textureSampleGrad(grad_tex, samp_rep, w * 1.37, dx * 1.37, dy * 1.37);
  let gd = textureSampleGrad(grad_tex, samp_rep, w.yx * 5.1 + 0.11, dx.yx * 5.1, dy.yx * 5.1).yxwz;

  // slabs: expansion joints and cracks
  let sl = vec2f(4.35, 5.10);
  let off = vec2f(0.9, 0.0);
  let jq = abs(fract((w + off) / sl + 0.5) - 0.5) * sl;
  let jd = min(jq.x, jq.y) + (c.x - 0.5) * 0.03;
  let joint = 1.0 - smoothstep(0.012, 0.045, jd);
  let slab = hash21(floor((w + off) / sl + 0.5));
  let crack = smoothstep(0.83, 0.97, a.w * 0.72 + b.w * 0.42 + (c.x - 0.5) * 0.25);

  var alb = mix(vec3f(0.112, 0.104, 0.094), vec3f(0.262, 0.245, 0.216), sat(a.x * 0.7 + b.x * 0.55 - 0.18));
  alb *= 0.86 + 0.22 * slab;
  alb *= 0.80 + 0.40 * d.z; // aggregate
  alb = mix(alb, vec3f(0.34, 0.31, 0.27), smoothstep(0.72, 0.80, d.y * 0.4 + d.z * 0.6) * 0.35);
  alb *= 1.0 - 0.30 * smoothstep(0.55, 0.80, b.y * 0.6 + a.x * 0.5); // oil stains
  // worn lane paint along the main aisle
  let lane = abs(abs(w.x - 0.1 * sin(w.y * 0.1)) - 2.32);
  let wear = smoothstep(0.50, 0.62, c.x * 0.6 + b.x * 0.5);
  let paint = (1.0 - smoothstep(0.052, 0.064, lane)) * wear * inside * step(w.y, 22.0);
  alb = mix(alb, vec3f(0.52, 0.37, 0.055) * (0.75 + 0.4 * d.z), paint * 0.85);
  var rough = 0.80 + 0.12 * d.z;
  var hgt = gd.zw * 0.0015 + gc.xy * 0.0035;
  alb = mix(alb, vec3f(0.050, 0.040, 0.028), max(joint, crack) * 0.85);

  // laterite silt drifting off the beds
  let dm = smoothstep(0.38, 0.62, gm.b + (b.x - 0.5) * 0.75 + (c.x - 0.5) * 0.30 + max(joint, crack) * 0.10);
  let dirt = mix(vec3f(0.128, 0.066, 0.036), vec3f(0.330, 0.182, 0.098), sat(c.x * 0.7 + d.z * 0.5 - 0.1)) * (0.80 + 0.4 * b.x);
  alb = mix(alb, mix(dirt, vec3f(0.46, 0.38, 0.26) * (0.8 + 0.35 * d.z), sand), dm);
  rough = mix(rough, 0.95, dm);
  hgt = mix(hgt, gc.xy * 0.010 + gd.zw * 0.0045, dm);

  // moss and low weeds
  let mm = smoothstep(0.42, 0.66, gm.g + (b.x - 0.5) * 0.85 + (c.x - 0.5) * 0.35 + max(joint, crack) * 0.30 - 0.05);
  let moss = mix(vec3f(0.030, 0.052, 0.012), vec3f(0.128, 0.170, 0.034), sat(d.z * 0.8 + c.x * 0.5 - 0.15));
  alb = mix(alb, moss, mm * 0.92);
  rough = mix(rough, 0.97, mm);
  hgt = mix(hgt, gd.zw * 0.008 + gc.xy * 0.006, mm);
  // litter flecks
  let fl = smoothstep(0.80, 0.86, c.y * 0.35 + d.x * 0.75) * smoothstep(0.35, 0.7, gm.g * 0.6 + gm.b * 0.6 + b.x * 0.3);
  alb = mix(alb, mix(vec3f(0.22, 0.11, 0.035), vec3f(0.36, 0.25, 0.07), d.z), fl * 0.7);

  // standing water
  let detail = (c.x - 0.5) * 0.010 + (d.z - 0.5) * 0.004 + (b.x - 0.5) * 0.016 + mm * 0.008 - joint * 0.02;
  // the map holds the fine shape of shallow puddles, the mesh everything else
  let shallow = gm.r * 0.16 - 0.08;
  let deep = max(step(0.075, shallow), 1.0 - inside);
  let depth = mix(shallow + FLOOD * F.env.x - detail, water_y() - i.h, deep);
  let damp = smoothstep(-0.034, -0.002, depth);
  let wat = smoothstep(0.0, 0.005, depth);
  alb *= mix(1.0, 0.40, damp);
  rough = mix(rough, 0.30, damp * 0.85);
  // rain leaves a film that smooths the grain and mirrors the yard
  let wetall = F.env.x;
  let film = wetall * smoothstep(0.30, 0.62, a.x * 0.45 + b.x * 0.55 + joint * 0.2) * (1.0 - 0.75 * mm) * (1.0 - 0.45 * dm);
  alb *= 1.0 - (0.42 * wetall + 0.18 * film) * (1.0 - damp);
  rough = mix(rough, 0.36, wetall * 0.8);
  rough = mix(rough, 0.13, film * 0.9);

  var n = normalize(i.n);
  let ts = 1.0 / (1.0 + dist * 0.03);
  n = normalize(n - vec3f(hgt.x, 0.0, hgt.y) * 6.0 * ts * (1.0 - wat) * (1.0 - 0.85 * film));
  var cls = M_SOLID;
  if (wat > 0.0) {
    // tea-stained shallow water over leaf mould
    let murk = 1.0 - exp(-depth * vec3f(24.0, 29.0, 46.0));
    alb = mix(alb, mix(alb, vec3f(0.020, 0.026, 0.012), murk), wat);
    let rp = ruffle(w, dx, dy, dist, depth);
    n = normalize(mix(n, vec3f(-rp.x, 1.0, -rp.y), wat));
    rough = mix(rough, 0.035, wat);
    if (wat > 0.5) { cls = M_WATER; }
  }
  let ao = mix(1.0, gm.a, inside);
  return pack(alb, ao, n, rough, cls, 0.0, 0.0, max(damp, wetall), i.clip, i.prev);
}
