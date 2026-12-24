// Deferred lighting: sun with soft shadows, traced irradiance, leaf
// translucency, screen-space reflections, festoon lamps, fog and sky.
@group(1) @binding(0) var g0_t: texture_2d<f32>;
@group(1) @binding(1) var g1_t: texture_2d<f32>;
@group(1) @binding(2) var g2_t: texture_2d<f32>;
@group(1) @binding(3) var depth_t: texture_depth_2d;
@group(1) @binding(4) var shadow_t: texture_depth_2d_array;
@group(1) @binding(5) var gi0: texture_3d<f32>;
@group(1) @binding(6) var gi1: texture_3d<f32>;
@group(1) @binding(7) var gi2: texture_3d<f32>;
@group(1) @binding(8) var ao_t: texture_2d<f32>;
@group(1) @binding(9) var pano: texture_2d<f32>;
@group(1) @binding(10) var fog_t: texture_3d<f32>;
@group(1) @binding(11) var hist_t: texture_2d<f32>;
@group(1) @binding(12) var<uniform> lamps: Lamps;

//#include shadow_lib
//#include gi_lib

fn ggx(n: vec3f, v: vec3f, l: vec3f, rough: f32, f0: vec3f) -> vec3f {
  let h = normalize(v + l);
  let ndh = sat(dot(n, h));
  let ndv = max(dot(n, v), 1e-3);
  let ndl = sat(dot(n, l));
  let a = max(rough * rough, 0.004);
  let a2 = a * a;
  let d = a2 / max(PI * sq(ndh * ndh * (a2 - 1.0) + 1.0), 1e-6);
  let k = a * 0.5;
  let vis = 0.25 / ((ndv * (1.0 - k) + k) * (ndl * (1.0 - k) + k));
  let f = f0 + (1.0 - f0) * pow(1.0 - sat(dot(v, h)), 5.0);
  return min(f * d * vis * ndl, vec3f(24.0));
}
// Karis' analytic split-sum fit.
fn env_brdf(f0: vec3f, rough: f32, ndv: f32) -> vec3f {
  let r = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
  let a = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
  let ab = vec2f(-1.04, 1.04) * a + r.zw;
  return f0 * ab.x + ab.y;
}

fn ao_at(uv: vec2f, z: f32) -> f32 {
  // depth-aware upsample of the half-resolution AO
  let hs = vec2f(textureDimensions(ao_t));
  let q = uv * hs - 0.5;
  let b = floor(q);
  let f = q - b;
  var s = 0.0;
  var ws = 1e-4;
  for (var j = 0; j < 2; j++) {
    for (var i = 0; i < 2; i++) {
      let t = textureLoad(ao_t, clamp(vec2i(b) + vec2i(i, j), vec2i(0), vec2i(hs) - 1), 0).xy;
      let bw = select(1.0 - f.x, f.x, i == 1) * select(1.0 - f.y, f.y, j == 1);
      let w = (bw + 0.02) / (0.02 + abs(ao_far(t.y) - z) / z);
      s += t.x * w;
      ws += w;
    }
  }
  return s / ws;
}

fn trace_screen(p: vec3f, r: vec3f, noise: f32) -> vec4f {
  // steps grow so that any step count reaches the far side of the yard
  let grow = pow(150.0, 1.0 / f32(SSR_STEPS));
  var t = 0.05 + 0.07 * noise;
  var pt = 0.0;
  let c0 = F.view_proj * vec4f(p, 1.0);
  let cr = F.view_proj * vec4f(r, 0.0);
  t *= 1.0 + c0.w * 0.12;
  for (var i = 0; i < SSR_STEPS; i++) {
    let c = c0 + cr * t;
    if (c.w <= F.cam.w) { break; }
    let uv = to_uv(c);
    if (any(uv <= vec2f(0.0)) || any(uv >= vec2f(1.0))) { break; }
    let d = lin_depth(textureLoad(depth_t, vec2i(uv * F.size.xy), 0));
    let dz = c.w - d;
    if (dz > 0.0 && dz < 0.16 + (t - pt) * 1.1) {
      var a = pt;
      var b = t;
      for (var k = 0; k < 5; k++) {
        let m = (a + b) * 0.5;
        let cm = c0 + cr * m;
        let dm = lin_depth(textureLoad(depth_t, vec2i(to_uv(cm) * F.size.xy), 0));
        if (cm.w > dm) { b = m; } else { a = m; }
      }
      let hp = p + r * b;
      let pc = F.prev_view_proj * vec4f(hp, 1.0);
      let pu = to_uv(pc);
      let e = min(pu, 1.0 - pu);
      let fade = smoothstep(0.0, 0.07, e.x) * smoothstep(0.0, 0.07, e.y) * step(0.0, pc.w) * F.misc.z;
      return vec4f(min(textureSampleLevel(hist_t, samp, pu, 0.0).rgb, vec3f(60.0)), fade);
    }
    pt = t;
    t = t * grow + 0.01;
  }
  return vec4f(0.0);
}

