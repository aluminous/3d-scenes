// The pool and the stream: a surface that shows its bed where it is shallow, foam where it is churned, and mirrors the sky.

struct VO { @builtin(position) pos: vec4f, @location(0) world: vec3f, @location(1) flow: vec4f, @location(2) tilt: f32 };

// `flow`: metres a second along x and z, how churned, how rough; `tilt`: how much it falls on a metre to the south.
@vertex fn vs(@location(0) p: vec3f, @location(1) flow: vec4f, @location(2) tilt: f32) -> VO {
  return VO(F.vp * vec4f(p, 1.0), p, flow, tilt);
}

// Pattern that is carried along: two copies set out in turn, and each fades before it is drawn out too far.
fn carried(p: vec2f, v: vec2f, size: f32, lod: f32) -> vec4f {
  let a = fract(F.cam.w / 2.6); let b = fract(F.cam.w / 2.6 + 0.5);
  let x = textureSampleLevel(t_noise, s_rep, (p - v * (a * 2.6)) / size, lod);
  let y = textureSampleLevel(t_noise, s_rep, (p - v * (b * 2.6)) / size + 0.47, lod);
  return mix(x, y, abs(2.0 * a - 1.0));
}

// The same for foam, sharp in every direction, and drawn out by `along` the way that the water goes.
fn strung(p: vec2f, v: vec2f, size: f32, dx: vec2f, dy: vec2f, along: vec2f) -> vec4f {
  let a = fract(F.cam.w / 2.6); let b = fract(F.cam.w / 2.6 + 0.5);
  var x = vec4f(0.0); var y = vec4f(0.0);
  for (var k = -1.0; k < 1.5; k += 1.0) {
    x += textureSampleGrad(t_noise, s_aniso, (p + along * k - v * (a * 2.6)) / size, dx / size, dy / size);
    y += textureSampleGrad(t_noise, s_aniso, (p + along * k - v * (b * 2.6)) / size + 0.47, dx / size, dy / size);
  }
  // the mean of three is duller than each of them
  return (mix(x, y, abs(2.0 * a - 1.0)) / 3.0 - 0.5) * 1.35 + 0.5;
}

fn web_noise(p: vec2f, foot: f32) -> f32 { return textureSampleLevel(t_noise, s_rep, p * 0.043, max(log2(foot * 0.043 * 512.0), 0.0)).r * 2.0 - 1.0; }

