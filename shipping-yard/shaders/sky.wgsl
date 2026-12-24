// Physically based atmosphere after Hillaire 2020, plus a cloud layer, baked
// into a panorama used for the background, reflections and probe misses.
const RG: f32 = 6360.0;
const RT: f32 = 6460.0;

const SOLAR: vec3f = vec3f(22.0, 21.2, 20.4);

@group(1) @binding(0) var tlut: texture_2d<f32>;
@group(1) @binding(1) var mlut: texture_2d<f32>;
@group(1) @binding(2) var svlut: texture_2d<f32>;
@group(1) @binding(3) var psrc: texture_2d<f32>;

struct Med { ray: vec3f, mie: f32, ext: vec3f };
fn medium(h: f32) -> Med {
  var m: Med;
  let r = exp(-h / 8.0);
  let a = exp(-h / 1.2) * HAZE;
  let o = max(0.0, 1.0 - abs(h - 25.0) / 15.0);
  m.ray = vec3f(5.802e-3, 13.558e-3, 33.1e-3) * r;
  m.mie = 3.996e-3 * a;
  m.ext = m.ray + vec3f(4.44e-3 * a) + vec3f(0.650e-3, 1.881e-3, 0.085e-3) * o;
  return m;
}
// Distance to a sphere of radius R from radius r with cosine mu, or -1.
fn hit_sphere(r: f32, mu: f32, R: f32) -> f32 {
  let disc = r * r * (mu * mu - 1.0) + R * R;
  if (disc < 0.0) { return -1.0; }
  let s = sqrt(disc);
  let a = -r * mu - s;
  if (a > 0.0) { return a; }
  let b = -r * mu + s;
  return select(-1.0, b, b > 0.0);
}
fn t_uv(r: f32, mu: f32) -> vec2f {
  let H = sqrt(RT * RT - RG * RG);
  let rho = sqrt(max(r * r - RG * RG, 0.0));
  let d = max(0.0, -r * mu + sqrt(max(r * r * (mu * mu - 1.0) + RT * RT, 0.0)));
  let dmin = RT - r;
  let dmax = rho + H;
  return vec2f((d - dmin) / (dmax - dmin), rho / H);
}
fn t_sun(r: f32, mu: f32) -> vec3f { return textureSampleLevel(tlut, samp, t_uv(r, mu), 0.0).rgb; }

@fragment fn fs_trans(i: FsQuad) -> @location(0) vec4f {
  let H = sqrt(RT * RT - RG * RG);
  let rho = H * i.uv.y;
  let r = sqrt(rho * rho + RG * RG);
  let dmin = RT - r;
  let dmax = rho + H;
  let d = dmin + i.uv.x * (dmax - dmin);
  var mu = 1.0;
  if (d > 0.0) { mu = clamp((H * H - rho * rho - d * d) / (2.0 * r * d), -1.0, 1.0); }
  let len = max(hit_sphere(r, mu, RT), 0.0);
  var od = vec3f(0.0);
  for (var k = 0; k < 40; k++) {
    let t = (f32(k) + 0.5) / 40.0 * len;
    od += medium(sqrt(r * r + t * t + 2.0 * r * mu * t) - RG).ext * (len / 40.0);
  }
  return vec4f(exp(-od), 1.0);
}

@fragment fn fs_multi(i: FsQuad) -> @location(0) vec4f {
  let mus = i.uv.x * 2.0 - 1.0;
  let r = RG + 0.01 + i.uv.y * (RT - RG - 0.02);
  let sd = vec3f(sqrt(1.0 - mus * mus), mus, 0.0);
  var l2 = vec3f(0.0);
  var fms = vec3f(0.0);
  for (var a = 0; a < 8; a++) {
    for (var b = 0; b < 8; b++) {
      let th = acos(1.0 - 2.0 * (f32(a) + 0.5) / 8.0);
      let ph = TAU * (f32(b) + 0.5) / 8.0;
      let d = vec3f(sin(th) * cos(ph), cos(th), sin(th) * sin(ph));
      let tg = hit_sphere(r, d.y, RG);
      let len = select(hit_sphere(r, d.y, RT), tg, tg > 0.0 && d.y < 0.0);
      var T = vec3f(1.0);
      let ds = len / 20.0;
      for (var k = 0; k < 20; k++) {
        let t = (f32(k) + 0.3) * ds;
        let q = vec3f(0.0, r, 0.0) + d * t;
        let rr = length(q);
        let m = medium(rr - RG);
        let sc = m.ray + m.mie;
        let st = exp(-m.ext * ds);
        let mu2 = dot(q / rr, sd);
        let vis = select(1.0, 0.0, hit_sphere(rr, mu2, RG) > 0.0 && mu2 < 0.0);
        let S = sc * t_sun(rr, mu2) * vis / (4.0 * PI);
        l2 += T * (S - S * st) / m.ext;
        fms += T * (sc - sc * st) / m.ext;
        T *= st;
      }
      if (tg > 0.0 && d.y < 0.0) {
        let q = normalize(vec3f(0.0, r, 0.0) + d * tg);
        l2 += T * t_sun(RG + 0.01, dot(q, sd)) * sat(dot(q, sd)) * 0.3 / PI;
      }
    }
  }
  l2 /= 64.0;
  fms /= 64.0;
  return vec4f(l2 / (1.0 - fms), 1.0);
}