fn stars(d: vec3f) -> f32 {
  let q = d * 210.0;
  let c = floor(q);
  let h = hash21(c.xy + c.z * 37.0);
  if (h < 0.9955) { return 0.0; }
  let r = length(fract(q) - 0.5);
  return (1.0 - smoothstep(0.0, 0.45, r)) * (0.3 + 0.7 * hash21(c.yz)) * (0.8 + 0.2 * sin(F.time.x * 3.0 + h * 900.0));
}

fn sky(d: vec3f) -> vec3f {
  let s = textureSampleLevel(pano, samp_sky, pano_uv(d), 0.0);
  var c = s.rgb;
  // the key light stays a little above the horizon, the disc itself goes down
  let k = dot(d, select(F.sun_dir.xyz, F.sky_sun.xyz, F.sun_dir.w < 0.25));
  let clear = 1.0 - s.a;
  if (F.sun_dir.w > 0.75) { // moon
    let m = smoothstep(0.99988, 0.99993, k);
    c += vec3f(1.6, 1.75, 2.0) * 0.16 * m * clear * F.env.z;
  } else if (F.sun_dir.w < 0.25) {
    let m = smoothstep(0.999955, 0.99998, k);
    c += F.sun_col.rgb * 60.0 * m * clear;
  }
  if (F.env.z > 0.0) { c += stars(d) * clear * F.env.z * vec3f(0.10, 0.11, 0.13) * smoothstep(0.02, 0.25, d.y); }
  return c;
}

fn fog_apply(c: vec3f, uv: vec2f, z: f32, ray: vec3f) -> vec3f {
  var col = c;
  let far = FOG_FAR;
  if (z > far) {
    // beyond the froxel volume: exponential haze into the horizon colour
    let len = length(ray);
    let d2 = (z - far) * len;
    let dir = ray / len;
    let hz = textureSampleLevel(pano, samp_sky, pano_uv(normalize(vec3f(dir.x, max(dir.y, 0.0) * 0.90 + 0.025, dir.z))), 4.2).rgb * (1.0 - 0.13 * smoothstep(0.02, 0.10, dir.y));
    let t = exp(-d2 * 0.00235 * (1.0 + 2.2 * F.env.y));
    col = mix(hz, col, t);
  }
  // a slice holds the haze up to its far side, half a slice beyond its centre
  let w = fog_slice(z) - 0.5 / f32(textureDimensions(fog_t).z);
  let f = textureSampleLevel(fog_t, samp, vec3f(uv, w), 0.0);
  return col * f.a + f.rgb;
}

