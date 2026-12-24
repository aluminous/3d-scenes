// Paints the rocks. On the page each pixel once, however many small triangles meet there: the first pass has noted what is in front
// (`lay.wgsl`), and `seen.wgsl` picks the colour up. In the tarn, which is small, straight away

// One of the rocks. The last row of its pose: which stone it is, nothing, nothing, what one unit of its corners measures
struct Copy {
  pose: mat4x4f,
  // chance, palette, brightness, moss
  own: vec4f,
}
@group(2) @binding(1) var<storage, read> copies: array<Copy>;

// how far one pixel to the right and one up lead along the grain, in metres
var<private> dX: vec3f;
var<private> dY: vec3f;

// the noise inside the stone, as coarse as pixels are. `by`: how many times it repeats in a metre
fn inside(p: vec3f, by: vec3f, blur: f32) -> vec4f {
  let x = dX*by;
  let y = dY*by;
  return textureSampleLevel(t_stone, s_repeat, p, log2(96.0) + 0.5*log2(max(dot(x, x), dot(y, y))) + blur);
}

// a face that cuts the block of noise at a slant never shows the same mark twice
const SLANT = mat3x3f(0.8035, 0.5050, -0.3152, -0.0376, 0.5715, 0.8197, 0.5941, -0.6468, 0.4783);

fn ramp4(a: vec3f, b: vec3f, c: vec3f, d: vec3f, v: f32, t: vec3f) -> vec3f {
  let w = vec3f(0.018);
  let k = sstep3v(t - w, t + w, vec3f(v));
  return mix(mix(mix(a, b, k.x), c, k.y), d, k.z);
}