fn phase_r(c: f32) -> f32 { return 3.0 / (16.0 * PI) * (1.0 + c * c); }
fn phase_m(c: f32) -> f32 {
  let g = 0.80;
  let k = 3.0 / (8.0 * PI) * (1.0 - g * g) / (2.0 + g * g);
  return k * (1.0 + c * c) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
}

fn atmosphere(d: vec3f, sd: vec3f) -> vec3f {
  let r0 = RG + 0.02;
  let tg = hit_sphere(r0, d.y, RG);
  let hits = d.y < 0.0 && tg > 0.0;
  let len = select(hit_sphere(r0, d.y, RT), tg, hits);
  let c = dot(d, sd);
  let pr = phase_r(c);
  let pm = phase_m(c);
  var T = vec3f(1.0);
  var L = vec3f(0.0);
  var pt = 0.0;
  for (var k = 0; k < 32; k++) {
    let t = len * sq((f32(k) + 1.0) / 32.0);
    let ds = t - pt;
    let q = vec3f(0.0, r0, 0.0) + d * (pt + ds * 0.4);
    pt = t;
    let rr = length(q);
    let m = medium(rr - RG);
    let mu = dot(q / rr, sd);
    let st = exp(-m.ext * ds);
    let vis = select(1.0, 0.0, mu < 0.0 && hit_sphere(rr, mu, RG) > 0.0);
    let ms = textureSampleLevel(mlut, samp, vec2f(mu * 0.5 + 0.5, sat((rr - RG) / (RT - RG))), 0.0).rgb;
    let S = (m.ray * pr + m.mie * pm) * t_sun(rr, mu) * vis + (m.ray + m.mie) * ms;
    L += T * (S - S * st) / m.ext;
    T *= st;
  }
  if (hits) { L += T * t_sun(r0, sd.y) * sat(sd.y) * vec3f(0.10, 0.11, 0.09) / PI; }
  return L * SOLAR;
}
@fragment fn fs_skyview(i: FsQuad) -> @location(0) vec4f {
  return vec4f(atmosphere(pano_dir(i.uv), F.sky_sun.xyz), 1.0);
}

fn cfbm(p: vec2f, lod: f32) -> f32 {
  let a = textureSampleLevel(noise_tex, samp_rep, p * 0.018, lod).x;
  let b = textureSampleLevel(noise_tex, samp_rep, p.yx * 0.047 + 0.31, lod).x;
  let c = textureSampleLevel(noise_tex, samp_rep, p * 0.137 + 0.77, lod);
  return a * 0.56 + b * 0.27 + c.x * 0.12 + (1.0 - c.y) * 0.05;
}
fn cloud_density(p: vec2f, cover: f32, lod: f32) -> f32 {
  let w = vec2f(cfbm(p + 11.0, 2.0), cfbm(p - 23.0, 2.0)) - 0.5;
  let n = cfbm(p + w * 6.0, lod);
  return smoothstep(mix(0.66, 0.24, cover), mix(0.86, 0.60, cover), n);
}

