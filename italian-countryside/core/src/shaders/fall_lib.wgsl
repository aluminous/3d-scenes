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

// The same with the edge as uneven as it is: first as if it were as high as anywhere, so that no ray is lost, then nearer and nearer.
fn curtain_at(o: vec3f, dir: vec3f) -> f32 {
  var at = meet(o, dir, vec4f(4.0, 0.0, 1.0, 3.2));
  if (at <= 0.0) { return -1.0; }
  for (var k = 0; k < 2; k++) {
    let s = o.x + dir.x * at - F.lip.x;
    if (abs(s) > F.lip.w + 12.0) { return -1.0; }
    let b = brink_at(s); let hit = meet(o, dir, b);
    // what goes close over the edge meets it as well
    let over = (F.lip.z + b.y + 0.3 - o.z) / dir.z;
    at = select(select(at, over, over > 0.0), hit, hit > 0.0);
  }
  return at;
}

// For how long the water at a height has been falling.
fn fallen(y: f32, b: vec4f) -> f32 { return sqrt(max(F.lip.y + b.x - y, 0.0) * 2.0 / GRAV); }

fn thick(t: f32) -> f32 { return 0.30 + 0.34 * t + 0.09 * t * t; } // half of it, in metres

// How far streams stray sideways at a place `s` after `t` seconds: they lean as they fall, and their edges are torn.
fn leaning(s: f32, t: f32) -> f32 {
  return (textureSampleLevel(t_water, s_rep, vec2f(s * 0.013 + 0.13, t * 0.07), 2.0).a - 0.5) * 4.6 * min(t * 0.35, 1.0);
}
fn stray(p: vec3f) -> f32 {
  let s = p.x - F.lip.x; let t = sqrt(max(F.lip.y - p.y, 0.0) * 2.0 / GRAV);
  let torn = textureSampleLevel(t_water, s_rep, vec2f(s * 0.052 + 0.71, t / 2.4 - F.flow.x), 1.0).a - 0.5;
  return leaning(s, t) + torn * 2.4 * sat(t * 0.6);
}

struct Drop { s: f32, t: f32, q: f32, give: f32 };
fn drop_at(p: vec3f, aside: f32) -> Drop {
  let s = p.x - F.lip.x;
  // streams widen as they fall, and close up the gaps between them
  let t0 = sqrt(max(F.lip.y - p.y, 0.0) * 2.0 / GRAV);
  let u = s / (1.0 + 0.040 * t0) + aside;
  let b = brink_at(u); let r = 0.25 + 0.75 * t0;
  let give = b.z * mix(0.5, 0.2, sat(t0 * 0.4)) + mix(0.25, 0.4, sat(t0 * 0.4)) * (brink_at(u - r).z + brink_at(u + r).z);
  let t = fallen(p.y, b);
  return Drop(u, t, (p.z - F.lip.z - b.y - b.w * t) / thick(t), give);
}
