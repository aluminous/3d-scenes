// The sky behind it all, with the sun, the moon and the stars.
const MOON = 0.0105; // half of how wide it is, in radians: larger than life, as it seems to be
struct Out { @builtin(position) at: vec4f, @location(0) ndc: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let p = vec2f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1.);
  return Out(vec4f(p, 0., 1.), p - f.face.zw);
}
@fragment fn fs(v: Out) -> @location(0) vec4f {
  let d = normalize(f.ahead.xyz + f.right.xyz*v.ndc.x + f.up.xyz*v.ndc.y);
  var c = sky(d);
  let up = max(d.z, 0.);
  // what is left of a light that comes from behind the air
  let left = exp(-f.dims.rgb*f.dims.w/(up + 0.035));
  // the sun, a little larger than life, darker toward its edge
  let a = acos(clamp(dot(d, f.sun.xyz), -1., 1.))/0.0062;
  let aa = f.eye.w/0.0062;
  let disc = 1. - smoothstep(1. - aa, 1. + aa, a);
  if f.sun.w > 0. {
    let limb = 0.45 + 0.55*sqrt(max(1. - a*a, 0.));
    c += disc*limb*f.sun.w*min(l.sun.rgb*9000., vec3f(60.*l.sun.w)*l.sun.rgb/max(max(l.sun.r, l.sun.g), 1e-9))*smoothstep(-0.004, 0.004, d.z);
  }
  // how much is left of the stars where the moon lights up the air
  let glows = bright(c)*f.look.x/l.sun.w/0.05;
  var hidden = 1./(1. + glows*glows*glows);
  if f.moon.w > 0. && dot(d, f.moon.xyz) > 0. {
    let side = normalize(cross(f.moon.xyz, vec3f(0., 0., 1.)));
    let over = cross(side, f.moon.xyz);
    let q = vec2f(dot(d, side), dot(d, over))/MOON;
    let b = length(q);
    let e = f.eye.w/MOON;
    let on = (1. - smoothstep(1. - e, 1. + e, b))*f.moon.w;
    // a full moon is as bright along its edge as in the middle. It keeps its face: an eye settles on it
    let n = f.face.xy;
    let on_it = vec2f(q.x*n.y - q.y*n.x, dot(q, n));
    let face = textureSampleLevel(moon_t, smooth_, vec2f(0.5 + 0.5*on_it.x, 0.5 - 0.5*on_it.y), log2(max(e*64., 1.))).r;
    let through = left/max(max(left.r, left.g), max(left.b, 1e-6));
    let one = l.sun.w/f.look.x; // what is as bright as white paper in the picture
    let own = 2.3*pow(face, 1.4)*mix(vec3f(1., 0.96, 0.88), through, 0.35)*sqrt(max(left.g, 0.))*one;
    // what the dust throws only a little off its way
    c += f.moon.w*0.10*exp(-0.55*max(b - 1., 0.))*vec3f(1., 0.95, 0.86)*sqrt(max(left.g, 0.))*one;
    c = mix(c, own + c*0.5, on);
    hidden *= 1. - on;
  }
  if f.look.w > 0. {
    // cells on the faces of a cube
    let m = abs(d);
    var q = d.yz/m.x;
    var side = select(0, 1, d.x > 0.);
    if m.y > m.x && m.y > m.z { q = d.xz/m.y; side = select(2, 3, d.y > 0.); }
    if m.z > m.x && m.z >= m.y { q = d.xy/m.z; side = 4; }
    for (var layer = 0; layer < 2; layer++) {
      let n = f32(46 + 60*layer);
      let g = q*n;
      let i = vec2i(floor(g)) + vec2i(side*911, layer*577);
      let h = vec4f(hash(i, 21u), hash(i, 22u), hash(i, 23u), hash(i, 24u));
      let o = (fract(g) - 0.2 - 0.6*h.xy)/n;
      let r = max(f.eye.w*0.75, 0.0006);
      let mag = pow(h.z, 9.)*9. + 0.35*h.z*h.z;
      let tint = mix(vec3f(1., 0.82, 0.62), vec3f(0.72, 0.85, 1.), h.w);
      let twinkle = 1. + 0.25*sin(f.wind.w*(3. + 5.*h.w) + h.x*40.)*(1. - up);
      c += tint*mag*twinkle*exp(-dot(o, o)/(r*r)*1.6)*f.look.w*left*l.sun.w*4.6*hidden;
    }
    // the milky way, faintly
    let band = dot(d, normalize(vec3f(0.55, -0.5, 0.66)));
    let cloud = noise(vec2f(atan2(d.y, d.x)*0.35, band*0.9)).r*0.6 + noise(d.xy*0.45 + d.z*0.2).g*0.5;
    c += vec3f(0.85, 0.9, 1.)*exp(-band*band*24.)*smoothstep(0.35, 0.95, cloud)*f.look.w*left*l.sun.w*0.4*hidden;
  }
  return vec4f(max(c, vec3f(0.)), 0.);
}
