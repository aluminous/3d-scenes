// A bed of lily pads: at most one to a cell, and it keeps inside it. xy: middle, z: radius (0: none), w: which way its notch points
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
