// Instanced meshes: solids (rock, wood, cloth), leaf cards and modelled blades.

struct VIn {
  @location(0) pos: vec3f, @location(1) nrm: vec4f, @location(2) uv: vec2f,
  @location(3) a: vec4f,  // material, tint, branch sway, flutter
  @location(4) b: vec4f,  // lean, phase, light let through, follows ground
  @builtin(instance_index) ii: u32,
};
struct VOut {
  @builtin(position) clip: vec4f,
  @location(0) wpos: vec3f, @location(1) nrm: vec4f, @location(2) uv: vec2f,
  @location(3) @interpolate(flat) mat: vec4f, // material with the part to draw after the point, tint, through, seed
  @location(4) tint: vec3f, @location(5) prev: vec3f, @location(6) open: f32,
};

struct Placed { p: vec3f, prev: vec3f, n: vec3f, inst: Inst };

// Gulls circle, flap for a while and then glide.
fn fly(v: VIn, it: Inst, t: f32) -> Placed {
  let seed = fract(it.tint.w);
  let r = it.rot.x * (1.0 + 0.22 * sin(t * 0.11 + seed * 40.0)); let a = it.rot.z + t * it.rot.y / it.rot.x;
  let c = it.pos.xyz + vec3f(cos(a) * r, 1.6 * sin(t * 0.23 + seed * 20.0), sin(a) * r * 0.8);
  let s = sign(it.rot.y);
  let f = normalize(vec3f(-sin(a), 0.08 * cos(t * 0.23 + seed * 20.0), cos(a) * 0.8) * s);
  let side = normalize(cross(vec3f(0.0, 1.0, 0.0), f));
  let roll = -0.42 * s; // lean into the turn
  let x = side * cos(roll) + cross(f, side) * sin(roll); let y = cross(f, x);
  let work = smoothstep(0.35, 0.65, sin(t * 0.55 + seed * 33.0) * 0.5 + 0.5);
  let beat = sin(t * (8.0 + 2.0 * seed) + seed * 60.0);
  let w = v.a.z; // along the wing
  let lift = w * w * (0.34 * beat * work + 0.10) + w * (0.10 * beat * work);
  let q = v.pos + vec3f(-sign(v.pos.x) * abs(lift) * 0.25, lift, 0.0);
  let n = normalize(v.nrm.xyz + vec3f(-sign(v.pos.x) * w * beat * work * 0.7, 0.0, 0.0));
  let p = c + (x * q.x + y * q.y + f * q.z) * it.pos.w;
  return Placed(p, p, x * n.x + y * n.y + f * n.z, it);
}

// Leaves let go by the canopy: they rock, spin and slide down the wind, and settle.
fn tumble(v: VIn, it: Inst, t: f32) -> Placed {
  let seed = fract(it.tint.w); let life = 8.5 + 5.0 * fract(seed * 17.0);
  let clock = t / life + seed * 7.0; let age = fract(clock); let s = age * life;
  let r = hash3(vec3u(u32(seed * 4096.0), u32(floor(clock)) & 0xffffu, 3u)) - 0.5;
  let wind = vec3f(F.wind.x, 0.0, F.wind.y) * F.wind.z;
  let ph = seed * 50.0;
  var c = it.pos.xyz + vec3f(r.x * 5.0, r.y, r.z * 5.0) + wind * (0.10 * s)
        + vec3f(sin(s * 1.9 + ph), 0.16 * sin(s * 3.8 + ph), cos(s * 1.6 + ph)) * 0.42;
  c.y -= s * 0.62;
  let ground = textureSampleLevel(t_land, s_clamp, land_uv(c.xz), 0.0).r + 0.02;
  let down = smoothstep(0.5, 0.0, c.y - ground);
  c.y = max(c.y, ground);
  let e = vec3f(sin(s * 1.9 + ph) * 0.9, s * (1.0 + r.x) + ph, cos(s * 2.3 + ph) * 0.8) * vec3f(1.0 - down, 1.0, 1.0 - down);
  let cx = cos(e.x); let sx = sin(e.x); let cy = cos(e.y); let sy = sin(e.y); let cz = cos(e.z); let sz = sin(e.z);
  let m = mat3x3f(vec3f(cy, 0.0, -sy), vec3f(0.0, 1.0, 0.0), vec3f(sy, 0.0, cy))
        * mat3x3f(vec3f(1.0, 0.0, 0.0), vec3f(0.0, cx, sx), vec3f(0.0, -sx, cx)) * mat3x3f(vec3f(cz, sz, 0.0), vec3f(-sz, cz, 0.0), vec3f(0.0, 0.0, 1.0));
  let size = it.pos.w * smoothstep(0.0, 0.06, age) * smoothstep(1.0, 0.94, age);
  let p = c + m * v.pos * size;
  return Placed(p, p, m * v.nrm.xyz, it);
}

