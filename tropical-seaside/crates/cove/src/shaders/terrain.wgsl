// Ground tiles with skirts. Heights come from the land texture.

struct TIn { @location(0) uv: vec3f, @location(1) tile: vec4f }; // grid position and skirt flag; tile origin, size
struct TOut { @builtin(position) clip: vec4f, @location(0) wpos: vec3f, @location(1) prev: vec3f };

fn land_h(p: vec2f) -> f32 { return textureSampleLevel(t_land, s_clamp, land_uv(p), 0.0).r; }

@vertex fn vs(v: TIn) -> TOut {
  let xz = v.tile.xy + v.uv.xy * v.tile.z;
  let p = vec3f(xz.x, land_h(xz) - v.uv.z * 0.6, xz.y);
  return TOut(F.vp * vec4f(p, 1.0), p, (F.vp_prev * vec4f(p, 1.0)).xyw);
}

@group(2) @binding(0) var<uniform> light_vp: mat4x4f;
@vertex fn vs_shadow(v: TIn) -> @builtin(position) vec4f {
  let xz = v.tile.xy + v.uv.xy * v.tile.z;
  return light_vp * vec4f(xz.x, land_h(xz) - v.uv.z * 0.6 - 0.02, xz.y, 1.0);
}

// Footprints and trails: depth and slope, rounded by a cubic spline so the cells do not show.
fn mark(p: vec2f) -> vec3f {
  let q = (p - MARK_MIN) * MARK_PER_M - 0.5;
  if (any(q < vec2f(2.0)) || any(q >= vec2f(f32(MARK_W), f32(MARK_H)) - 3.0)) { return vec3f(0.0); }
  let i = vec2u(floor(q)) - 1u; let f = fract(q); let g = 1.0 - f;
  let wx = vec4f(g.x * g.x * g.x, 4.0 - 3.0 * f.x * f.x * (1.0 + g.x), 4.0 - 3.0 * g.x * g.x * (1.0 + f.x), f.x * f.x * f.x) / 6.0;
  var wy = vec4f(g.y * g.y * g.y, 4.0 - 3.0 * f.y * f.y * (1.0 + g.y), 4.0 - 3.0 * g.y * g.y * (1.0 + f.y), f.y * f.y * f.y) / 6.0;
  let sx = vec4f(-g.x * g.x, f.x * (3.0 * f.x - 4.0), g.x * (4.0 - 3.0 * g.x), f.x * f.x) * 0.5;
  var sy = vec4f(-g.y * g.y, f.y * (3.0 * f.y - 4.0), g.y * (4.0 - 3.0 * g.y), f.y * f.y) * 0.5;
  var r = vec3f(0.0);
  for (var y = 0u; y < 4u; y++) {
    let k = (i.y + y) * MARK_W + i.x;
    let row = vec4f(marks[k], marks[k + 1u], marks[k + 2u], marks[k + 3u]);
    let a = dot(row, wx);
    r += vec3f(a * wy[y], dot(row, sx) * wy[y], a * sy[y]);
  }
  return vec3f(r.x, r.yz * MARK_PER_M);
}

