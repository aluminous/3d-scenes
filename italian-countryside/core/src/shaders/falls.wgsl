// Falling water and the spray it throws up, at half the picture's size: first a slab round the curve on which the water falls,
// then the mist, which drifts off with the wind and shows a rainbow when the sun is right.

@group(2) @binding(1) var t_water: texture_2d<f32>;
@group(2) @binding(2) var g_depth: texture_depth_2d;

fn bell(x: f32, w: f32) -> f32 { return exp(-sq(x / w)); }

fn thick(t: f32) -> f32 { return 0.30 + 0.34 * t + 0.09 * t * t; } // half of it, in metres

struct Drop { s: f32, t: f32, q: f32, give: f32 };
fn drop_at(p: vec3f) -> Drop {
  let s = p.x - F.lip.x;
  // streams lean and widen as they fall, and close up the gaps between them
  let t0 = sqrt(max(F.lip.y - p.y, 0.0) * 2.0 / GRAV);
  let lean = (textureSampleLevel(t_water, s_rep, vec2f(s * 0.013 + 0.13, t0 * 0.07), 2.0).a - 0.5) * 4.6 * min(t0 * 0.35, 1.0);
  let u = s / (1.0 + 0.040 * t0) + lean;
  let b = brink_at(u); let r = 0.25 + 0.75 * t0;
  let give = b.z * mix(0.5, 0.2, sat(t0 * 0.4)) + mix(0.25, 0.4, sat(t0 * 0.4)) * (brink_at(u - r).z + brink_at(u + r).z);
  let t = fallen(p.y, b);
  return Drop(u, t, (p.z - F.lip.z - b.y - b.w * t) / thick(t), give);
}

// How dense the water is at a place of the slab, 0 to 1. `foot`: metres to a pixel.
fn curtain(o: Drop, foot: f32) -> f32 {
  let t = max(o.t, 0.02);
  let gx = vec2f(foot, 0.0); let gy = vec2f(0.0, foot / (GRAV * max(t, 0.25)));
  let a = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 27.0 + o.q * 0.016, t / 2.4 - F.flow.x), gx / 27.0, gy / 2.4);
  let b = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 17.0 - o.q * 0.026 + 0.37, t / 1.7 - F.flow.y), gx / 17.0, gy / 1.7);
  // the same pattern four times as fine, which repeats together with the coarse one
  let d = textureSampleGrad(t_water, s_aniso, vec2f(o.s / 7.1 + o.q * 0.05, t / 0.6 - F.flow.x * 4.0), gx / 7.1, gy / 0.6);
  let broken = smoothstep(0.08, 1.3, t); let late = smoothstep(3.2, 5.0, t);
  // more and less of it comes over the edge from one moment to the next
  let swell = (a.a + b.a - 1.0) * 1.5;
  let much = clamp(o.give + swell * 0.55 * broken, 0.0, 1.5);
  let edge = smoothstep(0.0, 0.25, o.give);
  let clumps = max(a.r, b.r * 0.92);
  let bits = max(a.g, b.g);
  // where little comes down there are threads with gaps between them, where much does, clump follows clump
  let whole = (0.40 + 0.75 * a.b + 0.30 * d.b) * smoothstep(0.02, 0.35, o.give);
  let full = clumps * smoothstep(0.10, 0.75, much);
  let some = bits * (0.25 + 0.55 * much) * (0.60 + 0.40 * d.r + 0.25 * d.g);
  let fine = max(a.b, b.b) * (0.12 + 0.42 * much) + max(d.r, d.g) * 0.30 * much;
  let torn = 1.0 - (1.0 - 0.96 * full * (0.72 + 0.28 * d.b + 0.2 * d.g)) * (1.0 - min(some, 1.0) * 0.85) * (1.0 - min(fine, 1.0) * 0.72);
  let body = mix(min(whole, 1.0), torn, broken) * edge * (1.0 - 0.22 * late);
  // it stands out where a clump comes down
  let out = mix(0.9, 0.24 + 0.50 * full + 0.30 * some + 0.16 * fine, broken);
  let shell = smoothstep(0.0, 0.46, out - abs(o.q));
  // fine spray that the falling water drags along
  let haze = exp(-o.q * o.q * 1.5) * (0.010 + 0.050 * (0.35 + bits) * much + 0.045 * late) * broken * smoothstep(0.0, 0.6, o.give);
  return body * shell + haze;
}

// ---- mist

const BOX_LO = vec3f(-80.0, -3.0, -26.0);
const BOX_HI = vec3f(120.0, 88.0, 70.0);

fn cloud3(p: vec3f, size: f32, lod: f32) -> f32 {
  let a = textureSampleLevel(t_noise, s_rep, vec2f(p.x + p.z * 0.35, p.y) / size, lod).r;
  let b = textureSampleLevel(t_noise, s_rep, vec2f(p.z - p.x * 0.35, p.y) / size + 0.43, lod).r;
  let c = textureSampleLevel(t_noise, s_rep, p.xz / size + vec2f(0.17, 0.71), lod).r;
  return (a + b + c) / 3.0;
}

