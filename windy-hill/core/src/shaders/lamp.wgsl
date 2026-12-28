// The light of the lighthouse by night: the lamp itself, its two beams in the haze, and its path on the sea
struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
  // which of these it is, how bright
  @location(1) @interpolate(flat) K: vec2f,
  @location(2) W: vec3f,
}

// how many seconds it takes to go round
const ROUND = 16.0;

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> V {
  var out: V;
  let q = array<vec2f, 6>(vec2f(-1, 0), vec2f(1, 0), vec2f(1, 1), vec2f(-1, 0), vec2f(1, 1), vec2f(-1, 1))[i32(vi)];
  let a = F.cam.w*6.2832/ROUND;
  let way = vec3f(cos(a), 0.0, sin(a));
  let eye = F.cam.xyz - LAMP;
  let d = length(eye);
  let flat_ = normalize(vec3f(eye.x, 0.0, eye.z));
  // it shines at us twice in every round
  let at_us = pow(abs(dot(way, flat_)), 90.0);
  var p = LAMP;
  var bright = 0.0;
  if ii == 0u {
    let r = max(7.0, d*F.right.w/F.mist.z*4.0)*(1.0 + 2.6*at_us);
    // well in front of the gallery: that far out the depth of a pixel is only known to some metres
    p += eye/d*20.0 + (F.right.xyz*q.x + F.up.xyz*(q.y*2.0 - 1.0))*r;
    bright = 0.65 + 0.35*at_us;
  } else if ii < 3u {
    let beam = select(way, -way, ii == 2u);
    let side = cross(beam, eye/d);
    p += beam*(q.y*620.0) + side/max(length(side), 1e-3)*q.x*(1.6 + 30.0*q.y);
    // haze throws light onward rather than back
    let k = dot(beam, flat_)*0.5 + 0.5;
    bright = 0.30 + 0.45*k*k*k;
  } else {
    let s = mix(100.0, d*0.72, q.y);
    p = vec3f(LAMP.x, -39.6, LAMP.z) + flat_*s + vec3f(-flat_.z, 0.0, flat_.x)*q.x*(12.0 + 0.035*s);
    bright = 0.10 + 0.60*at_us;
  }
  out.U = q;
  out.K = vec2f(f32(ii), bright*sstep(0.12, 0.45, F.sun.w));
  out.W = p;
  out.pos = clip(F.vp*vec4f(p, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  let u = frag.U;
  let across = 1.0 - u.x*u.x;
  var a = 0.0;
  if frag.K.x < 0.5 {
    let r = length(vec2f(u.x, u.y*2.0 - 1.0));
    a = sstep(0.24, 0.12, r) + 0.7*pow(sat(1.0 - r), 3.0);
  } else if frag.K.x < 2.5 {
    a = across*across*pow(sat(1.0 - u.y), 1.6)*min(u.y*40.0 + 0.4, 1.0);
  } else {
    // broken by the waves into bands that keep their size on the page
    let v = frag.W.xz - F.cam.xz;
    let s = vec2f(atan2(v.x, -v.y)*9.0, pow(max(F.cam.y - frag.W.y, 0.0)/length(v), 0.62)*62.0 - F.cam.w*0.05);
    a = across*sstep(0.50, 0.58, textureSample(t_noise, s_noise, s).z)*sstep(0.0, 0.1, u.y)*sstep(1.0, 0.5, u.y);
  }
  return GBuf(vec4f(1.0, 0.92, 0.70, sat(a*frag.K.y)), vec4f(0.0));
}
