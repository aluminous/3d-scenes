// Instancing, wind and G-buffer packing for all geometry.
struct Inst {
  m0: vec4f, m1: vec4f, m2: vec4f, // rows of the 3x4 model matrix
  a: vec4f, // hard: seed, paint rgb            | foliage: seed, sway (m), bob scale, brightness
  b: vec4f, // hard: rust, livery, moss, length | foliage: hue shift, dryness, -, -
  c: vec4f, // movement since the last frame, for things that fly or fall | turn back to the last frame, for doors
};
struct Look { dark: vec4f, light: vec4f, vein: vec4f, opt: vec4f };
@group(1) @binding(0) var<storage, read> insts: array<Inst>;
@group(1) @binding(1) var<uniform> looks: array<Look, 24>;
@group(1) @binding(2) var livery: texture_2d_array<f32>;
@group(1) @binding(3) var ground_map: texture_2d<f32>;

struct View { vp: mat4x4f };
@group(2) @binding(0) var<uniform> view: View;
// Into a sun map. What stands behind its near side is pressed flat onto it, so that
// its shadow stays.
fn on_map(p: vec3f) -> vec4f {
  let c = view.vp * vec4f(p, 1.0);
  return vec4f(c.xy, max(c.z, 0.0), c.w);
}

fn xf_point(i: Inst, p: vec3f) -> vec3f {
  let q = vec4f(p, 1.0);
  return vec3f(dot(i.m0, q), dot(i.m1, q), dot(i.m2, q));
}
fn xf_dir(i: Inst, d: vec3f) -> vec3f {
  return vec3f(dot(i.m0.xyz, d), dot(i.m1.xyz, d), dot(i.m2.xyz, d));
}
fn origin(i: Inst) -> vec3f { return vec3f(i.m0.w, i.m1.w, i.m2.w); }

// Gust fronts travelling along the wind.
fn gust(p: vec2f, t: f32) -> f32 {
  let d = F.wind.xy;
  let s = dot(p, d);
  let c = dot(p, vec2f(-d.y, d.x));
  let a = sin(s * 0.17 - t * 0.85 + sin(c * 0.12 + t * 0.13) * 1.7);
  let b = sin(s * 0.43 - t * 1.6 + c * 0.21);
  return sat(0.45 + 0.38 * a + 0.17 * b);
}

// w = (bend, flutter, phase, bob)
fn sway(p: vec3f, n: vec3f, base: vec3f, w: vec4f, flex: f32, bobk: f32, t: f32) -> vec3f {
  let g = gust(base.xz, t);
  let st = F.wind.z;
  let dir = vec3f(F.wind.x, 0.0, F.wind.y);
  let side = vec3f(-dir.z, 0.0, dir.x);
  let ph = w.z * TAU + dot(base.xz, vec2f(1.7, 2.3)); // w.z wraps, so only whole multiples of ph
  let own = base.x * 0.7 + base.z * 0.5;
  let b = w.x * flex;
  var o = dir * (b * st * (0.2 + 0.8 * g) * (0.62 + 0.24 * sin(t * 1.35 + own)));
  o += side * (b * st * 0.22 * sin(t * 1.03 + own * 1.3));
  let k = bobk * w.w * st * (0.3 + 0.7 * g);
  o.y += k * 0.085 * sin(t * 2.25 + ph);
  o += side * (k * 0.075 * sin(t * 1.85 + ph + 1.1));
  o += dir * (k * 0.060 * (0.6 + 0.6 * sin(t * 1.55 + ph + 2.7)));
  let fl = w.y * st * (0.2 + 1.3 * g * g) * 0.013;
  o += n * (fl * sin(t * (8.0 + 5.0 * fract(w.z * 7.13)) + ph * 5.0 + dot(p, vec3f(3.1, 2.7, 3.7))));
  o.y -= dot(o.xz, o.xz) * 0.22;
  return o;
}

// Plants lean away from the visitor and shiver when touched.
fn nudge(p: vec3f, w: vec4f, dt: f32) -> vec3f {
  let soft = sat(w.x * 2.2 + w.w * 0.8 + w.y * 0.35);
  let d = p - F.player.xyz;
  let l = length(d.xz);
  let near = (1.0 - smoothstep(0.12, F.player.w, l)) * step(-0.3, d.y) * (1.0 - smoothstep(1.7, 2.3, d.y));
  var o = vec3f(d.x, 0.0, d.z) / max(l, 0.08) * near * 0.42 * soft;
  o.y -= near * 0.14 * soft;
  for (var i = 0; i < 4; i++) {
    let q = F.touches[i];
    let age = q.w - dt;
    if (q.w < 0.0 || age < 0.0) { continue; }
    let v = p - q.xyz;
    let r = length(v);
    let wave = exp(-age * 1.7) * exp(-r * r * 0.42) * sin(age * 12.5 - r * 2.6);
    o += (v / max(r, 0.1) * 0.10 + vec3f(0.0, 0.05, 0.0)) * wave * soft;
  }
  return o;
}

struct GOut {
  @location(0) g0: vec4f, // sqrt(albedo), ao
  @location(1) g1: vec4f, // octahedral normal, roughness, material class
  @location(2) g2: vec4f, // translucency | metalness, emissive, wetness, -
  @location(3) vel: vec2f,
};

// Where a point stood in the last picture, for the motion vectors.
fn was_at(p: vec3f) -> vec3f { return (F.prev_view_proj * vec4f(p, 1.0)).xyw; }

fn pack(alb: vec3f, ao: f32, n: vec3f, rough: f32, cls: f32, x: f32, emis: f32, wet: f32, pixel: vec4f, prev: vec3f) -> GOut {
  var o: GOut;
  o.g0 = vec4f(sqrt(sat3(alb)), ao);
  o.g1 = vec4f(oct_enc(n), rough, cls / 3.0);
  o.g2 = vec4f(x, emis, wet, 0.0);
  let flip = vec2f(0.5, -0.5);
  o.vel = (pixel.xy * F.size.zw - F.jitter.xy * flip) - (prev.xy / prev.z * flip + 0.5);
  return o;
}
// Turn a normal round where the back of its surface faces the viewer.
fn face_viewer(n: vec3f, p: vec3f, dpx: vec3f, dpy: vec3f) -> vec3f {
  let across = cross(dpx, dpy);
  return select(n, -n, dot(n, across) * dot(F.cam.xyz - p, across) < 0.0);
}
// Perturb a normal by a height gradient given in uv space.
fn bump(n: vec3f, dpx: vec3f, dpy: vec3f, dux: vec2f, duy: vec2f, g: vec2f) -> vec3f {
  let det = dux.x * duy.y - dux.y * duy.x;
  if (abs(det) < 1e-14) { return n; }
  let inv = 1.0 / det;
  let tu = (dpx * duy.y - dpy * dux.y) * inv;
  let tv = (dpy * dux.x - dpx * duy.x) * inv;
  let gu = tu / max(dot(tu, tu), 1e-9);
  let gv = tv / max(dot(tv, tv), 1e-9);
  return normalize(n - gu * g.x - gv * g.y);
}
