// The outline of the tarn; `land.rs` has the same
const TARN = vec3f(-296.0, 7.6, 216.0);

fn lobes(a: f32) -> f32 {
  return 20.5 + 3.2*sin(a*2.0 + 0.6) + 2.1*sin(a*3.0 + 2.0) + 1.1*sin(a*5.0 + 0.4) + 0.5*sin(a*9.0 + 1.0);
}

fn tarn_at(p: vec2f) -> f32 {
  let d = p - TARN.xz;
  if dot(d, d) > 15000.0 {
    return 99.0;
  }
  let c = cos(0.42);
  let s = sin(0.42);
  let u = (d.x*c + d.y*s)/1.42;
  let v = d.y*c - d.x*s;
  return (length(vec2f(u, v)) - lobes(atan2(v, u)))*1.12;
}

fn on_shore(a: f32, T: f32) -> vec2f {
  let r = T/1.12 + lobes(a);
  let c = cos(0.42);
  let s = sin(0.42);
  let u = r*cos(a)*1.42;
  let v = r*sin(a);
  return TARN.xz + vec2f(u*c - v*s, u*s + v*c);
}