// The colour of a rock at W, where it faces n0. wx, wy: from there to what the next pixels show. `back`: how far it was cut back
// there. `sky`: how open that is, or 2 if the stone does not know
fn colour(W: vec3f, wx: vec3f, wy: vec3f, n0: vec3f, back: f32, sky: f32, copy: u32) -> vec3f {
  let pose = copies[copy].pose;
  let own = copies[copy].own;
  which = u32(pose[0].w);
  // its sizes, and how it is turned
  let S = vec3f(length(pose[0].xyz), length(pose[1].xyz), length(pose[2].xyz));
  let R = mat3x3f(pose[0].xyz/S.x, pose[1].xyz/S.y, pose[2].xyz/S.z);
  let d = distance(W, F.cam.xyz);
  let p1 = d*F.right.w;
  let sc = (S.x + S.y + S.z)/3.0;
  let s = i32(stones[which].flake.w);
  let g0 = normalize(n0*R*S);
  let P = (W - pose[3].xyz)*R/S;
  // where this was in the uncut stone
  let O = P - g0*back*pose[3].w;
  dX = stones[which].grain*(wx*R/S)*sc;
  dY = stones[which].grain*(wy*R/S)*sc;
  var g: vec3f;
  var id: vec3i;
  var nb: vec3i;
  var e: f32;
  plates3(grain(O), stones[which].flake.xyz, s, &id, &nb, &e, &g);
  let e2 = ee;
  // flakes only a pixel or two thick blend into the face
  var A = flake(id);
  let B = flake(nb);
  let T = stones[which].flake.y*sc;
  let k1 = sstep(0.62, 0.22, p1/T);
  let L = stones[which].grain*P*sc;
  let NA = normalize(R*(A.N/S));
  let NB = normalize(R*(B.N/S));
  var N = normalize(mix(n0, NA, k1));
  // the joint, measured along the face, its corners rounded as a pen would
  let gb = g*stones[which].grain;
  let gw = normalize(R*gb);
  let Q = O + gb*e;
  let gn = dot(gw, N);
  let rt = sqrt(max(1.0 - gn*gn, 0.07));
  // > 0: the neighbour stands higher
  let gap = (rise(B, Q, g0) - rise(A, Q, g0))*sc;
  let bl = A.b != B.b;
  // the upright step between two flakes: a face of its own that belongs to the higher one
  // (thinner than a line, it is left to the pen)
  let tilt = dot(gb, g0);
  let wall = step(e, sqrt(max(1.0 - tilt*tilt, 0.06))*0.021*stones[which].flake.y)*step(1.6, abs(gap)/p1)*step(0.1, k1);
  if wall > 0.0 {
    N = normalize(gw - n0*dot(gw, n0))*select(1.0, -1.0, gap > 0.0);
    if gap > 0.0 {
      A = B;
    }
  }
  let rr = stones[which].flake.y*0.42;
  let hh = max(rr - (e2 - e), 0.0)/rr;
  e = (e - hh*hh*rr*0.25)*sc/rt;
  let px = max(length(vec2f(dot(g, dX), dot(g, dY)))/rt, p1*0.6);
  let aa = px*0.6;
  let hb = 0.5*sat(1.0 - e/(px*0.75))*k1*(1.0 - wall);
  N = normalize(mix(N, normalize(mix(n0, NB, k1)), hb));
  A.r = mix(A.r, B.r, hb);
  // stone noise that runs with the grain
  let sd = vec3f(stones[which].flake.w*0.37, stones[which].flake.w*0.19, stones[which].flake.w*0.53) + own.x*7.0;
  let big = sstep(0.7, 1.0, T)*vec3f(1.0);
  let kk = 1.0/clamp(T/0.22, 0.45, mix(1.6, 5.5, big.x));
  let by0 = vec3f(0.045, 0.10, 0.07);
  let by1 = vec3f(0.16, 0.62, 0.34)*kk;
  let by2 = vec3f(0.55, 1.7, 0.95)*kk;
  let by3 = vec3f(1.6, 4.1, 2.5)*kk;
  let f0 = inside(L*by0 + sd.zyx, by0, 0.0);
  let f1 = inside(L*by1 + sd, by1, 0.0);
  let b1 = textureSampleLevel(t_stone, s_repeat, L/(stones[which].flake.xyz*sc)*vec3f(0.13, 0.15, 0.14) + sd*0.31, 2.4);
  let f2 = inside(L*by2 + sd.yzx, by2, 0.0);
  let f3 = inside(L*by3 + sd.zxy, by3, 0.0);
  let eh = h3(id + nb, s + 5);
  let seam = max(sstep(0.05, 0.30, abs(gap)/T), sstep(0.012, 0.06, 1.0 - dot(NA, NB)));
  let brk = sstep(0.34, 0.44, f2.w + 0.30*max(gap, 0.0)/T + select(0.0, 0.2, bl));
  let wi = px*(0.24 + 0.50*eh.x*eh.x) + clamp(gap, 0.0, T)*0.13 + select(0.0, T*0.10*eh.y, bl);
  var ink = cov(e, wi, px*1.12)*seam*brk*k1;
  let sl = dot(gw, F.sun.xyz);
  let nl = dot(N, F.sun.xyz);
  let ws = min(max(gap, 0.0)*max(sl + 0.25, 0.0)/max(nl, 0.30)*1.5, T*1.1);
  let shd = sstep(ws + aa, ws - aa, e)*step(px*0.35, ws)*k1;
  // a worn, paler arris above a drop
  let rim = sstep(T*0.10 + px*1.4, T*0.03, abs(e - T*0.12 - px))*sstep(-0.10, -0.35, gap/T)*sstep(0.45, 0.55, f2.y)*k1;
  // smaller flakes inside some of the large ones: a face needs quiet places too
  let S2 = stones[which].flake.xyz*sc*vec3f(0.40, 0.34, 0.40);
  var r2 = vec3f(0.5);
  var m = N;
  var i2 = 0.0;
  var c2 = 0.0;
  let k2 = sstep(0.55, 0.20, p1/S2.y)*sstep(0.40, 0.50, A.r.y + (f1.x - 0.5)*0.5)*(1.0 - wall);
  if k2 > 0.01 {
    let a = L/S2 + (f2.xyz - 0.5)*0.5 + 0.16*sin(L.yzx/S2*1.9 + sd);
    var h2: vec3f;
    var i: vec3i;
    var j: vec3i;
    var w: f32;
    plates3(a, S2, s + 20, &i, &j, &w, &h2);
    let hw = normalize(R*(h2*stones[which].grain));
    let hn = dot(hw, N);
    let ht = sqrt(max(1.0 - hn*hn, 0.07));
    r2 = h3(i, s + 21);
    let q = h3(i, s + 22) - 0.5;
    let rj = h3(j, s + 21);
    let df = rj.x - r2.x;
    let ad = abs(df);
    let lo = df > 0.0;
    w /= ht;
    let pw = max(length(vec2f(dot(h2, dX), dot(h2, dY)))/ht, p1*0.6);
    m = normalize(N + R*(q*vec3f(0.30, 0.55, 0.70)*k2*stones[which].grain));
    let wt = pw*0.16;
    let ww = wt + pw*0.40*select(rj.y, r2.y, lo) + ad*S2.y*0.10;
    i2 = cov2(w, select(wt, ww, lo), select(ww, wt, lo), pw*1.1)*sstep(0.10, 0.30, ad)*sstep(0.40, 0.50, f2.z*0.6 + f1.w*0.4 + 0.10*ad);
    let w2 = min(max(ad - 0.1, 0.0)*S2.y*0.55*max(dot(select(-hw, hw, lo), F.sun.xyz) + 0.25, 0.0)/max(nl, 0.3), S2.y*0.8);
    c2 = cov2(w, select(0.0, w2, lo), select(w2, 0.0, lo), pw*1.1);
  }
  var ao = sky;
  let gy = W.y - h_grad(W.xz).x;
  let ft = sstep(-0.4, 2.2, gy/T + (f2.y - 0.5)*1.4);
  if ao > 1.5 {
    ao = mix(0.45, 1.0, sstep(-0.2, 3.5, gy/T));
  }
  // in the light: four flat tones, one to a flake, now and then a second brushed across it
  let q1 = 1.0 - wall;
  let pal = own.y;
  let v = dot(m, F.sun.xyz) + (b1.x - 0.5)*0.22*q1 + (A.r.z - 0.5)*0.18*q1 + (r2.z - 0.5)*0.10*k2 - 0.12*wall;
  let a1 = mix(vec3f(0.36, 0.305, 0.25), vec3f(0.36, 0.335, 0.34), pal);
  let a2_ = mix(vec3f(0.50, 0.45, 0.36), vec3f(0.575, 0.55, 0.50), pal);
  let a3 = mix(vec3f(0.655, 0.61, 0.49), vec3f(0.735, 0.72, 0.645), pal);
  let a4 = mix(vec3f(0.80, 0.76, 0.62), vec3f(0.88, 0.88, 0.81), pal);
  var al = ramp4(a1, a2_, a3, a4, v, vec3f(0.18, 0.44, 0.70));
  al = mix(al, a4*1.05, rim*0.7);
  // blocks are mostly mixed from one pot, a few flakes from another
  var w = (f0.z - 0.5)*4.0 + 2.5 + (h3(vec3i(A.b, 5, 0), s).x - 0.5)*1.6 + (A.r.z - 0.5)*1.5 + (r2.z - 0.5)*k2*0.7;
  var hu = select(select(select(select(mix(vec3f(0.95, 0.99, 1.03), vec3f(0.92, 1.0, 1.02), pal), vec3f(0.93, 1.0, 0.90), w < 4.1), vec3f(1.0), w < 3.2), mix(vec3f(1.02, 0.96, 0.89), vec3f(1.03, 0.98, 0.96), pal), w < 2.1), mix(vec3f(1.05, 0.91, 0.81), vec3f(1.07, 0.94, 0.90), pal), w < 1.1);
  // iron
  let ru = step(0.945, A.r.y)*0.8 + step(0.93, r2.y)*k2*0.6;
  hu = mix(hu, mix(vec3f(1.02, 0.78, 0.66), vec3f(1.10, 0.80, 0.70), pal), sat(ru));
  al *= hu*(0.93 + 0.14*r2.x*k2 + 0.07*A.r.x);
  al *= mix(1.0, 0.86, sstep(0.555, 0.565, b1.y)*0.8*q1);
  // in shade: near black in the cracks, teal or slate where a flake sees the sky
  let ks = 0.40 + 0.30*m.y + (A.r.x - 0.5)*0.46 + (r2.x - 0.5)*0.26*k2 + (b1.z - 0.5)*0.36*q1 + (f0.x - 0.5)*0.30 - (1.0 - ao)*0.62 - 0.12*wall;
  let s0 = mix(vec3f(0.24, 0.21, 0.20), vec3f(0.31, 0.21, 0.21), pal);
  let s1 = mix(vec3f(0.42, 0.39, 0.36), vec3f(0.60, 0.43, 0.42), pal);
  let s2 = mix(vec3f(0.57, 0.56, 0.50), vec3f(0.80, 0.60, 0.58), pal);
  let s3 = mix(vec3f(0.76, 0.74, 0.62), vec3f(1.05, 0.80, 0.76), pal);
  var sh = ramp4(s0, s1, s2, s3, ks, vec3f(0.14, 0.40, 0.68))*mix(vec3f(1.0), hu, 0.45);
  // green thrown up by the grass
  sh += vec3f(0.09, 0.13, 0.0)*al*sstep(1.6, 0.0, gy)*sstep(0.4, -0.4, m.y)*1.3;
  // under the nose: pits, crystals and short scratches
  let nr = sstep(0.0085, 0.0030, p1);
  if nr > 0.01 {
    let by4 = vec3f(1.5, 4.3, 2.4);
    let by5 = vec3f(9.7, 12.1, 10.3);
    let f4 = inside(SLANT*(L*by4) + sd, by4, 1.7);
    let f5 = inside(SLANT*(L*by5) + sd.yxz, by5, 0.0);
    let bz = mix(0.30, 1.0, sstep(0.44, 0.56, f2.z*0.6 + f1.z*0.4));
    al *= 1.0 - (0.10*sstep(0.40, 0.375, f4.x) - 0.07*sstep(0.62, 0.645, f4.z))*nr*bz;
    al = mix(al, al*0.50, sstep(0.33, 0.29, f5.y)*nr*0.8);
    al = mix(al, min(al*1.25 + 0.04, vec3f(1.0)), sstep(0.70, 0.73, f5.z)*nr*0.7);
    sh *= 1.0 - 0.17*sstep(0.40, 0.375, f4.x)*nr*bz;
  }
  // hatching that follows the grain and dies out, and a few cracks across it
  let gl = L.y*9.0/clamp(T/0.22, 0.6, mix(2.0, 7.0, big.x)) + f1.y*5.0 + f2.z*2.4;
  let gf = fwidth(gl);
  let hat = cov(abs(fract(gl) - 0.5), 0.045, gf)*sstep(0.55, 0.63, f2.w)*sstep(0.50, 0.15, gf);
  let cw = fwidth(f2.x)*1.1 + 0.002;
  let crk = cov(abs(f2.x - 0.49), 0.005, cw)*sstep(0.56, 0.62, f1.w)*sstep(0.11, 0.03, cw);
  // moss in the seams and on what faces up; lichen in small coins
  let mo = m.y*0.44 + f1.w*0.46 + f2.y*0.28 + (f3.y - 0.5)*0.22 + sstep(T*0.5, 0.0, e)*0.14 + (1.0 - ao)*0.16 - 0.22*(1.0 - own.w);
  var ms = sstep(0.98, 1.0, mo)*step(0.02, own.w)*(1.0 - wall*0.8);
  var mc = mix(vec3f(0.33, 0.40, 0.15), vec3f(0.47, 0.53, 0.20), sstep(0.47, 0.50, f3.x));
  mc = mix(mc, vec3f(0.60, 0.63, 0.26), sstep(0.62, 0.65, f3.z)*step(0.3, v));
  let lc = L/0.31 + sd;
  let li = floor(lc);
  let lr = h3(vec3i(li), 77);
  let ld = length(lc - li - 0.3 - 0.4*lr) - (0.06 + 0.17*lr.x)*step(lr.y, 0.30) + (f3.x - 0.5)*0.30 + (f2.z - 0.5)*0.12;
  let la = p1/0.31*0.8;
  let lic = sstep(la, -la, ld)*step(lr.y, 0.30)*sstep(0.10, 0.03, p1);
  let lk = select(vec3f(0.84, 0.64, 0.30), vec3f(0.80, 0.83, 0.70), lr.z < 0.80);
  al = mix(al, lk, lic*0.7);
  sh = mix(sh, lk*0.75, lic*0.5);
  al = mix(al, mix(al*0.7, mc, 0.86), ms);
  sh = mix(sh, mc*vec3f(0.80, 0.78, 0.60), ms*0.9);
  // where the sea reaches: a pale tide line, dark wet rock and weed under it, foam at the waterline
  if W.x > 250.0 && W.y < -29.0 {
    let wy = W.y + 40.0 + (f1.x - 0.5)*2.6 + (f2.y - 0.5)*1.1;
    let wt = sstep(4.9, 4.2, wy);
    let we = sstep(3.1, 2.6, wy + (f3.x - 0.5)*1.4);
    al = mix(al, al*1.10 + 0.05, sstep(7.4, 6.2, wy)*(1.0 - wt)*0.8);
    al *= mix(1.0, 0.56, wt);
    sh *= mix(1.0, 0.72, wt);
    al = mix(al, vec3f(0.27, 0.35, 0.17), we*0.62);
    sh = mix(sh, vec3f(0.24, 0.33, 0.20), we*0.5);
    let fo = sstep(0.75, 0.55, W.y + 40.0 + (f2.y - 0.5)*1.5 - 0.45*sin(F.cam.w*0.9 + W.z*0.35 + W.x*0.2));
    al = mix(al, vec3f(0.95, 0.98, 0.97), fo);
    sh = mix(sh, vec3f(1.35, 1.32, 1.22), fo);
    ms *= 1.0 - max(wt, fo);
  }
  // a step only a pixel or two high is simply a line
  ink = mix(ink, sstep(5.0, 2.2, abs(gap)/p1), wall);
  let line = max(max(ink, i2*k2*0.85*q1), max(hat*0.45, crk*0.75*q1)*(1.0 - ms*0.7))*(1.0 - lic*0.5);
  let open = sstep(0.30, 0.36, ao + (A.r.y - 0.5)*0.16);
  var lit = sstep(0.0, 0.035, v)*sstep(-0.12, 0.0, dot(N, F.sun.xyz) + (b1.x - 0.5)*0.1)*shadow_at(W + n0*0.11)*mix(0.25, 1.0, cloud_shade_v(W.xz))*(1.0 - max(shd, c2*k2*0.85)*0.94)*open;
  // where the sun only grazes a face, its steps catch the light here and there
  {
    let gz = dot(n0, F.sun.xyz);
    lit *= mix(1.0, sstep(-0.30, -0.04, gz)*mix(sstep(0.44, 0.50, f2.y*0.7 + f1.x*0.3), 1.0, sstep(0.06, 0.24, gz)), wall);
  }
  let Ng = 0.62*F.sun.w;
  al = mix(al, dot(al, vec3f(0.3, 0.59, 0.11))*vec3f(0.82, 1.0, 1.12), Ng);
  sh = mix(sh, dot(sh, vec3f(0.3, 0.59, 0.11))*vec3f(0.82, 1.0, 1.12), Ng);
  var col = mix(sh*F.c_shade.xyz, al*F.c_sun.xyz, lit)*mix(0.70, 1.0, ft)*own.z;
  col = mix(col, F.c_ink.xyz*0.40 + col*0.10, line*0.94);
  return fog_it(col, W);
}

