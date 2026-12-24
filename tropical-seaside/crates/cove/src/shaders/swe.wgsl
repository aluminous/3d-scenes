// Shallow-water equations on a staggered grid (after Stelling and Duinmeijer): conserves mass, carries
// momentum through breaking bores, and lets the waterline run up and down the beach.
//   state: x depth at the cell centre, y velocity on the +x face, z velocity on the +z face

struct Step { t: f32, dt: f32, brush: vec2f, brush_pos: vec2f, brush_vel: vec2f };
@group(1) @binding(0) var<uniform> S: Step;
@group(1) @binding(1) var t_bed: texture_2d<f32>;   // bed height, how much the open sea drives this cell
@group(1) @binding(2) var t_in: texture_2d<f32>;
@group(1) @binding(3) var out: texture_storage_2d<rgba32float, write>;

const G = 9.81;
const DRY = 0.0015;

fn hi() -> vec2i { return vec2i(textureDimensions(t_bed)) - 1; }
fn st(p: vec2i) -> vec3f { return textureLoad(t_in, clamp(p, vec2i(0), hi()), 0).xyz; }
fn bed(p: vec2i) -> f32 { return textureLoad(t_bed, clamp(p, vec2i(0), hi()), 0).x; }

fn limiter(a: f32, b: f32) -> f32 { // slope shared by both sides, zero at extremes
  return select(0.0, 2.0 * a * b / (a + b), a * b > 1e-12);
}

// Manning friction: thin sheets of swash are held back far more than deep water.
fn drag(h: f32, speed: f32) -> f32 {
  let d = max(h, 0.004);
  return S.dt * (0.0042 * pow(d, -0.3333) * speed + 0.0004) / d;
}

