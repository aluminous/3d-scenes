// Falling water and the spray it throws up, at half the picture's size: first a slab round the curve on which the water falls,
// then the mist, which drifts off with the wind and shows a rainbow when the sun is right.

@group(2) @binding(1) var t_water: texture_2d<f32>;
@group(2) @binding(2) var g_depth: texture_depth_2d;
@group(2) @binding(3) var t_billow: texture_3d<f32>;

fn bell(x: f32, w: f32) -> f32 { return exp(-sq(x / w)); }

// How much water there is at a place of the slab, 1 being enough to hide most of what lies behind. `foot`: metres to a pixel.
fn curtain(o: Drop, foot: f32) -> f32 {
  let t = max(o.t, 0.02);
  let fy = foot / (GRAV * max(t, 0.25));
  let a = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 27.0 + o.q * 0.016, t / 2.4 - F.flow.x), vec2f(foot / 27.0, 0.0), vec2f(0.0, fy / 2.4));
  let b = textureSampleGrad(t_water, s_aniso, vec2f(0.37 - o.s / 19.0 + o.q * 0.022, t / 1.7 - F.flow.y), vec2f(foot / 19.0, 0.0), vec2f(0.0, fy / 1.7));
  let c = textureSampleGrad(t_water, s_aniso, vec2f(0.11 + o.s / 15.0 + o.q * 0.030, t / 2.4 - F.flow.x + 0.31), vec2f(foot / 15.0, 0.0), vec2f(0.0, fy / 2.4));
  let d = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 9.3 + o.q * 0.050, t / 0.6 - F.flow.x * 4.0), vec2f(foot / 9.3, 0.0), vec2f(0.0, fy / 0.6));
  // a sheet of strands where it leaves the edge, torn into comets as it falls
  let broken = smoothstep(0.4, 1.9, t);
  let much = max(o.give + (a.a + b.a - 1.0) * 1.3 * broken * sat(o.give * 4.0 - 0.1), 0.0);
  // clear water bends over the edge; white threads begin in it, here sooner and there later, and run together
  var sheet = 3.2 * a.b + 2.3 * d.b;
  sheet *= smoothstep(0.10, 0.75, o.t * (0.25 + 1.10 * sat(sheet * 0.9 - 0.25)));
  let torn = 4.4 * a.r + 4.0 * b.r + 3.6 * c.g + 0.9 * a.b + 0.5 * d.b;
  let rho = mix(sheet, torn, broken) * much;
  // it stands out where much comes down
  let out = 0.32 + 0.40 * sat(rho * 0.22);
  // fine spray that the falling water drags along
  let haze = exp(-o.q * o.q * 1.3) * 0.10 * smoothstep(1.0, 4.0, t) * smoothstep(0.0, 0.6, o.give);
  return rho * exp(-sq(o.q / out)) / out + haze;
}

// The same without detail, for the light that passes through it.
fn curtain_soft(o: Drop, foot: f32) -> f32 {
  let t = max(o.t, 0.02);
  let fy = foot / (GRAV * max(t, 0.25));
  let a = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 27.0 + o.q * 0.016, t / 2.4 - F.flow.x), vec2f(foot / 27.0, 0.0), vec2f(0.0, fy / 2.4));
  let b = textureSampleGrad(t_water, s_aniso, vec2f(0.37 - o.s / 19.0 + o.q * 0.022, t / 1.7 - F.flow.y), vec2f(foot / 19.0, 0.0), vec2f(0.0, fy / 1.7));
  let broken = smoothstep(0.1, 1.5, t);
  let much = max(o.give + (a.a + b.a - 1.0) * 1.3 * broken * sat(o.give * 4.0 - 0.1), 0.0);
  let rho = mix(5.0 * a.b, 4.4 * a.r + 4.0 * b.r + 2.2 * a.g + 1.4 * a.b, broken) * much;
  let out = 0.32 + 0.40 * sat(rho * 0.22);
  return rho * exp(-sq(o.q / out)) / out;
}

