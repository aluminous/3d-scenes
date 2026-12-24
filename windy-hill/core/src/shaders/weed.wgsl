struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  @location(1) W: vec3f,
  @location(2) @interpolate(flat) K: vec4f,
  @location(3) @interpolate(flat) C: vec3f,
}

// Twelve leaves, four corners each
@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) instance: u32) -> V {
  let g = grown[field.first + instance];
  var root = bitcast<vec3f>(g.a.xyz);
  let ii = i32(g.a.w & 255u);
  let tile = vec2i(vec2u(g.a.w >> 8u, g.a.w >> 20u) & vec2u(4095u)) - 2048;
  let sz = bitcast<f32>(g.b.x);
  let wi = unpack2x16float(g.b.y);
  let kind = i32(g.b.z & 3u);
  let lit = bitcast<f32>(g.b.w);
  let s = rnd3(vec3i(ii + 99, tile.x + 31, tile.y + 817));
  let d = distance(root, F.cam.xyz);
  let leaf = i32(vi >> 2u);
  let q = vec2f(f32(vi & 1u)*2.0 - 1.0, f32((vi >> 1u) & 1u));
  let fi = f32(leaf);
  var dir: vec3f;
  let up = vec3f(0, 1, 0);
  var len: f32;
  var wid: f32;
  var tilt: f32;
  let rl = rnd3(vec3i(ii*13 + leaf, tile.x + 5, tile.y + 6));
  // clover: three round leaves on each of four stalks
  if kind == 0 {
    let st = floor(fi/3.0);
    var a = st*2.4 + s.z*6.28;
    let o = vec2f(cos(a), sin(a))*(0.035 + 0.045*fract(st*0.61 + s.x))*sz;
    let t1 = root.xz + o;
    root.x = t1.x;
    root.z = t1.y;
    root.y += (0.07 + 0.06*fract(st*0.37 + s.y))*sz;
    a += mod1(fi, 3.0)*2.094;
    dir = vec3f(cos(a), 0.12, sin(a));
    len = 0.046*sz;
    wid = 0.027*sz;
    tilt = 0.1;
  } else if kind == 1 {
    var a = fi*2.4 + s.z*6.28;
    tilt = 0.35 + 0.75*rl.x;
    dir = vec3f(cos(a), tilt, sin(a));
    len = (0.13 + 0.09*rl.y)*sz;
    wid = 0.020*sz;
  } else {
    var a = fi*2.4 + s.z*6.28;
    tilt = 0.45 + 0.8*rl.x;
    dir = vec3f(cos(a), tilt, sin(a));
    len = (0.10 + 0.09*rl.y)*sz;
    wid = 0.040*sz;
  }
  dir = normalize(dir);
  let sd = normalize(cross(dir, up));
  let nl = cross(sd, dir);
  var P = root + dir*len*q.y + sd*wid*q.x;
  P.y -= len*select(0.55, 0.1, kind == 0)*q.y*q.y;
  let t2 = P.xz + (wi*0.12 + F.wind.xy*sin(F.cam.w*3.0 + s.z*9.0 + fi)*0.02)*len*4.0*q.y;
  P.x = t2.x;
  P.z = t2.y;
  var out: V;
  out.pos = clip(F.vp*vec4f(P, 1.0));
  out.W = P;
  out.U = q;
  out.K = vec4f(f32(kind), d, rl.z, s.x);
  let nd = dot(normalize(nl + vec3f(0.0, 0.4, 0.0)), F.sun.xyz);
  var c = select(select(vec3f(0.30, 0.43, 0.13), vec3f(0.44, 0.54, 0.15), kind == 1), vec3f(0.34, 0.47, 0.13), kind == 0);
  c = mix(c, vec3f(0.56, 0.50, 0.20), step(0.93, rl.z));
  c *= select(select(0.74, 1.0, nd > 0.2), 1.22, nd > 0.55);
  out.C = light(c, lit*sstep(-0.1, 0.15, nd));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let y = frag.U.y;
  let pr = select(sin(3.1416*pow(clamp(y, 0.0, 1.0), select(0.62, 0.75, frag.K.x < 1.5))), sqrt(max(0.0, 1.0 - pow(abs(y*2.0 - 1.0), 2.4))), frag.K.x < 0.5);
  let x = abs(frag.U.x)/max(pr, 0.001);
  if x > 1.0 || pr < 0.05 {
    discard;
  }
  let nr = sstep(11.0, 3.0, frag.K.y);
  var c = frag.C*select(0.84, 1.0, frag.U.x > 0.0);
  // the pale chevron of clover
  if frag.K.x < 0.5 {
    c = mix(c, c*1.22 + 0.03, sstep(0.10, 0.05, abs(y - 0.55 + abs(frag.U.x)*0.25))*nr*0.8);
  }
  c *= 1.0 - 0.50*sstep(0.16, 0.03, abs(frag.U.x))*nr*step(0.5, frag.K.x);
  c *= 1.0 - 0.62*sstep(0.70, 0.95, x)*mix(0.5, 1.0, nr);
  out = put(fog_it(c, frag.W), vec3f(0, 1, 0), 0.0);
  return out;
}
