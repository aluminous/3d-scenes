// The ground: rings of a grid round the eye, each twice as coarse as the one inside it, coloured by what grows there.

struct VO { @builtin(position) pos: vec4f, @location(0) world: vec3f, @location(1) prev: vec3f };

// Height without what is too fine for steps of `s` metres.
fn ground_height(p0: vec2f, s: f32) -> f32 {
  // coarse steps would lift the ground in front of the wall of rock, so that there it rises a step farther back
  let off = abs(p0 - F.lip.xz);
  let p = p0 + vec2f(0.0, (s - 2.0) * step(2.0, s) * smoothstep(260.0, 200.0, off.x) * smoothstep(190.0, 110.0, off.y));
  let b = beyond(p);
  var h = 0.0;
  if (b < 1.0) {
    h = spline(t_near, near_uv(p)) + relief(p, lane_at(p)) * (1.0 - smoothstep(0.6, 2.0, s));
  }
  if (b > 0.0) { h = mix(h, spline(t_far, far_uv(p)), b); }
  return h;
}

fn place(g: vec2f, b: vec4f, c: vec2f) -> vec3f {
  var p = b.xy + g * b.z;
  // towards its edge, a ring takes on the shape of the next one; the hole for a finer one can reach as far out as 0.75
  let r = max(abs(p.x - c.x), abs(p.y - c.y)) / b.w;
  let m = sat((r - 0.75) / 0.22);
  p -= fract(p / (2.0 * b.z)) * 2.0 * b.z * m;
  return vec3f(p.x, ground_height(p, b.z * (1.0 + m)), p.y);
}

// `g`: corner within a block, in cells. `b`: corner of the block, metres to a cell, half the size of the ring; `c`: its middle.
@vertex fn vs(@location(0) g: vec2f, @location(1) b: vec4f, @location(2) c: vec2f) -> VO {
  let w = place(g, b, c);
  return VO(F.vp * vec4f(w, 1.0), w, (F.vp_prev * vec4f(w, 1.0)).xyw);
}

struct Light { vp: mat4x4f };
@group(2) @binding(0) var<uniform> L: Light;
@vertex fn vs_shadow(@location(0) g: vec2f, @location(1) b: vec4f, @location(2) c: vec2f) -> @builtin(position) vec4f {
  let w = place(g, b, c);
  return L.vp * vec4f(w - vec3f(0.0, 0.03, 0.0), 1.0);
}

// From afar a wood is a blanket of crowns, also between the trees that stand there. x, y: the way a crown bends, z: how
// deep between crowns, w: which crown.
fn crowns(p: vec2f) -> vec4f {
  let q = p / 8.6; let i = floor(q);
  var best = 9.0; var at = vec2f(0.0); var id = 0u;
  for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
    let c = i + vec2f(f32(x), f32(y)); let h = hash2(i32(c.x), i32(c.y), 31u);
    let o = q - c - vec2f(f32(h & 255u), f32((h >> 8u) & 255u)) / 255.0;
    let d = length(o) / (0.62 + 0.55 * f32((h >> 16u) & 255u) / 255.0);
    if (d < best) { best = d; at = o; id = h; }
  } }
  return vec4f(at, smoothstep(0.35, 1.05, best), f32(id >> 24u) / 255.0);
}

fn sq3(v: vec3f) -> vec3f { return v * v; }
fn lesser(a: f32, b: f32) -> f32 { return select(b, a, abs(a) < abs(b)); }

