// The islands off the headland, and the lighthouse
struct V {
  @builtin(position) pos: vec4f,
  @location(0) W: vec3f,
  @location(1) N: vec3f,
  @location(2) T: vec2f,
}

struct A {
  @location(0) P: vec3f,
  @location(1) N: vec3f,
  // what it is part of, metres below the edge of the cliff
  @location(2) T: vec2f,
}

@vertex
fn vs(vert: A) -> V {
  var out: V;
  out.W = vert.P;
  out.N = vert.N;
  out.T = vert.T;
  out.pos = clip(F.vp*vec4f(vert.P, 1.0));
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  let w = frag.W;
  let p = w.xz;
  let n = normalize(frag.N);
  let d = distance(w, F.cam.xyz);
  // metres to a pixel
  let px = d*F.right.w;
  let k = i32(frag.T.x + 0.5);
  let A_ = textureSample(t_noise, s_noise, p/630.0);
  let B = textureSample(t_noise, s_noise, p/190.0);
  let C = textureSample(t_noise, s_noise, p/71.0);
  var c: vec3f;
  var nl = dot(n, F.sun.xyz);
  var foam = 0.0;
  if k < 2 {
    // turf in broad flat tones, with bracken in patches
    let h = A_.x*0.62 + B.x*0.38;
    var g = mix(vec3f(0.42, 0.57, 0.16), vec3f(0.60, 0.70, 0.20), sstep(0.45, 0.47, h));
    g = mix(g, vec3f(0.84, 0.82, 0.34), sstep(0.55, 0.57, h));
    g = mix(g, vec3f(0.25, 0.38, 0.15), sstep(0.60, 0.62, A_.z*0.6 + B.z*0.4));
    if k == 0 {
      nl = dot(normalize(vec3f(n.x*2.2, n.y, n.z*2.2)), F.sun.xyz) + (B.z - 0.5)*0.30 + (C.x - 0.5)*0.16;
      c = g*fold_tone(p, nl, A_.z, B.x);
    } else {
      // rock in flat tones, no harder than a pixel, or it would glitter
      let v = nl + (textureSample(t_noise, s_noise, vec2f((p.x + p.y)/90.0, w.y/26.0)).z - 0.5)*0.30;
      let f = fwidth(v)*0.4 + 0.02;
      c = mix(vec3f(0.36, 0.31, 0.27), vec3f(0.54, 0.49, 0.41), sstep(0.14 - f, 0.14 + f, v));
      c = mix(c, vec3f(0.71, 0.67, 0.56), sstep(0.40 - f, 0.40 + f, v));
      c = mix(c, vec3f(0.86, 0.83, 0.71), sstep(0.64 - f, 0.64 + f, v));
      // the turf hangs over its edge
      let hang = 2.6 + 11.0*(C.z - 0.45);
      let e = 0.3 + px*0.8;
      c = mix(c, g*mix(vec3f(0.50, 0.60, 0.52), vec3f(1.0), sstep(-0.1, 0.3, nl)), sstep(hang + e, hang - e, frag.T.y));
      // wet below, and the surf runs up
      let up = w.y + 40.0;
      c *= mix(vec3f(0.42, 0.46, 0.50), vec3f(1.0), sstep(3.4 - e, 3.4 + e, up + (B.x - 0.5)*3.0));
      let u = textureSample(t_noise, s_noise, vec2f(p.x + p.y, p.x - p.y)/61.0 + F.cam.w*0.006);
      foam = sstep(e, -e, up - 1.9 - 3.4*(u.x - 0.42) - 0.7*sin(F.cam.w*0.8 + u.z*19.0));
      c = mix(c, vec3f(0.95, 0.98, 0.97), foam);
    }
  } else if k == 2 {
    c = vec3f(0.96, 0.95, 0.89);
  } else if k == 3 {
    c = vec3f(0.80, 0.23, 0.17);
  } else if k == 4 {
    c = vec3f(0.27, 0.30, 0.34);
  } else {
    c = vec3f(0.22, 0.31, 0.38);
  }
  let f = fwidth(nl)*0.7;
  c = light(c, max(sstep(-f, 0.10 + f, nl), foam*0.8)*mix(0.62, 1.0, cloud_far(p)));
  // a light in the window
  if k == 5 {
    c = mix(c, vec3f(1.0, 0.80, 0.42), sstep(0.15, 0.5, F.sun.w));
  }
  let ink = select(mix(0.75, 0.30, sstep(700.0, 3000.0, d))*(1.0 - foam), 0.12, k > 1);
  return put(fog_it(c, w), n, ink);
}
