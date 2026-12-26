// How much sand runs over the ground somewhere. It comes from one small piece (`streamers.rs`) that is laid over all of the
// land: bent, and in two sizes that take turns from place to place, or one would see the same again and again.
const PIECE = vec2f(32., 16.); // in meters, along the wind and across
const RUNS = 5.; // how fast it moves over the ground, in meters a second
const MEAN = 0.0975; // of the piece, over many moments (`check slides` looks at it)

// `q`: along the wind, and across, as the sand that is there at time 0 moves
fn moves_with(q: vec2f, t: f32) -> vec2f { return vec2f(q.x - RUNS*t, q.y); }
// How the piece is bent there, and how much of it has its true size
fn bends(q: vec2f) -> vec3f {
  let a = noise(vec2f(q.x/160., q.y/80.)).g - 0.5;
  let b = noise(vec2f(q.x/128., q.y/40. + 0.4)).r - 0.5;
  return vec3f(18.*a, 6.4*b, smoothstep(-0.08, 0.08, noise(vec2f(q.x/320. + 0.2, q.y/110.)).r - 0.5));
}
// How much sand such streamers have in the air over a square meter, against how much the wind can lift. `wide`: over how
// many meters that is the mean of them
fn carries(runs: f32, wide: f32) -> f32 {
  let one = 0.04 + 1.7*runs*runs/(runs*runs + 1.);
  return mix(one, 0.07 + 0.62*min(runs, 2.5), smoothstep(0.2, 2., wide));
}
// How dense it is to the eye, seen from above
const DENSE = 0.06;
// 1 is the mean
fn running(q: vec2f, bends: vec3f, wide: f32) -> f32 {
  let blur = log2(max(wide, 0.05)*16.);
  // From afar one sees only some that are drawn out along the wind: they are to look like silk, not like scratches
  let far = smoothstep(0.2, 0.7, wide);
  let one = bends.z*(1. - far);
  let other = (1. - bends.z)*(1. - far);
  let at = q + bends.xy;
  var sum = 0.;
  if one > 0. { sum += one*textureSampleLevel(streams_t, round_, at/PIECE, blur).r; }
  if other > 0. { sum += other*textureSampleLevel(streams_t, round_, (at*vec2f(0.8, -0.8) + vec2f(11., 5.))/PIECE, blur - 0.3).r; }
  if far > 0. { sum += far*textureSampleLevel(streams_t, round_, (at*vec2f(0.4, -0.8) + vec2f(5., 12.))/PIECE, blur - 0.3).r; }
  // right before us each has threads of its own
  let near_ = 1. - smoothstep(0.1, 0.25, wide);
  if near_ > 0. {
    let fine = textureSampleLevel(streams_t, round_, (at*vec2f(2.3, -3.1) + vec2f(3., 9.))/PIECE, blur + 1.4).r;
    sum *= mix(1., 0.3 + 0.7*fine/MEAN, near_);
  }
  return sum/MEAN;
}