@fragment fn fs_pano(i: FsQuad) -> @location(0) vec4f {
  let d = pano_dir(i.uv);
  var c = textureSampleLevel(svlut, samp_rep, i.uv, 0.0).rgb;
  let night = F.env.z;
  // faint airglow and scattered harbour light after dark
  c += mix(vec3f(0.016, 0.022, 0.040), vec3f(0.040, 0.034, 0.034), pow(sat(1.0 - d.y), 6.0)) * 0.55 * night;
  // afterglow: the sky keeps burning where the sun went down
  let up = F.sky_sun.y;
  if (up < 0.05 && up > -0.30) {
    let az = dot(normalize(d.xz + vec2f(1e-5)), normalize(F.sky_sun.xz + vec2f(1e-5)));
    let near = sq(az * 0.5 + 0.5);
    let e = max(d.y, 0.0);
    let k = smoothstep(0.05, -0.03, up) * exp(min(up + 0.03, 0.0) * 15.0);
    c += k * (vec3f(1.00, 0.36, 0.08) * 0.42 * exp(-e * 9.0) * near * near
            + vec3f(0.85, 0.24, 0.30) * 0.17 * exp(-sq((e - 0.15) / 0.17)) * near
            + vec3f(0.44, 0.25, 0.44) * 0.075 * exp(-sq((e - 0.20) / 0.16)) * (1.0 - near)
            + vec3f(0.07, 0.12, 0.30) * 0.085);
  }
  var alpha = 0.0;
  if (d.y > 0.005) {
    let sd = F.sun_dir.xyz;
    let t = 1.0 / (d.y + 0.055);
    let drift = F.wind.xy * F.time.x * 0.012;
    let p = vec2f(d.x, d.z) * t * 7.5 + drift + vec2f(3.0, 8.0);
    let cover = F.sky_sun.w;
    let den = cloud_density(p, cover, 0.0);
    if (den > 0.001) {
      // march a little toward the light for self-shadowing
      let sdir = normalize(sd.xz + vec2f(1e-4)) * mix(1.6, 0.5, sat(sd.y));
      let s1 = cloud_density(p + sdir * 0.8, cover, 1.0);
      let s2 = cloud_density(p + sdir * 2.2, cover, 2.0);
      let shade = exp(-(s1 * 1.1 + s2 * 0.9) * 1.25);
      let k = dot(d, sd);
      let silver = pow(sat(k), 12.0) * 1.8 * (1.0 - den * 0.7) + 0.55;
      let amb = textureSampleLevel(svlut, samp_rep, pano_uv(normalize(vec3f(d.x, 1.2, d.z))), 0.0).rgb;
      let hz = textureSampleLevel(svlut, samp_rep, pano_uv(normalize(vec3f(d.x, 0.08, d.z))), 0.0).rgb;
      let lit = F.sun_col.rgb / PI * silver * mix(0.22, 1.0, shade) * 0.62;
      var cc = lit + (amb * 0.8 + hz * 0.35) * mix(1.0, 0.62, den) + vec3f(0.020, 0.022, 0.030) * night;
      cc *= mix(1.0, 0.42, F.env.y); // rain clouds are thick
      let fade = smoothstep(0.02, 0.22, d.y);
      alpha = den * mix(0.90, 1.0, cover) * fade;
      c = mix(c, cc, alpha);
    }
  }
  // overcast veil
  let veil = F.env.y;
  if (veil > 0.0) {
    let g = lum(textureSampleLevel(svlut, samp_rep, vec2f(i.uv.x, 0.45), 0.0).rgb) * 0.75 + 0.015 * night;
    c = mix(c, vec3f(0.92, 0.98, 1.04) * g * (0.8 + 0.4 * cfbm(d.xz / (max(d.y, 0.0) + 0.3) * 5.0, 1.0)), veil * 0.86);
    alpha = max(alpha, veil);
  }
  return vec4f(max(c, vec3f(0.0)), alpha);
}

// Wrap-aware downsample that widens toward the lobe of each mip.
@fragment fn fs_mip(i: FsQuad) -> @location(0) vec4f {
  let px = 1.0 / vec2f(textureDimensions(psrc, 0));
  var c = vec4f(0.0);
  var w = 0.0;
  for (var y = -2; y <= 2; y++) {
    for (var x = -2; x <= 2; x++) {
      let o = vec2f(f32(x), f32(y));
      let k = exp(-dot(o, o) * 0.32);
      let uv = vec2f(i.uv.x + o.x * px.x, clamp(i.uv.y + o.y * px.y, 0.002, 0.998));
      let s = textureSampleLevel(psrc, samp_rep, uv, 0.0);
      c += vec4f(min(s.rgb, vec3f(60.0)), s.a) * k;
      w += k;
    }
  }
  return c / w;
}