fn place(v: VIn) -> Placed {
  let it = insts[visible[v.ii] & 0xffffffu];
  let code = i32(it.tint.w); let how = code & 15;
  if (how == 1) { // carried by the water
    let b = bodies[code >> 4u];
    let l = it.pos.xyz + quat_rot(it.rot, v.pos * it.pos.w);
    return Placed(b.pos.xyz + quat_rot(b.rot, l), b.was.xyz + quat_rot(b.was_rot, l), quat_rot(b.rot, quat_rot(it.rot, v.nrm.xyz)), it);
  }
  if (how == 2) { var q = fly(v, it, F.cam.w); q.prev = fly(v, it, F.cam_prev.w).p; return q; }
  if (how == 3) { var q = tumble(v, it, F.cam.w); q.prev = tumble(v, it, F.cam_prev.w).p; return q; }
  let lp = quat_rot(it.rot, v.pos * it.pos.w);
  var p = it.pos.xyz + lp;
  if (v.b.w > 0.5) { // ground cover hugs the terrain
    p.y += textureSampleLevel(t_land, s_clamp, land_uv(p.xz), 0.0).r - it.pos.y;
  }
  let b = v.b * vec4f(2.55 * it.pos.w, 1.0, 1.0, 1.0);
  let d = sway(p, it.pos.xyz, v.a, b, it.tint.w, F.cam.w, F.gust.xy);
  let e = sway(p, it.pos.xyz, v.a, b, it.tint.w, F.cam_prev.w, F.gust.zw);
  return Placed(p + d, p + e, quat_rot(it.rot, v.nrm.xyz), it);
}

@vertex fn vs(v: VIn) -> VOut {
  let q = place(v);
  var o: VOut;
  o.clip = F.vp * vec4f(q.p, 1.0);
  o.wpos = q.p;
  o.nrm = vec4f(q.n, v.nrm.w);
  o.uv = v.uv;
  let how = i32(q.inst.tint.w) & 15;
  // two is added to the seed of things that fly or float
  let part = f32(visible[v.ii] >> 24u) / 256.0;
  o.mat = vec4f(round(v.a.x * 255.0) + part, v.a.y, v.b.z, fract(q.inst.tint.w) + select(0.0, 2.0, how > 0));
  o.tint = q.inst.tint.rgb;
  o.prev = (F.vp_prev * vec4f(q.prev, 1.0)).xyw;
  let c = textureSampleLevel(t_cover, s_clamp, land_uv(q.p.xz), 0.0).b;
  // shade under the canopy eases with height: crowns themselves are open to the sky
  let up = q.p.y - textureSampleLevel(t_land, s_clamp, land_uv(q.p.xz), 0.0).r;
  o.open = 1.0 - 0.72 * c * smoothstep(5.5, 1.0, up);
  return o;
}

