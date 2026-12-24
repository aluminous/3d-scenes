struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
}

@vertex
fn vs(@builtin(vertex_index) vi: u32) -> V {
  var out: V;
  let p = vec2f(vec2u((vi << 1u) & 2u, vi & 2u));
  out.U = p;
  out.pos = clip(vec4f(p*2.0 - 1.0, 1.0, 1.0));
  return out;
}

const E0 = -0.035;
const E1 = 1.05;

// two panoramas of clouds, seen in turn. The heights of their fields are mixed, so contours slide instead of fading
@group(1) @binding(3) var s_pano: sampler;
@group(1) @binding(4) var t_clouds_a: texture_2d<f32>;
@group(1) @binding(5) var t_clouds_b: texture_2d<f32>;

fn pano(uv: vec2f) -> vec4f {
  return mix(textureSampleLevel(t_clouds_a, s_pano, uv, 0.0), textureSampleLevel(t_clouds_b, s_pano, uv, 0.0), F.misc.w);
}

@fragment
fn fs(frag: V) -> GBuf {
  var out: GBuf;
  let h = F.ivp*vec4f(frag.U*2.0 - 1.0, 1.0, 1.0);
  let d = normalize(h.xyz/h.w - F.cam.xyz);
  let el = asin(clamp(d.y, -1.0, 1.0));
  let az = atan2(d.x, -d.z);
  // wash, with the faint banding of a brushed gradient
  let br = (textureSample(t_noise, s_noise, vec2f(az*0.6, el*3.0)).z - 0.5)*0.05;
  let e = max(0.0, el) + br*sstep(0.0, 0.2, el);
  var c = mix(F.c_hor.xyz, F.c_mid.xyz, sstep(-0.01, 0.24, e));
  c = mix(c, F.c_top.xyz, sstep(0.14, 0.72, e));
  let sd = max(0.0, dot(d, F.disc.xyz));
  c += F.c_sun.xyz*vec3f(1.0, 0.8, 0.55)*(pow(sd, 8.0)*0.10 + pow(sd, 60.0)*0.22)*F.disc.w;
  c = mix(c, vec3f(1.0, 0.98, 0.86), sstep(0.99935, 0.99955, sd)*F.disc.w);
  // stars
  if F.sun.w > 0.01 && el > 0.0 {
    let g = vec2f(az*cos(el), el)*46.0;
    let id = floor(g);
    let r = rnd3(vec3i(vec2i(id), 3) + 9000);
    let tw = 0.6 + 0.4*sin(F.cam.w*(1.0 + r.z*3.0) + r.x*40.0);
    var q = length(fract(g) - 0.2 - 0.6*r.xy);
    c += vec3f(0.85, 0.92, 1.0)*sstep(0.055*r.z + 0.012, 0.0, q)*tw*F.sun.w*step(0.35, r.z)*sstep(0.02, 0.3, el);
    let mw = textureSample(t_noise, s_noise, vec2f(az*0.35 + el*0.3, el*0.4)).x;
    c += vec3f(0.10, 0.13, 0.22)*sstep(0.5, 0.8, mw)*F.sun.w*0.5;
  }
  let ra = az - F.misc.z;
  var line = 0.0;
  // torn cirrus, two flat values
  let hi = sstep(0.10, 0.30, el);
  if el > 0.03 {
    var s = d.xz/(d.y + 0.22);
    let R = 0.5;
    s = mat2x2f(cos(R), sin(R), -sin(R), cos(R))*s;
    s.x -= F.cam.w*0.0011;
    let wa = textureSample(t_noise, s_noise, s*0.13).x;
    let w1 = textureSample(t_noise, s_noise, s*vec2f(0.17, 1.05) + wa*0.10).z;
    let w2 = textureSample(t_noise, s_noise, s*vec2f(0.75, 2.9) + 0.4).x;
    let w = w1*0.50 + w2*0.30 + wa*0.20;
    let fw = fwidth(w) + 0.003;
    c = mix(c, mix(F.c_mid.xyz, F.c_c2.xyz, 0.62), sstep(0.635 - fw, 0.635 + fw, w)*hi*0.62);
    c = mix(c, mix(F.c_c2.xyz, F.c_c1.xyz, 0.45), sstep(0.69 - fw, 0.69 + fw, w)*hi*0.72);
  }
  let uv = vec2f(ra/6.2831853 + 0.5, (el - E0)/(E1 - E0));
  if uv.y > 0.002 && uv.y < 0.998 {
    // dry-brush wobble on every contour
    let jig = (textureSample(t_noise, s_noise, vec2f(ra*7.0, el*7.0)).xz - 0.5)*0.0016;
    let k = pano(uv + jig*vec2f(0.35, 1.0));
    let a = sstep(0.40, 0.60, k.w);
    if a > 0.0 {
      let n = textureSample(t_noise, s_noise, vec2f(ra, el)*9.0).z - 0.5;
      let n2 = textureSample(t_noise, s_noise, vec2f(ra, el)*2.3).x - 0.5;
      let v = k.x + n*0.055 + n2*0.05;
      let fw = clamp(fwidth(v)*0.7, 0.004, 0.03);
      var q = F.c_c4.xyz;
      q = mix(q, F.c_c3.xyz, sstep(0.27 - fw, 0.27 + fw, v));
      q = mix(q, F.c_c2.xyz, sstep(0.41 - fw, 0.41 + fw, v));
      q = mix(q, mix(F.c_c2.xyz, F.c_c1.xyz, 0.55), sstep(0.53 - fw, 0.53 + fw, v));
      q = mix(q, F.c_c1.xyz, sstep(0.62 - fw, 0.62 + fw, v));
      q = mix(q, F.c_c0.xyz, sstep(0.72 - fw, 0.72 + fw, v));
      // broken pen line where a billow turns away
      let pen = sstep(0.25, 0.09, k.z)*sstep(0.47, 0.60, textureSample(t_noise, s_noise, vec2f(ra, el)*5.0 + 0.5).x);
      if F.up.w < 0.5 || F.up.w > 1.5 {
        q = mix(q, mix(F.c_ink.xyz, F.c_c4.xyz, 0.55), pen*0.62*(1.0 - k.y));
      }
      let air = mix(F.c_hor.xyz, F.c_c2.xyz, 0.35);
      q = mix(q, air, sstep(0.05, 1.0, k.y)*0.92);
      let rimS = pow(sd, 14.0)*F.disc.w;
      q += F.c_sun.xyz*vec3f(0.30, 0.20, 0.08)*rimS*(1.0 - k.z);
      if F.up.w > 4.5 {
        q = k.xyz;
      }
      c = mix(c, q, a);
      line = max(pen, sstep(0.5, 0.0, abs(k.w - 0.5)*2.0)*sstep(0.45, 0.55, textureSample(t_noise, s_noise, vec2f(ra, el)*4.0).z))*a*(1.0 - k.y*0.8);
    } else if F.up.w > 4.5 {
      c = vec3f(0.0);
    }
  }
  c = mix(c, mix(F.c_fog.xyz, F.c_hor.xyz, 0.5), sstep(0.045, -0.01, el));
  if F.up.w > 1.5 && F.up.w < 2.5 {
    c = mix(vec3f(1.0, 0.985, 0.93), F.c_ink.xyz, line*0.8);
  }
  out.c = vec4f(c, 1.0);
  out.n = vec4f(0.5, 0.5, 0.5, 0.0);
  return out;
}