@fragment fn fs(i: VO) -> GOut {
  let p = i.world.xz;
  let away = i.world - F.cam.xyz; let dist = length(away); let v = away / dist;
  let above = i.world.y > F.lip.y - 9.0; // the river before it falls
  let dx = dpdx(p); let dy = dpdy(p); let foot = max(length(dx), length(dy));
  let q = near_uv(p);
  let lane = textureSampleLevel(t_lie, s_clamp, q, 0.0);
  // ripples
  let lod = max(log2(foot / 5.0 * 512.0), 0.0);
  let e = 0.05;
  let speed = i.flow.xy; let rough = i.flow.w;
  let h0 = carried(p, speed, 5.0, lod).r + 0.45 * carried(p, speed * 1.2, 1.9, lod + 1.4).r;
  let hx = carried(p + vec2f(e, 0.0), speed, 5.0, lod).r + 0.45 * carried(p + vec2f(e, 0.0), speed * 1.2, 1.9, lod + 1.4).r;
  let hz = carried(p + vec2f(0.0, e), speed, 5.0, lod).r + 0.45 * carried(p + vec2f(0.0, e), speed * 1.2, 1.9, lod + 1.4).r;
  // waves run out over the pool from where the water strikes, and die down on their way
  let hit = vec2f(clamp(p.x, F.fall.x - F.lip.w, F.fall.x + F.lip.w), F.fall.z);
  let far_off = distance(p, hit); let run = (p - hit) / max(far_off, 0.1);
  let bend = web_noise(p, foot) * 5.0;
  let swell = (cos(far_off * 2.1 - F.cam.w * 5.2 + bend) * 0.16 + cos(far_off * 3.7 - F.cam.w * 6.6 + bend * 1.7) * 0.10) * exp(-far_off / 17.0) * smoothstep(46.0, 40.0, far_off) * select(1.0, 0.0, above);
  let slope = vec2f(hx - h0, hz - h0) / e * (0.05 + 0.33 * rough) + run * swell;
  let n = normalize(vec3f(-slope.x, 1.0, i.tilt - slope.y));

  // it ends between the stones of the shore, and laps at them
  let bed = spline(t_near, q) + relief(p, lane_at(p)) * (1.0 - smoothstep(27.0, 90.0, dist)); let deep = clamp(i.world.y - bed, 0.0, select(99.0, 1.1, above));
  let n1 = textureSampleLevel(t_noise, s_rep, p * 0.021, max(log2(foot * 0.021 * 512.0), 0.0));
  let n2 = textureSampleLevel(t_noise, s_rep, p * 0.13 + 0.31, max(log2(foot * 0.13 * 512.0), 0.0));
  let bent = p + (v.xz / max(-v.y, 0.25) * 0.55 - slope * 0.5) * min(deep, 1.5);
  var stones = vec3f(0.0); var rim = 1.0;
  if (deep < 0.5) {
    let r = shingle(bent, dx * 1.5, dy * 1.5, n1, n2);
    rim = deep - ((r.h - 0.42) * 0.12 + (n2.b - 0.42) * 0.22) * smoothstep(0.30, 0.06, foot) + (h0 - 0.72) * 0.05;
    stones = r.c * 0.40;
  }
  if (rim < 0.0) { discard; }
  // what the light shows of the bed
  if (deep > 0.3) {
    let g = textureSampleGrad(t_mat_c, s_aniso, bent / 2.4, 1, dx / 2.4, dy / 2.4);
    stones = mix(stones, g.rgb * g.rgb * vec3f(0.42, 0.44, 0.38), smoothstep(0.3, 0.5, deep));
  }
  let path = deep * (1.0 + 1.0 / max(-v.y, 0.3));
  let clear = exp(-path * vec3f(0.85, 0.34, 0.36));
  let churn = i.flow.z;
  let brook = above || distance(p, F.fall.xz) > 46.0;
  // bubbles make it pale
  let thin = smoothstep(0.02, 0.36, rim); // a film at its edge
  let milk = smoothstep(0.20, 1.0, churn) * select(select(1.0, 0.55, brook), 0.25, above) * thin;
  let depths = mix(vec3f(0.022, 0.070, 0.066), vec3f(0.19, 0.31, 0.29), milk);
  var c = mix(stones * clear + depths * (1.0 - clear), depths, milk * 0.8);
  // foam, thick where the water falls and in strings farther on
  // it is drawn out where the river makes for the edge
  let drawn = select(vec2f(1.0), vec2f(1.5, 0.35), above); let fp = p * drawn; let fv = speed * drawn;
  let fx = dx * drawn * F.jitter.w; let fy = dy * drawn * F.jitter.w;
  let along = fv / max(length(fv), 0.6) * select(0.0, 1.0, brook);
  let web = strung(fp, fv, select(9.0, 3.6, brook), fx, fy, along * 0.42);
  let fine = strung(fp + 3.0, fv * 1.1, select(2.6, 1.3, brook), fx, fy, along * 0.16); let tiny = strung(fp + 7.0, fv, 0.55, fx, fy, along * 0.06);
  // the clear sheet that bends over the edge ends in strings, behind the white water: its churn tells how long it has been falling
  let fallen = (churn - 0.80) * 5.0;
  if (above && fallen > 0.24 + 0.60 * sat((web.a + fine.r - 1.0) * 1.7 + 0.5) + (grain(i.pos.xy) - 0.5) * 0.10) { discard; }
  let edge = smoothstep(0.25, 0.05, deep) * (0.05 + 0.25 * churn);
  let strings = select(web.a * 0.50 + fine.a * 0.32 + fine.r * 0.24 + tiny.b * 0.16, web.a * 0.36 + fine.a * 0.34 + web.r * 0.26 + tiny.b * 0.30, brook);
  let less = select(0.0, 0.10, brook);
  let foam = smoothstep(1.08 + less - churn * 0.74 - edge, 1.34 + less - churn * 0.62 - edge, strings) * smoothstep(0.03, 0.26, rim + (tiny.g - 0.5) * 0.20 + (fine.g - 0.5) * 0.16);
  // it lies in heaps, which are bright towards the sun, and water shows through it
  let sunward = normalize(F.sun.xz) * drawn;
  let fine2 = strung(fp + 3.0 + sunward * 0.09, fv * 1.1, select(2.6, 1.3, brook), fx, fy, along * 0.16);
  let tiny2 = strung(fp + 7.0 + sunward * 0.035, fv, 0.55, fx, fy, along * 0.06);
  let relief = clamp((fine.r - fine2.r) * 3.0 + (tiny.r - tiny2.r) * 1.8, -0.55, 0.45);
  let lumpy = (0.34 + 0.56 * fine.r + 0.34 * web.r) * (0.58 + 0.60 * tiny.r) * (1.0 + relief);
  c = mix(c, vec3f(0.72, 0.77, 0.78) * min(lumpy, 1.05), foam * (0.55 + 0.42 * smoothstep(0.25, 0.75, fine.b * 0.5 + tiny.b * 0.5)));

  // what stands round about hides part of the sky that it would mirror
  var open = 1.0;
  let r = reflect(v, normalize(mix(n, vec3f(0.0, 1.0, 0.0), 0.5)));
  for (var k = 1.0; k < 8.0; k += 1.0) {
    let far = 2.2 * k * k; let at = i.world + r * far;
    let h = textureLoad(t_near, vec2i(clamp(near_uv(at.xz), vec2f(0.001), vec2f(0.999)) * LAND_N), 0).r;
    open = min(open, sat((at.y - h) / (far * 0.10) + 0.5));
  }
  // the white water stands in the mirror of the pool
  if (!brook && r.z < -0.02) {
    let at = i.world + r * ((F.lip.z + 9.0 - i.world.z) / r.z);
    // its spray has no edge, and the ripples draw out what there is of one
    let side = abs(at.x - F.lip.x) + (web.b - 0.5) * 14.0 + (fine.r - 0.5) * 16.0;
    let shown = smoothstep(F.lip.w + 20.0, F.lip.w - 16.0, side) * step(at.y, F.lip.y);
    open = max(open, shown * 0.72);
    c = mix(c, vec3f(0.62, 0.68, 0.70) * (0.75 + 0.5 * web.r), shown * 0.52 * (1.0 - foam) * pow(1.0 - sat(dot(n, -v)), 3.0));
  }
  // foam and ripples were farther up a frame ago, or each frame would leave another copy of them; the bed in the shallows was not
  let gone = speed * clamp(F.cam.w - F.cam_prev.w, 0.0, 0.1) * max(smoothstep(0.05, 0.40, foam), smoothstep(0.15, 0.50, deep));
  let was = (F.vp_prev * vec4f(i.world - vec3f(gone.x, -i.tilt * gone.y, gone.y), 1.0)).xyw;
  return g_out(c, 1.0, n, mix(0.07 + 0.10 * rough + 0.12 * smoothstep(0.02, 0.4, foot), 0.8, foam), CLS_WATER, foam, 1.0 - foam, open, velocity_of(i.pos.xy, was));
}
