// Water that flies up where the swell hits the rock (`spray.rs`). A burst is a crowd of gouts and drops, each thrown its own way
struct Burst {
  // where, and seconds since it went up
  @location(3) at: vec4f,
  // the way out to the water (two), how high it flies, its chance
  @location(4) way: vec4f,
}

struct V {
  @builtin(position) pos: vec4f,
  // across, along its way
  @location(0) U: vec2f,
  @location(1) W: vec3f,
  // light, pixels to half its width, chance
  @location(2) @interpolate(flat) K: vec3f,
}

const G = 9.8;
// so many of them hold together, the others are drops
const GOUTS = 60;

@vertex
fn vs(@builtin(vertex_index) i: u32, b: Burst) -> V {
  var out: V;
  let n = i32(i/6u);
  let r = rnd3(vec3i(n, i32(b.way.w), 21));
  let s = rnd3(vec3i(n, i32(b.way.w), 22));
  let high = b.way.z;
  // it goes on rising for a moment
  let t = b.at.w - 0.5*r.x*r.x;
  // the higher one flies the smaller it is
  var up = mix(0.28, 0.85, r.y*r.y);
  var size = mix(1.9, 0.6, r.y)*(0.5 + 0.8*r.z);
  if n >= GOUTS {
    up = mix(0.45, 1.0, sqrt(r.y));
    size = mix(0.12, 0.42, r.z*r.z);
  }
  let out_ = vec3f(b.way.x, 0.0, b.way.y);
  let side = vec3f(-out_.z, 0.0, out_.x);
  let across = s.x + s.y - 1.0;
  let fast = sqrt(2.0*G*high);
  let way = vec3f(0.0, fast*up, 0.0) + (out_*(0.04 + 0.28*s.z) + side*across*0.26)*fast;
  let push = vec3f(F.wind.x, 0.0, F.wind.y)*F.wind.z*3.0*(1.0 - 0.6*r.z);
  let P = b.at.xyz + side*across*(1.5 + 0.22*high) + way*t + (push - vec3f(0.0, G, 0.0))*t*t*0.5;
  let px = distance(P, F.cam.xyz)*F.right.w;
  // past the top of its way it breaks up
  size *= sat(t*6.0)*mix(1.0, 0.3, sstep(0.7, 1.7, t*G/way.y));
  size = max(size*sqrt(high/9.0), px*0.7);
  if t <= 0.0 || P.y < b.at.y - size {
    out.pos = clip(vec4f(2.0, 2.0, 2.0, 1.0));
    return out;
  }
  // drawn out along its way, as we see it
  let to = normalize(F.cam.xyz - P);
  let now = way + (push - vec3f(0.0, G, 0.0))*t;
  var L = now - to*dot(now, to);
  let pace = length(L);
  L = select(F.up.xyz, L/pace, pace > 0.01);
  let S = cross(L, to);
  let q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(1, 1), vec2f(-1, -1), vec2f(1, 1), vec2f(-1, 1))[i % 6u];
  out.W = P + S*q.x*size + L*q.y*size*(1.0 + 0.12*pace);
  out.U = q;
  out.K = vec3f(shadow_at(P)*mix(0.3, 1.0, cloud_shade_v(P.xz)), size/px, r.z + f32(n)*0.37);
  out.pos = clip(F.vp*vec4f(out.W, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  // it thins out behind, and is torn at its edge
  let n = nz(vec2f(frag.U.x*0.17, frag.U.y*0.09) + frag.K.z);
  let u = vec2f(frag.U.x/(0.70 + 0.30*frag.U.y), frag.U.y);
  let inside = 1.0 - length(u) - (n.x - 0.32)*1.1;
  let al = sat(inside*frag.K.y + 0.5);
  if al < 0.08 {
    discard;
  }
  let c = mix(vec3f(0.60, 0.82, 0.89), vec3f(0.97, 0.99, 0.98), step(0.44, n.z + inside*0.25 + frag.K.x*0.08));
  var out = put(fog_it(light(c, mix(0.76, 1.0, frag.K.x)), frag.W), normalize(F.cam.xyz - frag.W), 0.2);
  out.c.w = al;
  return out;
}
