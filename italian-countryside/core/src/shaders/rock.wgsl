// The scanned surfaces, laid on flat and on steep ground.

const M_GRAVEL = 0;
const M_STONES = 1;
const M_MOSS = 2;
const M_SOIL = 3;
const M_THATCH = 4;
const M_SCHIST = 5;
const M_LICHEN = 6;
const M_CLODS = 11;
const M_SWARD = 15;

struct Mat { c: vec3f, h: f32, n: vec2f, rough: f32, ao: f32 };

// A surface laid flat on the ground, `size` metres to a repeat. Two copies turned against each other take turns, so that the
// repetition does not show.
fn flat_mat(k: i32, p: vec2f, size: f32, dx: vec2f, dy: vec2f, turn: f32) -> Mat {
  let q = p / size;
  let r = vec2f(q.x * 0.545 - q.y * 0.839, q.x * 0.839 + q.y * 0.545) * 1.13 + 0.37;
  let gx = dx / size; let gy = dy / size;
  let rx = vec2f(gx.x * 0.545 - gx.y * 0.839, gx.x * 0.839 + gx.y * 0.545) * 1.13;
  let ry = vec2f(gy.x * 0.545 - gy.y * 0.839, gy.x * 0.839 + gy.y * 0.545) * 1.13;
  let a = textureSampleGrad(t_mat_c, s_aniso, q, k, gx, gy); let b = textureSampleGrad(t_mat_c, s_aniso, r, k, rx, ry);
  let w = sat((turn - 0.5) * 3.0 + 0.5 + (b.a - a.a) * 0.8);
  let na = textureSampleGrad(t_mat_n, s_aniso, q, k, gx, gy); let nb = textureSampleGrad(t_mat_n, s_aniso, r, k, rx, ry);
  let ma = na.xy * 2.0 - 1.0; let mb = nb.xy * 2.0 - 1.0;
  // the picture's up is -z
  let va = vec2f(ma.x, -ma.y); let tb = vec2f(mb.x, -mb.y);
  let vb = vec2f(tb.x * 0.545 + tb.y * 0.839, -tb.x * 0.839 + tb.y * 0.545);
  let c = mix(a, b, w); let n = mix(na, nb, w);
  return Mat(c.rgb * c.rgb, c.a, mix(va, vb, w), n.z, n.w);
}

// Rock on a steep face, seen from the side that it faces most.
fn steep_mat(k: i32, p: vec3f, n: vec3f, size: f32, dx: vec3f, dy: vec3f) -> Mat {
  let side = abs(n.x) > abs(n.z);
  let q = select(vec2f(p.x, -p.y), vec2f(p.z, -p.y), side) / size;
  let gx = select(vec2f(dx.x, -dx.y), vec2f(dx.z, -dx.y), side) / size;
  let gy = select(vec2f(dy.x, -dy.y), vec2f(dy.z, -dy.y), side) / size;
  let c = textureSampleGrad(t_mat_c, s_aniso, q, k, gx, gy); let m = textureSampleGrad(t_mat_n, s_aniso, q, k, gx, gy);
  return Mat(c.rgb * c.rgb, c.a, m.xy * 2.0 - 1.0, m.z, m.w);
}

// The grain of a surface on something that is seen from close by, whose own picture is too coarse for that: its colour as a share
// of its mean, its height, how it turns the normal, and its hollows. `luck` picks the side from which the picture is laid on it.
struct Grain { c: vec3f, h: f32, n: vec3f, ao: f32 };
fn grain_on(k: i32, p: vec3f, n: vec3f, size: f32, dx: vec3f, dy: vec3f, luck: f32) -> Grain {
  var w = n * n; w *= w; w /= w.x + w.y + w.z;
  var q = p.xz; var gx = dx.xz; var gy = dy.xz; var right = vec3f(1.0, 0.0, 0.0); var up = vec3f(0.0, 0.0, -1.0);
  if (luck > w.y) {
    up = vec3f(0.0, 1.0, 0.0);
    q = vec2f(p.x, -p.y); gx = vec2f(dx.x, -dx.y); gy = vec2f(dy.x, -dy.y);
    if (luck > w.y + w.z) { right = vec3f(0.0, 0.0, 1.0); q.x = p.z; gx.x = dx.z; gy.x = dy.z; }
  }
  let c = textureSampleGrad(t_mat_c, s_aniso, q / size, k, gx / size, gy / size);
  let m = textureSampleGrad(t_mat_n, s_aniso, q / size, k, gx / size, gy / size);
  let mean = textureSampleLevel(t_mat_c, s_rep, q / size, k, 8.0);
  let d = m.xy * 2.0 - 1.0;
  return Grain(c.rgb * c.rgb / max(mean.rgb * mean.rgb, vec3f(0.004)), c.a - mean.a, right * d.x + up * d.y, m.w);
}

