// Every shader also gets the numbers that `numbers` in shaders.rs lists, such as HALF and HN of the hill.

fn sat(x: f32) -> f32 {
  return clamp(x, 0.0, 1.0);
}

// how much of a pixel p wide is covered by a pen line of half width w whose middle is e away: hairlines fade, they do not break into dots
fn cov(e: f32, w: f32, p: f32) -> f32 {
  return clamp((min(e + 0.5*p, w) - max(e - 0.5*p, -w))/p, 0.0, 1.0);
}

// the same for a line that is a wide on this side of the joint and b on the other, so that a pixel on the thin side still sees its share of the thick one
fn cov2(e: f32, a: f32, b: f32, p: f32) -> f32 {
  return clamp((min(e + 0.5*p, a) - max(e - 0.5*p, -b))/p, 0.0, 1.0);
}

// the noise without derivatives, for vertex shaders
fn nz(p: vec2f) -> vec4f {
  return textureSampleLevel(t_noise, s_noise, p, 0.0);
}

fn pcg(v_in: vec3u) -> vec3u {
  var v = v_in;
  v = v*1664525u + 1013904223u;
  v.x += v.y*v.z;
  v.y += v.z*v.x;
  v.z += v.x*v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y*v.z;
  v.y += v.z*v.x;
  v.z += v.x*v.y;
  return v;
}

fn rnd3(v: vec3i) -> vec3f {
  return vec3f(pcg(vec3u(v)))*(1.0/4294967295.0);
}

fn h_grad(p: vec2f) -> vec3f {
  let g = clamp((p + HALF)/(2.0*HALF), vec2f(0.0), vec2f(0.99999))*HN;
  let i = vec2i(g);
  let f = g - vec2f(i);
  let a = textureLoad(t_height, i, 0).x;
  let b = textureLoad(t_height, i + vec2i(1, 0), 0).x;
  let c = textureLoad(t_height, i + vec2i(0, 1), 0).x;
  let d = textureLoad(t_height, i + vec2i(1, 1), 0).x;
  return vec3f(mix(mix(a, b, f.x), mix(c, d, f.x), f.y), mix(b - a, d - c, f.y)*HN/(2.0*HALF), mix(c - a, d - b, f.x)*HN/(2.0*HALF));
}

fn eye_to(p: vec2f, y: f32) -> f32 {
  return distance(vec3f(p.x, y, p.y), F.cam.xyz);
}

// + kind of path: 0 bare earth, 1 paved
fn mask4(p: vec2f) -> vec4f {
  return textureSampleLevel(t_mask, s_clamp, (p + HALF)/(2.0*HALF), 0.0)*vec4f(8.0, 4.0, 1.0, 1.0);
}

// metres to path, to rock
fn mask_at(p: vec2f) -> vec2f {
  let m = textureSampleLevel(t_mask, s_clamp, (p + HALF)/(2.0*HALF), 0.0).xy;
  return m*vec2f(8.0, 4.0);
}

// gust fronts: two noise layers advected at different speeds. xy = push, z = gust
fn wind_at(p: vec2f) -> vec3f {
  return calm_wind_at(p, 0.0);
}

// calm: from 0 to 1, how much of its trembling is left out
fn calm_wind_at(p: vec2f, calm: f32) -> vec3f {
  let T = F.wind.w;
  let a = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*T)/120.0, calm*3.5).x;
  let b = textureSampleLevel(t_noise, s_noise, (p - F.wind.xy*T*1.4)/37.0 + 0.37, calm*5.0).z;
  let g = sstep(0.40, 0.74, a*0.62 + b*0.38);
  let s = F.wind.z;
  var w = vec3f(F.wind.xy*(0.12 + 0.25*s + g*(0.25 + 1.1*s)), g*(0.35 + 0.9*s));
  // one that was sent off: a front that bends everything and lets it swing back. k: metres behind it
  let k = F.gust.w - dot(p, F.gust.xy) - b*9.0;
  if F.gust.z > 0.0 && k > 0.0 {
    let e = F.gust.z*exp(-k*0.11);
    w += vec3f(F.gust.xy*e*sin(k*0.42)*1.5, e*sat(k*0.5)*0.7);
  }
  return w;
}

// clouds draw their shadows over the land; when the sun is low its light comes in under them
fn under(k: f32) -> f32 {
  return mix(1.0, k, sstep(0.14, 0.50, F.sun.y));
}

