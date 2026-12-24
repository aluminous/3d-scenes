// What moves through grass and water leaves something behind: blades swing back, rings run out. This works it out in small steps of
// time, for a square round the visitor. A cell has a number in the world, and lies in the texture where that number falls when the
// texture is laid out over the world again and again. So nothing has to be moved along with the visitor.
// A cell of grass: how far the blades are pushed over there (two), how fast that changes (two). Of water: its height, how fast that
// changes, how steep it is (two).
struct Stir {
  // the cell in the middle, now and when the texture was written
  middle: vec2i,
  before: vec2i,
  // what moves through, a finger and the visitor: from, to
  ways: array<vec4f, 2>,
  // how firmly each does
  firm: vec2f,
  // seconds in this step
  dt: f32,
  // how deep a finger presses into the water, in metres
  press: f32,
}
@group(0) @binding(0) var<uniform> S: Stir;
@group(0) @binding(1) var t_was: texture_2d<f32>;
@group(0) @binding(2) var t_is: texture_storage_2d<rgba16float, write>;

// `stir.rs` has the same: cells along a side, metres to a cell
const N = 512;
const CELL = 0.1;
// how fast a ring runs, how wide a finger presses
const PACE = 1.0;
const WIDE = 0.25;

fn was(i: vec2i) -> vec4f {
  // what was too far away is at rest
  if any(abs(i - S.before) >= vec2i(N/2)) {
    return vec4f(0.0);
  }
  return textureLoad(t_was, i & vec2i(N - 1), 0);
}

// from the nearest point of a way to here
fn beside(way: vec4f, p: vec2f) -> vec2f {
  let v = way.zw - way.xy;
  return p - way.xy - v*clamp(dot(p - way.xy, v)/max(dot(v, v), 0.000001), 0.0, 1.0);
}

// springs that take their neighbours along a little
fn blades(p: vec2f, a: vec4f, round: vec2f) -> vec4f {
  var o = a.xy;
  var v = (a.zw + (round*60.0 - o*48.0)*S.dt)*exp(-3.0*S.dt);
  o += v*S.dt;
  for (var k = 0; k < 2; k++) {
    let r = beside(S.ways[k], p);
    let q = S.firm[k]*exp(-dot(r, r)*select(5.0, 1.6, k == 0));
    let on = S.ways[k].zw - S.ways[k].xy;
    // aside, and a little along
    let to = (r/(length(r) + 0.05)*1.5 + on/(length(on) + 0.05)*0.6)*q;
    let hold = q*(1.0 - exp(-30.0*S.dt));
    o = mix(o, to, hold);
    v *= 1.0 - hold;
  }
  return vec4f(o, v);
}

// T: metres to the bank, below 0. h: how high the water is to the right, left, front and back
fn water(p: vec2f, a: vec2f, h: vec4f, T: f32) -> vec4f {
  // how the pressure here differs from that round it
  let r = beside(S.ways[0], p);
  let s = dot(r, r)/(WIDE*WIDE);
  let press = S.press*(4.0*s - 4.0)/(WIDE*WIDE)*exp(-s);
  let round = (dot(h, vec4f(1.0)) - 4.0*a.x)/(CELL*CELL);
  let v = (a.y + (round + press)*PACE*PACE*S.dt)*exp(-(0.5 + 5.0*smoothstep(-0.9, -0.2, T))*S.dt);
  return vec4f(a.x + v*S.dt, v, (h.xz - h.yw)/(2.0*CELL));
}

@compute @workgroup_size(8, 8)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let at = vec2i(id.xy);
  let i = S.middle + ((at - S.middle + N/2) & vec2i(N - 1)) - N/2;
  let p = (vec2f(i) + 0.5)*CELL;
  let x = vec2i(1, 0);
  let a = was(i);
  let r = was(i + x);
  let l = was(i - x);
  let f = was(i + x.yx);
  let b = was(i - x.yx);
  let T = tarn_at(p);
  // a strip along the bank stays at rest, so that grass and water do not see each other
  var next = vec4f(0.0);
  if T > 0.0 {
    next = blades(p, a, r.xy + l.xy + f.xy + b.xy - 4.0*a.xy);
  } else if T < -0.15 {
    next = water(p, a.xy, vec4f(r.x, l.x, f.x, b.x), T);
  }
  textureStore(t_is, at, next);
}