@group(2) @binding(0) var<uniform> light_vp: mat4x4f;
struct SOut { @builtin(position) clip: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) layer: i32 };
@vertex fn vs_shadow(v: VIn) -> SOut {
  let q = place(v);
  return SOut(light_vp * vec4f(q.p, 1.0), v.uv, i32(round(v.a.x * 255.0)));
}
@fragment fn fs_shadow_leaf(i: SOut) {
  if (textureSample(t_leaf, s_clamp, i.uv, i.layer).a < 0.42) { discard; }
}

// solid materials with bark or grain, one bit each
const WOODY = (1u << M_BARK) | (1u << M_DRIFT) | (1u << M_EMBER) | (1u << M_HUSK) | (1u << M_PAINT);

struct Mat { col: vec3f, n: vec3f, rough: f32, ao: f32, wet: f32, through: f32, cls: u32, glow: f32 };

fn solid(i: VOut) -> GOut {
  let p = i.wpos;
  let n0 = normalize(i.nrm.xyz);
  let noise = textureSample(t_noise, s_rep, p.xz * 0.21 + p.y * 0.13);
  let cov = textureSample(t_cover, s_clamp, land_uv(p.xz));
  let foam = textureSampleLevel(t_foam, s_clamp, sim_uv(p.xz), 0.0);
  let surf = textureSampleLevel(t_surf, s_clamp, sim_uv(p.xz), 0.0);
  let tl = p.y + (noise.r - 0.5) * 0.7;
  // splashed by recent waves, or simply within reach of the tide
  let splash = foam.z * smoothstep(0.75, 0.0, p.y - max(surf.x, 0.0)) * in_sim(p.xz);
  var wet = max(splash, smoothstep(0.45, 0.05, tl));
  let id = i32(i.mat.x);
  // derivatives must be taken outside the branches; then each material samples only what it needs
  let dx = dpdx(p); let dy = dpdy(p); let du = dpdx(i.uv); let dv = dpdy(i.uv);
  let tilt = uv_frame(n0, p, i.uv);
  var bark = vec4f(0.0); var nb = n0;
  if (((WOODY >> u32(id)) & 1u) == 1u) {
    bark = textureSampleGrad(t_mat, s_aniso, i.uv, D_BARK, du, dv);
    nb = normalize(n0 + tilt * (bark.xy * 2.0 - 1.0));
  }
  var o = Mat(vec3f(0.5), n0, 0.85, i.nrm.w, wet, 0.0, CLS_SOLID, 0.0);
  switch (id) {
    case M_ROCK: { // boulders: worn granite
      let rk = tri(D_ROCK, p, dx, dy, n0, 0.42); let rk2 = tri(D_ROCK, p, dx, dy, n0, 0.13);
      let up = n0.y; let away = distance(p, F.cam.xyz);
      var rn = n0 + rk[0].xyz * 0.85 + rk2[0].xyz * 0.7; var fine = 0.5;
      if (away < 16.0) { // grain and pits up close
        let rf = tri(D_ROCK, p, dx, dy, n0, 1.55); let near = smoothstep(16.0, 6.0, away);
        rn += rf[0].xyz * 0.8 * near; fine = mix(0.5, rf[1].a, near);
      }
      o.n = normalize(rn);
      var c = mix(vec3f(0.135, 0.118, 0.105), vec3f(0.47, 0.415, 0.355), sat(rk[1].a * 0.70 + rk2[1].a * 0.45 + (fine - 0.5) * 0.7 - 0.12));
      let speck = textureSampleGrad(t_noise, s_rep, (p.xz + p.y) * 3.1, dx.xz * 3.1, dy.xz * 3.1).b;
      c *= 0.86 + 0.28 * speck;
      // lichen on dry tops, moss in the shade
      let crust = smoothstep(0.52, 0.66, noise.b * 0.75 + fine * 0.25) * smoothstep(0.1, 0.6, up) * smoothstep(0.5, 1.0, p.y);
      c = mix(c, vec3f(0.50, 0.50, 0.41), crust * 0.6);
      c = mix(c, vec3f(0.46, 0.27, 0.085), smoothstep(0.62, 0.74, noise.g * 0.5 + noise.b * 0.3 + fine * 0.2) * smoothstep(0.1, 0.6, up) * smoothstep(0.5, 1.0, p.y) * 0.5);
      let moss = smoothstep(0.35, 0.8, o.n.y) * smoothstep(0.35, 0.75, cov.b + (noise.r - 0.5) * 0.9);
      c = mix(c, vec3f(0.075, 0.12, 0.03) * (0.6 + rk[1].b), moss * 0.9);
      c = mix(c, vec3f(0.085, 0.084, 0.052) * (0.6 + 0.8 * rk[1].a), smoothstep(0.65, 0.05, tl) * 0.72);
      c = mix(c, vec3f(0.42, 0.405, 0.36), smoothstep(0.28, 0.0, abs(tl - 0.80)) * smoothstep(0.45, 0.75, rk[1].a) * 0.55);
      o.col = c * i.tint; o.ao *= sat(0.45 + 0.8 * rk[1].b); o.rough = 0.80;
    }
    case M_BARK: { // living bark, lichen-grey with moss low down
      o.n = nb;
      var c = mix(vec3f(0.060, 0.046, 0.036), vec3f(0.275, 0.225, 0.178), bark.a);
      // pale lichen in blotches, grey-green at their edges
      let bl = noise.b * 0.65 + noise.r * 0.2 + bark.a * 0.18;
      c = mix(c, vec3f(0.215, 0.235, 0.165), smoothstep(0.50, 0.60, bl) * 0.55);
      c = mix(c, vec3f(0.42, 0.41, 0.36), smoothstep(0.60, 0.68, bl) * 0.7);
      let moss = smoothstep(0.42, 0.66, noise.r + 0.25 * n0.y + 0.10) * smoothstep(5.0, 0.5, p.y - cov.r) * smoothstep(0.2, 0.7, cov.b);
      c = mix(c, vec3f(0.07, 0.115, 0.028), moss * 0.7);
      o.col = c * i.tint; o.ao *= sat(0.35 + 1.0 * bark.b); o.rough = 0.88;
    }
    case M_DRIFT: { // driftwood: sun-bleached, silvery grain
      o.n = normalize(mix(n0, nb, 0.7));
      o.col = mix(vec3f(0.20, 0.155, 0.115), vec3f(0.56, 0.50, 0.42), sat(bark.a * 0.9 + (noise.b - 0.5) * 0.5)) * i.tint;
      o.ao *= sat(0.45 + 0.8 * bark.b);
    }
    case M_CANVAS: {
      let weave = textureSampleGrad(t_mat, s_aniso, i.uv * 4.0, D_WEAVE, du * 4.0, dv * 4.0);
      let stain = textureSampleGrad(t_mat, s_aniso, i.uv * 0.45, D_WEAVE, du * 0.45, dv * 0.45).a;
      o.n = normalize(n0 + tilt * ((weave.xy * 2.0 - 1.0) * 0.6)); o.cls = CLS_CLOTH; o.through = 0.45; o.rough = 0.90;
      o.col = i.tint * (0.72 + 0.42 * stain) * (0.92 + 0.16 * weave.a);
    }
    case M_ROPE: {
      let tw = sin(i.uv.x * TAU + i.uv.y * 60.0);
      o.col = i.tint * (0.72 + 0.28 * tw); o.n = normalize(n0 + vec3f(0.0, 0.25 * tw, 0.0)); o.rough = 0.9;
    }
    case M_PALM: { // the trunk
      let ring = textureSampleGrad(t_mat, s_aniso, i.uv, D_PALM, du, dv);
      o.n = normalize(n0 + tilt * (ring.xy * 2.0 - 1.0));
      o.col = mix(vec3f(0.12, 0.095, 0.072), vec3f(0.40, 0.345, 0.275), ring.a) * i.tint; o.ao *= sat(0.4 + 0.9 * ring.b);
    }
    case M_PLAIN: { // plain painted or moulded things, coloured per vertex row
      o.col = i.tint * (0.85 + 0.3 * noise.r); o.rough = 0.45 + 0.3 * i.mat.y;
    }
    case M_EMBER: { // charred logs: ash on the ridges, embers breathing in the cracks between
      let live = sat(F.fire.w); let hot = i.mat.y;
      let coal = tri(D_ROCK, p, dx, dy, n0, 3.4);
      o.n = normalize(n0 + coal[0].xyz * 0.9);
      o.col = mix(vec3f(0.030, 0.027, 0.025) * (0.6 + bark.a), vec3f(0.33, 0.31, 0.29), smoothstep(0.55, 0.85, coal[1].b) * hot * 0.55);
      let breath = 0.72 + 0.28 * sin(noise.b * 40.0 + F.cam.w * 1.7);
      o.glow = live * hot * smoothstep(0.52, 0.22, coal[1].b) * breath;
    }
    case M_HUSK: {
      o.n = normalize(mix(n0, nb, 0.5));
      o.col = mix(vec3f(0.12, 0.07, 0.035), vec3f(0.30, 0.20, 0.10), bark.a) * i.tint;
    }
    case M_SHELL: { // shells and pale pebbles
      let rib = sin(i.uv.x * 46.0);
      o.col = mix(i.tint, vec3f(0.85, 0.80, 0.74), 0.4 + 0.2 * rib); o.rough = 0.35; o.n = n0;
    }
    case M_PAINT: { // the dinghy: paint that has seen a few summers
      let hull = vec3f(0.045, 0.235, 0.255); let trim = vec3f(0.78, 0.74, 0.66); let inner = vec3f(0.46, 0.50, 0.44);
      var c = select(select(hull, inner, i.mat.y > 0.5), trim, i.mat.y > 0.8);
      let plank = textureSampleGrad(t_mat, s_aniso, i.uv.yx * vec2f(1.1, 0.7), D_BARK, vec2f(0.002, 0.0), vec2f(0.0, 0.002));
      let worn = smoothstep(0.60, 0.80, noise.b * 0.45 + bark.a * 0.35 + plank.a * 0.30);
      c = mix(c, mix(vec3f(0.22, 0.165, 0.115), vec3f(0.46, 0.39, 0.31), bark.a), worn * 0.85);
      c *= 0.80 + 0.34 * noise.r;
      o.col = c * i.tint; o.n = normalize(mix(n0, nb, 0.12 + 0.35 * worn)); o.rough = mix(0.34, 0.8, worn);
      // wet only near the water it rides on
      o.wet = smoothstep(0.13, 0.02, p.y - surf.x + (noise.r - 0.5) * 0.10) * in_sim(p.xz) * step(i.mat.y, 0.5);
      o.col = mix(o.col, vec3f(0.10, 0.13, 0.05), o.wet * 0.35 * smoothstep(0.4, 0.6, noise.g));
    }
    case M_GLOW: { o.col = vec3f(0.95, 0.80, 0.55); o.rough = 0.15; o.glow = sat(F.lamp.w); } // lantern glass
    case M_FAR: { // islands on the horizon: forest over rock
      let a = textureSampleLevel(t_noise, s_rep, p.xz * 0.0021 + p.y * 0.0006, 0.0); let b = textureSampleLevel(t_noise, s_rep, p.xz * 0.011 + p.y * 0.004, 0.0);
      let steep = smoothstep(0.80, 0.55, n0.y + (b.r - 0.5) * 0.35);
      let green = mix(vec3f(0.030, 0.062, 0.020), vec3f(0.085, 0.125, 0.035), sat(b.b * 0.8 + a.r * 0.5 - 0.15));
      let stone = mix(vec3f(0.13, 0.115, 0.10), vec3f(0.34, 0.30, 0.25), b.b);
      var c = mix(green, stone, max(steep * 0.8, smoothstep(16.0, 6.0, p.y + (b.r - 0.5) * 14.0)));
      c = mix(c, vec3f(0.62, 0.55, 0.42), smoothstep(5.0, 1.5, p.y) * smoothstep(0.45, 0.6, a.b));
      o.col = c; o.n = normalize(n0 + vec3f(b.r - 0.5, 0.0, b.b - 0.5) * 1.1); o.rough = 0.95; o.wet = 0.0;
    }
    default: { o.col = i.tint; }
  }
  o.col = pow(o.col, vec3f(1.0 + 0.28 * o.wet)) * (1.0 - 0.25 * o.wet);
  o.rough = mix(o.rough, 0.22, o.wet * 0.85);
  let g = gpack(o.col, o.ao, o.n, o.rough, o.cls, o.through, o.wet, o.glow, i.open, velocity_of(i.clip.xy, i.prev));
  if (i.mat.w >= 2.0 && id == M_HUSK) { return mark_flier(g); } // bobbing coconuts would leave a smear on the foam
  return g;
}

