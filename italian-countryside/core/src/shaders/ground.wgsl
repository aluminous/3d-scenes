// The ground: rings of a grid round the eye, each twice as coarse as the one inside it, coloured by what grows there.

struct VO { @builtin(position) pos: vec4f, @location(0) world: vec3f, @location(1) prev: vec3f };

// Height without what is too fine for steps of `s` metres.
fn ground_height(p: vec2f, s: f32) -> f32 {
  let b = beyond(p);
  var h = 0.0;
  if (b < 1.0) {
    let lane = textureSampleLevel(t_lie, s_clamp, near_uv(p), 0.0).z;
    h = spline(t_near, near_uv(p)) + relief(p, lane) * (1.0 - smoothstep(0.6, 2.0, s));
  }
  if (b > 0.0) { h = mix(h, spline(t_far, far_uv(p)), b); }
  return h;
}

fn place(g: vec2f, b: vec4f, c: vec2f) -> vec3f {
  var p = b.xy + g * b.z;
  // towards its edge, a ring takes on the shape of the next one
  let r = max(abs(p.x - c.x), abs(p.y - c.y)) / b.w;
  let m = sat((r - 0.70) / 0.24);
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

@fragment fn fs(i: VO) -> GOut {
  let p = i.world.xz;
  let away = i.world - F.cam.xyz; let dist = length(away); let v = -away / dist;
  let dx3 = dpdx(i.world); let dy3 = dpdy(i.world);
  let dx = dx3.xz; let dy = dy3.xz;
  let foot = max(length(dx), length(dy));
  let far = beyond(p);
  let lie = textureSampleLevel(t_lie, s_clamp, near_uv(p), 0.0);
  let far_lie = textureSampleLevel(t_far_lie, s_clamp, far_uv(p), 0.0);
  let nxz = mix(lie.xy, far_lie.xy, far);
  var n = vec3f(nxz.x, sqrt(max(1.0 - dot(nxz, nxz), 0.02)), nxz.y);
  let up = n;
  let lane = lie.z; let open = mix(lie.w, 1.0, far);

  let g = turf_at(p, foot);
  let n1 = g.n1; let n2 = g.n2; let c = g.c; let turf = g.turf; let rows = g.rows;
  let clods = mix(vec3f(0.165, 0.110, 0.066), vec3f(0.235, 0.170, 0.110), sat(c.tone + (n1.g - 0.5) * 0.6)) * (0.80 + 0.35 * sq(sin(dot(p, vec2f(0.8, 0.6)) * 2.2 + n1.r * 6.0)) * smoothstep(0.8, 0.1, foot));

  // steep ground is rock, and so is the bed of the stream
  let cliff = smoothstep(0.72, 0.54, n.y + (n2.g - 0.5) * 0.16);
  let bare = sat(c.bare);
  let fallow = bare * (1.0 - cliff) * smoothstep(0.80, 0.93, n.y) * smoothstep(110.0, 150.0, distance(p, F.fall.xz)) * smoothstep(0.35, 0.75, bare);

  // the ground itself up close
  let near = 1.0 - smoothstep(0.055, 0.16, foot);
  let d = abs(lane) + (n2.r - 0.5) * 0.42 + (n1.b - 0.5) * 0.22;
  let track = 1.0 - smoothstep(1.55, 2.05, d);
  let wheel = bell(d - 0.80, 0.34);
  let middle = 1.0 - smoothstep(0.16, 0.44, d + (n2.b - 0.5) * 0.35);

  var m = Mat(turf, 0.5, vec2f(0.0), 0.9, 1.0);
  if (near > 0.0 && (cliff < 1.0 || track > 0.0)) {
    let under = flat_mat(M_SOIL, p, 2.3, dx, dy, n1.g);
    let straw = flat_mat(M_THATCH, p, 1.9, dx, dy, n1.r);
    var s = under;
    s.c *= vec3f(0.62, 0.60, 0.50); straw_tone(&s, straw, sat(0.10 + 0.75 * c.dry + (n2.g - 0.5)));
    // short thick turf leaves little of it bare
    let sward = sat(1.15 - c.tall * 2.2) * (1.0 - c.wheat) * (1.0 - c.bare) * smoothstep(0.20, 0.55, 0.62 + (n2.r - 0.5) * 0.9 - 0.4 * c.dry);
    s.c = mix(s.c, turf * (0.45 + 1.1 * s.h), sward * 0.85);
    m = Mat(mix(m.c, s.c, near), s.h, s.n * near, mix(0.9, s.rough, near), mix(1.0, s.ao, near));
  }
  let sight = 1.0 - smoothstep(0.25, 0.9, foot);
  // from afar, what stands on the ground hides it
  let hidden = smoothstep(0.02, 0.10, foot);
  m.c = mix(m.c, turf, hidden * (1.0 - track));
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
    var l = loose; l.c = mix(loose.c, vec3f(lum(loose.c)), 0.45) * vec3f(1.42, 1.36, 1.25);
    var road = over(l, fine, sat(wheel * 1.25 + (n1.b - 0.5) * 0.5));
    var turfy = m; turfy.c = mix(m.c, turf * 0.8 + 0.02, 0.35);
    road = over(road, turfy, middle * 0.62);
    let bright = 0.84 + 0.24 * wheel + (n1.g - 0.5) * 0.34 + (n2.g - 0.5) * 0.22;
    road.c *= bright;
    m = over(m, road, track);
    thin *= 1.0 - track;
  }
  // on slopes it shows in slabs between the grass
  let slope = smoothstep(0.93, 0.84, n.y);
  let rocky = max(cliff, mix(bare, smoothstep(0.42, 0.62, bare * 0.70 + (n2.b - 0.5) * 0.75 + (n1.r - 0.5) * 0.45), slope) - fallow);
  if (rocky > 0.0) {
    // washed stones where it is flat, and rock where it is steep
    var r = flat_mat(M_GRAVEL, p, 1.6, dx, dy, n1.g); let coarse = flat_mat(M_STONES, p, 3.4, dx, dy, n2.r);
    r = over(r, coarse, smoothstep(0.35, 0.65, n1.r));
    r.c = mix(r.c, vec3f(lum(r.c)), 0.55); r.c = r.c * (0.35 + 1.1 * r.h) * vec3f(0.86, 0.86, 0.82) * mix(0.75, 1.2, n1.b);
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
  if (thin < 0.25) { cls = CLS_SOLID; }

  // bumps
  let e = 0.09;
  let bumps = (1.0 - far) * (1.0 - smoothstep(0.04, 0.35, foot));
  if (bumps > 0.0) {
    let h0 = relief(p, lane);
    let gx = textureSampleLevel(t_lie, s_clamp, near_uv(p + vec2f(1.0, 0.0)), 0.0).z - textureSampleLevel(t_lie, s_clamp, near_uv(p - vec2f(1.0, 0.0)), 0.0).z;
    let gz = textureSampleLevel(t_lie, s_clamp, near_uv(p + vec2f(0.0, 1.0)), 0.0).z - textureSampleLevel(t_lie, s_clamp, near_uv(p - vec2f(0.0, 1.0)), 0.0).z;
    let slope = clamp(vec2f(gx, gz) * 0.5, vec2f(-1.0), vec2f(1.0));
    let hx = relief(p + vec2f(e, 0.0), lane + slope.x * e) - h0; let hz = relief(p + vec2f(0.0, e), lane + slope.y * e) - h0;
    n = normalize(n - vec3f(hx, 0.0, hz) / e * bumps);
  }
  let side = steep_basis(n);
  let k = max(cliff, 0.0);
  let flat_n = normalize(n + vec3f(m.n.x, 0.0, m.n.y) * 0.9);
  let steep_n = normalize(n + (side[0] * m.n.x + side[1] * m.n.y) * 1.1);
  n = normalize(mix(flat_n, steep_n, k));
  // the uneven tops of a sward
  if (cls == CLS_TURF) {
    let q = vec2f(n2.b - 0.5, n2.r - 0.5) * 0.9 + vec2f(n1.b - 0.5, n1.r - 0.5) * 0.5;
    n = normalize(n + vec3f(q.x, 0.0, q.y) * hidden);
  }
  let shade = mix(1.0, 0.55, sat(c.tall * 2.4) * (1.0 - hidden) * (1.0 - track) * (1.0 - cliff)); // under the blades
  return g_out(m.c, m.ao * shade, n, clamp(m.rough, 0.2, 1.0), cls, thin, wet, open, velocity_of(i.pos.xy, i.prev));
}

fn straw_tone(s: ptr<function, Mat>, b: Mat, t: f32) {
  let m = over(*s, b, t);
  (*s).c = mix(m.c, m.c * vec3f(0.80, 0.86, 0.62), 0.6); (*s).h = m.h; (*s).n = m.n; (*s).rough = m.rough; (*s).ao = m.ao;
}