@fragment fn fs_main(i: FsQuad) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let uv = i.pos.xy * F.size.zw;
  let ray = view_ray(uv);
  let d = textureLoad(depth_t, px, 0);
  if (d <= 0.0) {
    let c = sky(normalize(ray));
    return vec4f(fog_apply(c, uv, FOG_FAR, ray), 1.0);
  }
  let g0 = textureLoad(g0_t, px, 0);
  let g1 = textureLoad(g1_t, px, 0);
  let g2 = textureLoad(g2_t, px, 0);
  let z = lin_depth(d);
  let p = F.cam.xyz + ray * z;
  let v = -normalize(ray);
  let n = oct_dec(g1.xy);
  let alb = g0.rgb * g0.rgb;
  let rough = g1.z;
  let cls = round(g1.w * 3.0);
  let leaf = cls == M_LEAF;
  let water = cls == M_WATER;
  let metal = select(0.0, g2.x, cls == M_METAL);
  let trans = select(0.0, g2.x, leaf);
  let noise = ign(i.pos.xy);

  let ssao = ao_at(uv, z);
  let ao = g0.a * ssao;
  let l = F.sun_dir.xyz;
  let ndl = dot(n, l);
  let ndv = max(dot(n, v), 1e-3);
  var f0 = mix(vec3f(0.04), alb, metal);
  if (water) { f0 = vec3f(0.021); }
  let diff = alb * (1.0 - metal);

  // --- key light
  let q = p + n * 0.35 + v * 0.12;
  // vines on the outside of a wall stay outside, and so does the wall next door
  let inside = box_of(p + select((n + v) * 0.12, v * 0.35, leaf));
  var sun = vec3f(0.0);
  if (leaf || ndl > 0.0) {
    var at = p;
    if (inside >= 0) { // the next fold of the sheet is too close for the shadow maps
      let h = F.open[2 * inside + 1];
      at = off_walls(p, inside, 0.25, h.y - 0.25, h.z - BOX_H, h.z - 0.25);
    }
    sun = F.sun_col.rgb * sun_shadow(at, select(n, n * sign(ndl + 1e-4), leaf), noise);
  }
  var c = vec3f(0.0);
  if (leaf) {
    // light through the blade: yellower, strongest looking into the sun
    let tint = pow(max(alb, vec3f(1e-4)), vec3f(0.72)) * vec3f(1.05, 1.0, 0.42);
    let back = sat(-ndl * 0.75 + 0.25);
    let glow = pow(sat(dot(v, -l)), 4.0);
    let sss = tint * trans * (back * 0.62 + glow * (0.30 + 0.9 * back));
    let front = diff * sat(ndl * 0.92 + 0.08);
    c += sun * (front + sss * mix(0.55, 1.0, g0.a)) / PI;
  } else {
    c += sun * diff * sat(ndl) / PI;
  }
  // rain clouds hide the disc, so its glint spreads until none is left
  c += sun * ggx(n, v, l, max(rough, 0.09 + 0.5 * F.env.y), f0) * select(1.0, 0.75 * sat(g0.a * 1.35 - 0.2), leaf);

  // --- bounce and sky light from the probe volume
  let around = gi_around(gi_place(q, inside));
  let e = gi_facing(around, n) * F.misc.x;
  // colour-preserving multi-bounce AO
  let ma = max(vec3f(ao), ((ao * (2.0404 * diff - 0.3324) + (-4.7951 * diff + 0.6417)) * ao + (2.7552 * diff + 0.6903)) * ao);
  c += e * diff * ma;
  if (leaf) {
    let eb = gi_facing(around, -n) * F.misc.x;
    c += eb * pow(max(alb, vec3f(1e-4)), vec3f(0.80)) * vec3f(0.95, 1.0, 0.45) * trans * 0.42 * ao;
  }

  // --- reflections
  let r0 = reflect(-v, n);
  var refl = textureSampleLevel(pano, samp_sky, pano_uv(r0), rough * 6.0).rgb;
  // darken the sky mirror where the probes see little sky
  let open = lum(gi_diffuse(gi_place(q + r0 * 0.8, inside), r0)) / max(lum(textureSampleLevel(pano, samp_sky, pano_uv(r0), 5.0).rgb), 1e-4);
  var so = sat(open * 1.15);
  so *= mix(sat(pow(ndv + ao, exp2(-16.0 * rough - 1.0)) - 1.0 + ao), 1.0, 0.25);
  refl = refl * so + e * 0.25 * rough;
  let mirror = 1.0 - smoothstep(0.28, 0.40, rough);
  if (leaf) {
    refl *= 1.0 - 0.45 * mirror; // half of what a wet leaf mirrors is other leaves
  } else if (mirror > 0.0) {
    var h = n;
    if (!water) { // sample the lobe, TAA averages it
      let u = hash22(i.pos.xy + F.time.z * 1.37);
      let a2 = sq(rough * rough);
      let ct = sqrt((1.0 - u.x * 0.8) / (1.0 + (a2 - 1.0) * u.x * 0.8));
      let st = sqrt(max(1.0 - ct * ct, 0.0));
      let t1 = normalize(cross(n, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.9)));
      h = normalize(n * ct + (t1 * cos(u.y * TAU) + cross(n, t1) * sin(u.y * TAU)) * st);
    }
    let r = reflect(-v, h);
    let s = trace_screen(p + n * 0.02, r, noise);
    refl = mix(refl, s.rgb, s.a * mirror);
  }
  // level ground under a film of rain mirrors more than its grain would allow
  let film = select(g2.z, 0.0, leaf || water) * smoothstep(0.75, 0.97, n.y) * (1.0 - smoothstep(0.20, 0.42, rough));
  c += refl * env_brdf(f0, rough, ndv) * (1.0 + 1.7 * film);

  // --- festoon lamps
  if (F.env.w > 0.001 && distance(p, lamps.info.yzw) < lamps.col.w) {
    let through = select(vec3f(0.0), pow(max(alb, vec3f(1e-4)), vec3f(0.8)) * vec3f(1.0, 1.0, 0.45) * trans * 0.45, leaf);
    for (var k = 0; k < i32(lamps.info.x); k++) {
      let lp = lamps.pos[k];
      let dl = lp.xyz - p;
      let d2 = dot(dl, dl);
      if (d2 > sq(lp.w)) { continue; }
      let ld = dl * inverseSqrt(d2);
      let nl = dot(n, ld);
      let li = lamps.col.rgb * lamp_fall(d2, lp.w, 0.06) * F.env.w;
      c += li * diff * sat(nl) / PI * mix(ao, 1.0, 0.4);
      c += li * through * sat(-nl * 0.7 + 0.3) / PI;
      c += li * ggx(n, v, ld, max(rough, 0.24), f0) * 0.9; // a bulb has size, so its glint spreads
    }
  }
  // --- emissive: bulbs, and far windows tinted by their panes
  if (g2.y > 0.0) {
    let pane = g2.y < 0.5;
    c += lamps.col.rgb * select(vec3f(1.0), alb * 7.7, pane) * g2.y * select(max(F.env.w, 0.045) * 26.0, 3.2, pane);
    if (g2.y > 0.5) { c += vec3f(1.0, 0.8, 0.5) * 0.05; }
  }
  return vec4f(fog_apply(c, uv, z, ray), 1.0);
}
