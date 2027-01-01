// Plants and whatever else stands on the land, drawn in many copies. Group 1 has the land, then the plant sheets and the copies.

struct Copy { pos: vec3f, scale: f32, turn: u32, tint: u32, more: u32, spare: u32 };
@group(1) @binding(7) var t_leaf_c: texture_2d_array<f32>;  // root of the colour, cut-out
@group(1) @binding(8) var t_leaf_n: texture_2d_array<f32>;  // normal x and y, roughness, how much light shines through
@group(1) @binding(9) var<storage, read> copies: array<Copy>;
@group(1) @binding(10) var<storage, read> listed: array<u32>;
@group(1) @binding(11) var t_turf: texture_2d<f32>;         // root of the turf's colour, how open the sky is
@group(1) @binding(12) var t_far_c: texture_2d_array<f32>;  // trees from eight sides: root of the colour, cut-out multiplied in
@group(1) @binding(13) var t_far_n: texture_2d_array<f32>;  // normal, occlusion

const STEM = 16u;
const PETAL = 32u;
const BLADE_HALF = 0.03; // metres to each side that a blade's 1 means

struct VI {
  @location(0) pos: vec3f,
  @location(1) nrm: vec4f,  // w: how far a blade's edge is to the side
  @location(2) uv: vec2f,
  @location(3) mat: vec4f,  // occlusion, sway, phase, layer and flags
  @builtin(instance_index) copy: u32,
};

struct VO {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) nrm: vec3f,
  @location(2) side: vec3f,
  @location(3) tint: vec4f,  // w: how dry
  @location(4) prev: vec3f,
  @location(5) more: vec4f,  // occlusion, how open the sky is, petal, how much of the colour is that of the turf
  @location(6) turf: vec3f,
  @location(7) @interpolate(flat) layer: u32,
  @location(8) lie: vec2f,   // x and z of the ground's normal
};

struct Stand { now: vec3f, was: vec3f, n: vec3f, c: Copy, yaw: vec2f, grown: f32, reach: u32 };

fn turned(p: vec3f, yaw: vec2f) -> vec3f { return vec3f(p.x * yaw.x + p.z * yaw.y, p.y, p.z * yaw.x - p.x * yaw.y); }

// The bicycle's parts have a matrix each for now and for a frame ago, row by row in the three places after their own.
fn row(i: u32, k: u32) -> vec4f {
  let c = copies[i + 1u + (k >> 1u)];
  if ((k & 1u) == 0u) { return vec4f(c.pos, c.scale); }
  return vec4f(bitcast<f32>(c.turn), bitcast<f32>(c.tint), bitcast<f32>(c.more), bitcast<f32>(c.spare));
}
fn carried(i: u32, v: vec4f) -> vec3f { return vec3f(dot(row(i, 0u), v), dot(row(i, 1u), v), dot(row(i, 2u), v)); }
fn carried_before(i: u32, v: vec4f) -> vec3f { return vec3f(dot(row(i, 3u), v), dot(row(i, 4u), v), dot(row(i, 5u), v)); }