// Two levels of detail that take turns share out the pixels between them, by the same grain: up to a half after the
// point is how much has come, above that how much has gone.
fn left_out(i: VOut) -> bool {
  let part = fract(i.mat.x) * 2.0; let g = grain(i.clip.xy);
  if (part < 1.0) { return part > 0.0 && g >= part; }
  return g < part - 1.0;
}

// Skipping pixels keeps a card from sorting out hidden ones early, so only what is changing goes through the second one.
@fragment fn fs_solid(i: VOut) -> GOut { return solid(i); }
@fragment fn fs_solid_part(i: VOut) -> GOut {
  let g = solid(i);
  if (left_out(i)) { discard; }
  return g;
}

fn leaf_tone(c: vec3f, i: VOut) -> vec3f {
  // each plant leans warm or cool, each spray a little lighter or darker
  let warm = mix(vec3f(0.84, 0.97, 1.02), vec3f(1.20, 1.04, 0.74), fract(i.mat.w * 7.13 + i.mat.y * 0.35));
  return c * i.tint * warm * (0.74 + 0.48 * i.mat.y);
}

@fragment fn fs_leaf(i: VOut) -> GOut {
  let layer = i32(i.mat.x);
  // several frames add up to one picture, so each may look a step finer than its own pixels
  let t = textureSampleBias(t_leaf, s_clamp, i.uv, layer, -1.0);
  let nm = textureSampleBias(t_leaf_n, s_clamp, i.uv, layer, -1.0);
  let duv = max(length(dpdx(i.uv)), length(dpdy(i.uv))) * f32(textureDimensions(t_leaf).x) * 0.5;
  let afar = smoothstep(12.0, 45.0, distance(i.wpos, F.cam.xyz));
  // the card is lit like the crown it belongs to, but its relief runs along the card; blurred with distance, that
  // relief needs a push to keep its shape
  let card = uv_frame(normalize(cross(dpdx(i.wpos), dpdy(i.wpos))), i.wpos, i.uv);
  let n = normalize(normalize(i.nrm.xyz) + card * ((nm.xy * 2.0 - 1.0) * mix(0.8, 1.7, afar)));
  // keep coverage from thinning out in the distance, and let edges there dissolve rather than look cut out
  let mip = log2(max(duv, 1.0)); let soft = smoothstep(0.5, 3.0, mip);
  if (t.a * (1.0 + mip * 0.16) < mix(0.36, 0.16, soft) + mix(0.26, 0.66, soft) * grain(i.clip.xy) || left_out(i)) { discard; }
  let c = leaf_tone(t.rgb * t.rgb, i) * (1.0 + 0.32 * afar);
  // averaged leaves shine less than single ones
  let rough = mix(mix(0.62, 0.36, nm.a), 0.78, afar);
  return gpack(c, i.nrm.w, n, rough, CLS_LEAF, nm.b * i.mat.z * (1.0 - 0.35 * afar), 0.0, 0.0, i.open, velocity_of(i.clip.xy, i.prev));
}

