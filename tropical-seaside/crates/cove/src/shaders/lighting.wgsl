// Deferred resolve: sun, sky, bounce, fire, and the sky itself where nothing was drawn.

@group(2) @binding(0) var g_albedo: texture_2d<f32>;
@group(2) @binding(1) var g_nrm: texture_2d<f32>;
@group(2) @binding(2) var g_extra: texture_2d<f32>;
@group(2) @binding(3) var g_depth: texture_depth_2d;
@group(2) @binding(4) var t_ao: texture_2d<f32>;
@group(2) @binding(5) var t_surf: texture_2d<f32>;
@group(2) @binding(6) var t_caustic: texture_2d<f32>;

fn sky_view(d0: vec3f) -> vec3f {
  let d = normalize(vec3f(d0.x, max(d0.y, 0.0), d0.z));
  let a = textureSampleLevel(t_pano_a, s_rep, pano_edge(pano_uv(pano_dir_at(d, F.sky.y))), 0.0);
  let b = textureSampleLevel(t_pano_b, s_rep, pano_edge(pano_uv(pano_dir_at(d, F.sky.z))), 0.0);
  let p = mix(a, b, F.sky.x);
  var c = textureSampleLevel(t_sky, s_rep, sky_uv(d), 0.0).rgb;
  // sun and moon disks with darkened limbs
  let s = dot(d0, F.key.xyz);
  let rad = select(0.0105, 0.0065, F.key.w > 0.5);
  let q = sqrt(max(0.0, 2.0 - 2.0 * s)) / rad;
  if (q < 1.0 && d0.y > -0.01) {
    let limb = pow(1.0 - q * q, 0.28);
    if (F.key.w > 0.5) { c += F.key_col.rgb * 420.0 * limb; }
    else {
      let f = basis(F.key.xyz); let m = vec2f(dot(d0, f[0]), dot(d0, f[1])) / rad;
      let sea = textureSampleLevel(t_noise, s_rep, m * 0.11 + 0.2, 1.0).r;
      c += vec3f(1.0, 0.95, 0.85) * (1.5 * limb * mix(0.35, 1.1, smoothstep(0.35, 0.6, sea)));
    }
  }
  if (F.key_col.w > 0.0) { c += stars(d) * F.key_col.w; }
  return c * p.a + p.rgb;
}

fn pano_edge(uv: vec2f) -> vec2f { return vec2f(uv.x, clamp(uv.y, 0.002, 0.998)); }

fn stars(d: vec3f) -> vec3f {
  let a = abs(d); let m = max(a.x, max(a.y, a.z));
  var uv: vec2f; var face: u32;
  if (m == a.x) { uv = d.yz / d.x; face = select(0u, 1u, d.x > 0.0); }
  else if (m == a.y) { uv = d.xz / d.y; face = select(2u, 3u, d.y > 0.0); }
  else { uv = d.xy / d.z; face = select(4u, 5u, d.z > 0.0); }
  let g = uv * 90.0; let i = vec2i(floor(g));
  let r = hash2i(i, face + 11u); let r2 = hash2i(i, face + 31u);
  let q = fract(g) - 0.15 - 0.7 * r.xy;
  let mag = pow(r.z, 22.0) * 1.4 + pow(r2.x, 60.0) * 3.0;
  let tw = 0.75 + 0.25 * sin(F.cam.w * (2.0 + 3.0 * r2.y) + r2.z * 40.0);
  // the Milky Way, with dust laid out along it: round the band once is a whole number of repeats
  let pole = normalize(vec3f(0.55, 0.45, 0.7)); let off = dot(d, pole);
  let band = sq(sat(1.0 - abs(off) * 2.6));
  let q3 = basis(pole); let round = atan2(dot(d, q3[0]), dot(d, q3[1])) / TAU;
  let dust = textureSampleLevel(t_noise, s_rep, vec2f(round * 3.0, off * 0.9), 1.0).r * 0.65 + textureSampleLevel(t_noise, s_rep, vec2f(round * 8.0, off * 2.4 + 0.3), 1.0).r * 0.35;
  return mix(vec3f(0.75, 0.85, 1.0), vec3f(1.0, 0.85, 0.7), r2.y) * exp(-dot(q, q) * 90.0) * mag * tw * 0.14
    + vec3f(0.55, 0.62, 0.9) * (band * smoothstep(0.34, 0.72, dust) * 0.0035);
}

// How much of its surroundings a surface mirrors: rough ones little, even at a glancing angle (after Karis).
fn mirror(nv: f32, rough: f32, f0: f32) -> f32 {
  let r = rough * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
  let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
  return f0 * (r.z - 1.04 * a) + max(r.w + 1.04 * a, 0.0);
}

