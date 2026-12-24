// The cliff and the sea near it
// metres to whatever breaks the water, round the cliff

fn shore_at(p: vec2f) -> f32 {
  let q = (p - vec2f(280.0, -470.0))/vec2f(512.0, 768.0);
  let k = min(q, 1.0 - q);
  return mix(64.0, textureSampleLevel(t_shore, s_clamp, q, 0.0).x*64.0, sstep(0.0, 0.03, min(k.x, k.y)));
}

fn cliff_rock(w: vec3f, n: vec3f, d: f32, ink: ptr<function, f32>) -> vec3f {
  let px = d*F.right.w;
  let a = w.z*0.92 - w.x*0.39;
  let S = vec2f(7.5, 1.7);
  let u = vec2f(a, w.y + 0.34*a + 1.4*sin(a/17.0) + 0.5*sin(a/5.3 + w.y*0.2));
  var id: vec2i;
  var nb: vec2i;
  var e: f32;
  var g: vec2f;
  plates2(u/S, S, 41, &id, &nb, &e, &g);
  let r = h3(vec3i(id, 1), 42);
  let q = h3(vec3i(id, 2), 42) - 0.5;
  let k = sstep(1.3, 0.4, px);
  let v = dot(normalize(n + q*vec3f(0.9, 0.7, 0.9)*k), F.sun.xyz) + (textureSample(t_noise, s_noise, u/vec2f(60.0, 17.0)).z - 0.5)*0.3;
  var c = mix(vec3f(0.36, 0.31, 0.27), vec3f(0.52, 0.47, 0.40), sstep(0.16, 0.20, v));
  c = mix(c, vec3f(0.68, 0.64, 0.53), sstep(0.42, 0.46, v));
  c = mix(c, vec3f(0.82, 0.79, 0.67), sstep(0.68, 0.72, v));
  c *= 0.90 + 0.2*r.x;
  c = mix(c, c*vec3f(1.05, 0.80, 0.68), step(0.93, r.y)*k);
  c = mix(c, vec3f(0.42, 0.49, 0.20), sstep(0.62, 0.66, textureSample(t_noise, s_noise, w.xz/23.0).z + n.y*0.35)*0.8);
  let f = textureSample(t_noise, s_noise, u/vec2f(11.0, 4.3));
  (*ink) = max(cov(e, (0.02 + 0.15*r.z)*sstep(0.34, 0.62, f.x), px)*0.85, cov(abs(f.z - 0.47)*2.2, 0.035*sstep(0.40, 0.60, f.x), max(px, 0.02))*0.5)*k;
  return c;
}

// the turf hangs over the edge in tufts, a ragged fringe that runs down the rock. hg: metres below the edge
fn fringe(w: vec3f, g: vec3f, hg_in: f32, rk: ptr<function, vec3f>, ik: ptr<function, f32>) {
  var hg = hg_in;
  let a = w.z*0.92 - w.x*0.39;
  let f1 = textureSample(t_noise, s_noise, vec2f(a*0.115, 0.3)).z;
  let f2 = textureSample(t_noise, s_noise, vec2f(a*0.62, w.y*0.045)).z;
  let f3 = textureSample(t_noise, s_noise, vec2f(a*2.3, w.y*0.21)).x;
  hg += (f1 - 0.5)*5.0 + (f2 - 0.5)*3.4 + (f3 - 0.5)*0.9;
  let ha = fwidth(hg)*0.7 + 0.03;
  let tf = sstep(4.1 + ha, 4.1 - ha, hg);
  let tg = g*mix(vec3f(0.50, 0.60, 0.52), vec3f(1.0), sstep(0.45, 0.49, f2*0.6 + f3*0.4))*mix(vec3f(1.0), vec3f(1.14, 1.08, 0.92), sstep(0.56, 0.60, f2*0.45 + f3*0.55))*mix(0.62, 1.0, sstep(4.2, 2.2, hg));
  (*rk) = mix((*rk), tg, tf);
  (*ik) = max((*ik)*(1.0 - tf), cov(abs(hg - 4.1), 0.05, ha*1.5)*0.8*step(0.40, f1));
}

fn sand_col(p: vec2f, up: f32) -> vec3f {
  let c = mix(vec3f(0.86, 0.77, 0.56), vec3f(0.93, 0.86, 0.66), sstep(0.45, 0.48, textureSample(t_noise, s_noise, p/vec2f(31.0, 13.0)).z));
  return mix(c*vec3f(0.70, 0.72, 0.70), c, sstep(0.55, 0.75, up + (textureSample(t_noise, s_noise, p/19.0).x - 0.5)*0.8));
}

