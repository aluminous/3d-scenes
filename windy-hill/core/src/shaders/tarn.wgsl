// the world upside down
@group(2) @binding(0) var t_refl: texture_2d<f32>;
// is there one?
override MIRROR: bool;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32) -> V {
  var out: V;
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  out.W = TARN + vec3f(q.x*44.0, 0.0, q.y*44.0);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

fn pads(w: vec2f, p: vec2f, S: f32, seed: i32, nr: f32, c: ptr<function, vec3f>, on: ptr<function, f32>, ink: ptr<function, f32>) {
  let i = vec2i(floor(p/S));
  let q = pad_in(i, S, seed);
  if q.z <= 0.0 {
    return;
  }
  let v = p - q.xy;
  let l = length(v);
  let a = mod1(atan2(v.y, v.x) - q.w + 9.4248, 6.2832) - 3.1416;
  let fw = max(fwidth(l), 0.002);
  let R = q.z*(1.0 + 0.035*sin(a*5.0 + q.w) + 0.02*sin(a*11.0));
  let nt = sstep(-fw, fw, abs(a)*l - l*0.20 - 0.004);
  let in_ = sstep(fw, -fw, l - R)*nt;
  // underneath, the pad darkens the water toward us
  let sh = sstep(R*1.25, R*0.9, length(v + normalize(w - F.cam.xz)*R*0.10));
  (*c) *= 1.0 - 0.45*sh*(1.0 - in_)*(1.0 - (*on));
  let r = h3(vec3i(i, 2), seed);
  let ve = abs(fract(a*1.75 + 0.5) - 0.5)/1.75*l;
  var g = mix(vec3f(0.30, 0.46, 0.18), vec3f(0.47, 0.60, 0.22), step(0.5, r.x));
  g = mix(g, vec3f(0.62, 0.50, 0.22), step(0.90, r.y));
  g *= 0.88 + 0.16*step(0.0, sin(a + 0.6)) + 0.12*sstep(R*0.80, R*0.94, l);
  g *= 1.0 - 0.22*cov(ve, 0.006, fw)*nr*step(0.06, l);
  (*c) = mix((*c), g, in_);
  (*on) = max((*on), in_);
  (*ink) = max((*ink)*(1.0 - in_), in_*cov(abs(l - R*0.985), 0.006 + fw*0.35, fw)*0.85);
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let p = frag.W.xz;
  let T = tarn_at(p);
  if T > 3.0 {
    discard;
  }
  let d = distance(frag.W, F.cam.xyz);
  let t = F.cam.w;
  let px = d*F.right.w;
  let V_ = (F.cam.xyz - frag.W)/d;
  let uv = frag.pos.xy*F.res.zw;
  // still, but for patches where the wind comes down, and a ring now and then where something has touched it
  let gu = sstep(0.10, 0.75, wind_at(p*1.6).z);
  let n1 = textureSample(t_noise, s_noise, p/vec2f(5.3, 2.9) + vec2f(-t*0.018, t*0.011)).x;
  let n2 = textureSample(t_noise, s_noise, p/vec2f(1.9, 1.1) + vec2f(t*0.05, t*0.03)).z;
  let n3 = textureSample(t_noise, s_noise, p/17.0 + t*0.004).z;
  var s = (vec2f(n1, textureSample(t_noise, s_noise, p/vec2f(4.1, 3.3) + 0.4 - t*0.014).z) - 0.5)*0.018*(0.35 + gu) + (vec2f(n2, textureSample(t_noise, s_noise, p/1.7 + t*0.04).x) - 0.5)*0.020*gu*sstep(0.10, 0.03, px);
  let ri = vec2i(floor(p/8.0));
  let rr = h3(vec3i(ri, i32(floor(t/6.5 + h3(vec3i(ri, 3), 19).x))), 17);
  let ra = fract(t/6.5 + h3(vec3i(ri, 3), 19).x)*6.5;
  let rv = p - (vec2f(ri) + 0.5 + (rr.xy - 0.5)*0.35)*8.0;
  let rl = length(rv);
  var rg = 0.0;
  if rr.z < 0.55 {
    let w = ra*0.62 - rl;
    rg = sin(w*17.0)*sstep(0.0, 0.12, w)*sstep(1.1, 0.2, w)*exp(-ra*0.55)*sstep(2.9, 2.0, rl);
    s += rv/max(rl, 0.05)*rg*0.030;
  }
  // and what a finger has stirred. The side that falls away from us mirrors the light over the horizon. Along the bank the texture
  // holds grass
  var glint = 0.0;
  if T < -0.2 {
    let g = stirred(p).zw;
    let steep = length(g);
    s -= g*0.8/(1.0 + 6.0*steep);
    let up = 0.4*steep - dot(g, normalize(p - F.cam.xz));
    glint = sstep(-1.0, 1.0, (up - 0.085 - 0.12*(n2 - 0.5))/(0.008 + px*3.0))*sstep(0.01, 0.05, steep);
  }
  let F_ = mix(0.13, 1.0, pow(max(1.0 - V_.y, 0.0), 3.6));
  let al = dot(s, normalize(p - F.cam.xz));
  let ac = dot(s, F.right.xz);
  let q = vec2f(uv.x + ac*0.35*sstep(0.0, 0.03, min(uv.x, 1.0 - uv.x)), 1.0 - uv.y + al*1.9);
  let sky = mix(F.c_hor.xyz, F.c_mid.xyz, sstep(0.02, 0.35, V_.y + al*2.0));
  var r: vec3f;
  if MIRROR {
    r = textureSampleLevel(t_refl, s_clamp, clamp(q, vec2f(0.002), vec2f(0.998)), 0.0).xyz;
  } else {
    r = sky;
  }
  // far off, roughened water only holds the colour of the sky
  r = mix(r, sky, 0.25*gu*sstep(0.02, 0.10, px));
  // the bottom, where one can look down to it
  let dep = select(0.05, 0.12 + min(2.4, -T*0.24), T < 0.0);
  var b = mix(vec3f(0.50, 0.44, 0.30), vec3f(0.36, 0.36, 0.24), sstep(0.45, 0.5, textureSample(t_noise, s_noise, p/2.3).z));
  if px < 0.02 && dep < 0.9 {
    var id: vec2i;
    var nb: vec2i;
    var e: f32;
    var g: vec2f;
    let S = vec2f(0.15, 0.12);
    plates2((p + s*3.0 + 0.02*sin(p.yx*31.0))/S, S, 63, &id, &nb, &e, &g);
    let k = h3(vec3i(id, 1), 64);
    let o = step(k.x, 0.42)*sstep(0.012, 0.030, e)*sstep(0.9, 0.3, dep)*sstep(0.02, 0.012, px);
    b = mix(b, mix(vec3f(0.45, 0.42, 0.34), vec3f(0.66, 0.61, 0.50), k.y), o*0.7);
  }
  let deep = mix(vec3f(0.10, 0.22, 0.20), vec3f(0.16, 0.34, 0.31), n3);
  let lit = mix(0.35, 1.0, shadow_at(frag.W))*mix(0.4, 1.0, cloud_shade(p));
  let un = light(mix(b, deep, 1.0 - exp(-dep*1.7)), lit*0.75);
  var on = 0.0;
  var ink = 0.0;
  let nr = sstep(0.02, 0.008, px);
  var c = mix(un, r*vec3f(0.90, 0.94, 0.96), F_);
  // thin pale lines where the surface breaks the picture, and along the bank
  let ln = textureSampleLevel(t_noise, s_noise, p/vec2f(5.3, 2.9) + vec2f(-t*0.018, t*0.011), 3.4).x;
  c = mix(c, r*1.10 + 0.06, cov(abs(ln - 0.60), 0.006, fwidth(ln)*1.2 + 0.002)*gu*0.42*sstep(0.02, 0.012, px*0.4)*sstep(0.22, 0.10, V_.y));
  c += max(rg, 0.0)*0.10*F.c_sun.xyz;
  c = mix(c, F.c_hor.xyz, glint*0.42);
  let ft = max(fwidth(T), 0.004);
  c = mix(c, r*1.08 + 0.05, cov(abs(T + 0.10 + 0.12*(n2 - 0.5)), 0.02, ft)*0.6);
  // lilies are lit things lying on the mirror
  var pc = c;
  var pi = 0.0;
  pads(p, p, 1.35, 71, nr, &pc, &on, &pi);
  pads(p, p + 0.4, 0.74, 72, nr, &pc, &on, &pi);
  if on > 0.0 {
    c = mix(c, mix(light(pc, lit), r, 0.16*F_), on);
  } else {
    c = pc;
  }
  ink = pi;
  c = mix(c, F.c_ink.xyz*0.5 + c*0.2, ink);
  out = put(c, vec3f(0.0, 1.0, 0.0), 0.35);
  return out;
}
