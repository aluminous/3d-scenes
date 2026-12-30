// The water surface: solver in the cove, swell beyond it, wind waves on both.

@group(2) @binding(0) var t_surf: texture_2d<f32>;        // level, depth, velocity
@group(2) @binding(1) var t_slope: texture_2d<f32>;       // slope, forward throw of breaking crests
@group(2) @binding(2) var t_foam: texture_2d<f32>;        // fresh, old, wetness, churn
@group(2) @binding(3) var t_drift: texture_2d<f32>;       // how far the water has travelled, two generations
@group(2) @binding(4) var t_disp: texture_2d_array<f32>;  // wind waves: x, height, z, squeeze
@group(2) @binding(5) var t_wave: texture_2d_array<f32>;  // slope, squared slope, squeeze
@group(2) @binding(6) var t_scene: texture_2d<f32>;
@group(2) @binding(7) var t_depth: texture_depth_2d;
@group(2) @binding(8) var<storage, read> bodies: array<Body>;

// How much the first generation of foam texture shows just now; the second has the rest.
fn turn() -> f32 { return 1.0 - abs(generations(F.cam.w).x * 2.0 - 1.0); }
// What a blend of two unlike patterns with these weights has to be scaled by to stay as rough as either.
fn evened(k: f32) -> f32 { return inverseSqrt(k * k + (1.0 - k) * (1.0 - k)); }
fn inside(p: vec2f) -> f32 {
  let q = abs(sim_uv(p) - 0.5) * 2.0;
  return smoothstep(0.995, 0.955, max(q.x, q.y));
}

// How strongly each patch of wind waves shows: calmer in the shallows and behind the headlands.
fn weights(p: vec2f, depth: f32, ins: f32) -> vec3f {
  let open = smoothstep(30.0, 120.0, length(p - vec2f(0.0, 10.0)));
  return vec3f(smoothstep(0.03, 0.8, depth) * mix(0.62, 1.0, open),
               smoothstep(0.4, 3.2, depth) * mix(0.42, 1.0, open),
               (1.0 - ins) * smoothstep(100.0, 260.0, length(p)));
}

// B-spline filtered lookup: smooth to the second derivative, so highlights do not show the grid.
fn cubic(t: texture_2d<f32>, uv: vec2f) -> vec4f {
  let n = vec2f(textureDimensions(t));
  let x = uv * n - 0.5; let i = floor(x); let f = x - i;
  let f2 = f * f; let f3 = f2 * f;
  let w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0; let w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  let w3 = f3 / 6.0; let w2 = 1.0 - w0 - w1 - w3;
  let a = w0 + w1; let b = w2 + w3;
  let p0 = (i - 0.5 + w1 / a) / n; let p1 = (i + 1.5 + w3 / b) / n;
  return (textureSampleLevel(t, s_clamp, p0, 0.0) * a.x + textureSampleLevel(t, s_clamp, vec2f(p1.x, p0.y), 0.0) * b.x) * a.y
       + (textureSampleLevel(t, s_clamp, vec2f(p0.x, p1.y), 0.0) * a.x + textureSampleLevel(t, s_clamp, p1, 0.0) * b.x) * b.y;
}

// White water heaves and tumbles: lumps a metre or so across, riding with the flow.
fn heave(p: vec2f, dr: vec4f, wa: f32) -> f32 {
  let a = textureSampleLevel(t_noise, s_rep, (p - dr.xy) / 6.1 + F.cam.w * 51.0 / LAP, 0.5); let b = textureSampleLevel(t_noise, s_rep, (p - dr.zw) / 6.1 - F.cam.w * 51.0 / LAP, 0.5);
  return mix(b.g, a.g, wa) - 0.45 + 0.6 * (mix(b.b, a.b, wa) - 0.5);
}

struct WOut {
  @builtin(position) clip: vec4f,
  @location(0) wpos: vec3f, @location(1) q: vec2f, @location(2) crest: vec2f, // height, still depth
};