// ---- mist

const BOX_LO = vec3f(-80.0, -3.0, -26.0);
const BOX_HI = vec3f(120.0, 88.0, 70.0);

// `r`: from where the water hits the pool.
fn mist(r: vec3f) -> f32 {
  let up = max(r.y, 0.0);
  let slant = vec2f(F.wind.x, F.wind.y * 0.4) * (0.45 + 1.4 * F.wind.z);
  let q = r.xz - slant * up;
  let along = max(abs(q.x) - F.lip.w * 0.85, 0.0);
  let away = length(vec2f(along, q.y * 1.1));
  let plume = exp(-sq(away / (10.0 + 0.55 * up))) * exp(-up / 21.0);
  let creep = 0.32 * exp(-away / 19.0) * exp(-up / 6.0);
  // what bursts from the pool where the water strikes it
  let burst = 1.1 * exp(-sq(away / 8.5)) * exp(-sq(up / 11.0));
  let shape = plume * 0.80 + creep + burst;
  if (shape < 0.010) { return 0.0; }
  // billows rise from there and drift apart
  let moved = r - vec3f(F.flow.w, F.flow.z, 0.0);
  let a = textureSampleLevel(t_billow, s_rep, moved / 46.0, 0.0); let b = textureSampleLevel(t_billow, s_rep, moved.zxy / 23.0 + 0.3, 0.0);
  let n = a.r * 0.50 + b.r * 0.32 + a.g * 0.18;
  return max(shape * 1.10 + (n - 0.50) * 5.2 * sqrt(shape) - 0.08, 0.0) * smoothstep(-2.5, 0.5, r.y);
}

// Sunlight thrown back by the drops of a cloud of spray: 42 degrees round the point opposite the sun, red outside.
fn rainbow(c: f32) -> vec3f {
  let a = acos(clamp(c, -1.0, 1.0)) * 57.29578;
  let t = (a - 40.3) / 2.2;
  let bow = vec3f(bell(t - 0.95, 0.30), bell(t - 0.55, 0.26), bell(t - 0.12, 0.28));
  return bow * 0.75 + 0.10 * smoothstep(42.0, 36.0, a);
}

fn beam(c: f32, g: f32) -> f32 { return (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5)); }