@fragment fn fs(i: TOut) -> GOut {
  let p = i.wpos;
  let luv = land_uv(p.xz);
  let land = textureSample(t_land, s_clamp, luv);
  var n = normalize(vec3f(land.y, sqrt(max(1.0 - land.y * land.y - land.z * land.z, 0.02)), land.z));
  let cov = textureSample(t_cover, s_clamp, luv);
  let dist = distance(p, F.cam.xyz);
  let dx = dpdx(p); let dy = dpdy(p);
  let noise = textureSample(t_noise, s_rep, p.xz * 0.045);
  let noise2 = textureSample(t_noise, s_rep, p.xz * 0.21 + 0.4);

  // water state here
  let suv = sim_uv(p.xz);
  let ins = in_sim(p.xz);
  let surf = textureSampleLevel(t_surf, s_clamp, suv, 0.0);
  let foam = textureSampleLevel(t_foam, s_clamp, suv, 0.0);
  let below = max(select(-p.y, surf.x - p.y, ins > 0.5), 0.0);
  let ragged = (noise2.r - 0.5) * 0.5 + (noise.b - 0.5) * 0.4;
  var wet = sat(foam.z * 1.25 + ragged * foam.z * (1.0 - foam.z) * 2.0) * ins;
  wet = max(wet, smoothstep(0.32, 0.05, p.y + ragged * 0.25));

  // --- sand ---
  let g0 = textureSample(t_mat, s_aniso, p.xz / 1.35, D_SAND);
  let g1 = textureSample(t_mat, s_aniso, p.xz.yx / 0.47 + 0.3, D_SAND);
  let turn = mat2x2f(0.94, 0.34, -0.34, 0.94);
  let rp = turn * p.xz;
  let g2 = textureSample(t_mat, s_aniso, rp / 1.75, D_RIPPLES);
  let dry = 1.0 - smoothstep(0.02, 0.5, wet);
  let rippled = smoothstep(0.46, 0.62, noise.r + 0.15 * noise2.r) * smoothstep(0.86, 0.97, n.y) * max(dry, smoothstep(0.15, 0.5, below));
  let calm = 1.0 - smoothstep(0.3, 1.0, wet) * step(below, 0.02);
  var m = (g0.xy * 2.0 - 1.0) * (0.30 + 0.45 * calm) + (g1.yx * 2.0 - 1.0) * 0.35 * calm;
  m += ((g2.xy * 2.0 - 1.0) * turn) * rippled * 0.85; // turned back
  // walked over, dug about and smoothed by the wind on the dry upper beach
  let tr0 = textureSample(t_mat, s_aniso, p.xz / 2.7, D_TROD);
  let tr1 = textureSample(t_mat, s_aniso, rp / 4.3 + 0.37, D_TROD);
  let trod = dry * smoothstep(0.55, 1.05, p.y) * (1.0 - rippled * 0.7) * smoothstep(0.30, 0.62, noise2.r * 0.35 + noise.g * 0.55 + 0.30 * smoothstep(9.0, 3.0, abs(p.x)));
  m += ((tr0.xy * 2.0 - 1.0) * 0.95 + ((tr1.xy * 2.0 - 1.0) * turn) * 0.65) * trod;
  let hollow = (tr0.b + tr1.b - 0.90) * trod;
  var mk = vec3f(0.0);
  if (dist < 26.0) { mk = mark(p.xz) * smoothstep(26.0, 14.0, dist); }
  m -= mk.yz;
  // crumbs of shell and coral
  let cr = p.xz * 26.0; let ch = hash2i(vec2i(floor(cr)), 21u); let cd = fract(cr) - 0.3 - 0.4 * ch.xy;
  let shell = step(0.965, ch.z) * smoothstep(0.09, 0.02, dot(cd, cd) * (1.0 + 2.0 * ch.x)) * smoothstep(14.0, 5.0, dist);
  let tone = g0.a * 0.5 + g1.a * 0.3 + noise.r * 0.35;
  var sand = mix(vec3f(0.50, 0.405, 0.285), vec3f(0.685, 0.59, 0.455), sat(tone * 1.1 - 0.08 + hollow * 0.35));
  sand = mix(sand, sand * vec3f(0.90, 0.86, 0.80), smoothstep(0.45, 0.7, noise.g));
  sand *= 1.0 + 0.10 * (g2.a - 0.5) * rippled;
  sand = mix(sand, vec3f(0.80, 0.76, 0.70), shell * 0.7 * dry);
  // a little below the surface the sand is still damp
  sand *= mix(vec3f(1.0), vec3f(0.62, 0.57, 0.52), smoothstep(0.010, 0.040, -mk.x + (g1.a - 0.5) * 0.012));
  var sand_ao = (1.0 - sat(-mk.x * 22.0) * 0.42) * (1.0 + clamp(hollow, -0.6, 0.0) * 0.55);

  // --- forest floor ---
  let l0 = textureSample(t_mat, s_aniso, p.xz / 1.05, D_LITTER);
  let l1 = textureSample(t_mat, s_aniso, p.zx / 1.7 + 0.2, D_LITTER);
  var litter = mix(vec3f(0.165, 0.105, 0.058), vec3f(0.33, 0.20, 0.095), l0.a);
  litter = mix(litter, vec3f(0.40, 0.29, 0.15), smoothstep(0.72, 0.95, l0.a) * 0.8);
  // where the floor thins out towards the sand fewer leaves lie there, each of them whole
  let thick = smoothstep(0.28, 0.66, cov.r + (noise2.b - 0.5) * 0.35);
  let earth = smoothstep(0.50, 0.90, thick);
  let soil = max(smoothstep(0.0, 0.06, l0.a - mix(1.04, 0.18, thick)), earth);
  litter = mix(litter, vec3f(0.11, 0.17, 0.045), smoothstep(0.52, 0.72, noise.r * 0.6 + noise2.r * 0.5) * 0.75 * earth);
  litter *= 0.55 + 0.75 * l0.b;
  // the high-water mark: weed, twigs and scraps in a broken line, with an older, fainter one above
  let wander = (noise.r - 0.5) * 0.30 + (noise2.b - 0.5) * 0.10;
  let line = max(smoothstep(0.085, 0.0, abs(p.y - 0.66 - wander)), 0.7 * smoothstep(0.07, 0.0, abs(p.y - 0.98 - wander * 0.8)));
  let heap = textureSample(t_noise, s_rep, p.xz * 0.37 + 0.15);
  // dry scraps of leaf and weed, each lying clear of the sand: the thicker the line, the more of them show
  let bits = textureSample(t_mat, s_aniso, rp / 0.62 + 0.13, D_LITTER);
  let strewn = sat(line * 0.62 + (heap.b - 0.5) * 0.9 + (noise2.r - 0.5) * 0.7) * smoothstep(0.0, 0.30, line);
  let weed = smoothstep(0.0, 0.05, bits.a - mix(1.03, 0.46, strewn));
  let faded = 0.5 + 0.5 * sin(bits.a * 47.0);
  sand = mix(sand, mix(vec3f(0.115, 0.078, 0.044), vec3f(0.47, 0.345, 0.19), faded) * (0.55 + 0.6 * bits.b), weed * 0.95);
  var col = mix(sand, litter, soil);
  m = mix(m, (l0.xy * 2.0 - 1.0) + (l1.yx * 2.0 - 1.0) * 0.4, soil);
  m = mix(m, ((bits.xy * 2.0 - 1.0) * turn) * 1.3, weed * (1.0 - soil));

  // --- seabed ---
  let reef = smoothstep(0.35, 0.6, cov.a + (noise2.g - 0.5) * 0.5);
  if (reef > 0.0) {
    let c = textureSampleGrad(t_mat, s_aniso, p.xz / 2.6, D_REEF, dx.xz / 2.6, dy.xz / 2.6);
    let coral = mix(vec3f(0.10, 0.085, 0.05), vec3f(0.21, 0.15, 0.10), c.a) * (0.5 + c.b);
    col = mix(col, coral, reef);
    m = mix(m, c.xy * 2.0 - 1.0, reef);
  }
  let lie = n.y; // how steep the ground is, leaving out the bumps in it
  n = normalize(n + vec3f(m.x, 0.0, m.y) * smoothstep(140.0, 30.0, dist));

  // --- rock ---
  let steep = smoothstep(0.80, 0.66, lie + (noise2.r - 0.5) * 0.2) * smoothstep(-0.2, 0.4, p.y);
  let rk = smoothstep(0.30, 0.62, cov.g + steep * 0.5 + (noise2.b - 0.5) * 0.45);
  var ao = mix(sand_ao, 0.72 + 0.28 * l0.b, soil);
  var rough = mix(0.93, 0.85, soil);
  if (rk > 0.0) {
    let r = tri(D_ROCK, p, dx, dy, n, 0.31);
    let r2 = tri(D_ROCK, p, dx, dy, n, 0.083);
    var rn = n + r[0].xyz * 1.0 + r2[0].xyz * 0.9;
    if (dist < 18.0) { rn += tri(D_ROCK, p, dx, dy, n, 1.27)[0].xyz * 0.55 * smoothstep(18.0, 8.0, dist); }
    rn = normalize(rn);
    var rc = mix(vec3f(0.105, 0.094, 0.084), vec3f(0.415, 0.365, 0.305), sat(r[1].a * 0.62 + r2[1].a * 0.62 - 0.14));
    rc = mix(rc, vec3f(0.36, 0.255, 0.155), smoothstep(0.48, 0.70, noise.g * 0.6 + noise2.b * 0.4) * 0.42);
    // rain leaves dark streaks down the steep faces
    let run = textureSampleGrad(t_noise, s_rep, vec2f((p.x + p.z) * 0.31, p.y * 0.035), vec2f((dx.x + dx.z) * 0.31, dx.y * 0.035), vec2f((dy.x + dy.z) * 0.31, dy.y * 0.035));
    rc *= 1.0 - 0.16 * smoothstep(0.50, 0.75, run.b) * smoothstep(0.85, 0.55, n.y);
    // beds of slightly different stone, tilted the way the ledges are
    let bed = p.y + 0.16 * p.z + 0.10 * p.x + (noise.r - 0.5) * 2.6 + (noise2.r - 0.5) * 0.5;
    let seam = textureSampleLevel(t_noise, s_rep, vec2f(bed * 0.115, 0.37), 0.0);
    rc *= mix(vec3f(0.74, 0.70, 0.66), vec3f(1.16, 1.13, 1.08), smoothstep(0.36, 0.62, seam.b));
    rc *= 1.0 - 0.45 * smoothstep(0.10, 0.02, abs(fract(bed / 1.7) - 0.5)) * smoothstep(0.35, 0.6, noise2.b) * smoothstep(0.92, 0.7, n.y);
    let moss = smoothstep(0.55, 0.9, rn.y) * smoothstep(0.42, 0.62, noise.r * 0.6 + noise2.r * 0.35 + 0.18 * smoothstep(3.0, 8.0, p.y));
    rc = mix(rc, vec3f(0.085, 0.125, 0.035) * (0.7 + 0.8 * r[1].b), moss * 0.85);
    // tide line: algae, then a pale band of barnacles
    let tl = p.y + (noise2.r - 0.5) * 0.7;
    rc = mix(rc, vec3f(0.055, 0.058, 0.035), smoothstep(0.75, 0.1, tl) * 0.85);
    rc = mix(rc, vec3f(0.40, 0.385, 0.34), smoothstep(0.3, 0.0, abs(tl - 0.95)) * smoothstep(0.5, 0.75, r[1].a) * 0.5);
    col = mix(col, rc, rk); n = normalize(mix(n, rn, rk));
    ao = mix(ao, sat(0.45 + 0.75 * r[1].b), rk);
    rough = mix(rough, 0.80, rk);
    wet = mix(wet, max(wet, smoothstep(0.9, 0.2, tl) * 0.7), rk);
  }

  // water darkens porous ground; a film lingers on fresh-wet sand
  let porous = 1.0 - 0.45 * rk;
  let soak = wet * porous * mix(1.0, 0.40, smoothstep(0.03, 0.40, below));
  col = pow(col, vec3f(1.0 + 0.36 * soak)) * (1.0 - 0.27 * soak);
  let film = wet * smoothstep(0.55, 0.98, wet) * smoothstep(0.75, 0.95, n.y);
  rough = mix(rough, 0.42, wet * 0.8);
  if (film > 0.0 && rk < 0.5) { n = normalize(mix(n, vec3f(land.y, sqrt(max(1.0 - land.y * land.y - land.z * land.z, 0.02)), land.z), film * 0.88)); }
  rough = mix(rough, 0.10, film * 0.9);

  let open = 1.0 - 0.72 * cov.b;
  let cls = select(CLS_SAND, CLS_SOLID, max(soil, max(rk, reef)) > 0.5);
  return gpack(col, ao, n, rough, cls, 0.0, wet, 0.0, open, velocity_of(i.clip.xy, i.prev));
}