// Bright specks where a grain happens to face just right.
fn glints(p: vec2f, h: vec3f, foot: f32) -> f32 {
  let l = floor(log2(max(foot * 700.0, 1.0)));
  let s = 700.0 / exp2(l);
  var g = 0.0;
  for (var k = 0; k < 2; k++) {
    let q = p * s * (1.0 + 0.37 * f32(k)); let i = vec2i(floor(q));
    let r = hash2i(i, u32(k) + 3u);
    let t = normalize(vec3f((r.x - 0.5) * 0.9, 1.0, (r.y - 0.5) * 0.9));
    let c = smoothstep(0.9965, 0.9995, dot(t, h));
    let o = fract(q) - 0.5;
    g += c * step(0.55, r.z) * smoothstep(0.25, 0.05, dot(o, o));
  }
  return g;
}

// The four pixels of a quad each look at other points of the sun. Where the shadow is soft and they lie
// on one surface, they share what they found. `s`: light and how far it may be shared.
fn share(s: vec2f, p: vec3f, foot: f32, px: vec2i) -> f32 {
  let side = 1.0 - 2.0 * vec2f(px & vec2i(1));
  let dx = dpdxFine(p); let dy = dpdyFine(p);
  let a = dpdxFine(s) * side.x;
  let v = s.x + 0.5 * a.x * min(s.y, s.y + a.y) * smoothstep(14.0, 7.0, length(dx) / foot);
  let b = vec2f(dpdyFine(v), dpdyFine(s.y)) * side.y;
  return v + 0.5 * b.x * min(s.y, s.y + b.y) * smoothstep(14.0, 7.0, length(dy) / foot);
}