// Where a vertex is, and was a frame ago. `lift` is its place on the plant.
fn stand(v: VI) -> Stand {
  let index = listed[v.copy] & 0xffffffu;
  let c = copies[index];
  let a = f32(c.turn & 0xffffu) / 65535.0 * TAU; let yaw = vec2f(cos(a), sin(a));
  let lean = unpack4x8snorm(c.turn).zw;
  let more = unpack4x8unorm(c.more); let reach = c.more >> 24u;
  if (reach == 6u) {
    let p = vec4f(v.pos, 1.0);
    return Stand(carried(index, p), carried_before(index, p), carried(index, vec4f(v.nrm.xyz, 0.0)), c, yaw, 1.0, reach);
  }
  let away = distance(c.pos.xz, F.cam.xz);
  var grown = 1.0;
  if (reach < 4u) {
    // copies go one by one towards the end of their reach, and right before the eye
    grown = smoothstep(0.0, 0.09, 0.52 + 0.48 * more.y - away / F.reach[reach]);
    // and the coarser ones come where the finer ones go
    if (reach > 1u) { grown *= smoothstep(0.0, 0.09, away / F.reach[reach - 1u] - 0.48 - 0.46 * more.y); }
    grown *= smoothstep(0.10, 0.45, away + 0.5 * max(F.cam.y - c.pos.y - 0.9, 0.0));
  }
  var p = turned(v.pos, yaw) * (c.scale * grown);
  p.y *= more.x * 2.0;
  p = vec3f(p.x + lean.x * p.y, p.y, p.z + lean.y * p.y);

  // the wind bends it, and it trembles
  let gust = gust_at(c.pos.xz, F.gust.xy);
  let force = F.wind.z * (0.20 + 1.0 * gust) * more.z;
  let beat = v.mat.z * 40.0 + dot(c.pos.xz, vec2f(0.9, 1.3));
  let r1 = 2.1 + 1.7 * v.mat.z; let r2 = 6.3 + 2.1 * v.mat.z;
  let now = vec2f(sin(F.cam.w * r1 + beat), sin(F.cam.w * r2 + beat * 1.7));
  let was = vec2f(sin(F.cam_prev.w * r1 + beat), sin(F.cam_prev.w * r2 + beat * 1.7));
  let across = vec2f(-F.wind.y, F.wind.x);
  let sway = v.mat.y * select(p.y, 1.0, reach == 5u);
  let bent = F.wind.xy * (force * 0.62);
  let o1 = (bent + (F.wind.xy * now.x + across * now.y * 0.6) * (0.012 + force * 0.17)) * sway;
  let o0 = (bent + (F.wind.xy * was.x + across * was.y * 0.6) * (0.012 + force * 0.17)) * sway;
  let low = select(0.0, 0.5 / max(p.y, 0.05), reach != 5u);
  let n = turned(v.nrm.xyz, yaw);
  return Stand(c.pos + p + vec3f(o1.x, -min(dot(o1, o1) * low, max(p.y, 0.0) * 0.6), o1.y),
               c.pos + p + vec3f(o0.x, -min(dot(o0, o0) * low, max(p.y, 0.0) * 0.6), o0.y), n, c, yaw, grown, reach);
}

fn finish(v: VI, s: Stand, n: vec3f, side: vec3f, off: vec3f) -> VO {
  var o: VO;
  let w = s.now + off;
  o.pos = F.vp * vec4f(w, 1.0);
  o.prev = (F.vp_prev * vec4f(s.was + off, 1.0)).xyw;
  o.uv = v.uv; o.nrm = n; o.side = side;
  let flags = u32(v.mat.w * 255.0 + 0.5);
  o.layer = flags & 15u;
  let t = unpack4x8unorm(s.c.tint);
  let petal = f32((flags & PETAL) != 0u);
  o.tint = vec4f(t.rgb * 2.0, t.w * (1.0 - petal));
  let below = textureSampleLevel(t_turf, s_clamp, near_uv(s.c.pos.xz), 0.0);
  // no two leaves are of quite the same colour
  o.tint = vec4f(o.tint.rgb * mix(select(0.86 + 0.28 * fract(v.mat.z * 7.13), 0.74 + 0.52 * fract(v.mat.z * 7.13), s.reach == 5u), 1.0, petal), o.tint.w);
  o.more = vec4f(v.mat.x, mix(below.w, 1.0, select(0.0, 0.7, s.reach == 5u)), petal, 0.0);
  // farther off, grass takes on the colour of the ground, which knows no single plants
  if (s.reach < 4u && petal < 0.5) {
    let away = distance(s.c.pos.xz, F.cam.xz);
    o.more.w = smoothstep(14.0, 60.0, away);
    o.turf = below.rgb * below.rgb * mix(0.80, 1.20, v.mat.x);
    o.lie = textureSampleLevel(t_lie, s_clamp, near_uv(s.c.pos.xz), 0.0).xy;
  }
  return o;
}

fn firm(v: VI) -> VO {
  let s = stand(v);
  let side = turned(vec3f(1.0, 0.0, 0.0), s.yaw);
  return finish(v, s, s.n, normalize(side - s.n * dot(side, s.n) + vec3f(1e-4, 0.0, 0.0)), vec3f(0.0));
}
@vertex fn vs_leaf(v: VI) -> VO { return firm(v); }
@vertex fn vs_solid(v: VI) -> VO { return firm(v); }

// To the side of a blade, whose `n` is how it faces, or of a stem, whose `n` is the way it grows, as seen from `eye`.
fn across(v: VI, n: vec3f, eye: vec3f) -> vec3f {
  if ((u32(v.mat.w * 255.0 + 0.5) & STEM) != 0u) { return normalize(cross(n, eye) + vec3f(1e-5, 0.0, 0.0)); }
  return normalize(cross(vec3f(0.0, 1.0, 0.0), n) + vec3f(1e-5, 0.0, 0.0));
}