// Depth of the water crossing a face, taken from the side it comes from.
fn face_depth(v: f32, z0: f32, z1: f32, z2: f32, z3: f32, b1: f32, b2: f32) -> f32 {
  let z = select(z2 - 0.5 * limiter(z2 - z1, z3 - z2), z1 + 0.5 * limiter(z1 - z0, z2 - z1), v > 0.0);
  let up = select(z2 - b2, z1 - b1, v > 0.0);
  return clamp(z - max(b1, b2), 0.0, max(up, 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn cs_momentum(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy); let top = hi();
  if (any(p > top)) { return; }
  let dx = F.sim.z / f32(top.x + 1);
  let X = vec2i(1, 0); let Z = vec2i(0, 1);
  let c = st(p); let r = st(p + X); let l = st(p - X); let d = st(p + Z); let u = st(p - Z);
  let dr = st(p + X - Z); let dl = st(p - X + Z); let dg = st(p + X + Z);
  let bc = bed(p); let br = bed(p + X); let bd = bed(p + Z);
  let zc = c.x + bc; let zr = r.x + br; let zd = d.x + bd;
  var vel = c.yz;

  // x face between this cell and the next
  let hx = 0.5 * (c.x + r.x);
  if (max(zc, zr) - max(bc, br) > DRY && p.x < top.x) {
    let q0 = 0.5 * (l.y * 0.5 * (l.x + c.x) + c.y * hx);
    let q1 = 0.5 * (c.y * hx + r.y * 0.5 * (r.x + st(p + 2 * X).x));
    let r0 = 0.5 * (u.z * 0.5 * (u.x + c.x) + dr.z * 0.5 * (dr.x + r.x));
    let r1 = 0.5 * (c.z * 0.5 * (c.x + d.x) + r.z * 0.5 * (r.x + dg.x));
    let adv = max(q0, 0.0) * (c.y - l.y) + min(q1, 0.0) * (r.y - c.y)
            + max(r0, 0.0) * (c.y - u.y) + min(r1, 0.0) * (d.y - c.y);
    let h = max(hx, 0.02);
    var v = c.y - S.dt / dx * (adv / h + G * (zr - zc));
    let w4 = 0.25 * (c.z + r.z + u.z + dr.z);
    v /= 1.0 + drag(hx, length(vec2f(v, w4)));
    vel.x = v;
  } else { vel.x = 0.0; }

  let hz = 0.5 * (c.x + d.x);
  if (max(zc, zd) - max(bc, bd) > DRY && p.y < top.y) {
    let q0 = 0.5 * (u.z * 0.5 * (u.x + c.x) + c.z * hz);
    let q1 = 0.5 * (c.z * hz + d.z * 0.5 * (d.x + st(p + 2 * Z).x));
    let r0 = 0.5 * (l.y * 0.5 * (l.x + c.x) + dl.y * 0.5 * (dl.x + d.x));
    let r1 = 0.5 * (c.y * 0.5 * (c.x + r.x) + d.y * 0.5 * (d.x + dg.x));
    let adv = max(q0, 0.0) * (c.z - u.z) + min(q1, 0.0) * (d.z - c.z)
            + max(r0, 0.0) * (c.z - l.z) + min(r1, 0.0) * (r.z - c.z);
    let h = max(hz, 0.02);
    var v = c.z - S.dt / dx * (adv / h + G * (zd - zc));
    let u4 = 0.25 * (c.y + d.y + l.y + dl.y);
    v /= 1.0 + drag(hz, length(vec2f(v, u4)));
    vel.y = v;
  } else { vel.y = 0.0; }

  // a hand or a foot dragged through the water
  if (S.brush.x > 0.0) {
    let w = F.sim.xy + (vec2f(p) + 0.5) * dx - S.brush_pos;
    let k = exp(-dot(w, w) / sq(S.brush.y)) * S.brush.x * smoothstep(0.02, 0.15, c.x);
    vel += (S.brush_vel + w / S.brush.y * 1.6) * k;
  }
  let most = vec2f(0.45 * dx / S.dt);
  textureStore(out, p, vec4f(c.x, clamp(vel, -most, most), 0.0));
}

@compute @workgroup_size(8, 8, 1)
fn cs_continuity(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy); let top = hi();
  if (any(p > top)) { return; }
  let dx = F.sim.z / f32(top.x + 1);
  let X = vec2i(1, 0); let Z = vec2i(0, 1);
  let c = st(p); let l = st(p - X); let u = st(p - Z);
  let b = textureLoad(t_bed, p, 0);
  let bc = b.x; let bl = bed(p - X); let br = bed(p + X); let bu = bed(p - Z); let bd = bed(p + Z);
  let zc = c.x + bc; let zl = l.x + bl; let zu = u.x + bu;
  let zr = st(p + X).x + br; let zd = st(p + Z).x + bd;
  let zll = st(p - 2 * X).x + bed(p - 2 * X); let zrr = st(p + 2 * X).x + bed(p + 2 * X);
  let zuu = st(p - 2 * Z).x + bed(p - 2 * Z); let zdd = st(p + 2 * Z).x + bed(p + 2 * Z);
  let e = select(c.y * face_depth(c.y, zl, zc, zr, zrr, bc, br), 0.0, p.x >= top.x);
  let w = select(l.y * face_depth(l.y, zll, zl, zc, zr, bl, bc), 0.0, p.x <= 0);
  let s = select(c.z * face_depth(c.z, zu, zc, zd, zdd, bc, bd), 0.0, p.y >= top.y);
  let n = select(u.z * face_depth(u.z, zuu, zu, zc, zd, bu, bc), 0.0, p.y <= 0);
  var h = max(c.x - S.dt / dx * (e - w + s - n), 0.0);
  // dry sand drinks the last of the swash
  h = max(h - S.dt * 0.0011 * smoothstep(0.0, 0.35, bc) * smoothstep(0.05, 0.0, h), 0.0);
  var v = c.yz;
  if (b.y > 0.0) { // along the open edges the solution is eased towards the incoming swell
    let q = F.sim.xy + (vec2f(p) + 0.5) * dx;
    let sw = swell_at(q, S.t);
    let depth = max(-bc, 0.5);
    let k = 1.0 - exp(-S.dt * 5.0 * b.y);
    h = mix(h, max(depth + sw.h, 0.0), k);
    v = mix(v, sw.vel * sqrt(G / depth), k);
  }
  textureStore(out, p, vec4f(h, v, 0.0));
}

// Start from the incoming swell, shoaled and capped by the depth, so the cove is alive at once.
@compute @workgroup_size(8, 8, 1)
fn cs_start(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy); let top = hi();
  if (any(p > top)) { return; }
  let dx = F.sim.z / f32(top.x + 1);
  let q = F.sim.xy + (vec2f(p) + 0.5) * dx;
  let depth = max(-bed(p), 0.0);
  let sw = swell_at(q, S.t);
  let grow = pow(F.sea.x / max(depth, 0.4), 0.25);
  let e = clamp(sw.h * grow, -0.35 * depth, 0.35 * depth);
  textureStore(out, p, vec4f(max(depth + e, 0.0), sw.vel / max(abs(sw.h), 1e-3) * abs(e) * sqrt(G / max(depth, 0.3)), 0.0));
}
