// Sand that the wind blows off the crests: one ribbon from every piece of a crest, along the way the grains fly.
@group(1) @binding(0) var scene_t: texture_2d<f32>;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) p: vec3f,
  @location(1) side: vec2f, // across the ribbon, -1 to 1; how far along
  @location(2) @interpolate(flat) own: vec4f, // how thick; how wide a piece of crest it stands for; a number of its own; cell
  @location(3) high: f32,
  @location(4) half_: f32,
}
const PARTS = 7;
@vertex fn vs(
  @builtin(vertex_index) i: u32, @location(0) start: vec4f, @location(1) over: vec4f, @location(2) own: vec4f,
) -> Out {
  let t = f32(i >> 1u)/f32(PARTS);
  let e = f32(i & 1u)*2. - 1.;
  let long = own.y*(0.35 + 0.65*f.wind.z);
  let s = t*t*long;
  let w = vec3f(f.wind.xy, 0.);
  // off the crest nearly level, then slowly down and apart
  let rise = 0.02 + 0.055*s - 0.0022*s*s;
  let p = vec3f(start.xy + f.wind.xy*s, start.z + rise);
  let to = p - f.eye.xyz;
  var over_ = cross(w, to);
  over_ = normalize(over_ + 1e-4*vec3f(0., 0., 1.));
  // seen from the side it is a thin sheet, from above it is as wide as its piece of the crest
  let half_ = mix(0.8*start.w + 0.06*s, 0.12 + 0.085*s, abs(over_.z));
  let q = p + over_*e*half_;
  let k = t*t*3.;
  let ground = select(select(mix(over.z, over.w, k - 2.), mix(over.y, over.z, k - 1.), k < 2.), mix(over.x, over.y, k), k < 1.);
  var o: Out;
  o.at = f.clip*vec4f(q, 1.);
  o.p = q;
  o.side = vec2f(e, t*t);
  o.own = vec4f(own.x, start.w, own.z, own.w);
  o.high = max(ground + rise + over_.z*e*half_, 0.05);
  o.half_ = half_;
  return o;
}
@fragment fn fs(v: Out) -> @location(0) vec4f {
  let way = v.p - f.eye.xyz;
  let far = length(way);
  let d = way/far;
  let behind = textureLoad(scene_t, vec2i(v.at.xy*2.), 0).a;
  let gap = select(1., sat((1./max(behind, 1e-6) - far)/(0.6*v.half_) + 0.5), behind > 0.);
  if gap <= 0. { discard; }
  let along = dot(v.p.xy, f.wind.xy);
  let side = dot(v.p.xy, vec2f(-f.wind.y, f.wind.x));
  let t = f.wind.w;
  // gusts, then streaks, then wisps
  let gust = noise(vec2f((along - 9.*t)/210., side/90.)).g;
  let up = v.side.x*v.half_;
  let a = noise(vec2f((along - 9.5*t)/61., (side + up*1.5)/5.3)).r;
  let b = noise(vec2f((along - 8.*t)/23., (side*0.7 - up*2.)/2.9 + 0.3)).g;
  let c = noise(vec2f((along - 7.*t)/12., (up*1.7 + side*0.5)/1.3)).r;
  let windy = f.wind.z;
  var much = smoothstep(0.75 - 0.55*windy, 1.15 - 0.45*windy, 0.55*gust + 0.45*a + 0.25*b);
  much *= 0.25 + 1.5*smoothstep(0.25, 0.8, 0.5*b + 0.6*c);
  let across = exp(-3.2*v.side.x*v.side.x) - 0.04;
  let along_fade = pow(sat(1. - v.side.y), 1.6)*smoothstep(0., 0.02, v.side.y + 0.012);
  // a ribbon that comes toward us is long to look through
  let axis = abs(dot(d, vec3f(f.wind.xy, 0.)));
  let through = min(1./sqrt(max(1. - axis*axis, 0.02)), 4.);
  let thick = v.own.x*much*max(across, 0.)*along_fade*through*(0.25 + 0.4/(v.half_ + 0.3))*windy*0.36*f.touch.z;
  let alpha = (1. - exp(-thick))*gap;
  if alpha < 0.002 { discard; }
  let s = spot(v.p.xy, vec2f(0.), vec2f(0.));
  let sun = lit(s.shade, v.high, s.cell, 0.03);
  let c_ = dot(d, f.lamp.xyz);
  // grains send light onward, dust among them even more so
  let g = 0.72;
  let ahead = (1. - g*g)/pow(1. + g*g - 2.*g*c_, 1.5)/(4.*PI);
  let tint = f.sand.rgb*vec3f(1.6, 2.1, 2.7);
  let sky_ = l.sky[0].rgb + 0.35*l.sky[3].rgb;
  let bounce = f.sand.rgb/PI*l.sun.rgb*max(f.lamp.z, 0.08)*0.4;
  let light = l.sun.rgb*sun*(0.20 + 0.85*ahead) + l.glow.rgb*0.12 + sky_*0.9 + bounce;
  let left = left_after(v.p, far);
  let color = tint*light*left + air_color(d)*(1. - left);
  return vec4f(color, 1.)*alpha;
}
