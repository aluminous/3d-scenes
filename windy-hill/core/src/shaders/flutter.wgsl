// Draws what flies in the wind. Each is a small flat thing that turns over and over on its way
@group(2) @binding(0) var<storage, read> petals: array<Petal>;

struct V {
  @builtin(position) pos: vec4f,
  // across, along
  @location(0) U: vec2f,
  @location(1) W: vec3f,
  @location(2) @interpolate(flat) N: vec3f,
  // kind, light, pixels to half its width, chance
  @location(3) @interpolate(flat) K: vec4f,
}

// half its width and half its length, by kind
const SIZES = array<vec2f, 5>(vec2f(0.040, 0.040), vec2f(0.021, 0.029), vec2f(0.024, 0.024), vec2f(0.005, 0.070), vec2f(0.030, 0.052));

@vertex
fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
  var out: V;
  let o = petals[n];
  let d = distance(o.at, F.cam.xyz);
  if o.left <= 0.0 || d > 45.0 {
    out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
    return out;
  }
  let kind = o.kind & 7u;
  let r = rnd3(vec3i(i32(n), 3, 8));
  // the farther it goes the more it turns
  let a = r.x*6.28 + dot(o.at, vec3f(1.3, 2.9, 0.9));
  let b = r.y*6.28 + dot(o.at, vec3f(-0.8, 2.1, 1.7));
  var N = vec3f(sin(a)*cos(b), cos(a), sin(a)*sin(b));
  var L = vec3f(cos(a)*cos(b), -sin(a), cos(a)*sin(b));
  if o.kind >= 8u {
    N = vec3f(0.0, 1.0, 0.0);
    L = vec3f(cos(r.y*6.28), 0.0, sin(r.y*6.28));
  }
  var S = cross(N, L);
  if kind == 2u {
    // hairs on a stalk, which hangs down
    let t = (r.x - 0.5)*0.9;
    S = F.right.xyz*cos(t) + F.up.xyz*sin(t);
    L = F.up.xyz*cos(t) - F.right.xyz*sin(t);
    N = normalize(F.cam.xyz - o.at);
  }
  let px = d*F.right.w;
  let size = max(SIZES[kind]*(0.8 + 0.5*r.z), vec2f(px*1.1))*sat(o.left*3.0);
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i];
  out.W = o.at + S*q.x*size.x + L*q.y*size.y;
  out.U = q;
  out.N = N;
  out.K = vec4f(f32(kind), shadow_at(o.at)*mix(0.3, 1.0, cloud_shade_v(o.at.xz)), size.x/px, r.z);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  let kind = i32(frag.K.x + 0.5);
  let u = frag.U.x;
  // from its foot to its rim. The middle of a pixel at the edge may lie a little outside
  let v = sat(frag.U.y*0.5 + 0.5);
  // how far inside its outline, in half widths, or else how much of the pixel it covers
  var inside: f32;
  var al = -1.0;
  var c: vec3f;
  var thin = 0.7;
  if kind == 0 {
    inside = min(sqrt(v)*0.95 + 0.05 - abs(u), (1.0 - 0.22*u*u - v)*2.0);
    c = mix(vec3f(0.60, 0.08, 0.07), mix(vec3f(0.90, 0.18, 0.09), vec3f(0.98, 0.44, 0.18), step(0.72, frag.K.w)), sstep(0.10, 0.45, v));
    c *= mix(0.84, 1.06, step(0.0, sin(u*8.0 + frag.K.w*20.0) + v - 0.6));
  } else if kind == 1 {
    // broad toward its rim, and a small notch in it
    let w = sin(3.1416*pow(v*0.94 + 0.03, 1.5));
    inside = min(sqrt(max(w, 0.0)) - abs(u), (0.98 - v)*2.0 + abs(u)*0.9);
    c = mix(vec3f(0.97, 0.72, 0.70), vec3f(1.0, 0.98, 0.94), sstep(0.05, 0.50, v));
  } else if kind == 2 {
    let p = frag.U - vec2f(0.0, 0.1);
    let l = length(p);
    let a = atan2(p.x, p.y);
    let px = 1.0/frag.K.z;
    let hair = abs(fract(a*3.7 + 0.5) - 0.5)/3.7*l;
    let fan = step(abs(a), 1.75)*sstep(0.90, 0.80, l + 0.05*sin(a*9.0 + frag.K.w*30.0));
    let seed = length(vec2f(u, (frag.U.y + 0.84)*0.42))/0.055;
    al = max(max(cov(hair, 0.014, px), 0.34)*fan, cov(u, 0.014, px)*step(abs(frag.U.y + 0.35), 0.45));
    al = max(al, sat((1.0 - seed)*0.055*frag.K.z + 0.5));
    c = mix(vec3f(1.0, 0.99, 0.95), vec3f(0.42, 0.32, 0.20), step(seed, 1.2));
    thin = 1.0;
  } else if kind == 3 {
    inside = 1.0 - abs(frag.U.y)*0.6 - abs(u);
    c = mix(vec3f(0.55, 0.66, 0.18), vec3f(0.80, 0.76, 0.32), step(0.5, frag.K.w));
  } else {
    inside = (sqrt(max(1.0 - frag.U.y*frag.U.y, 0.0)) - abs(u))*0.9;
    c = mix(vec3f(0.42, 0.52, 0.16), vec3f(0.70, 0.68, 0.24), step(0.7, frag.K.w))*mix(0.82, 1.0, step(0.10, abs(u)));
  }
  let d = distance(frag.W, F.cam.xyz);
  al = select(al, sat(inside*frag.K.z + 0.5), al < 0.0)*sstep(45.0, 32.0, d)*sstep(0.6, 1.3, d);
  if al < 0.08 {
    discard;
  }
  // toward the sun or away from it: then its light comes through, and a little always does
  let side = select(frag.N, -frag.N, dot(frag.N, F.cam.xyz - frag.W) < 0.0);
  let nl = dot(side, F.sun.xyz);
  let lit = mix(0.4*thin, 1.0, sstep(0.0, 0.08, nl))*frag.K.y;
  var col = light(c, lit) + c*c*vec3f(1.30, 1.05, 0.80)*F.c_sun.xyz*sstep(0.0, 0.30, -nl)*thin*(1.0 - F.sun.w)*frag.K.y;
  var out = put(fog_it(col, frag.W), side, 0.5*sstep(3.0, 9.0, frag.K.z));
  out.c.w = al;
  return out;
}