@vertex fn vs_blade(v: VI) -> VO {
  let s = stand(v);
  let to = F.cam.xyz - s.now; let away = length(to);
  let side = across(v, s.n, to / max(away, 1e-3));
  // never thinner than most of a pixel, or it would flicker
  let half = max(abs(v.nrm.w) * BLADE_HALF * s.c.scale * F.misc.z, away * F.up.w * F.res.w * 0.62) * sign(v.nrm.w) * smoothstep(0.0, 0.3, s.grown);
  var n = s.n;
  if ((u32(v.mat.w * 255.0 + 0.5) & STEM) != 0u) { n = normalize(cross(side, s.n)); }
  // round across, and like its neighbours from afar
  n = normalize(n + side * sign(v.nrm.w) * 0.45);
  n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), 0.28 + 0.42 * smoothstep(6.0, 40.0, away)));
  return finish(v, s, n, side, side * half);
}

struct Light { vp: mat4x4f };
@group(2) @binding(0) var<uniform> L: Light;

@vertex fn vs_solid_shadow(v: VI) -> @builtin(position) vec4f { return L.vp * vec4f(stand(v).now, 1.0); }
@vertex fn vs_blade_shadow(v: VI) -> @builtin(position) vec4f {
  let s = stand(v);
  let half = max(abs(v.nrm.w) * BLADE_HALF * s.c.scale * F.misc.z, 0.0022) * sign(v.nrm.w);
  return L.vp * vec4f(s.now + across(v, s.n, F.sun.xyz) * half, 1.0);
}
struct SO { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) layer: u32 };
@vertex fn vs_leaf_shadow(v: VI) -> SO {
  return SO(L.vp * vec4f(stand(v).now, 1.0), v.uv, u32(v.mat.w * 255.0 + 0.5) & 15u);
}
@fragment fn fs_leaf_shadow(i: SO) { if (textureSample(t_leaf_c, s_rep, i.uv, i.layer).a < 0.4) { discard; } }

const STRAW = vec3f(0.36, 0.265, 0.115);

fn plant(i: VO, c: vec4f, m: vec4f) -> GOut {
  let petal = i.more.z;
  // leaves were scanned in flat light, which makes them brighter than they are; those on twigs are right already
  let tex = c.rgb * c.rgb * select(1.0, mix(0.42, 0.86, petal), i.layer == 0u);
  var alb = tex * i.tint.rgb;
  let l = lum(tex);
  alb = mix(alb, STRAW * (0.45 + 6.0 * l) * i.tint.g, sat(i.tint.w));
  alb = mix(alb, i.turf, 0.92 * i.more.w);
  let n0 = normalize(i.nrm); let b = cross(n0, i.side); let d = m.xy * 2.0 - 1.0;
  let twig = select(0.0, 1.0, i.layer == 1u);
  // the leaves of a twig point every way, or all would mirror the sun at once
  let n = normalize(n0 + (i.side * d.x - b * d.y) * mix(0.7, 1.15, twig) * (1.0 - i.more.w));
  let thin = sat(m.w * mix(0.85, 1.0, petal) * (1.0 - 0.3 * i.tint.w) * (1.0 + 0.5 * twig));
  alb *= mix(vec3f(1.0), vec3f(0.98, 0.86, 0.72), twig);
  // and it is lit like the ground, one blade after another
  if (i.more.w > 0.25 + 0.6 * grain(i.pos.xy)) {
    let up = vec3f(i.lie.x, sqrt(max(1.0 - dot(i.lie, i.lie), 0.02)), i.lie.y);
    return g_out(alb, mix(i.more.x, 1.0, 0.6), normalize(up + n * 0.25), 1.0, CLS_TURF, 0.55, 0.0, i.more.y, velocity_of(i.pos.xy, i.prev));
  }
  // blades point every way, though they are lit much alike: a few steps off, hardly any two mirror the sun at once
  let matt = select(0.0, mix(0.72, 1.0, smoothstep(2.0, 12.0, 0.05 / i.pos.z)), i.layer == 0u && petal < 0.5);
  return g_out(alb, i.more.x, n, clamp(max(m.z, matt), 0.35 + 0.35 * twig, 1.0), CLS_LEAF, thin, 0.0, i.more.y, velocity_of(i.pos.xy, i.prev));
}

