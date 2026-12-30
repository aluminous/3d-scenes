// What rocks (`outcrops.rs`) do to the light of sand, and of other rock.
// What the lamp sees of them (`cast.rs`): where that begins, and how wide a point is, in meters; then three ways that stand
// square, and 1 / how far it goes along each: to the right and up from the middle, and all the way away from the lamp
struct From_lamp { from_: vec4f, right: vec4f, up: vec4f, to: vec4f }
// Along the same three ways the middle of what such a picture should tell of round the eye, and 1 / how far that goes from there.
// The last two of both: along the light again, for all that it knows
struct From_eye { at: vec4f, sure: vec4f }
const PILES = 10; // for so many of them there is room for a picture of the sand beside it (`piles.rs`)
struct Outcrops {
  boxes: array<From_lamp, 4>, // the finest first, and each round the one before
  eyes: array<From_eye, 4>,
  wide: array<vec4f, PILES>,  // the corner of a picture of the sand beside one of them; 1 / its side; which part of that is in use
  there: array<vec4f, PILES>, // how much of that sand has come, 0 to 1
  many: vec4f,           // how many there are of sand, and of the lamp; how long the longest shadow is, in meters
  full: vec4f,           // for each of the lamp's 1 if there is anything in it
  come: vec4f,           // of four rocks that go over from one kind into another: which share of the pixels shows the new one
}
@group(2) @binding(0) var<uniform> o: Outcrops;
@group(2) @binding(1) var dark_t: texture_depth_2d_array;
@group(2) @binding(2) var nearest_: sampler;
@group(2) @binding(3) var sand_t: texture_2d_array<f32>; // the sand beside some rocks; then what comes first for the lamp