// noise whose marks keep their size on the page and yet stay put in the world: one octave of scale fades into the next
fn page_noise(p: vec2f, S: vec2f, px: f32, dx: vec2f, dy: vec2f) -> vec4f {
  let k = log2(max(px*5.0, 1.0));
  let i = floor(k);
  let f = sstep(0.2, 0.8, k - i);
  let s = exp2(i);
  return mix(textureSampleGrad(t_noise, s_noise, p/(S*s) + i*0.37, dx/(S*s), dy/(S*s)), textureSampleGrad(t_noise, s_noise, p/(S*s*2.0) + i*0.37 + 0.37, dx/(S*s*2.0), dy/(S*s*2.0)), f);
}

// water near enough to have waves. sd: metres to the shore or a rock
fn sea_near(p: vec2f, d: f32, sd: f32, ink: ptr<function, f32>) -> vec3f {
  // x along the crests, y the way they travel
  let t = F.cam.w;
  let px = d*F.right.w;
  var q = mat2x2f(0.86, -0.51, 0.51, 0.86)*p;
  let dx = dpdx(q);
  let dy = dpdy(q);
  q.x += 5.0*sin(q.y/31.0 + t*0.07);
  let A = page_noise(q + vec2f(0.0, -t*0.9), vec2f(150.0, 46.0), px, dx, dy);
  let B = page_noise(q + vec2f(t*0.4, -t*1.7), vec2f(52.0, 17.0), px, dx, dy);
  let k = A.z*0.60 + B.x*0.40;
  let fw = fwidth(k)*0.8 + 0.004;
  var c = mix(vec3f(0.145, 0.375, 0.50), vec3f(0.20, 0.47, 0.60), sstep(0.40 - fw, 0.40 + fw, k));
  c = mix(c, vec3f(0.29, 0.575, 0.69), sstep(0.55 - fw, 0.55 + fw, k));
  (*ink) = sstep(0.006 + fw, 0.0, abs(k - 0.40))*sstep(0.46, 0.58, B.z)*0.55;
  // the bottom shows through where it is shallow
  let sh = sd + (A.x - 0.5)*16.0 + (B.z - 0.5)*6.0;
  c = mix(c, mix(vec3f(0.17, 0.50, 0.60), vec3f(0.27, 0.63, 0.68), sstep(0.47, 0.50, B.x)), sstep(27.0, 24.0, sh));
  c = mix(c, vec3f(0.42, 0.76, 0.74), sstep(11.0, 9.0, sh));
  // crests catch the light
  let cr = B.x*0.55 + A.x*0.45;
  var cp = page_noise(q*vec2f(1.0, 1.5) + vec2f(t*0.7, -t*2.1), vec2f(58.0, 15.0), px, dx*vec2f(1.0, 1.5), dy*vec2f(1.0, 1.5)).z*0.74 + cr*0.26;
  // white horses run in the gusts
  let gu = sstep(0.40, 0.62, textureSample(t_noise, s_noise, p/610.0 + t*0.0012).x);
  cp -= 0.045*(1.0 - gu);
  c = mix(c, vec3f(0.62, 0.86, 0.90), sstep(0.665 - fw, 0.665 + fw, cr)*0.75);
  c = mix(c, vec3f(0.97, 0.99, 0.98), sstep(0.71 - fw, 0.71 + fw, cp)*0.95);
  // foam: a net that tears as it drifts away from the rock, and lines of surf running in
  if sd < 34.0 {
    let f = q + vec2f(sin(q.y*0.7 + t*0.5), cos(q.x*0.6 + t*0.4))*0.45;
    let S = vec2f(3.1, 1.9);
    var a: vec2i;
    var b: vec2i;
    var e: f32;
    var g: vec2f;
    plates2((f + vec2f(0.0, -t*0.35))/S, S, 51, &a, &b, &e, &g);
    let n = textureSample(t_noise, s_noise, p/27.0 + t*0.004).z;
    let n2 = textureSample(t_noise, s_noise, p/8.3 - t*0.01).x;
    let near = sstep(30.0, 1.0, sd + (n - 0.5)*26.0);
    // where this is a whole number, a line comes in. `spray.rs` has the same for the foot of the rock
    let u = sd/8.5 + t*0.13 + n*1.5;
    let w = fract(u);
    let run = sstep(0.0, 0.05, w)*sstep(0.52, 0.10, w)*sstep(26.0, 9.0, sd);
    let net = cov(e, (0.05 + 0.42*near*near)*(0.55 + 0.9*n2), max(px, 0.05))*sstep(0.10, 0.32, near);
    let solid = sstep(0.50, 0.56, run*0.75 + n2*0.35 + near*0.12) + sstep(2.1, 1.5, sd + (n2 - 0.5)*2.6 + 0.8*sin(t*0.9 + n*9.0));
    let fo = sat(max(net*0.92, solid));
    c = mix(c, mix(c, vec3f(0.55, 0.80, 0.85), 0.75), sat(near*1.2)*0.5);
    c = mix(c, vec3f(0.955, 0.985, 0.975), fo);
    (*ink) *= 1.0 - near;
  }
  return c;
}