@fragment fn fs_blade(i: VO) -> GOut {
  return plant(i, textureSampleBias(t_leaf_c, s_aniso, i.uv, 0, F.jitter.z), textureSampleBias(t_leaf_n, s_aniso, i.uv, 0, F.jitter.z));
}

// Whether a picture of leaves is seen so much from the side that they would be drawn out to stripes.
fn aslant(pos: vec4f) -> bool {
  let p = world_at(pos.xy * F.res.zw, pos.z) - F.cam.xyz;
  return abs(dot(normalize(cross(dpdx(p), dpdy(p))), normalize(p))) < 0.10 + 0.20 * grain(pos.xy);
}

@fragment fn fs_leaf(i: VO) -> GOut {
  let c = textureSampleBias(t_leaf_c, s_aniso, i.uv, i.layer, F.jitter.z);
  let m = textureSampleBias(t_leaf_n, s_aniso, i.uv, i.layer, F.jitter.z);
  // smaller copies of the picture lose thin parts of the cut-out
  let q = i.uv * 2048.0; let foot = max(dot(dpdx(q), dpdx(q)), dot(dpdy(q), dpdy(q)));
  let slant = aslant(i.pos);
  if (c.a * (1.0 + 0.18 * max(0.5 * log2(foot) + F.jitter.z, 0.0)) < 0.5 || slant) { discard; }
  return plant(i, c, m);
}

// Colour and roughness of what has been painted or polished, by its number in props.rs.
fn paint(k: u32) -> vec4f {
  switch (k) {
    case 0u: { return vec4f(0.022, 0.022, 0.023, 0.75); }  // rubber
    case 1u: { return vec4f(0.60, 0.61, 0.62, 0.10); }     // chrome
    case 2u: { return vec4f(0.22, 0.55, 0.49, 0.24); }     // celeste
    case 3u: { return vec4f(0.16, 0.070, 0.028, 0.42); }   // leather
    case 4u: { return vec4f(0.36, 0.22, 0.095, 0.70); }    // wicker
    case 5u: { return vec4f(0.060, 0.115, 0.060, 0.55); }  // shutters
    case 6u: { return vec4f(0.012, 0.016, 0.020, 0.10); }  // panes
    case 7u: { return vec4f(0.78, 0.78, 0.74, 0.25); }     // white
    case 8u: { return vec4f(0.42, 0.42, 0.41, 0.42); }     // steel
    default: { return vec4f(0.012, 0.085, 0.42, 0.30); }   // blue
  }
}

