// What hangs in the air round the visitor: dust and seeds by day, fireflies at night
const FLIES = 520u;

struct Mote {
  at: vec3f,
  // two of its chances
  s: vec3f,
  // 0 by day, 1 at night
  night: f32,
  // how bright a firefly is at the moment
  bright: f32,
}

fn mote_at(i: u32) -> Mote {
  let r = rnd3(vec3i(i32(i), 7, 3));
  let s = rnd3(vec3i(i32(i), 17, 9));
  let nt = sstep(0.08, 0.18, F.sun.w);
  let box = vec3f(46.0, 9.0, 46.0);
  var p = r*box;
  let t1 = p.xz + F.wind.xy*F.wind.w*(0.35 + 0.3*s.x)*mix(1.0, 0.08, nt);
  p.x = t1.x;
  p.z = t1.y;
  p += vec3f(sin(F.cam.w*(0.3 + s.y) + s.z*6.0), sin(F.cam.w*(0.5 + s.x) + s.y*6.0)*0.6, cos(F.cam.w*(0.35 + s.z) + s.x*6.0))*mix(0.6, 1.3, nt);
  let t2 = mod2v(p.xz - F.cam.xz, box.xz) - box.xz*0.5 + F.cam.xz;
  p.x = t2.x;
  p.z = t2.y;
  let tq = p.xz - TARN.xz;
  p.y = max(h_grad(p.xz).x, select(-40.0, TARN.y, dot(tq, tq) < 900.0)) + 0.3 + mod1(p.y, box.y)*mix(1.0, 0.28, nt);
  return Mote(p, s, nt, pow(sat(sin(F.cam.w*(0.8 + s.x) + s.y*30.0)*0.5 + 0.5), 3.0));
}
