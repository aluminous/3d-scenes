// Pen strokes that run with the slope, for hillsides at a distance
fn dash(u: vec2f, S: vec2f, seed: i32, dens: f32, fw: vec2f) -> f32 {
  let q = u/S;
  let i = vec2i(floor(q));
  let r = h3(vec3i(i, 0), seed);
  let s = h3(vec3i(i, 1), seed);
  var d = u - (vec2f(i) + vec2f(0.5, 0.25 + 0.5*r.y))*S;
  d.y -= d.x*(s.x - 0.5)*0.16 + d.x*d.x*(s.y - 0.5)/S.x*0.5;
  // as wide as the pen, whatever the distance
  let l = S.x*(0.10 + 0.36*r.z*r.z);
  let t = min(max(fw.y*(0.35 + 0.45*s.z), S.y*0.022), S.y*0.14);
  let k = d.x/l;
  return step(r.x, dens)*cov(d.x, l, fw.x)*cov(d.y, t*sqrt(max(0.0, 1.0 - k*k)), fw.y);
}

fn dashes(p: vec2f, h: f32) -> f32 {
  let u = lay(p, h);
  let fw = max(vec2f(abs(dpdx(u.x)) + abs(dpdy(u.x)), abs(dpdx(u.y)) + abs(dpdy(u.y))), vec2f(0.01));
  let bare = sstep(0.40, 0.52, textureSample(t_noise, s_noise, p/210.0 + 0.3).z);
  return max(dash(u, vec2f(19.0, 8.5), 31, 0.46*bare, fw), dash(u + vec2f(7.0, 3.0), vec2f(52.0, 17.0), 32, 0.5, fw));
}
