// Chance, and what a single grain of sand is like. Every shader knows this.
fn stir(p: vec2i, k: u32) -> u32 {
  var n = (bitcast<u32>(p.x)*0x8da6b343u) ^ (bitcast<u32>(p.y)*0xd8163841u) ^ (k*0xcb1ab31fu);
  n = (n ^ (n >> 13u))*0x5bd1e995u;
  n = (n ^ (n >> 15u))*0x5bd1e995u;
  return n ^ (n >> 13u);
}
fn hash(p: vec2i, k: u32) -> f32 { return f32(stir(p, k) & 0xffffu)/65535.; }
// three numbers at once, not as fine
fn thirds(n: u32) -> vec3f { return vec3f(vec3u(n, n >> 10u, n >> 20u) & vec3u(1023u))/1023.; }
fn three(p: vec2i, k: u32) -> vec3f { return thirds(stir(p, k)); }

// ───── turning things: x, y, z and w of a quaternion ─────

fn any_turn(h: vec3f) -> vec4f {
  let a = h.yz*6.2831853;
  return vec4f(sqrt(1. - h.x)*vec2f(sin(a.x), cos(a.x)), sqrt(h.x)*vec2f(sin(a.y), cos(a.y)));
}
fn turn(q: vec4f, v: vec3f) -> vec3f { return v + 2.*cross(q.xyz, cross(q.xyz, v) + q.w*v); }
fn turn_back(q: vec4f, v: vec3f) -> vec3f { return turn(vec4f(-q.xyz, q.w), v); }

// ───── a grain: twelve flat faces cut off a ball, as quartz breaks. The more it is worn, the more of the ball is left ─────

const FACES = 12u;
// The way a face looks, and how far it is from the middle. The ball is 1
fn face(own: vec2i, k: u32, worn: f32) -> vec4f {
  let s = vec2f(vec2u(k, k >> 1u) & vec2u(1u))*2. - 1.;
  let v = vec3f(0., 0.5257*s.x, 0.8507*s.y);
  let axis = k >> 2u;
  let even = select(select(v.yzx, v.zxy, axis == 1u), v, axis == 0u);
  let h = three(own, 40u + k);
  let far = hash(own, 60u + k);
  return vec4f(normalize(even + 0.9*(h - 0.5)), mix(0.46 + 0.46*far, 0.86 + 0.14*far, worn));
}
// `wide`: how many millimeters from side to side. The large ones hit hard and are worn round, the small ones are chips that
// stay sharp. Few of all, less than one in twelve, are really round
fn worn(own: vec2i, wide: f32) -> f32 { return clamp(0.10 + 0.24*log2(wide/0.2) + 0.55*(hash(own, 4u) - 0.5), 0., 0.80); }
// Few are as thick as they are long, and chips are flakes and splinters
fn sides(own: vec2i, wide: f32) -> vec3f {
  let h = three(own, 2u);
  return mix(vec3f(1.15, 0.70 + 0.26*h.y, 0.42 + 0.26*h.x), vec3f(1.12, 0.96, 0.66 + 0.26*h.x), smoothstep(0.10, 0.19, wide));
}
struct Struck {
  near: f32, far: f32, // where a line goes in and out. Not at all if far < near
  face: vec3f, back: vec3f, // which way the surface looks there
  next: vec4f, // the face that comes second where it goes in, and how much later
}
// Where a line meets a grain, in the grain's own directions and radii
fn strike(own: vec2i, o: vec3f, d: vec3f, worn: f32) -> Struck {
  let a = dot(d, d);
  let b = dot(o, d)/a;
  let r = b*b - (dot(o, o) - 1.)/a;
  var s = Struck(1., 0., vec3f(0., 0., 1.), vec3f(0., 0., 1.), vec4f(0., 0., 1., 9.));
  if r <= 0. { return s; }
  let half_ = sqrt(r);
  s.near = -b - half_;
  s.far = half_ - b;
  s.face = o + d*s.near;
  s.back = o + d*s.far;
  var second = -9.;
  for (var k = 0u; k < FACES; k++) {
    let f = face(own, k, worn);
    let along = dot(f.xyz, d);
    let t = (f.w - dot(f.xyz, o))/along;
    if along < 0. {
      if t > s.near {
        second = s.near;
        s.next = vec4f(s.face, 0.);
        s.near = t;
        s.face = f.xyz;
      } else if t > second {
        second = t;
        s.next = vec4f(f.xyz, 0.);
      }
    } else if t < s.far {
      s.far = t;
      s.back = f.xyz;
    }
  }
  s.next.w = s.near - second;
  return s;
}
// Where a line that is already inside comes out: which way the surface looks there
fn leave(own: vec2i, o: vec3f, d: vec3f, worn: f32) -> vec3f {
  let a = dot(d, d);
  let b = dot(o, d)/a;
  var far = sqrt(max(b*b - (dot(o, o) - 1.)/a, 0.)) - b;
  var back = o + d*far;
  for (var k = 0u; k < FACES; k++) {
    let f = face(own, k, worn);
    let along = dot(f.xyz, d);
    let t = (f.w - dot(f.xyz, o))/along;
    if along > 0. && t < far {
      far = t;
      back = f.xyz;
    }
  }
  return back;
}
struct Stuff {
  color: vec3f, // against that of all sand
  clear: f32,   // how much light goes through it
  rough: f32,   // its faces: like glass, or frosted
}
// Nearly all of it is quartz: most with a coat of iron, honey-colored, or red where that is thick; many clear or milky. One
// in a hundred is dark ore. `h`: three random numbers
fn stuff(h: vec3f, dark: bool) -> Stuff {
  var s = Stuff(mix(vec3f(0.78, 0.66, 0.52), vec3f(1.28, 1.16, 0.95), h.y), 0.15, mix(0.10, 0.42, smoothstep(0.50, 0.88, h.z)));
  if h.x > 0.55 { s.color = mix(vec3f(1.15, 1.35, 1.6), vec3f(1.45, 1.75, 2.2), h.y); s.clear = 1.; }
  if h.x > 0.86 { s.color = vec3f(1.55, 2.0, 2.6); s.clear = 0.3; }
  if h.x < 0.05 { s.color = vec3f(1.0, 0.58, 0.32); s.clear = 0.5; }
  if dark { s.color = vec3f(0.22, 0.24, 0.30); s.clear = 0.; }
  return s;
}
