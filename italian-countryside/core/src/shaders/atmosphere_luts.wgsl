@group(1) @binding(0) var t_trans: texture_2d<f32>;
@group(1) @binding(1) var t_ms: texture_2d<f32>;
@group(1) @binding(2) var out: texture_storage_2d<rgba16float, write>;
@group(2) @binding(0) var out_vol: texture_storage_3d<rgba16float, write>;

fn trans(r: f32, mu: f32) -> vec3f { return textureSampleLevel(t_trans, s_clamp, trans_uv(r, mu), 0.0).rgb; }
fn multi(r: f32, mu: f32) -> vec3f {
  return textureSampleLevel(t_ms, s_clamp, vec2f(mu * 0.5 + 0.5, sat((r - RG) / (RT - RG))), 0.0).rgb;
}

@compute @workgroup_size(8, 8, 1)
fn cs_trans(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out));
  let uv = vec2f(id.xy) / (n - 1.0);
  let hh = sqrt(RT * RT - RG * RG);
  let rho = hh * uv.y;
  let r = sqrt(rho * rho + RG * RG);
  let lo = RT - r; let hi = rho + hh;
  let d = lo + uv.x * (hi - lo);
  let mu = select(clamp((hh * hh - rho * rho - d * d) / (2.0 * r * d), -1.0, 1.0), 1.0, d < 1e-4);
  var od = vec3f(0.0);
  let steps = 56.0;
  for (var i = 0.5; i < steps; i += 1.0) {
    let t = d * sq(i / steps);
    od += medium(sqrt(r * r + t * t + 2.0 * r * mu * t) - RG).ext * (d * 2.0 * i / (steps * steps));
  }
  textureStore(out, id.xy, vec4f(exp(-od), 1.0));
}

@compute @workgroup_size(8, 8, 1)
fn cs_ms(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out));
  let uv = (vec2f(id.xy) + 0.5) / n;
  let mu_s = uv.x * 2.0 - 1.0;
  let r = RG + 0.01 + uv.y * (RT - RG - 0.02);
  let sun = vec3f(sqrt(max(0.0, 1.0 - mu_s * mu_s)), mu_s, 0.0);
  var lsum = vec3f(0.0); var fsum = vec3f(0.0);
  let dirs = 64;
  for (var k = 0; k < dirs; k++) {
    let z = 1.0 - (f32(k) + 0.5) * 2.0 / f32(dirs);
    let a = f32(k) * 2.39996323;
    let q = sqrt(1.0 - z * z);
    let d = vec3f(q * cos(a), z, q * sin(a));
    let b = r * d.y; let c = r * r - RG * RG;
    let disc = b * b - c;
    let hit = disc > 0.0 && b < 0.0;
    let len = select(exit_top(r, d.y), -b - sqrt(max(disc, 0.0)), hit);
    var tr = vec3f(1.0); var l = vec3f(0.0); var f = vec3f(0.0);
    let steps = 20.0;
    for (var i = 0.5; i < steps; i += 1.0) {
      let dt = len * 2.0 * i / (steps * steps);
      let p = vec3f(0.0, r, 0.0) + d * (len * sq(i / steps));
      let pr = length(p);
      let m = medium(pr - RG);
      let sc = m.ray + m.mie;
      let up = p / pr;
      let s_tr = trans(pr, dot(up, sun)) * clears_ground(pr, dot(up, sun));
      let st = exp(-m.ext * dt);
      let integ = (1.0 - st) / m.ext;
      l += tr * sc * s_tr * (1.0 / (4.0 * PI)) * integ;
      f += tr * sc * integ;
      tr *= st;
    }
    if (hit) {
      let g = normalize(vec3f(0.0, r, 0.0) + d * len);
      l += tr * trans(RG, dot(g, sun)) * max(dot(g, sun), 0.0) * (0.12 / PI);
    }
    lsum += l; fsum += f;
  }
  let l2 = lsum / f32(dirs); let fm = fsum / f32(dirs);
  textureStore(out, id.xy, vec4f(l2 / (1.0 - fm), 1.0));
}

// A ray from near the ground, and what the sun sends along it.
struct Ray { d: vec3f, r0: f32, sun: vec2f };
fn ray_up(d: vec3f, h0: f32) -> Ray {
  let c = dot(d, F.sun.xyz);
  return Ray(d, RG + h0, vec2f(rayleigh(c), mie(c, MIE_G)));
}

// Light gathered so far, and how much of what lies behind gets through.
struct Scatter { l: vec3f, t: vec3f };

// Carry on along a ray from t0 to t1.
fn walk(s: Scatter, q: Ray, t0: f32, t1: f32) -> Scatter {
  let dt = t1 - t0; let tm = t0 + dt * 0.5;
  let pr = sqrt(q.r0 * q.r0 + tm * tm + 2.0 * q.r0 * q.d.y * tm);
  let m = medium(pr - RG);
  let up = (vec3f(0.0, q.r0, 0.0) + q.d * tm) / pr;
  let mu = dot(up, F.sun.xyz);
  let ts = trans(pr, mu) * clears_ground(pr, mu);
  let sc = m.ray + m.mie;
  let src = F.sun_col.w * (ts * (m.ray * q.sun.x + m.mie * q.sun.y) + multi(pr, mu) * sc);
  let st = exp(-m.ext * dt);
  return Scatter(s.l + s.t * src * (1.0 - st) / m.ext, s.t * st);
}

@compute @workgroup_size(8, 8, 1)
fn cs_sky(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out));
  let az = (f32(id.x) + 0.5) / n.x * TAU;
  let v = f32(id.y) / (n.y - 1.0);
  let e = v * v * PI * 0.5;
  let q = ray_up(vec3f(sin(az) * cos(e), sin(e), -cos(az) * cos(e)), 0.05);
  let len = exit_top(q.r0, q.d.y); let steps = 40.0;
  var s = Scatter(vec3f(0.0), vec3f(1.0));
  for (var i = 0.0; i < steps; i += 1.0) { s = walk(s, q, len * sq(i / steps), len * sq((i + 1.0) / steps)); }
  textureStore(out, id.xy, vec4f(s.l, 1.0));
}

// Haze in front of the camera, a column of the volume at a time. Slice k holds what lies nearer than
// ((k + 1) / 32)^2 of AIR_FAR.
@compute @workgroup_size(8, 8, 1)
fn cs_air(@builtin(global_invocation_id) id: vec3u) {
  let n = vec3f(textureDimensions(out_vol));
  let d = normalize(ray_to(uv_ndc((vec2f(id.xy) + 0.5) / n.xy)));
  // keep rays that dip below the horizon in the lowest air instead of inside the planet
  let q = ray_up(normalize(vec3f(d.x, max(d.y, -0.002), d.z)), 0.01);
  var s = Scatter(vec3f(0.0), vec3f(1.0));
  for (var k = 0.0; k < n.z; k += 1.0) {
    s = walk(s, q, AIR_FAR * sq(k / n.z), AIR_FAR * sq((k + 1.0) / n.z));
    textureStore(out_vol, vec3u(id.xy, u32(k)), vec4f(s.l, lum(s.t)));
  }
}
