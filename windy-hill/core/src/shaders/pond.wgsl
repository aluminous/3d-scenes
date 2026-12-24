// The tarn: its outline (`land.rs` has the same) and its lily pads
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

// a bed of lily pads: at most one to a cell, and it keeps inside it. xy: middle, z: radius (0: none), w: which way its notch points
fn pad_in(i: vec2i, S: f32, seed: i32) -> vec4f {
  let r = h3(vec3i(i, 0), seed);
  let q = h3(vec3i(i, 1), seed);
  var c = (vec2f(i) + 0.5)*S;
  let T = tarn_at(c);
  let R = S*(0.17 + 0.17*r.y);
  let bed = sstep(0.50, 0.60, nz(c/31.0 + 0.13).z + 0.10*nz(c/6.0).x)*sstep(-1.2, -2.2, T)*sstep(-13.0, -8.0, T);
  c += (r.yz - 0.5)*(S - 2.0*R)*0.9 + 0.025*S*vec2f(sin(F.cam.w*0.5 + q.x*9.0), cos(F.cam.w*0.43 + q.y*9.0));
  return vec4f(c, select(0.0, R, r.x < bed*0.86), q.z*6.2832);
}
