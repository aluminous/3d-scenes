// The pool and the stream: a surface that shows its bed where it is shallow, foam where it is churned, and mirrors the sky.

struct VO { @builtin(position) pos: vec4f, @location(0) world: vec3f, @location(1) flow: vec4f, @location(2) prev: vec3f };

@vertex fn vs(@location(0) p: vec3f, @location(1) flow: vec4f) -> VO { // `flow`: metres a second along x and z, how churned, how rough
  return VO(F.vp * vec4f(p, 1.0), p, flow, (F.vp_prev * vec4f(p, 1.0)).xyw);
}

// Pattern that is carried along: two copies set out in turn, and each fades before it is drawn out too far.
fn carried(p: vec2f, v: vec2f, size: f32, lod: f32) -> vec4f {
  let a = fract(F.cam.w / 2.6); let b = fract(F.cam.w / 2.6 + 0.5);
  let x = textureSampleLevel(t_noise, s_rep, (p - v * (a * 2.6)) / size, lod);
  let y = textureSampleLevel(t_noise, s_rep, (p - v * (b * 2.6)) / size + 0.47, lod);
  return mix(x, y, abs(2.0 * a - 1.0));
}

@fragment fn fs(i: VO) -> GOut {
  let p = i.world.xz;
  let away = i.world - F.cam.xyz; let dist = length(away); let v = away / dist;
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
  let slope = vec2f(hx - h0, hz - h0) / e * (0.05 + 0.33 * rough);
  let n = normalize(vec3f(-slope.x, 1.0, -slope.y));

  // what the light shows of the bed
  let bed = spline(t_near, q); let deep = max(i.world.y - bed, 0.0);
  let bent = p + (v.xz / max(-v.y, 0.25) * 0.55 - slope * 0.5) * min(deep, 1.5);
  let g = textureSampleGrad(t_mat_c, s_aniso, bent / 2.4, 1, dx / 2.4, dy / 2.4);
  let stones = g.rgb * g.rgb * vec3f(0.42, 0.44, 0.38);
  let path = deep * (1.0 + 1.0 / max(-v.y, 0.3));
  let clear = exp(-path * vec3f(0.85, 0.34, 0.36));
  let churn = i.flow.z;
  // bubbles make it pale
  let milk = smoothstep(0.20, 1.0, churn);
  let depths = mix(vec3f(0.022, 0.070, 0.066), vec3f(0.19, 0.31, 0.29), milk);
  var c = mix(stones * clear + depths * (1.0 - clear), depths, milk * 0.8);
  // foam, thick where the water falls and in strings farther on
  let brook = distance(p, F.fall.xz) > 46.0;
  let web = carried(p, speed, select(9.0, 3.6, brook), lod + select(0.0, 1.3, brook));
  let fine = carried(p + 3.0, speed * 1.1, select(2.6, 1.3, brook), lod + select(1.2, 2.0, brook)); let tiny = carried(p + 7.0, speed, 0.55, lod + 3.2);
  let edge = smoothstep(0.25, 0.05, deep) * (0.05 + 0.25 * churn);
  let strings = select(web.a * 0.50 + fine.a * 0.32 + fine.r * 0.24 + tiny.b * 0.16, web.a * 0.36 + fine.a * 0.34 + web.r * 0.26 + tiny.b * 0.30, brook);
  let foam = smoothstep(1.08 - churn * 0.74 - edge, 1.34 - churn * 0.62 - edge, strings);
  // it is not flat, and water shows through it
  let lumpy = (0.40 + 0.62 * fine.r + 0.36 * web.r) * (0.62 + 0.62 * tiny.r);
  c = mix(c, vec3f(0.72, 0.77, 0.78) * min(lumpy, 1.05), foam * (0.55 + 0.42 * smoothstep(0.25, 0.75, fine.b * 0.5 + tiny.b * 0.5)));

  // what stands round about hides part of the sky that it would mirror
  var open = 1.0;
  let r = reflect(v, normalize(mix(n, vec3f(0.0, 1.0, 0.0), 0.5)));
  for (var k = 1.0; k < 8.0; k += 1.0) {
    let far = 2.2 * k * k; let at = i.world + r * far;
    let h = textureLoad(t_near, vec2i(clamp(near_uv(at.xz), vec2f(0.001), vec2f(0.999)) * LAND_N), 0).r;
    open = min(open, sat((at.y - h) / (far * 0.10) + 0.5));
  }
  return g_out(c, 1.0, n, mix(0.07 + 0.10 * rough + 0.12 * smoothstep(0.02, 0.4, foot), 0.8, foam), CLS_WATER, foam, 1.0 - foam, open, velocity_of(i.pos.xy, i.prev));
}
