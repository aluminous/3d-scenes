// What hangs in the air round the visitor: dust and seeds by day, fireflies at night
// How many there are at night, while the sun is low, and by day. `scene.rs` has the same
const FLIES = 520u;
const LOW = 260u;
const DAY = 70u;

struct Mote {
  at: vec3f,
  // one of its chances
  chance: f32,
  // 0: dust, 1: a firefly
  night: f32,
  // how bright a firefly is at the moment
  bright: f32,
  // how much of it can be seen
  there: f32,
}

fn mote_at(i: u32) -> Mote {
  let r = rnd3(vec3i(i32(i), 7, 3));
  let s = rnd3(vec3i(i32(i), 17, 9));
  // at nightfall one after the other vanishes as dust and comes back as a firefly. The two are not in the same place: the wind has
  // carried dust much farther
  let turn = sat(1.5*sstep(0.08, 0.18, F.sun.w) - 0.5*s.y);
  let nt = step(0.5, turn);
  let box = vec3f(46.0, 9.0, 46.0);
  var p = r*box;
  let t1 = p.xz + F.wind.xy*F.wind.w*(0.35 + 0.3*s.x)*mix(1.0, 0.08, nt);
  p.x = t1.x;
  p.z = t1.y;
  p += vec3f(sin(F.cam.w*(0.3 + s.y) + s.z*6.0), sin(F.cam.w*(0.5 + s.x) + s.y*6.0)*0.6, cos(F.cam.w*(0.35 + s.z) + s.x*6.0))*mix(0.6, 1.3, nt);
  let t2 = mod2v(p.xz - F.cam.xz, box.xz) - box.xz*0.5;
  // at the edge of the swarm it goes over to the other side
  var there = abs(2.0*turn - 1.0)*sstep(23.0, 21.0, max(abs(t2.x), abs(t2.y)));
  // some come only when the sun sinks, others only as fireflies
  if i >= LOW {
    there *= nt;
  } else if i >= DAY {
    there *= max(nt, sstep(0.40, 0.30, F.sun.y));
  }
  p.x = t2.x + F.cam.x;
  p.z = t2.y + F.cam.z;
  let tq = p.xz - TARN.xz;
  p.y = max(h_grad(p.xz).x, select(-40.0, TARN.y, dot(tq, tq) < 900.0)) + 0.3 + abs(p.y)*mix(1.0, 0.28, nt);
  return Mote(p, s.z, nt, pow(sat(sin(F.cam.w*(0.8 + s.x) + s.y*30.0)*0.5 + 0.5), 3.0), there);
}