// all at once, for the tarn
@fragment
fn fs(frag: V) -> GBuf {
  let n = normalize(frag.N);
  return put(colour(frag.W, dpdx(frag.W), dpdy(frag.W), n, frag.own.x, frag.own.y*2.0, frag.copy), n, 1.0);
}

struct Pixel {
  @builtin(position) pos: vec4f,
  // from the camera through this pixel to one metre in front of it
  @location(0) ray: vec3f,
}

@vertex
fn vs_page(@builtin(vertex_index) i: u32) -> Pixel {
  let p = vec2f(vec2u((i << 1u) & 2u, i & 2u))*2.0 - 1.0;
  let t = tan(F.right.w*F.res.y*0.5);
  let ahead = cross(F.up.xyz, F.right.xyz);
  return Pixel(clip(vec4f(p, 0.0, 1.0)), ahead + F.right.xyz*p.x*t*F.res.x*F.res.w + F.up.xyz*p.y*t);
}

// How far the next pixel leads along a face with the normal n: `seen`, unless something else begins there. `side`: the same on a wall
// that faces us
fn next(seen: vec3f, side: vec3f, ray: vec3f, n: vec3f) -> vec3f {
  let slant = dot(n, ray);
  let meant = side - ray*dot(n, side)/select(max(slant, 0.04), min(slant, -0.04), slant < 0.0);
  return select(seen, meant, dot(seen, seen) > max(dot(meant, meant), 64.0*dot(side, side)));
}

// every pixel of the page that the first pass has found a rock at
@fragment
fn fs_page(frag: Pixel) -> @location(0) vec4f {
  let at = vec2i(frag.pos.xy);
  let z = textureLoad(t_far, at, 0);
  let far = lin(z);
  let W = frag.ray*far;
  let wx = dpdx(W);
  let wy = dpdy(W);
  if z == 1.0 {
    discard;
  }
  let l = textureLoad(t_laid, at, 0).xy;
  let n = facing(l.x);
  let ray = normalize(frag.ray);
  let p = far*F.right.w;
  let back = f32(l.y & 65535u)/65535.0*2.0 - 1.0;
  let c = colour(F.cam.xyz + W, next(wx, F.right.xyz*p, ray, n), next(wy, F.up.xyz*p, ray, n), n, back, f32(l.x >> 24u)/127.5, l.y >> 16u);
  return vec4f(c, 1.0);
}