// `r`: from where the water hits the pool.
fn mist(r: vec3f) -> f32 {
  let up = max(r.y, 0.0);
  let slant = vec2f(F.wind.x, F.wind.y * 0.4) * (0.45 + 1.4 * F.wind.z);
  let q = r.xz - slant * up;
  let along = max(abs(q.x) - F.lip.w * 0.85, 0.0);
  let away = length(vec2f(along, q.y * 1.1));
  let plume = exp(-sq(away / (10.0 + 0.55 * up))) * exp(-up / 21.0);
  let creep = 0.32 * exp(-away / 19.0) * exp(-up / 6.0);
  let shape = plume + creep;
  if (shape < 0.010) { return 0.0; }
  let moved = r - vec3f(F.flow.w, F.flow.z, 0.0);
  let n = cloud3(moved, 46.0, 1.0) * 0.62 + cloud3(moved, 23.0, 1.0) * 0.38;
  return max(shape * 1.30 + (n - 0.52) * 2.4 * sqrt(shape) - 0.07, 0.0) * smoothstep(-2.5, 0.5, r.y);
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
  let e = F.sun_col.rgb; let l = F.sun.xyz;
  let o = F.cam.xyz;
  let pixel = 3.0 * F.up.w * F.res.w;

  // the falling water
  var water = vec4f(0.0);
  let water_at = curtain_at(o, dir);
  let hit = o + dir * water_at;
  if (water_at > 0.0 && hit.y > F.fall.y - 4.0 && water_at < reach + 6.0) {
    let c = drop_at(hit);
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
    let tint = mix(vec3f(0.97, 0.98, 1.0), vec3f(0.36, 0.55, 0.50), young * 0.8);
    var left = 1.0; var col = vec3f(0.0);
    for (var j = 0.0; j < N; j += 1.0) {
      let d = water_at - half + (j + luck) * step;
      if (d > reach || left < 0.02) { break; }
      let q = o + dir * d;
      let w = drop_at(q);
      if (abs(w.q) > 1.6 || q.y > F.lip.y + 3.0) { continue; }
      let rho = curtain(w, foot);
      if (rho < 0.004) { continue; }
      // how much water the sunlight has passed on its way here, close by and farther off
      let near = curtain(drop_at(q + l * (0.30 * h + 0.2)), foot);
      let far = curtain(drop_at(q + l * (1.1 * h + 0.6)), foot);
      let bright = 0.16 + 0.84 * exp(-1.5 * near - 1.9 * far);
      let deep = 0.35 + 0.65 * smoothstep(-1.1, 1.0, w.q);
      let a = 1.0 - exp(-rho * step / h * 2.7);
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
  var done = water.a <= 0.0; var shown = 0.0;
  if (end > begin) {
    const M = 18.0;
    let step = (end - begin) / M;
    let c = dot(dir, l);
    let phase = mix(0.150, beam(c, 0.6), 0.35);
    let bow = rainbow(-c);
    let amb = (ambient(vec3f(0.0, 1.0, 0.0)) * 0.6 + ambient(-dir) * 0.4) * 0.46;
    for (var j = 0.0; j < M; j += 1.0) {
      let d = begin + (j + luck) * step;
      if (!done && d > water_at) { col += left * water.rgb; shown = left * water.a; left *= 1.0 - water.a; done = true; }
      if (left < 0.02) { break; }
      let p = o + dir * d;
      let rho = mist(p - F.fall.xyz);
      if (rho <= 0.0) { continue; }
      let a = 1.0 - exp(-rho * step * 0.135);
      let sun = shadow_hard(p);
      // deep in the cloud less light arrives, but what does comes from all sides
      let deep = exp(-0.9 * max(rho - 0.15, 0.0));
      col += left * a * (e * sun * (phase * mix(0.55, 1.0, deep) + bow * 0.060) + amb);
      left *= 1.0 - a;
    }
    mean = min(mean, 0.5 * (begin + end));
  }
  if (!done) { col += left * water.rgb; shown = left * water.a; left *= 1.0 - water.a; }

  let cover = 1.0 - left;
  if (cover < 0.002) { return vec4f(0.0); }
  // the air in front of it, for as much of the pixel as it covers
  let w = sqrt(sat(mean * 0.001 / AIR_FAR));
  let air = textureSampleLevel(t_air, s_clamp, vec3f(uv, max(w - 0.5 / 32.0, 0.0)), 0.0); let f = sat(w * 32.0);
  // two more than it covers tells that this is falling water
  return vec4f(col * mix(1.0, air.a, f) + air.rgb * f * cover, cover + select(0.0, 2.0, shown > 0.2));
}
