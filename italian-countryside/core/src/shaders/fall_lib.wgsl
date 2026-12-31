// The curve on which the water falls, for the pass that draws it and for the one that lays it over the picture.

// Across the edge: how far above its middle and in front of it the water leaves the rock, how much of it there is, and how fast it goes.
@group(2) @binding(0) var<storage, read> brink: array<vec4f, 128>;

const GRAV = 9.81;

fn brink_at(s: f32) -> vec4f {
  let x = clamp((s / (F.lip.w + 12.0) * 0.5 + 0.5) * 128.0 - 0.5, 0.0, 126.99);
  let i = u32(x);
  return mix(brink[i], brink[i + 1u], fract(x));
}

// How far along a ray it meets the curve, or -1.
fn meet(o: vec3f, dir: vec3f, b: vec4f) -> f32 {
  let od = o.z - F.lip.z - b.y; let k = GRAV / (2.0 * b.w * b.w);
  let qa = k * dir.z * dir.z; let qb = 2.0 * k * od * dir.z + dir.y; let qc = k * od * od + o.y - F.lip.y - b.x;
  let disc = qb * qb - 4.0 * qa * qc;
  if (disc <= 0.0) { return -1.0; }
  if (qa < 1e-7) { return -qc / qb; }
  let root = sqrt(disc); let near = (-qb - root) / (2.0 * qa); let far = (-qb + root) / (2.0 * qa);
  let at = select(far, near, near > 0.0 && od + dir.z * near > 0.0);
  return select(-1.0, at, od + dir.z * at > 0.0);
}

// The same with the edge as uneven as it is.
fn curtain_at(o: vec3f, dir: vec3f) -> f32 {
  let rough = meet(o, dir, vec4f(0.0, 0.0, 1.0, 3.2));
  if (rough <= 0.0) { return -1.0; }
  let s = o.x + dir.x * rough - F.lip.x;
  if (abs(s) > F.lip.w + 12.0) { return -1.0; }
  let at = meet(o, dir, brink_at(s));
  return select(rough, at, at > 0.0);
}

// For how long the water at a height has been falling.
fn fallen(y: f32, b: vec4f) -> f32 { return sqrt(max(F.lip.y + b.x - y, 0.0) * 2.0 / GRAV); }