@fragment fn fs_solid(i: VO) -> GOut {
  let uv = i.uv * 16.0;
  let p = world_at(i.pos.xy * F.res.zw, i.pos.z);
  let dx = dpdx(p) * F.jitter.w; let dy = dpdy(p) * F.jitter.w;
  let c = textureSampleBias(t_mat_c, s_aniso, uv, i.layer, F.jitter.z);
  let m = textureSampleBias(t_mat_n, s_aniso, uv, i.layer, F.jitter.z);
  let line = fwidth(uv.y * 14.0);
  if (i.layer == 15u) {
    let k = u32(uv.x * 16.0);
    let c = paint(k);
    // the boards of a shutter
    let board = select(1.0, mix(0.62 + 0.5 * fract(uv.y * 14.0), 0.87, sat(line * 1.5)), k == 5u);
    let metal = select(0.0, 1.0, k == 1u || k == 8u);
    return g_out(c.rgb * board * i.tint.rgb, i.more.x, normalize(i.nrm), c.a, CLS_SOLID, metal, 0.0, i.more.y, velocity_of(i.pos.xy, i.prev));
  }
  let n0 = normalize(i.nrm); let b = cross(n0, i.side); let d = m.xy * 2.0 - 1.0;
  var n = normalize(n0 + (i.side * d.x + b * d.y) * select(1.0, 1.7, i.layer == 7u));
  var alb = c.rgb * c.rgb * i.tint.rgb;
  // the scanned bark is of a young tree with algae on it; old ones are grey and rough
  if (i.layer == 7u) { alb = mix(alb, vec3f(lum(alb)), 0.55) * vec3f(0.80, 0.70, 0.62) * mix(0.55, 1.15, c.a); }
  // sun and lichen have taken the red out of old tiles
  if (i.layer == 10u) { alb = mix(alb, vec3f(lum(alb)), 0.42) * vec3f(0.92, 0.86, 0.80); }
  var rough = m.z; var wet = 0.0; var ao = m.w;
  if (i.layer >= 12u) {
    // rocks: greyer than those that were scanned, mossy on top, dark where the spray wets them
    alb = mix(alb, vec3f(lum(alb)), 0.55) * 1.05;
    let k = textureSampleLevel(t_noise, s_rep, p.xz * 0.35 + p.y * 0.2, 2.0);
    var moss = smoothstep(0.45, 0.85, n.y + (k.r - 0.5) * 0.9) * 0.55;
    var green = mix(vec3f(0.050, 0.068, 0.018), vec3f(0.105, 0.115, 0.035), k.b);
    let close = smoothstep(12.0, 5.0, distance(p, F.cam.xyz));
    if (close > 0.0) {
      let luck = grain(i.pos.xy);
      let stone = grain_on(M_LICHEN, p, n0, 0.95, dx, dy, luck); let soft = grain_on(M_MOSS, p, n0, 0.60, dx, dy, luck);
      moss = mix(moss, 0.92 * smoothstep(0.42, 0.74, moss * 1.4 + (soft.h - stone.h) * 0.9), close);
      alb *= mix(vec3f(1.0), clamp(stone.c, vec3f(0.35), vec3f(1.9)), 0.75 * close);
      green *= mix(vec3f(1.0), clamp(vec3f(lum(soft.c)), vec3f(0.25), vec3f(2.2)) * vec3f(0.86, 0.80, 0.80), close);
      n = normalize(n + mix(stone.n * 0.9, soft.n * 1.1, moss) * close);
      ao *= mix(1.0, mix(stone.ao, soft.ao, moss), close);
    }
    alb = mix(alb, green, moss);
    // and where the stream laps at them
    let lapped = smoothstep(0.09, 0.02, p.y - level_at(p.xz) + (k.g - 0.5) * 0.10);
    wet = max(wet_at(p) * (1.0 - 0.6 * moss), lapped);
    alb *= mix(1.0, 0.42, wet); rough = mix(max(rough, 0.6), 0.22, wet);
  } else if (i.layer == 0u || i.layer == 5u) {
    // pebbles
    wet = smoothstep(0.16, 0.05, p.y - level_at(p.xz));
    alb *= mix(1.0, 0.45, wet); rough = mix(rough, 0.24, wet);
  }
  return g_out(alb, i.more.x * ao, n, rough, CLS_SOLID, 0.0, wet, i.more.y, velocity_of(i.pos.xy, i.prev));
}

// Sprays of many twigs in one picture.
@vertex fn vs_spray(v: VI) -> VO {
  var o = firm(v);
  let layer = u32(v.mat.w * 255.0 + 0.5);
  o.layer = layer; o.tint.w = 0.0; o.more.z = 0.0;
  o.tint = vec4f(unpack4x8unorm(copies[listed[v.copy] & 0xffffffu].tint).rgb * 2.0 * (0.90 + 0.20 * fract(v.mat.z * 7.13)), 0.0);
  return o;
}

@fragment fn fs_spray(i: VO) -> GOut {
  let c = textureSampleBias(t_far_c, s_aniso, i.uv, i.layer, F.jitter.z); let m = textureSampleBias(t_far_n, s_aniso, i.uv, i.layer, F.jitter.z);
  let slant = aslant(i.pos);
  if (c.a < 0.10 + 0.74 * grain(i.pos.xy) || slant) { discard; }
  let alb = sq3(c.rgb / c.a) * vec3f(0.98, 0.86, 0.72) * i.tint.rgb;
  let q = m.xyz / c.a * 2.0 - 1.0;
  let n0 = normalize(i.nrm); let b = cross(n0, i.side);
  let n = normalize(n0 * (0.40 + 0.60 * q.z) + (i.side * q.x - b * q.y) * 1.05);
  return g_out(alb, i.more.x * m.w / c.a, n, 0.70, CLS_LEAF, 0.60, 1.0, i.more.y, velocity_of(i.pos.xy, i.prev));
}
@vertex fn vs_spray_shadow(v: VI) -> SO { return SO(L.vp * vec4f(stand(v).now, 1.0), v.uv, u32(v.mat.w * 255.0 + 0.5)); }
@fragment fn fs_spray_shadow(i: SO) { if (textureSample(t_far_c, s_rep, i.uv, i.layer).a < 0.42) { discard; } }