@vertex fn vs(@location(0) g: vec3f) -> WOut { // angle -0.5..0.5, radius, spacing
  // turn the fan towards the view and open it just wide enough
  let f = normalize(F.fwd.xz + vec2f(0.0, 1e-5));
  let cp = length(F.fwd.xz); let sp = abs(F.fwd.y);
  let den = cp - F.up.w * sp;
  // and a little more, since breaking crests lean over by up to a metre
  let half = select(PI, min(atan2(F.right.w, den) + 0.09 + 0.9 / max(g.y, 0.3), PI), den > 0.12);
  let a = g.x * 2.0 * half;
  let d = vec2f(f.x * cos(a) - f.y * sin(a), f.x * sin(a) + f.y * cos(a));
  let q = F.cam.xz + d * g.y;
  let ins = inside(q);
  var depth = F.sea.x; var h = 0.0; var throw_ = vec2f(0.0);
  if (ins < 1.0) { h = swell_at(q, F.cam.w).h * smoothstep(5000.0, 1500.0, g.y); }
  if (ins > 0.0) {
    let s = cubic(t_surf, sim_uv(q));
    h = mix(h, s.x, ins); depth = mix(depth, s.y, ins);
    throw_ = textureSampleLevel(t_slope, s_clamp, sim_uv(q), 0.0).zw * ins;
  }
  let w = weights(q, depth, ins);
  if (ins > 0.0) {
    let churn = textureSampleLevel(t_foam, s_clamp, sim_uv(q), 0.0).w;
    if (churn > 0.0) {
      let dr = textureSampleLevel(t_drift, s_clamp, sim_uv(q), 0.0);
      h += heave(q, dr, turn()) * churn * ins * min(depth, 0.9) * 0.46;
    }
  }
  var o = vec3f(0.0);
  for (var c = 0; c < 3; c++) {
    let lod = log2(max(g.z * f32(textureDimensions(t_disp).x) / tile(c), 1.0));
    if (lod < 8.0) { o += textureSampleLevel(t_disp, s_rep, q / tile(c), c, lod).xyz * w[c]; }
  }
  var p = vec3f(q.x, h, q.y) + o;
  // a breaking crest runs ahead of its base
  let over = throw_ * 0.85 * smoothstep(0.05, 0.7, h);
  p.x += over.x; p.z += over.y;
  p.y -= g.y * g.y / (2.0 * 6360000.0);
  var out: WOut;
  out.clip = F.vp * vec4f(p, 1.0);
  out.wpos = p; out.q = q; out.crest = vec2f(h + o.y, depth);
  return out;
}

struct Hit { c: vec3f, k: f32 };

// Reflections of the shore from the picture itself.
fn mirror(p: vec3f, r: vec3f, rnd: f32) -> Hit {
  let clip0 = F.vp * vec4f(p, 1.0); let clip1 = F.vp * vec4f(p + r * 60.0, 1.0);
  if (clip1.w <= 0.05) { return Hit(vec3f(0.0), 0.0); }
  // walk evenly in screen space; 1/w is linear along the way
  let a = vec3f(ndc_uv(clip0.xy / clip0.w), 1.0 / clip0.w); let b = vec3f(ndc_uv(clip1.xy / clip1.w), 1.0 / clip1.w);
  var d = b - a;
  let far = max(abs(d.x), abs(d.y));
  d *= min(1.0, 1.1 / max(far, 1e-4));
  var last = 0.0; var z_last = clip0.w;
  for (var i = 0.0; i < 18.0; i += 1.0) {
    let t = sq((i + rnd + 0.3) / 18.0);
    let q = a + d * t;
    if (any(q.xy < vec2f(0.0)) || any(q.xy > vec2f(1.0)) || q.z <= 0.0) { break; }
    let z = lin_z(textureLoad(t_depth, vec2i(q.xy * F.res.xy), 0)); let zr = 1.0 / q.z;
    // the ray went behind something it was in front of a step ago
    if (zr > z && z > z_last - 0.4 - z_last * 0.04) {
      var lo = last; var hi = t;
      for (var k = 0; k < 4; k++) {
        let m = 0.5 * (lo + hi); let qm = a + d * m;
        if (1.0 / qm.z > lin_z(textureLoad(t_depth, vec2i(qm.xy * F.res.xy), 0))) { hi = m; } else { lo = m; }
      }
      let end = a + d * hi; let qh = end.xy;
      // the picture shows what stands behind a wave, but the wave is in the way of its reflection
      let run = (1.0 / end.z - clip0.w) / (clip1.w - clip0.w) * 60.0;
      if (run > 0.0 && run < 60.0) {
        for (var k = 1.0; k < 5.5; k += 1.0) {
          let s = p + r * (run * (k - 0.5 * rnd) / 5.2);
          if (inside(s.xz) > 0.5 && textureSampleLevel(t_surf, s_clamp, sim_uv(s.xz), 0.0).x > s.y + 0.04) { return Hit(vec3f(0.0), 0.0); }
        }
      }
      let e = min(min(qh.x, 1.0 - qh.x), min(qh.y, 1.0 - qh.y));
      return Hit(min(textureSampleLevel(t_scene, s_clamp, qh, 0.0).rgb, vec3f(30.0)), smoothstep(0.0, 0.06, e));
    }
    last = t; z_last = zr;
  }
  return Hit(vec3f(0.0), 0.0);
}