@fragment fn fs(i: Full) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let ray = view_ray(i.uv);
  let depth = textureLoad(g_depth, px, 0);
  let v = -normalize(ray);

  let ga = textureLoad(g_albedo, px, 0); let gn = textureLoad(g_nrm, px, 0); let ge = textureLoad(g_extra, px, 0);
  let z = lin_z(max(depth, 1e-6));
  let p = F.cam.xyz + ray * z;
  let dist = length(ray) * z;
  let alb = ga.rgb * ga.rgb;
  let n = oct_dec(gn.xy);
  let rough = max(gn.z, 0.06);
  let cls = u32(gn.w * 3.0 + 0.5);
  let ao_ss = textureSampleLevel(t_ao, s_clamp, i.uv, 0.0).r;
  let ao = ga.a * ao_ss;
  let open = ge.a;
  let l = F.key.xyz;
  let rnd = grain(i.pos.xy);
  let nl = dot(n, l);

  // light under water: absorbed on the way down, gathered into caustics
  var sun = F.key_col.rgb; var sky_t = vec3f(1.0);
  var lit = p; var blur = 0.0; // where shade falls from, and how smeared it is
  let suv = sim_uv(p.xz);
  let inside = max(abs(suv.x - 0.5), abs(suv.y - 0.5)) < 0.49;
  let level = select(0.0, textureSampleLevel(t_surf, s_clamp, suv, 0.0).x, inside);
  let deep = level - p.y;
  if (deep > 0.0) {
    let mu = sqrt(1.0 - (1.0 - l.y * l.y) / 1.77);
    let off = l.xz / max(l.y, 0.2) * 0.72 * deep;
    let cuv = (p.xz + off) / tile(0);
    let lod = clamp(abs(deep - 1.1) * 0.9, 0.0, 3.5);
    let split = 0.0011 * min(deep, 2.0);
    let c = vec3f(textureSampleLevel(t_caustic, s_rep, cuv - split, lod).r, textureSampleLevel(t_caustic, s_rep, cuv, lod).r,
                  textureSampleLevel(t_caustic, s_rep, cuv + split, lod).r);
    let k = smoothstep(0.02, 0.45, deep) * smoothstep(7.0, 1.5, deep) * 0.85;
    sun *= mix(vec3f(1.0), c, k) * exp(-WATER_K * (deep / mu)) * 0.96;
    sky_t = exp(-WATER_K * deep * 1.25);
    // the light came in through the moving surface, which bends and spreads it
    lit = mix(p, vec3f(p.x + off.x, level, p.z + off.y), smoothstep(0.05, 0.4, deep));
    blur = 0.34 * min(deep, 2.0);
  }

  // places turned away from the light have nothing to share
  var sh = vec2f(0.0); let foot = z * F.up.w * 2.0 * F.res.w;
  let through = ge.r;
  if (depth > 0.0 && (nl > 0.0 || through > 0.0)) {
    let sn = select(n, normalize(n + l * 0.8), cls == CLS_LEAF);
    sh = sun_shadow(lit, sn, rnd, select(10.0, 8.0, cls == CLS_LEAF), blur);
    sh.y = select(smoothstep(1.0, 3.0, sh.y / foot), 0.0, cls == CLS_LEAF);
  }
  let shade = share(sh, p, foot, px);
  if (depth <= 0.0) { return vec4f(sky_view(-v), 0.0); }
  let e = sun * (shade * cloud_shade(p));

  var c = vec3f(0.0);
  let amb = ambient(n) * sky_t * open;
  if (cls == CLS_LEAF) {
    // leaves: wrapped front light plus light glowing through from behind
    // crown normals point outwards whichever side is seen, so from inside the light arrives through the leaf
    let seen = smoothstep(-0.30, 0.30, dot(n, v));
    let ln = mix(-nl, nl, seen);
    let front = sat(ln * 0.75 + 0.25);
    let back = sat(-ln * 0.65 + 0.45);
    let halo = 0.35 + 1.9 * pow(sat(dot(-v, l)), 5.0);
    // what green leaves let through is yellower than they are; petals and feathers, as blue as they are green, keep their colour
    let pale = smoothstep(0.55, 0.90, alb.b / max(alb.g, 1e-3));
    let glow = pow(alb, vec3f(0.74)) * mix(vec3f(0.98, 1.14, 0.42), vec3f(1.0), pale);
    c = e * (alb * front / PI + glow * (through * back * halo * 0.36));
    let am2 = ambient(-n) * sky_t * open;
    // deep in the crown the light has already passed through other leaves
    let filtered = mix(vec3f(0.92, 1.12, 0.46), vec3f(1.0, 1.02, 0.86), sat(ao * ao * open));
    c += (alb * amb + glow * am2 * through * 0.45) * ao * filtered;
    // a crown seen from afar averages its leaves: hardly any sheen
    let sheen = max(1.25 - 1.35 * rough, 0.0);
    c += e * ggx(n, v, l, rough, 0.04) * 1.2 * sheen;
    let r = reflect(-v, n);
    c += env_at(r, max(rough, 0.5)) * fresnel(max(abs(dot(n, v)), 0.35), 0.03) * 0.36 * sheen * ao * ao * open * smoothstep(-0.2, 0.5, r.y);
  } else {
    var d = sat(nl);
    if (cls == CLS_SAND) { // sand scatters light back towards its source and stays bright at grazing angles
      let vl = sat(dot(v, l)); d = sat(nl) * (0.86 + 0.22 * vl) + 0.05 * sat(nl) * (1.0 - sat(dot(n, v)));
    }
    c = alb * (e * d / PI);
    if (cls == CLS_CLOTH) { c += e * pow(alb, vec3f(0.85)) * (through * sat(-nl) / PI) * 0.85; }
    // bright ground beyond the shade throws light back under trees and into hollows
    c += alb * amb * mix(vec3f(ao), vec3f(1.0), alb * (1.0 - ao) * 0.6);
    let wet = ge.g;
    let f0 = mix(0.035, 0.022, wet);
    c += e * ggx(n, v, l, rough, f0);
    let r = reflect(-v, n);
    let fr = mirror(sat(dot(n, v)), rough, f0);
    c += env_at(r, rough) * fr * ao * open * smoothstep(-0.25, 0.15, r.y) * sky_t;
    if (cls == CLS_SAND && deep <= 0.0) {
      let h = normalize(v + l);
      let fade = smoothstep(16.0, 3.0, dist) * (1.0 - wet);
      if (fade > 0.0) { c += e * (glints(p.xz, normalize(h + (n - vec3f(0.0, 1.0, 0.0)) * -0.6), foot) * fade * 0.55); }
    }
  }
  if (F.fire.w + F.lamp.w > 0.0) {
    c += alb * fire_at(p, n) * mix(ao, 1.0, 0.4);
    if (through > 0.0) { c += pow(alb, vec3f(0.8)) * fire_at(p, -n) * (through * select(0.5, 1.0, cls == CLS_CLOTH)); }
  }
  c += mix(vec3f(1.0, 0.24, 0.03), vec3f(1.0, 0.62, 0.24), sat(alb.r * 1.5)) * select(max(ge.b - 1.5 * FLIER, 0.0) * 7.0, 0.0, cls == CLS_LEAF);
  // light scattered into the view by the water in front is added when the surface is drawn
  return vec4f(aerial(c, i.uv, dist), 1.0);
}