// Trees far away: a picture from the closest of eight sides, turned to the eye.
struct FO {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) prev: vec3f,
  @location(2) yaw: vec2f,
  @location(3) tint: vec3f,
  @location(4) open: f32,
  @location(5) @interpolate(flat) layers: vec2u,
  @location(6) @interpolate(flat) part: f32,
  @location(7) @interpolate(flat) foot: vec2f,
};
struct Far { at: vec3f, layers: vec2u, part: f32, c: Copy, yaw: vec2f };

fn far_picture(v: VI, d: vec2f) -> Far { // `d`: towards the one who looks
  let c = copies[listed[v.copy] & 0xffffffu];
  let a = f32(c.turn & 0xffffu) / 65535.0 * TAU;
  let side = fract((atan2(d.x, d.y) - a) / TAU) * 8.0;
  let k = u32(side); let first = u32(v.mat.w * 255.0 + 0.5);
  let up = unpack4x8unorm(c.more).x * 2.0;
  let at = c.pos + vec3f(d.y * v.pos.x, v.pos.y * up, -d.x * v.pos.x) * c.scale;
  return Far(at, vec2u(first + (k & 7u), first + ((k + 1u) & 7u)), side - f32(k), c, vec2f(cos(a), sin(a)));
}

@vertex fn vs_far(v: VI) -> FO {
  let c = copies[listed[v.copy] & 0xffffffu];
  let f = far_picture(v, normalize(F.cam.xz - c.pos.xz + vec2f(1e-3, 0.0)));
  let tint = unpack4x8unorm(f.c.tint).rgb * 2.0 * stand_tone(c.pos.xz);
  return FO(F.vp * vec4f(f.at, 1.0), v.uv, (F.vp_prev * vec4f(f.at, 1.0)).xyw, f.yaw, tint, 1.0, f.layers, f.part, c.pos.xz);
}

@fragment fn fs_far(i: FO) -> GOut {
  let luck = grain(i.pos.xy);
  let layer = select(i.layers.x, i.layers.y, fract(luck * 7.0 + 0.5) < i.part);
  let c = textureSampleBias(t_far_c, s_aniso, i.uv, layer, F.jitter.z); let m = textureSampleBias(t_far_n, s_aniso, i.uv, layer, F.jitter.z);
  // smaller pictures would let more and more of the sky through
  if (c.a < 0.14 + 0.40 * luck) { discard; }
  // the whole crown is a ball with a bright and a dark side
  let q = vec2f(i.uv.x * 2.0 - 1.0, 1.0 - i.uv.y * 2.0);
  let to = normalize(F.cam.xz - i.foot + vec2f(1e-3, 0.0));
  let ball = normalize(vec3f(to.y * q.x, q.y * 0.9 + 0.25, -to.x * q.x) + vec3f(to.x, 0.0, to.y) * sqrt(max(1.0 - dot(q, q), 0.05)));
  let side = 0.5 + 0.5 * dot(ball, F.sun.xyz);
  let tint = mix(i.tint, vec3f(lum(i.tint)), 0.40) * vec3f(0.94, 0.88, 0.80);
  let alb = sq3(c.rgb / c.a) * tint * mix(0.58, 1.06, smoothstep(0.15, 0.95, side));
  let n = normalize(m.xyz / c.a * 2.0 - 1.0);
  return g_out(alb, m.w / c.a, turned(n, i.yaw), 0.8, CLS_LEAF, 0.55, 0.0, i.open, velocity_of(i.pos.xy, i.prev));
}
fn sq3(v: vec3f) -> vec3f { return v * v; }

struct FS { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) layer: u32 };
@vertex fn vs_far_shadow(v: VI) -> FS {
  let to = normalize(F.sun.xz);
  let f = far_picture(v, to);
  // it leans back behind the picture that the visitor sees, or it would throw its shadow on that; its foot stays in place
  let back = abs(v.pos.x) * f.c.scale * mix(1.05, 0.08, v.uv.y);
  return FS(L.vp * vec4f(f.at - vec3f(to.x, 0.0, to.y) * back, 1.0), v.uv, f.layers.x);
}
@fragment fn fs_far_shadow(i: FS) { if (textureSample(t_far_c, s_rep, i.uv, i.layer).a < 0.45) { discard; } }
