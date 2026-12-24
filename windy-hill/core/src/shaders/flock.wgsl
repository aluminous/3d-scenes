// Starlings at dusk. Together they are a sheet that flies a figure of eight, folds and stretches, and is darkest where it is seen from
// its edge. Each one keeps its place in it only loosely: it flies as those round it do, without touching them. Now and then a hawk
// comes through.
struct Turn {
  // what they circle over, and how fast that moves
  home: vec3f,
  drift: vec3f,
  // the hawk, and how much they fear it
  hawk: vec4f,
  // to the right for the visitor: x, z
  right: vec2f,
  // seconds since the beginning, and in this step
  time: f32,
  dt: f32,
  count: u32,
  // 1: put all of them in their places
  fresh: u32,
}
@group(0) @binding(0) var<uniform> S: Turn;
@group(0) @binding(1) var<storage, read> was: array<Starling>;
@group(0) @binding(2) var<storage, read_write> now: array<Starling>;

// `starlings.rs` has the same: after so many seconds everything that goes to and fro is where it began
const LONG = 900.0;
// those before and after a bird in the buffer are near it in the sheet as well: so many of them it minds
const ROUND = 96;

fn chance(a: u32) -> vec3f {
  var v = vec3u(a, a ^ 0x5bd1e995u, a*7u + 3u)*1664525u + 1013904223u;
  v.x += v.y*v.z;
  v.y += v.z*v.x;
  v.z += v.x*v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y*v.z;
  v.y += v.z*v.x;
  v.z += v.x*v.y;
  return vec3f(v)/2147483647.5 - 1.0;
}

// to and fro `times` in that long time
fn swing(times: f32, t: f32, late: f32) -> f32 {
  return sin(t*times*6.2831853/LONG + late);
}

// the place of a bird: a goes along the sheet, b across it, each from -1 to 1
fn place(a: f32, b: f32, t: f32) -> vec3f {
  let long = 1.7 + 0.9*swing(29.0, t, 0.0);
  let u = t + a*long;
  let way = vec3f(38.0*swing(35.0, u, 0.0), 0.0, 19.0*swing(70.0, u, 0.7));
  let fold = 4.6*swing(110.0, t, a*2.3) + 1.8*swing(173.0, t, a*3.7);
  // turned about its length it shows now its breadth, now its edge
  let turn = 1.6*swing(47.0, t, a*1.1) + 0.8*swing(97.0, t, a*2.6 + 1.0);
  let up = fold + b*10.0*cos(turn);
  let deep = 9.0*swing(83.0, t, 2.0 - a*2.2) + b*10.0*sin(turn);
  let p = way + vec3f(0.0, up, deep);
  return S.home + vec3f(p.x*S.right.x - p.z*S.right.y, p.y, p.x*S.right.y + p.z*S.right.x);
}

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let i = i32(id.x);
  let n = i32(S.count);
  if i >= n {
    return;
  }
  let r = chance(id.x);
  let a = (f32(i) + 0.5)/f32(n)*2.0 - 1.0;
  // fewer toward the edges
  let b = r.x*(0.35 + 0.65*abs(r.y))*sqrt(1.0 - 0.85*a*a);
  let to = place(a, b, S.time) + r.yzx*mix(0.7, 3.5, pow(abs(r.z), 9.0));
  let speed = (place(a, b, S.time + 0.1) - place(a, b, S.time))*10.0 + S.drift;
  var me = was[i];
  if S.fresh == 1u {
    now[i] = Starling(to, r.z*3.1416, speed, 0.0);
    return;
  }
  var near = 0.01;
  var way = vec3f(0.0);
  var off = vec3f(0.0);
  for (var j = max(i - ROUND, 0); j < min(i + ROUND, n); j++) {
    let d = was[j].at - me.at;
    let q = dot(d, d);
    let w = 1.0/(q*q*0.05 + q + 0.5);
    near += w;
    way += was[j].way*w;
    off -= d*max(1.0 - q/1.6, 0.0);
  }
  var push = (way/near - me.way)*2.5 + off*6.0 + (to - me.at)*1.6 + (speed - me.way)*1.2;
  let k = me.at - S.hawk.xyz;
  push += k/(length(k) + 0.1)*exp(-dot(k, k)/120.0)*S.hawk.w;
  push *= min(1.0, 22.0/(length(push) + 0.001));
  var v = me.way + push*S.dt;
  let pace = length(v) + 0.001;
  v *= clamp(pace, 6.0, 19.0)/pace;
  // the turn, seen from above
  let side = (v.z*me.way.x - v.x*me.way.z)/(pace*S.dt*9.8);
  me.at += v*S.dt;
  me.way = v;
  me.bank = mix(me.bank, atan(side), min(1.0, S.dt*6.0));
  // they beat faster when they climb
  me.beat = (me.beat + S.dt*(26.0 + 2.0*v.y + 6.0*r.x)) % 6.2831853;
  now[i] = me;
}