@fragment fn fs(i: VO) -> GOut {
  let p = i.world.xz;
  let away = i.world - F.cam.xyz; let dist = length(away); let v = -away / dist;
  let dx3 = dpdx(i.world) * F.jitter.w; let dy3 = dpdy(i.world) * F.jitter.w;
  let dx = dx3.xz; let dy = dy3.xz;
  let foot = max(length(dx), length(dy));
  let far = beyond(p);
  let lie = textureSampleLevel(t_lie, s_clamp, near_uv(p), 0.0);
  let far_lie = textureSampleLevel(t_far_lie, s_clamp, far_uv(p), 0.0);
  let nxz = mix(lie.xy, far_lie.xy, far);
  var n = vec3f(nxz.x, sqrt(max(1.0 - dot(nxz, nxz), 0.02)), nxz.y);
  let up = n;
  let lane = lane_at(p); let open = mix(lie.w, 1.0, far);

  let g = turf_at(p, foot);
  let n1 = g.n1; let n2 = g.n2; let c = g.c; let rows = g.rows;
  // tufts and stalks that are too small to be sown
  let fine1 = textureSampleGrad(t_noise, s_aniso, p * 0.37, dx * 0.37, dy * 0.37); let fine2 = textureSampleGrad(t_noise, s_aniso, p * 1.7 + 0.4, dx * 1.7, dy * 1.7);
  let grainy = ((fine1.g - 0.5) * 1.10 + (fine1.r - 0.5) * 0.80) * smoothstep(1.4, 0.3, foot) + (fine2.g - 0.5) * 1.25 * smoothstep(0.35, 0.08, foot);
  // short turf as it looks from above: blade beside blade, and in clumps
  let short = smoothstep(0.62, 0.30, c.tall) * (1.0 - c.wheat) * (1.0 - 0.8 * sat(c.bare)) * smoothstep(0.42, 0.10, foot) * (1.0 - far);
  var sod = Mat(vec3f(1.0), 0.5, vec2f(0.0), 1.0, 1.0);
  if (short > 0.0) {
    sod = flat_mat(M_SWARD, p, 1.25, dx, dy, n1.b); let clump = flat_mat(M_SWARD, p + 7.3, 3.3, dx, dy, n1.g);
    let mean = max(sq3(textureSampleLevel(t_mat_c, s_rep, p, M_SWARD, 9.0).rgb), vec3f(0.002));
    let share = pow(clamp(sod.c / mean, vec3f(0.10), vec3f(3.0)), vec3f(1.2)) * pow(clamp(vec3f(lum(clump.c) / lum(mean)), vec3f(0.12), vec3f(2.6)), vec3f(1.8));
    sod.c = mix(vec3f(1.0), clamp(mix(share, vec3f(lum(share)), 0.35), vec3f(0.12), vec3f(2.4)), short);
    sod.n = (sod.n * 0.8 + clump.n * 1.1) * short; sod.ao = mix(1.0, sod.ao * clump.ao, short); sod.h = clump.h;
  }
  let turf = g.turf * sod.c * max(1.0 + grainy * (1.0 - 0.5 * short), 0.25) * mix(vec3f(1.0), vec3f(1.16, 1.0, 0.80), sat((fine1.b - 0.45) * 1.6) * smoothstep(1.4, 0.3, foot) * (1.0 - c.wheat));
  let clods = mix(vec3f(0.165, 0.110, 0.066), vec3f(0.235, 0.170, 0.110), sat(c.tone + (n1.g - 0.5) * 0.6)) * (0.80 + 0.35 * sq(sin(dot(p, vec2f(0.8, 0.6)) * 2.2 + n1.r * 6.0)) * smoothstep(0.8, 0.1, foot));

  // steep ground is rock, and so is the bed of the stream
  let cliff = smoothstep(0.72, 0.54, n.y + (n2.g - 0.5) * 0.16) * (1.0 - far * smoothstep(0.25, 0.6, c.wood));
  let bare = sat(c.bare) * (1.0 - far * smoothstep(0.93, 0.87, n.y)); // nobody ploughs a steep slope
  let washed = smoothstep(0.08, 0.20, c.tall - 0.55 + 0.526 * c.bare);
  let fallow = bare * (1.0 - washed) * (1.0 - cliff) * smoothstep(0.80, 0.93, n.y) * smoothstep(110.0, 150.0, distance(p, F.fall.xz)) * smoothstep(0.35, 0.75, bare);

  // the ground itself up close
  let near = 1.0 - smoothstep(0.055, 0.16, foot);
  let d = abs(lane) + (n2.r - 0.5) * 0.42 + (n1.b - 0.5) * 0.22;
  let track = 1.0 - smoothstep(1.55, 2.05, d);
  let wheel = bell(d - 0.80, 0.34);
  let middle = 1.0 - smoothstep(0.16, 0.44, d + (n2.b - 0.5) * 0.35);

  var m = Mat(turf, 0.5, vec2f(0.0), 0.9, 1.0);
  if (short > 0.97) {
    m.h = sod.h;
  } else if (near > 0.0 && (cliff < 1.0 || track > 0.0)) {
    let under = flat_mat(M_SOIL, p, 2.3, dx, dy, n1.g);
    let straw = flat_mat(M_THATCH, p, 1.9, dx, dy, n1.r);
    var s = under;
    s.c = mix(s.c, vec3f(lum(s.c)), 0.45) * vec3f(0.60, 0.60, 0.50); straw_tone(&s, straw, sat(0.10 + 0.75 * c.dry + (n2.g - 0.5)));
    // short thick turf leaves little of it bare
    let sward = sat(1.15 - c.tall * 2.2) * (1.0 - c.wheat) * (1.0 - c.bare) * smoothstep(0.20, 0.55, 0.62 + (n2.r - 0.5) * 0.9 - 0.4 * c.dry);
    // and between tufts there are moss and small herbs
    let herbs = mix(0.62 * (1.0 - c.wheat) * smoothstep(0.30, 0.55, n2.g * 0.6 + n1.b * 0.4), 0.92, F.misc.w) * (1.0 - c.bare);
    s.c = mix(s.c, turf * mix(0.45 + 1.1 * s.h, 1.0, short), max(max(sward, herbs) * 0.85, short * 0.92));
    m = Mat(mix(m.c, s.c, near), s.h, s.n * near, mix(0.9, s.rough, near), mix(1.0, s.ao, near));
  }
  let sight = 1.0 - smoothstep(0.25, 0.9, foot);
  // from afar, what stands on the ground hides it; nearer by, one looks down between tall stalks, where little light gets
  let hidden = smoothstep(0.02, 0.10, foot);
  let deep = smoothstep(0.12, 0.45, c.tall) * smoothstep(48.0, 14.0, distance(i.world, F.cam.xyz)) * (1.0 - track);
  m.c = mix(m.c, turf, hidden * (1.0 - track)) * mix(1.0, mix(0.62, 0.36, c.wheat), deep * (1.0 - F.misc.w));
  var cls = CLS_TURF; var thin = 0.55 * hidden; var wet = 0.0;
  if (fallow > 0.0) {
    var s = Mat(clods, 0.5, vec2f(0.0), 0.95, 1.0);
    if (foot < 0.12) { s = flat_mat(M_CLODS, p, 2.6, dx, dy, n1.g); s.c = s.c * 2.1 + clods * 0.35; }
    m = over(m, s, fallow); thin *= 1.0 - fallow;
  }
  if (track > 0.0) {
    var fine = flat_mat(M_GRAVEL, p, 2.1, dx, dy, n1.r);
    let loose = flat_mat(M_STONES, p, 1.45, dx, dy, n1.g);
    // white limestone dust, ground fine under the wheels
    fine.c = mix(fine.c, vec3f(lum(fine.c)), 0.30) * vec3f(1.06, 1.02, 0.94);
    var l = loose; l.c = mix(loose.c, vec3f(lum(loose.c)), 0.45) * vec3f(1.42, 1.36, 1.25) * (0.42 + 0.95 * loose.h);
    fine.c *= 0.66 + 0.62 * fine.h; fine.n *= 1.35; l.n *= 1.5;
    // stones that the wheels have left lie between them and along the edges
    let strewn = flat_mat(M_STONES, p + 3.7, 0.62, dx, dy, n1.b);
    var grit = strewn; grit.c = mix(strewn.c, vec3f(lum(strewn.c)), 0.5) * vec3f(1.40, 1.32, 1.20) * (0.40 + 1.0 * strewn.h);
    var road = over(l, fine, sat(wheel * 1.15 + 0.12 + (n1.b - 0.5) * 0.6));
    road = over(road, grit, 0.55 * smoothstep(0.40, 0.72, n2.b + 0.22 * bell(d - 1.45, 0.35) - 0.20 * wheel));
    var turfy = m; turfy.c = mix(m.c, turf * 0.8 + 0.02, 0.35);
    road = over(road, turfy, middle * 0.62);
    let bright = 0.80 + 0.26 * wheel + (n1.g - 0.5) * 0.42 + (n2.g - 0.5) * 0.30;
    road.c *= bright;
    // everything on it is covered with dust, which does not shine
    road.rough = max(road.rough, 0.94);
    m = over(m, road, track);
    thin *= 1.0 - track;
  }
  // on slopes it shows in slabs between the grass
  let slope = smoothstep(0.93, 0.84, n.y);
  let rocky = max(cliff, mix(bare, smoothstep(0.42, 0.62, bare * 0.70 + (n2.b - 0.5) * 0.75 + (n1.r - 0.5) * 0.45), slope) - fallow);
  if (rocky > 0.0) {
    // washed stones where it is flat, and rock where it is steep
    var r = shingle(p, dx, dy, n1, n2);
    var steep = rock_at(i.world, n, dx3, dy3, n1, n2, 0.62);
    // it lies in steps, dark in their corners
    let step = fract((i.world.y + 0.17 * i.world.x + (n1.r - 0.5) * 7.0 + (n2.r - 0.5) * 2.4) * 0.41);
    let clear = smoothstep(0.42, 0.66, n1.g * 0.5 + n2.b * 0.5);
    steep.m.c *= (0.42 + 0.34 * mix(0.75, smoothstep(0.0, 0.45, step), clear) + 0.24 * (n2.g - 0.3)) * vec3f(0.94, 0.975, 1.0);
    let flat_wet = max(wet_at(i.world), smoothstep(0.80, 0.97, bare) * 0.8) * 0.9;
    r.c *= mix(1.0, 0.45, flat_wet); r.rough = mix(r.rough, 0.25, flat_wet);
    let k = smoothstep(0.93, 0.80, n.y);
    m = over(m, r, rocky * (1.0 - k)); m = over(m, steep.m, rocky * k);
    wet = rocky * mix(flat_wet, steep.wet, k); thin *= 1.0 - rocky;
  }
  // beside the water it is dark and wet, as far as the waves reach
  let soaked = (1.0 - far) * smoothstep(0.30, 0.04, i.world.y - level_at(p) + (n2.g - 0.5) * 0.34 + (n1.b - 0.5) * 0.20 + (m.h - 0.5) * 0.16);
  m.c *= mix(1.0, 0.40, soaked); wet = max(wet, soaked);
  // between blades nothing shines
  let grassy = (1.0 - track) * (1.0 - rocky) * (1.0 - fallow);
  m.n = mix(m.n, sod.n, short * grassy); m.ao *= mix(1.0, sod.ao, grassy);
  m.rough = mix(mix(m.rough, 1.0, grassy), 0.24 + 0.3 * m.h, soaked);
  if (grassy < 0.5) { cls = CLS_SOLID; }

  // bumps
  let e = 0.09;
  let bumps = (1.0 - far) * (1.0 - smoothstep(0.04, 0.35, foot));
  if (bumps > 0.0) {
    let h0 = relief(p, lane);
    // where roads meet, the distance may jump on one side
    let gx = lesser(lane_at(p + vec2f(1.0, 0.0)) - lane, lane - lane_at(p - vec2f(1.0, 0.0)));
    let gz = lesser(lane_at(p + vec2f(0.0, 1.0)) - lane, lane - lane_at(p - vec2f(0.0, 1.0)));
    let slope = clamp(vec2f(gx, gz), vec2f(-1.0), vec2f(1.0));
    let hx = relief(p + vec2f(e, 0.0), lane + slope.x * e) - h0; let hz = relief(p + vec2f(0.0, e), lane + slope.y * e) - h0;
    n = normalize(n - vec3f(hx, 0.0, hz) / e * bumps);
  }
  let side = steep_basis(n);
  let k = max(cliff, 0.0);
  let flat_n = normalize(n + vec3f(m.n.x, 0.0, m.n.y) * 0.9);
  let steep_n = normalize(n + (side[0] * m.n.x + side[1] * m.n.y) * 1.1);
  n = normalize(mix(flat_n, steep_n, k));
  // the crowns of a wood
  let blanket = smoothstep(0.35, 0.75, c.wood) * hidden * (1.0 - track) * (1.0 - rocky);
  if (blanket > 0.0) {
    let k = crowns(p); let seen = 1.0 - smoothstep(2.5, 9.0, foot);
    let tuft = textureSampleLevel(t_noise, s_rep, p * 0.31, max(log2(foot * 0.31 * 512.0), 0.0));
    // nearer by one sees that it is scrub, and how little light gets there between the trees
    // (two samples turned against each other, or one would see the noise repeat)
    let turned = vec2f(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80);
    let twigs = textureSampleLevel(t_noise, s_rep, p * 0.87 + 0.6, max(log2(foot * 0.87 * 512.0) - 0.8, 0.0))
      + textureSampleLevel(t_noise, s_rep, turned * 1.13, max(log2(foot * 1.13 * 512.0) - 0.8, 0.0)) - 0.5;
    let b = crowns((p + (tuft.rb - 0.5) * 3.4) * 3.0 + 17.0); let scrub = 1.0 - smoothstep(0.9, 3.2, foot);
    let round = mix(k.xy, k.xy * 0.45 + b.xy * 0.70 + (twigs.rb - 0.5) * 2.2, scrub) + (tuft.rb - 0.5) * 1.6;
    n = normalize(mix(n, up + vec3f(round.x, 0.0, round.y) * 1.5 * seen, blanket));
    let leaf = mix(vec3f(0.036, 0.060, 0.017), vec3f(0.078, 0.104, 0.028), k.w) * (0.62 + 0.76 * tuft.g) * stand_tone(p);
    let gap = mix(k.z, sat(max(k.z * 0.6, b.z * 0.85) + (0.5 - twigs.g) * 1.3), scrub);
    m.c = mix(m.c, leaf * mix(0.74, mix(1.15, 0.22, gap), seen) * mix(1.0, 0.62, scrub), blanket);
    m.ao = mix(m.ao, mix(0.7, mix(1.0, 0.30, gap), seen), blanket);
  }
  // the uneven tops of a sward
  if (cls == CLS_TURF) {
    let q = vec2f(n2.b - 0.5, n2.r - 0.5) * 0.9 + vec2f(n1.b - 0.5, n1.r - 0.5) * 0.5;
    n = normalize(n + vec3f(q.x, 0.0, q.y) * hidden * (1.0 - blanket));
  }
  let shade = mix(1.0, 0.55, max(sat(c.tall * 2.4) * (1.0 - hidden) * (1.0 - track), deep) * (1.0 - cliff)); // under the blades
  return g_out(m.c, m.ao * shade, n, clamp(m.rough, 0.2, 1.0), cls, thin, wet, open, velocity_of(i.pos.xy, i.prev));
}

fn straw_tone(s: ptr<function, Mat>, b: Mat, t: f32) {
  let m = over(*s, b, t);
  (*s).c = mix(m.c, m.c * vec3f(0.80, 0.86, 0.62), 0.6); (*s).h = m.h; (*s).n = m.n; (*s).rough = m.rough; (*s).ao = m.ao;
}