const DARK = 2048.; // points along the side of the lamp's pictures
const SHARED = 16.; // so many of them share one number that tells how far from the lamp the first thing is
// The farther away what hides the lamp, the softer the edge of its shadow: so many meters for each
const SOFT = 0.0065;
// A picture tells of what is so many of its points away, or farther, up to where the next one takes over: there its edge is
// about as soft as a point is wide. So none has to be blurred by many points, and none is too coarse
const SHARP = 0.45/SOFT;
// Whether such a picture knows all that throws a shadow there, 0 to 1: toward its edges less and less, also away from the lamp
// and toward it. It stays where it is for a while, and then all of it goes on at once. So that nobody sees that, what is so far
// from the eye that it would soon be missing counts as if it were
fn within_dark(p: vec3f, b: From_lamp, eye: From_eye) -> f32 {
  let q = p - b.from_.xyz;
  let at = vec3f(dot(q, b.right.xyz), dot(q, b.up.xyz), dot(q, b.to.xyz));
  let own = abs(at - vec3f(0., 0., eye.at.w))*vec3f(b.right.w, b.up.w, eye.sure.w);
  let most = max(own, abs(at - eye.at.xyz)*eye.sure.xyz);
  return sat((0.98 - max(max(most.x, most.y), most.z))/0.08);
}
// Which part of all that is so far away a picture has to tell of. `near`: of what is nearer than it is meant for;
// `ways`: from where on it is meant for, and from where on the next one
fn told(far: vec4f, near: f32, ways: vec2f) -> vec4f {
  let a = clamp(far/(0.8*ways.x) - 0.75, vec4f(0.), vec4f(1.));
  let b = clamp(far/(0.8*ways.y) - 0.75, vec4f(0.), vec4f(1.));
  return select(vec4f(0.), (near + (1. - near)*a)*(1. - b), far > vec4f(0.));
}
// How much of the lamp is hidden there by what picture number `k` tells of. `which`: 1 for that one; `off`: see `beside_rock`;
// `px`: what a pixel covers
fn hidden(p: vec3f, off: vec3f, b: From_lamp, next: f32, near: f32, k: i32, which: vec4f, px: f32) -> f32 {
  let point = b.from_.w;
  let ways = SHARP*vec2f(point, next);
  let q = p + 1.3*point*near*off - b.from_.xyz;
  let at = vec2f(0.5 + 0.5*b.right.w*dot(q, b.right.xyz), 0.5 - 0.5*b.up.w*dot(q, b.up.xyz))*DARK;
  let deep = dot(q, b.to.xyz);
  let long = 1./b.to.w;
  // most of the land has nothing between itself and the lamp, or nothing that this picture has to tell of
  let first = long*dot(textureLoad(sand_t, vec2i(at/SHARED), PILES, 0), which);
  if deep - first <= select(0.6*ways.x, 0., near > 0.) { return 0.; }
  let meter = 0.5*DARK*vec2f(b.right.w, b.up.w); // so many points it has
  // what hides the lamp, and how far away is it?
  var sum = vec2f(0.);
  for (var i = 0; i < 4; i++) {
    let a = f32(i)*1.5708 + 0.4;
    let c = round(at + 3.3*vec2f(cos(a), sin(a)));
    let far = deep - long*textureGather(dark_t, nearest_, c/DARK, k);
    let w = told(far, near, ways);
    sum += vec2f(dot(w, far), dot(w, vec4f(1.)));
  }
  if sum.y < 0.01 { return 0.; }
  let soft = clamp(SOFT*sum.x/sum.y, max(point, 0.35*px), 5.*point)*meter;
  var dark = 0.;
  for (var i = 0; i < 8; i++) {
    let a = f32(i)*2.39996 + 0.7;
    let to = at + sqrt((f32(i) + 0.5)/8.)*soft*vec2f(cos(a), sin(a)) - 0.5;
    let t = fract(to);
    let w = told(deep - long*textureGather(dark_t, nearest_, (floor(to) + 1.)/DARK, k), near, ways);
    dark += mix(mix(w.w, w.z, t.x), mix(w.x, w.y, t.x), t.y);
  }
  return dark/8.;
}
// The share of the lamp that all of them leave. `off`: which way it goes off the rock that the point itself is on, if any
fn beside_rock(p: vec3f, off: vec3f, px: f32) -> f32 {
  if o.many.y == 0. { return 1.; }
  // from the finest to the widest. Written out one by one, as drivers do not like to look up these in a loop
  let a = o.boxes[0];
  let b = o.boxes[1];
  let c = o.boxes[2];
  let d = o.boxes[3];
  let first = 0.6*SHARP/max(o.many.z, 1e-3); // the shadow has to be longer than that for one to be asked at all
  let in_a = within_dark(p, a, o.eyes[0]);
  var dark = 0.;
  if in_a > 0. && o.full.x > 0. { dark = in_a*hidden(p, off, a, b.from_.w, 1., 0, vec4f(1., 0., 0., 0.), px); }
  if dark > 0.99 { return 0.; }
  let in_b = within_dark(p, b, o.eyes[1]);
  if in_b > 0. && o.full.y > 0. && (in_a < 1. || b.from_.w*first < 1.) { dark += in_b*hidden(p, off, b, c.from_.w, 1. - in_a, 1, vec4f(0., 1., 0., 0.), px); }
  if dark > 0.99 { return 0.; }
  let in_c = within_dark(p, c, o.eyes[2]);
  if in_c > 0. && o.full.z > 0. && (in_b < 1. || c.from_.w*first < 1.) { dark += in_c*hidden(p, off, c, d.from_.w, 1. - in_b, 2, vec4f(0., 0., 1., 0.), px); }
  if dark > 0.99 { return 0.; }
  let in_d = within_dark(p, d, o.eyes[3]);
  if in_d > 0. && o.full.w > 0. && (in_c < 1. || d.from_.w*first < 1.) { dark += in_d*hidden(p, off, d, 1e6, 1. - in_c, 3, vec4f(0., 0., 0., 1.), px); }
  return sat(1. - dark);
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
      let come = o.there[k].x;
      sum = vec4f(sum.xyz + come*t.xyz, sum.w*mix(1., t.w, come));
    }
  }
  return sum;
}
