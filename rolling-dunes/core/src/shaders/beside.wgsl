// What rocks (`outcrops.rs`) do to the light of sand, and of other rock.
// How the lamp sees one: its middle, and 1 / half of what its picture shows; then three ways that stand square
struct From_lamp { middle: vec4f, right: vec4f, up: vec4f, to: vec4f }
struct Outcrops {
  boxes: array<From_lamp, 3>,
  wide: array<vec4f, 3>, // the corner of the picture of its sand; 1 / its side; which part of that is in use
  many: vec4f,           // how many there are
}
@group(2) @binding(0) var<uniform> o: Outcrops;
@group(2) @binding(1) var dark_t: texture_depth_2d_array;
@group(2) @binding(2) var darker: sampler_comparison;
@group(2) @binding(3) var sand_t: texture_2d_array<f32>;

const DARK = 2048.; // the side of the lamp's pictures
// How much of the lamp rock number `k` leaves here. `p`: against the middle of everything; `px`: what a pixel covers
fn behind_rock(p: vec3f, k: i32, px: f32) -> f32 {
  let b = o.boxes[k];
  let to = (p - b.middle.xyz)*b.middle.w;
  let q = vec3f(dot(to, b.right.xyz), dot(to, b.up.xyz), dot(to, b.to.xyz));
  if max(abs(q.x), abs(q.y)) > 0.998 || q.z < -1. { return 1.; }
  let at = vec2f(0.5 + 0.5*q.x, 0.5 - 0.5*q.y);
  let deep = min(0.5 + 0.5*q.z, 1.);
  // how far away is what hides the lamp? The farther, the softer its edge
  var sum = 0.;
  var all_ = 0.;
  let look = 0.012*8.*b.middle.w*0.5 + 2./DARK;
  for (var i = 0; i < 6; i++) {
    let a = f32(i)*2.39996;
    let r = sqrt((f32(i) + 0.5)/6.)*look;
    let i_ = vec2i(clamp((at + r*vec2f(cos(a), sin(a)))*DARK, vec2f(0.), vec2f(DARK - 1.)));
    let d = textureLoad(dark_t, i_, k, 0);
    if d < deep - 0.0005 { sum += d; all_ += 1.; }
  }
  if all_ == 0. { return 1.; }
  let far = max(0.5 + 0.5*q.z - sum/all_, 0.); // of twice the half size
  let soft = max(max(0.0065*far, 0.35*px*b.middle.w), 1.1/DARK);
  var lit_ = 0.;
  for (var i = 0; i < 10; i++) {
    let a = f32(i)*2.39996 + 0.7;
    let r = sqrt((f32(i) + 0.5)/10.)*soft;
    lit_ += textureSampleCompareLevel(dark_t, darker, at + r*vec2f(cos(a), sin(a)), k, deep);
  }
  return lit_/10.;
}
// What sand has piled up beside them (`drifts.rs`): how much higher it lies, how that rises along both ways, and how much of
// the sky one sees from there
fn drift(p: vec2f) -> vec4f {
  var sum = vec4f(0., 0., 0., 1.);
  for (var k = 0; k < i32(o.many.x); k++) {
    let w = o.wide[k];
    let at = (p - w.xy)*w.z;
    if all(at > vec2f(0.)) && all(at < vec2f(w.w)) {
      let t = textureSampleLevel(sand_t, smooth_, at, k, 0.);
      sum = vec4f(sum.xyz + t.xyz, sum.w*t.w);
    }
  }
  return sum;
}
// The share of the lamp that all of them leave
fn beside_rock(p: vec3f, px: f32) -> f32 {
  var left = 1.;
  for (var k = 0; k < i32(o.many.x); k++) {
    if left > 0. { left *= behind_rock(p, k, px); }
  }
  return left;
}