@fragment fn fs(i: Full) -> @location(0) vec4f {
  // each frame looks at another one of the four pixels that this one stands for
  let px = min(vec2i(i.pos.xy) * 2 + quarter(), vec2i(F.res.xy) - 1);
  let uv = (vec2f(px) + 0.5) * F.res.zw;
  let ray = view_ray(uv); let len = length(ray); let dir = ray / len;
  let depth = textureLoad(g_depth, px, 0);
  let reach = lin_z(max(depth, 1e-6)) * len;
  let luck = grain(i.pos.xy);
  // spray is whiter than anything the film was balanced for
  let e = F.sun_col.rgb * vec3f(0.94, 0.985, 1.065); let l = F.sun.xyz;
  let o = F.cam.xyz;
  let pixel = 2.0 * F.up.w * F.res.w;

  // the falling water
  var water = vec4f(0.0);
  let water_at = curtain_at(o, dir);
  let hit = o + dir * water_at;
  if (water_at > 0.0 && hit.y > F.fall.y - 4.0 && water_at < reach + 6.0) {
    let aside = stray(hit);
    let c = drop_at(hit, aside);
    let h = thick(c.t);
    let slope = abs(dir.z + 3.2 * dir.y / (GRAV * max(c.t, 0.3)));
    let half = min(1.25 * h / max(slope, 0.16), h * 5.0);
    let shade = shadow_hard(hit + vec3f(0.0, 0.0, 1.0));
    let foot = water_at * pixel;
    const N = 12.0;
    let step = 2.0 * half / N;
    let amb = (ambient(vec3f(0.0, 1.0, 0.0)) * 0.45 + ambient(vec3f(0.0, 0.0, 1.0)) * 0.65) * 0.55;
    // clear and green where it bends over the edge, white once it has torn
    let young = smoothstep(0.75, 0.10, c.t);
    let tint = mix(vec3f(0.97, 0.98, 1.0), vec3f(0.36, 0.55, 0.50), young * 0.5);
    var left = 1.0; var col = vec3f(0.0);
    for (var j = 0.0; j < N; j += 1.0) {
      let d = water_at - half + (j + luck) * step;
      if (d > reach || left < 0.02) { break; }
      let q = o + dir * d;
      let w = drop_at(q, aside);
      if (abs(w.q) > 1.6 || q.y > F.lip.y + 3.0) { continue; }
      let rho = curtain(w, foot);
      if (rho < 0.004) { continue; }
      // how much water the sunlight has passed on its way here, close by and farther off
      let near = curtain_soft(drop_at(q + l * (0.30 * h + 0.2), aside), foot);
      let far = curtain_soft(drop_at(q + l * (1.1 * h + 0.6), aside), foot * 1.5);
      let bright = 0.20 + 0.80 * exp(-0.26 * near - 0.34 * far);
      let deep = 0.35 + 0.65 * smoothstep(-1.1, 1.0, w.q);
      let a = 1.0 - exp(-rho * step / h * 0.55);
      col += left * a * tint * (e * (shade * bright * 0.235) + amb * deep);
      left *= 1.0 - a;
    }
    water = vec4f(col, 1.0 - left);
  }

  // the mist, with the water inside it
  var left = 1.0; var col = vec3f(0.0); var mean = select(reach, min(water_at, reach), water.a > 0.0);
  let lo = (F.fall.xyz + BOX_LO - o) / dir; let hi = (F.fall.xyz + BOX_HI - o) / dir;
  let a3 = min(lo, hi); let b3 = max(lo, hi);
  let begin = max(max(a3.x, max(a3.y, a3.z)), 0.0); let end = min(min(b3.x, min(b3.y, b3.z)), reach);
  var done = water.a <= 0.0;
  if (end > begin) {
    const M = 18.0;
    let step = (end - begin) / M;
    let c = dot(dir, l);
    let phase = mix(0.150, beam(c, 0.6), 0.35);
    let bow = rainbow(-c);
    let amb = (ambient(vec3f(0.0, 1.0, 0.0)) * 0.6 + ambient(-dir) * 0.4) * 0.46;
    for (var j = 0.0; j < M; j += 1.0) {
      let d = begin + (j + luck) * step;
      if (!done && d > water_at) { col += left * water.rgb; left *= 1.0 - water.a; done = true; }
      if (left < 0.02) { break; }
      let p = o + dir * d;
      let rho = mist(p - F.fall.xyz);
      if (rho <= 0.0) { continue; }
      let a = 1.0 - exp(-rho * step * 0.135);
      let sun = shadow_hard(p);
      // deep in the cloud less light arrives, but what does comes from all sides
      let deep = exp(-0.55 * max(rho - 0.15, 0.0) - 1.1 * mist(p + l * 4.0 - F.fall.xyz));
      col += left * a * (e * vec3f(0.96, 1.0, 1.05) * sun * (phase * mix(0.55, 1.0, deep) + bow * 0.060) + amb);
      left *= 1.0 - a;
    }
    mean = min(mean, 0.5 * (begin + end));
  }
  if (!done) { col += left * water.rgb; left *= 1.0 - water.a; }

  let cover = 1.0 - left;
  if (cover < 0.002) { return vec4f(0.0); }
  // the air in front of it, for as much of the pixel as it covers
  let w = sqrt(sat(mean * 0.001 / AIR_FAR));
  let air = textureSampleLevel(t_air, s_clamp, vec3f(uv, max(w - 0.5 / 32.0, 0.0)), 0.0); let f = sat(w * 32.0);
  return vec4f(col * mix(1.0, air.a, f) + air.rgb * f * cover, cover);
}