// Slope of a leaf's relief: panels bulge between the side veins (at whole turns of `turns`, which run
// forward by `rake`), and the midrib lies in a groove.
fn quilt(x: f32, turns: f32, rake: f32) -> vec2f {
  let s = sin(turns); let m = x / 0.13;
  return vec2f(rake * sign(x) * s - 2.2 * m * exp(-m * m), -s) * smoothstep(1.0, 0.8, abs(x));
}

fn blade(i: VOut, front: bool) -> GOut {
  let kind = i32(i.mat.x);
  let x = i.uv.x * 2.0 - 1.0; let y = i.uv.y;
  var c = vec3f(0.1, 0.2, 0.04); var rough = 0.5;
  var n = normalize(i.nrm.xyz) * select(-1.0, 1.0, front || kind == M_GRASS); // tufts are lit as a whole
  let near = smoothstep(11.0, 3.0, distance(i.wpos, F.cam.xyz));
  let blot = textureSampleLevel(t_noise, s_rep, vec2f(i.uv.x * 0.09, y * 0.17) + i.mat.w * 5.7 + i.mat.y * 3.1, 0.0);
  var rel = vec2f(0.0); // slope of the relief across and along the leaf
  switch (kind) {
    case M_GRASS: { // dune grass: straw tips, green hearts
      let straw = sat(y * 1.1 - 0.25 + (i.mat.y - 0.5) * 1.5);
      c = mix(vec3f(0.115, 0.175, 0.040), vec3f(0.56, 0.41, 0.175), straw); rough = 0.6;
      c *= 0.88 + 0.12 * sin(x * 9.0);
    }
    case M_FROND: {
      let old = smoothstep(0.80, 1.0, i.mat.y);
      c = mix(vec3f(0.070, 0.150, 0.026), vec3f(0.17, 0.245, 0.050), y * 0.6 + 0.4 * i.mat.y);
      c = mix(c, vec3f(0.36, 0.25, 0.10), max(old, smoothstep(0.93, 1.0, y) * 0.8)); rough = 0.38;
      c *= 1.0 + 0.35 * smoothstep(0.16, 0.0, abs(x));
    }
    case M_BROAD: { // broad leaves with veins
      let v = abs(x);
      let vein = smoothstep(0.93, 1.0, cos((y * 1.0 - v * 0.32) * 46.0)) * (1.0 - v * 0.6);
      let mid = smoothstep(0.07, 0.02, v);
      c = mix(vec3f(0.045, 0.125, 0.028), vec3f(0.105, 0.215, 0.045), 0.25 + 0.5 * i.mat.y + 0.25 * (1.0 - v));
      c *= 0.80 + 0.42 * blot.r;
      c = mix(c, vec3f(0.22, 0.31, 0.10), max(vein * 0.40, mid * 0.75));
      // a few rusty specks, and margins that begin to dry
      c = mix(c, vec3f(0.20, 0.125, 0.045), max(smoothstep(0.70, 0.76, blot.b) * 0.7, smoothstep(0.90, 1.0, v + (blot.g - 0.5) * 0.12) * 0.35));
      rel = quilt(x, (y - v * 0.32) * 46.0, 0.32) * 0.34;
      rough = 0.30 + 0.16 * blot.g;
    }
    case M_FERN: { // fern and strappy plants
      c = mix(vec3f(0.055, 0.130, 0.022), vec3f(0.19, 0.285, 0.050), y * 0.7 + 0.3 * i.mat.y); rough = 0.52;
      c *= 1.0 + 0.3 * smoothstep(0.2, 0.0, abs(x));
    }
    case M_PETAL: {
      c = mix(vec3f(0.80, 0.56, 0.10), vec3f(0.94, 0.92, 0.89), smoothstep(0.10, 0.34, y)); rough = 0.6;
    }
    case M_GLORY: { // flowers of the beach morning glory
      c = mix(vec3f(0.40, 0.05, 0.22), vec3f(0.72, 0.22, 0.52), y); rough = 0.6;
    }
    case M_DRY: { // dry fronds and fallen leaves
      c = mix(vec3f(0.22, 0.13, 0.06), vec3f(0.46, 0.31, 0.15), i.mat.y); rough = 0.8;
    }
    case M_LEAF: { // leaves of the trees, one by one
      let v = abs(x);
      c = mix(vec3f(0.026, 0.078, 0.016), vec3f(0.128, 0.205, 0.036), smoothstep(0.0, 0.88, i.mat.y));
      // a few turn yellow, then red, from the tip down
      let turn = smoothstep(0.895, 0.915, i.mat.y) * smoothstep(0.0, 0.5, y + 6.0 * (i.mat.y - 0.93));
      c = mix(c, mix(vec3f(0.50, 0.36, 0.045), vec3f(0.36, 0.085, 0.025), smoothstep(0.965, 0.985, i.mat.y)), turn);
      let vein = smoothstep(0.72, 1.0, cos((y - v * 0.26) * 58.0)) * (1.0 - v) * 0.30;
      c = mix(c, c * 1.55 + vec3f(0.030, 0.036, 0.010), max(vein, smoothstep(0.10, 0.03, v) * 0.75) * near);
      rel = quilt(x, (y - v * 0.26) * 58.0, 0.26) * 0.26;
      rough = 0.40;
      if (!front) { c = c * 1.12 + vec3f(0.012, 0.016, 0.008); rough = 0.66; } // the underside is pale and dull
    }
    case M_SHED: { // leaves the trees have let go: from yellow through rust to brown, no two alike
      let v = abs(x);
      let dry = sat(fract(i.mat.w * 13.7 + i.mat.y) * 1.15 + (blot.r - 0.5) * 0.9 + (v - 0.4) * 0.22);
      c = mix(vec3f(0.155, 0.205, 0.035), vec3f(0.49, 0.335, 0.050), smoothstep(0.02, 0.22, dry));
      c = mix(c, vec3f(0.42, 0.150, 0.036), smoothstep(0.30, 0.58, dry));
      c = mix(c, vec3f(0.185, 0.096, 0.048), smoothstep(0.62, 0.90, dry));
      let vein = smoothstep(0.70, 1.0, cos((y - v * 0.30) * 50.0)) * (1.0 - v * 0.7);
      let mid = smoothstep(0.10, 0.03, v);
      c = mix(c, c * 0.62, vein * 0.55 * near);
      c = mix(c, c * 1.25 + vec3f(0.06, 0.045, 0.018), mid * 0.75);
      c = mix(c, vec3f(0.075, 0.042, 0.024), smoothstep(0.60, 0.70, blot.b + 0.10 * v) * 0.85);
      rel = quilt(x, (y - v * 0.30) * 50.0, 0.30) * 0.50;
      rough = 0.55 + 0.3 * dry;
      if (!front) { c = c * 0.82 + vec3f(0.035, 0.030, 0.022); rough = 0.85; }
    }
    default: { // bird feathers
      c = mix(vec3f(0.78), vec3f(0.12), smoothstep(0.82, 0.95, y)); rough = 0.7;
    }
  }
  c = c * i.tint;
  n = bump(n, i.wpos, i.uv, rel * near * select(-1.0, 1.0, front));
  let g = gpack(c, i.nrm.w, n, rough, CLS_LEAF, i.mat.z, 0.0, 0.0, i.open, velocity_of(i.clip.xy, i.prev));
  if (i.mat.w >= 2.0) { return mark_flier(g); }
  return g;
}

@fragment fn fs_blade(i: VOut, @builtin(front_facing) front: bool) -> GOut { return blade(i, front); }
@fragment fn fs_blade_part(i: VOut, @builtin(front_facing) front: bool) -> GOut {
  let g = blade(i, front);
  if (left_out(i)) { discard; }
  return g;
}