// Foam is a net of bubble walls. x: how close a point is to a wall, y: where foam gathers, z: relief towards the sun
fn froth(p: vec2f, l: vec2f, dx: vec2f, dy: vec2f) -> vec3f {
  let big = textureSampleGrad(t_noise, s_rep, p / 5.3, dx / 5.3, dy / 5.3);
  let q = p + (big.rb - 0.5) * 0.6;
  let mid = textureSampleGrad(t_noise, s_rep, q / 2.9, dx / 2.9, dy / 2.9);
  let fine = textureSampleGrad(t_noise, s_rep, q / 0.83 + 0.3, dx / 0.83, dy / 0.83);
  let m2 = textureSampleGrad(t_noise, s_rep, (q + l * 0.09) / 2.9, dx / 2.9, dy / 2.9);
  let f2 = textureSampleGrad(t_noise, s_rep, (q + l * 0.030) / 0.83 + 0.3, dx / 0.83, dy / 0.83);
  let bumpy = (mid.a - m2.a) * 0.55 + (mid.b - m2.b) * 1.3 + (fine.a - f2.a) * 0.45 + (fine.b - f2.b) * 0.7;
  return vec3f(max(mid.a, fine.a * 0.80 + 0.04), (big.r - 0.5) * 1.5 + (mid.b - 0.5) * 0.7, bumpy);
}

struct Out { @location(0) c: vec4f, @location(1) vel: vec2f };

// Inside the planking of the dinghy, the first body. Its lines are drawn in `props.rs`.
fn aboard(p: vec3f) -> bool {
  let b = bodies[0]; let d = p - b.pos.xyz;
  if (dot(d, d) > 4.5) { return false; }
  let q = quat_rot(vec4f(-b.rot.xyz, b.rot.w), d) + vec3f(0.0, 0.10, 0.0);
  let t = q.z / 3.3 + 0.47;
  if (t < 0.0 || t > 1.0) { return false; }
  let beam = (0.50 + 0.14 * sin(PI * min(t * 1.15, 1.0))) * pow(max(1.0 - pow(max(t - 0.42, 0.0) / 0.58, 2.5), 0.0), 0.72) + 0.012;
  let sheer = 0.36 + 0.54 * pow(max(t - 0.35, 0.0), 1.8) + 0.04 * max(0.35 - t, 0.0);
  let keel = -0.16 + 0.50 * pow(smoothstep(0.70, 1.02, t), 1.6) + 0.05 * smoothstep(0.2, 0.0, t);
  let k = (q.y - keel) / (sheer - keel);
  if (k <= 0.0 || k > 1.0) { return false; }
  let c = 1.0 - pow(k, 1.0 / 0.86);
  return abs(q.x) < beam * pow(max(1.0 - c * c, 0.0), 0.39) - 0.004;
}

