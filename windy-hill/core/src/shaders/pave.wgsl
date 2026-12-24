// The path: bare earth, crust, shale and paving
const SA = vec2f(0.80, 0.40);
const SB = vec2f(0.27, 0.15);

fn wander(p: vec2f) -> vec2f {
  return p + 0.055*sin(p.yx*5.3 + 1.0) + 0.022*sin(p.yx*14.0 + 2.0);
}

// turf has closed over parts of the bare earth
fn isle(n: f32, kind: f32) -> f32 {
  return sstep(0.555, 0.63, n)*1.1*sstep(0.45, 0.05, kind);
}

// distance to the path's middle, its edge eaten away by noise
fn rough_path(p: vec2f, m: vec4f) -> f32 {
  return m.x*mix(0.70, 1.0, sstep(0.0, 0.5, m.z)) + (nz(p/11.0).x - 0.5)*1.7 + (nz(p/3.1).x - 0.5)*0.7 + isle(nz(p/4.3 + 0.2).z, m.z);
}

fn laid(id: vec2i, S: vec2f, seed: i32, h: ptr<function, f32>, r: ptr<function, vec3f>) -> f32 {
  let a = h3(vec3i(id, 0), seed);
  (*r) = h3(vec3i(id, 1), seed);
  let c = (vec2f(id) + 0.5 + (a.xy - 0.5)*0.85)*S;
  let m = mask4(c);
  let w = rough_path(c, m);
  let cov = mix(0.10, 0.80, sstep(0.0, 0.9, m.z))*sstep(1.30, 0.62, w);
  (*h) = 0.35 + 0.65*(*r).y;
  return step((*r).x, cov);
}

fn gap_of(r: vec3f, ty: f32) -> f32 {
  return SA.y*(0.055 + 0.10*r.z*r.z)*(1.0 - 0.75*step(ty, 0.12));
}

fn stone_col(ty: f32, r: vec3f) -> vec3f {
  // paved: tans, some pink, some grey-green
  var a = mix(vec3f(0.60, 0.51, 0.41), vec3f(0.78, 0.70, 0.56), r.y);
  a = mix(a, vec3f(0.70, 0.55, 0.46), step(0.80, r.z));
  a = mix(a, vec3f(0.62, 0.64, 0.55), step(r.z, 0.18));
  // shale: ochres and a few pale flakes
  var b = mix(vec3f(0.58, 0.40, 0.25), vec3f(0.77, 0.57, 0.36), r.y);
  b = mix(b, mix(vec3f(0.62, 0.60, 0.54), vec3f(0.76, 0.75, 0.69), r.x), step(0.72, r.z));
  b = mix(b, vec3f(0.66, 0.42, 0.30), step(r.z, 0.14));
  // sand crust
  var c = mix(vec3f(0.84, 0.60, 0.40), vec3f(0.92, 0.72, 0.50), r.y);
  c = mix(c, vec3f(0.68, 0.47, 0.33), step(r.z, 0.18));
  return select(mix(b, a, sstep(0.62, 0.82, ty)), mix(c, b, sstep(0.12, 0.30, ty)), ty < 0.5);
}
// closer than this the large stones are real geometry
const NEAR3D = 40.0;

// for whatever grows here: 1 where a slab is in the way
fn on_slab(p: vec2f) -> f32 {
  let u = wander(p)/SA;
  var id: vec2i;
  var nb: vec2i;
  var e: f32;
  var g: vec2f;
  plates2(u, SA, 3, &id, &nb, &e, &g);
  var h: f32;
  var r: vec3f;
  return laid(id, SA, 3, &h, &r)*sstep(0.0, 0.05, e);
}