fn cloud_shade(p: vec2f) -> f32 {
  let q = p - F.wind.xy*F.cam.w*7.0;
  let n = textureSample(t_noise, s_noise, q/2300.0).x*0.7 + textureSample(t_noise, s_noise, q/760.0).z*0.3;
  return under(sstep(0.60, 0.545, n));
}

// the same shadows over the open country, where they are smaller and a little thinner
fn cloud_far(p: vec2f) -> f32 {
  let q = p - F.wind.xy*F.cam.w*7.0;
  return under(sstep(0.655, 0.625, nz(q/2300.0).x*0.7 + nz(q/760.0).z*0.3));
}

fn cloud_shade_v(p: vec2f) -> f32 {
  let q = p - F.wind.xy*F.cam.w*7.0;
  return under(sstep(0.60, 0.545, nz(q/2300.0).x*0.7 + nz(q/760.0).z*0.3));
}

// how near the border of the detailed ground, where grass thins out. The cliff side has none: there the land ends in air
fn rim_of(p: vec2f) -> f32 {
  return max(max(-p.x, abs(p.y)), mix(p.x, 0.0, sstep(-250.0, -190.0, p.y)*sstep(320.0, 260.0, p.y)));
}

// sand and cliff faces grow nothing
fn bare(p: vec2f, hg: vec3f) -> bool {
  let q = p - TARN.xz;
  return (p.x > 250.0 && (hg.x < -34.0 || hg.y*hg.y + hg.z*hg.z > 1.1)) || (hg.x < 7.66 && dot(q, q) < 2600.0);
}

fn grass_col(a: f32, b: f32, c: f32) -> vec3f {
  var k = mix(vec3f(0.37, 0.55, 0.12), vec3f(0.56, 0.68, 0.14), sstep(0.34, 0.58, a*0.6 + b*0.4));
  k = mix(k, vec3f(0.76, 0.765, 0.17), sstep(0.50, 0.72, c*0.45 + b*0.55));
  return k;
}

// along and across the slope
fn lay(p: vec2f, h: f32) -> vec2f {
  var u = vec2f(dot(p, vec2f(0.966, 0.259)), dot(p, vec2f(-0.259, 0.966)) + h*3.5);
  u.y += 5.0*sin(u.x/61.0) + 2.5*sin(u.x/23.0 + u.y/40.0);
  return u;
}

// seen from afar a meadow is flat tongues of colour lying across the slope. k: how far
fn strokes(c: vec3f, p: vec2f, h: f32, k: f32) -> vec3f {
  let u = lay(p, h);
  let a = nz(u/vec2f(560.0, 170.0)).z*0.6 + nz(u/vec2f(190.0, 56.0) + 0.3).x*0.4;
  let b = nz(u/vec2f(150.0, 34.0) + 0.7).z;
  var q = mix(vec3f(0.46, 0.575, 0.185), vec3f(0.59, 0.68, 0.20), sstep(0.43, 0.45, a));
  q = mix(q, vec3f(0.72, 0.74, 0.24), sstep(0.57, 0.59, a));
  return mix(c, mix(q, q*vec3f(0.80, 0.87, 0.84), sstep(0.62, 0.64, b)), k);
}

// those marks are for hillsides seen along the ground, not from the air
fn grazing(w: vec3f) -> f32 {
  return 1.0 - 0.62*sstep(0.10, 0.42, (F.cam.y - w.y)/distance(w, F.cam.xyz));
}

fn light(alb_in: vec3f, lit: f32) -> vec3f {
  var alb = alb_in;
  alb = mix(alb, dot(alb, vec3f(0.3, 0.59, 0.11))*vec3f(0.82, 1.0, 1.12), 0.62*F.sun.w);
  return alb*mix(F.c_shade.xyz, F.c_sun.xyz, lit);
}

fn fog_amt(d: f32) -> f32 {
  return (1.0 - exp(-d*d/(d + 900.0)/4300.0))*0.93;
}

// air in two steps, as a background painter does it: first everything drifts toward the blue of the air while
// keeping its own light and dark, and only much farther out does it wash into the haze of the horizon
fn fog_it(c_in: vec3f, w: vec3f) -> vec3f {
  var c = c_in;
  let d = distance(w, F.cam.xyz);
  let a = 1.0 - exp(-pow(d/2300.0, 1.85));
  let l = dot(c, vec3f(0.3, 0.59, 0.11));
  c = mix(c, F.c_air.xyz*(0.46 + 1.16*l), a*0.90);
  return mix(c, F.c_fog.xyz, (1.0 - exp(-pow(d/12500.0, 1.7)))*0.94);
}