@fragment fn fs(i: WOut) -> Out {
  let dry = aboard(i.wpos);
  let px = vec2i(i.clip.xy); let uv = i.clip.xy * F.res.zw;
  let ray = F.cam.xyz - i.wpos; let dist = length(ray); let v = ray / dist;
  let q = i.q; let ins = inside(q); let suv = sim_uv(q);
  let zw = lin_z(i.clip.z);
  let raw = textureLoad(t_depth, px, 0);
  let here = select(200.0, (lin_z(raw) - zw) * dist / zw, raw > 0.0); // water in front of what lies behind this pixel
  let depth = i.crest.y;

  // --- shape ---
  var slope = vec2f(0.0); var foam = vec4f(0.0); var drift = vec4f(0.0); var flow = vec2f(0.0);
  let wa = turn(); let even = evened(wa);
  if (ins > 0.0) {
    slope = cubic(t_slope, suv).xy * ins;
    drift = cubic(t_drift, suv);
    // fronts are ragged, finer than the solver's cells
    let ra = textureSampleLevel(t_noise, s_rep, (q - drift.xy) / 3.7, 0.0).rb; let rb = textureSampleLevel(t_noise, s_rep, (q - drift.zw) / 3.7 + 0.4, 0.0).rb;
    foam = cubic(t_foam, suv + (mix(rb, ra, wa) - 0.5) * (even * 1.27 * F.sim.w)) * ins;
    flow = textureSampleLevel(t_surf, s_clamp, suv, 0.0).zw;
  }
  if (ins < 1.0) { slope += swell_at(q, F.cam.w).slope * (1.0 - ins) * smoothstep(5000.0, 1500.0, dist); }
  let w = weights(q, depth, ins);
  let dx = dpdx(q); let dy = dpdy(q);
  var spread = 0.00012; var pinch = 0.0;
  for (var c = 0; c < 3; c++) {
    let s = textureSampleGrad(t_wave, s_aniso, q / tile(c), c, dx / tile(c), dy / tile(c));
    slope += s.xy * w[c] * (1.0 + 0.6 * sat(s.w));
    spread += max(s.z - dot(s.xy, s.xy), 0.0) * w[c] * w[c];
    pinch += s.w * w[c];
  }
  // fine ripples ride on the swash
  if (depth < 1.0 && dist < 40.0) {
    let ra = textureSampleGrad(t_wave, s_aniso, (q - drift.xy) / 3.1, 0, dx / 3.1, dy / 3.1).xy;
    let rb = textureSampleGrad(t_wave, s_aniso, (q - drift.zw) / 3.1 + 0.5, 0, dx / 3.1, dy / 3.1).xy;
    slope += mix(rb, ra, wa) * (even * 0.30 * smoothstep(0.004, 0.05, depth) * smoothstep(1.0, 0.2, depth) * smoothstep(40.0, 10.0, dist));
  }
  var n = normalize(vec3f(-slope.x, 1.0, -slope.y));
  let raise = max(0.03 - dot(n, v), 0.0);
  n = normalize(n + v * raise);
  let nv = clamp(dot(n, v), 0.02, 1.0);
  let sig = sqrt(spread);

  // --- light ---
  let l = F.key.xyz; let rnd = grain(i.clip.xy);
  let shade = sun_shadow(i.wpos + vec3f(0.0, 0.03, 0.0), vec3f(0.0, 1.0, 0.0), rnd, 7.0, 0.0).x * cloud_shade(i.wpos);
  let sun = F.key_col.rgb * shade;
  let up = ambient(vec3f(0.0, 1.0, 0.0));

  // --- below the surface ---
  let t = refract(-v, n, 1.0 / 1.33);
  // how far down the floor is: what the picture shows below this pixel, but never more than the water is deep here
  let fall = min(here * abs(v.y), mix(1e3, depth + 0.02, step(0.5, ins)));
  let along = clamp(fall / max(-t.y, 0.15), 0.0, 5.0);
  let bent = F.vp * vec4f(i.wpos + t * along, 1.0);
  var uv2 = ndc_uv(bent.xy / max(bent.w, 1e-3));
  // shorten the bend where it would leave the picture
  let off = (uv2 - uv) * sat(here * 6.0);
  let room = select(uv, 1.0 - uv, off > vec2f(0.0)) * 0.28;
  uv2 = uv + off * min(1.0, min(room.x / max(abs(off.x), 1e-5), room.y / max(abs(off.y), 1e-5)));
  // what stands up in front of the water must not be bent into it: bend less where it is in the way
  var see = uv2; var d2 = textureLoad(t_depth, vec2i(see * F.res.xy), 0); var seen = F.cam.xyz + view_ray(see) * lin_z(d2);
  for (var k = 0; k < 3 && d2 > i.clip.z && seen.y > i.wpos.y; k++) {
    see = select(mix(uv, see, 0.5), uv, k == 2);
    d2 = textureLoad(t_depth, vec2i(see * F.res.xy), 0); seen = F.cam.xyz + view_ray(see) * lin_z(d2);
  }
  if (any(see != uv2)) { // take the floor to be level over that last bit
    let aim = view_ray(uv2); seen = F.cam.xyz + aim * ((seen.y - F.cam.y) / min(aim.y, -1e-4));
  }
  // the way through the water to what is seen there
  let thick = select(200.0, min(distance(seen, i.wpos), 200.0), d2 > 0.0);
  let behind = textureSampleLevel(t_scene, s_clamp, see, 0.0).rgb;
  // further out the floor falls away for good, whatever the solver's flat floor says
  let deeper = smoothstep(90.0, 420.0, length(q));
  let path = mix(thick, 200.0, deeper);
  let k = WATER_K;
  let through = exp(-k * path);
  let cs = dot(t, l);
  let phase = 0.55 + 0.75 * pow(sat(0.5 + 0.5 * cs), 4.0);
  let kd = k * 1.15 + vec3f(0.012);
  let glow = (sun * 0.92 * phase * max(l.y, 0.08) + up * PI * 0.55) / (4.0 * PI);
  var body = WATER_SCATTER / (k + kd) * glow * 3.4 * (1.0 - exp(-(k + kd) * path));
  // aerated water behind a break is milky and bright
  let milk = sat(foam.x * 0.55 + foam.w * 0.75);
  let cloudy = 1.0 - exp(-milk * min(path, 3.0) * 2.4);
  let pale = vec3f(0.42, 0.72, 0.70) * (sun * max(l.y, 0.1) * 0.75 + up * PI) / PI * 0.62;
  var below = behind * through + body;
  below = mix(below, pale, cloudy * 0.75);
  // sun coming through the thin top of a wave
  let toward = pow(sat(dot(-v, normalize(vec3f(l.x, 0.12, l.z)))), 2.5);
  let face = sat(dot(slope, normalize(v.xz + vec2f(1e-5))) * -1.0 + 0.10);
  let lift = smoothstep(0.10, 0.75, i.crest.x) + 0.6 * smoothstep(0.2, 0.9, pinch);
  below += vec3f(0.045, 0.40, 0.33) * sun * (lift * (0.10 + toward * 1.2) * (0.25 + face) * 0.16);

  // --- mirrored light ---
  let edge = smoothstep(0.0, 0.03, here) * smoothstep(0.002, 0.012 + dist * 0.0005, depth);
  let fr = 0.02 + 0.98 * pow(1.0 - nv, 5.0 * exp(-2.69 * sig)) / (1.0 + 22.7 * pow(sig, 1.5));
  var r = reflect(-v, n);
  r.y = abs(r.y) + 0.01; r = normalize(r);
  let rough = pow(2.0 * spread, 0.25);
  var sky = env_at(normalize(r + vec3f(0.0, sig * 0.9, 0.0)), min(rough * 0.8, 0.8));
  if (dist < 160.0 && rough < 0.55) {
    let m = mirror(i.wpos + n * 0.02, r, rnd);
    sky = mix(sky, m.c, m.k * smoothstep(160.0, 90.0, dist) * smoothstep(0.55, 0.25, rough));
  }
  let spark = ggx(n, v, l, max(rough, 0.055), 0.02) * sun;
  var c = mix(below, sky, fr * edge) + min(spark, vec3f(60.0)) * edge;

  // --- foam ---
  let cap = smoothstep(0.62, 1.05, pinch) * smoothstep(3.0, 7.5, F.wind.z) * 0.8; // whitecaps
  let amount = vec2f(max(foam.x, cap), foam.y);
  var ride = 0.0;
  if (amount.x + amount.y > 0.01) {
    let ls = normalize(l.xz + vec2f(1e-4));
    // count height as distance, or the pattern smears down steep fronts
    let qf = q - vec2f(0.0, i.wpos.y * 1.3);
    // a thin sheet running up the sand carries a loose lace, deep churned water a thick cap
    let a = sat(max(amount.x * mix(0.52, 1.0, smoothstep(0.05, 0.35, depth)), amount.y * 0.58) + 0.12 * min(amount.x, amount.y));
    let far = smoothstep(8.0, 60.0, dist);
    // two generations of the pattern take turns; blend the nets, not the finished foam, so it stays crisp
    let fa = froth(qf - drift.xy, ls, dx, dy); let fb = froth(qf - drift.zw + 7.3, ls, dx, dy);
    let mid = vec3f(0.5, 0.0, 0.0);
    let f = mid + mix(fb - mid, fa - mid, wa) * even;
    // walls thin out and part as the foam ages, and close up where it is fresh
    let have = sat(a * (1.0 + f.y * (1.0 - a) * 1.6)); let t0 = 1.03 - 1.06 * pow(have, 0.85);
    let fm = vec2f(smoothstep(t0, t0 + mix(0.20, 0.42, far), f.x) * smoothstep(0.04, 0.18, have), clamp(f.z + (f.x - 0.5) * 0.45, -0.55, 0.45));
    let cover = sat(fm.x) * smoothstep(0.0, 0.012, here) * smoothstep(0.001, 0.006, depth);
    var g = vec2f(0.0);
    let boil = foam.w * min(depth, 0.9);
    if (boil > 0.03 && dist < 90.0) {
      let h0 = heave(q, drift, wa);
      g = vec2f(heave(q + vec2f(0.16, 0.0), drift, wa) - h0, heave(q + vec2f(0.0, 0.16), drift, wa) - h0) * (boil * 0.46 / 0.16);
    }
    let fnn = normalize(n + vec3f(-g.x * 1.6, 0.25, -g.y * 1.6));
    // froth scatters light right through itself, so its shadows are soft and blue-green
    let nl = sat(dot(fnn, l) * 0.80 + 0.20) * (1.0 + fm.y * 1.25);
    let white = mix(vec3f(0.62, 0.76, 0.78), vec3f(0.84, 0.86, 0.86), smoothstep(0.15, 0.85, fm.x));
    let lit = white * (sun * nl / PI + ambient(fnn) * (0.95 + fm.y * 0.55)) + white * fire_at(i.wpos, fnn);
    // at night plankton lights the breakers
    let stir = sq(sat(foam.w)); let knot = sat(fm.x * fm.x * 0.8 + fm.y * 1.3);
    let blue = mix(vec3f(0.012, 0.16, 0.40), vec3f(0.06, 0.50, 0.62), knot) * (F.key_col.w * stir * (0.12 + knot) * 0.017);
    c = mix(c, lit + blue, cover * 0.94);
    ride = smoothstep(0.1, 0.5, cover) * ins;
    c += blue * milk * 0.6;
  }
  if (dry) { discard; }
  // foam moves with the water, so the temporal filter has to look for it upstream
  let old = F.vp_prev * vec4f(i.wpos - vec3f(flow.x, 0.0, flow.y) * (F.misc.y * ride), 1.0);
  c = aerial(c, uv, dist);
  // the last millimetres melt into the sand
  c = mix(textureLoad(t_scene, px, 0).rgb, c, smoothstep(0.0, 0.006, here) * smoothstep(0.0, 0.004, depth));
  return Out(vec4f(c, 1.0), velocity_of(i.clip.xy, old.xyw));
}