fn over(a: Mat, b: Mat, t: f32) -> Mat { // b shows first where it stands higher
  let w = sat((t - 0.5) * 2.2 + 0.5 + (b.h - a.h) * 1.1 * (1.0 - abs(2.0 * t - 1.0))) * step(0.001, t);
  return Mat(mix(a.c, b.c, w), mix(a.h, b.h, w), mix(a.n, b.n, w), mix(a.rough, b.rough, w), mix(a.ao, b.ao, w));
}

// Washed stones, small and large, beside the water and on its bed. `n1`, `n2`: slow and faster noise at the place, as in `turf_at`.
fn shingle(p: vec2f, dx: vec2f, dy: vec2f, n1: vec4f, n2: vec4f) -> Mat {
  var r = flat_mat(M_GRAVEL, p, 1.6, dx, dy, n1.g); let coarse = flat_mat(M_STONES, p, 3.4, dx, dy, n2.r);
  r = over(r, coarse, smoothstep(0.35, 0.65, n1.r));
  r.c = mix(r.c, vec3f(lum(r.c)), 0.55); r.c = r.c * (0.35 + 1.1 * r.h) * vec3f(0.86, 0.86, 0.82) * mix(0.75, 1.2, n1.b);
  return r;
}

fn steep_basis(n: vec3f) -> mat2x3f { // to the right and up along a face
  let r = normalize(vec3f(n.z, 0.0, -n.x) + vec3f(1e-4, 0.0, 0.0));
  return mat2x3f(r, cross(n, r));
}

// How wet the rock is that the spray reaches.
fn wet_at(p: vec3f) -> f32 {
  let round = smoothstep(68.0, 26.0, distance(p.xz, F.fall.xz)) * smoothstep(58.0, 16.0, p.y - F.fall.y);
  let behind = smoothstep(27.0, 16.0, abs(p.x - F.fall.x)) * smoothstep(-40.0, 0.0, F.fall.z + 6.0 - p.z);
  return max(round, behind * step(p.y, F.fall.w));
}

struct Rock { m: Mat, wet: f32 };

// Layered grey rock with moss on its ledges. `n1`, `n2`: slow and faster noise at the place, as in `turf_at`; `mossy`: how much of it.
fn rock_at(p: vec3f, n: vec3f, dx: vec3f, dy: vec3f, n1: vec4f, n2: vec4f, mossy: f32) -> Rock {
  var r = steep_mat(M_SCHIST, p, n, 8.0, dx, dy);
  let small = steep_mat(M_SCHIST, p + vec3f(3.1, 1.7, 5.3), n, 2.3, dx, dy);
  r.c = r.c * 0.55 + small.c * 0.55; r.n = r.n * 0.8 + small.n * 0.7; r.ao = min(r.ao, small.ao); r.h = 0.5 * (r.h + small.h);
  // no two beds are of the same grey
  let bed = (p.y + 0.17 * (p.x - F.lip.x)) * 0.085;
  let k = textureSampleLevel(t_noise, s_rep, vec2f(p.x * 0.0035, bed), 1.0);
  r.c *= mix(0.95, 2.35, sat(k.r * 1.7 - 0.35)) * mix(vec3f(1.20, 1.03, 0.82), vec3f(0.94, 1.0, 1.05), sat(k.b * 1.6 - 0.3));
  // water has left dark and pale stripes
  let stripe = textureSampleLevel(t_noise, s_rep, vec2f((p.x + p.z * 0.6) * 0.075, p.y * 0.006), 1.0);
  r.c *= mix(1.0, 0.48, smoothstep(0.54, 0.72, stripe.r)); r.c = mix(r.c, vec3f(0.33, 0.32, 0.29), 0.45 * smoothstep(0.60, 0.80, stripe.b));
  let lichen = steep_mat(M_LICHEN, p, n, 3.4, dx, dy);
  r = over(r, lichen, 0.62 * smoothstep(0.42, 0.68, n1.b + (n2.g - 0.5) * 0.5));
  let moss = mossy * smoothstep(0.22, 0.62, n.y + (n1.r - 0.5) * 0.7 + (r.ao - 0.8) * 0.5);
  r.c = mix(r.c, mix(vec3f(0.050, 0.070, 0.018), vec3f(0.115, 0.125, 0.038), n2.r), moss * 0.92); r.rough = mix(r.rough, 0.95, moss);
  let wet = wet_at(p) * (1.0 - moss * 0.6);
  // bumps too small to be seen spread what a wet face mirrors, or it would sparkle from afar
  let blunt = mix(0.24, 0.52, smoothstep(0.015, 0.12, max(length(dx), length(dy))));
  r.c *= mix(1.0, 0.40, wet); r.rough = mix(max(r.rough, 0.55), blunt, wet);
  return Rock(r, wet);
}
