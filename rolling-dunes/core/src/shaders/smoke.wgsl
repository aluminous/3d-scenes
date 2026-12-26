// Sand that the wind blows off the crests: one ribbon from every piece of a crest, along the way the grains fly.
@group(1) @binding(0) var scene_t: texture_2d<f32>;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) p: vec3f,
  @location(1) side: vec2f, // across the ribbon, -1 to 1; how much is left of it on its way
  @location(2) @interpolate(flat) much: f32,
  @location(3) high: f32, // above the ground
  @location(4) up: f32, // above the middle of the ribbon
  @location(5) dense: vec2f, // how much of it lies behind each other; how thick it is, from its middle up
}
const PARTS = 7;
@vertex fn vs(
  @builtin(vertex_index) i: u32, @location(0) start: vec4f, @location(1) over: vec4f, @location(2) own: vec4f,
) -> Out {
  let t = f32(i >> 1u)/f32(PARTS);
  let e = f32(i & 1u)*2. - 1.;
  // the land goes round: the piece nearest to us
  let round_ = 1./f.levels[0].z;
  let crest = vec3f(start.xy - round((start.xy - f.eye.xy)/round_)*round_, start.z);
  // far away fewer pieces, each for more of the crest (`crests.rs` leaves out the same ones)
  let piece = max(0.004*distance(crest.xy, f.eye.xy), 0.6);
  let share = start.w/piece;
  let there = 1. - smoothstep(0.75*share, share, own.z);
  let long = own.y*(0.35 + 0.65*f.wind.z);
  let s = t*t*long;
  // off the crest nearly level, then slowly down and apart
  let rise = 0.02 + 0.055*s - 0.0022*s*s;
  let p = crest + vec3f(f.wind.xy*(s - 0.4), rise);
  // across the wind it is a flat ellipse, so wide that it runs into the next one, and lies along the crest. We see it from
  // one end to the other
  let wide = max(start.w, 1.14*piece);
  let across = vec3f(-f.wind.y, f.wind.x, own.w);
  let is = vec2f(1.26*wide + 0.06*s, 0.12 + 0.085*s);
  // not thinner than what can be drawn without gaps, but then fainter
  let half_ = vec2f(is.x, max(is.y, 2.5*f.eye.w*distance(p, f.eye.xyz)));
  // all of it is turned the same way, or it would fold where it passes the eye
  let off = crest + vec3f(0., 0., 0.25) - f.eye.xyz;
  let n = normalize(cross(vec3f(f.wind.xy, 0.), off) + vec3f(0., 0., 1e-4));
  let way = vec2f(dot(n, across), n.z);
  let seen = length(half_*way);
  let end = half_*half_*way/seen*e;
  let q = p + across*end.x + vec3f(0., 0., end.y);
  let k = 3.*s/own.y;
  let ground = select(select(mix(over.z, over.w, k - 2.), mix(over.y, over.z, k - 1.), k < 2.), mix(over.x, over.y, k), k < 1.);
  var o: Out;
  o.at = f.clip*vec4f(q - f.eye.xyz, 1.);
  if there <= 0. { o.at = vec4f(0., 0., -1., 1.); }
  o.p = q;
  o.side = vec2f(e, pow(1. - t*t, 1.6)*smoothstep(0., 1.4, s));
  // and none that the eye looks out of
  let beside = dot(off.xy, across.xy);
  let out_ = smoothstep(0.7, 2., length(vec2f(beside/is.x, (off.z - own.w*beside)/0.6)));
  o.much = own.x*there*length(is*way)/seen*out_;
  o.up = end.y;
  o.high = max(ground + rise + end.y, 0.05);
  o.dense = vec2f(0.55*wide/(seen + 0.3*wide), half_.y);
  return o;
}
// Noise that is finer than a pixel would make flecks of a veil
fn soft_noise(at: vec2f, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(noise_t, round_, at, dx, dy); }
@fragment fn fs(v: Out) -> @location(0) vec4f {
  let turn = mat3x3f(vec3f(f.wind.x, -f.wind.y, 0.), vec3f(f.wind.y, f.wind.x, 0.), vec3f(0., 0., 1.));
  // along the wind, across it, and up from the middle of the ribbon: how they change from pixel to pixel
  let dx = turn*vec3f(dpdx(v.p.xy), dpdx(v.up));
  let dy = turn*vec3f(dpdy(v.p.xy), dpdy(v.up));
  let way = v.p - f.eye.xyz;
  let far = length(way);
  let d = way/far;
  // a pixel here is four in the picture of the ground, and along a slope each of them lies at another distance
  let end = vec2i(textureDimensions(scene_t)) - 1;
  let i = vec2i(v.at.xy)*2;
  let behind = vec4f(textureLoad(scene_t, min(i, end), 0).a, textureLoad(scene_t, min(i + vec2i(1, 0), end), 0).a,
    textureLoad(scene_t, min(i + vec2i(0, 1), end), 0).a, textureLoad(scene_t, min(i + 1, end), 0).a);
  let free = clamp((1./max(behind, vec4f(1e-6)) - far)/(0.6*v.dense.y) + 0.5, vec4f(0.), vec4f(1.));
  // right before the eye one would see that it is flat
  let gap = dot(free, vec4f(0.25))*smoothstep(1.5, 9., far);
  if gap <= 0. { discard; }
  let along = dot(v.p.xy, f.wind.xy);
  let side = dot(v.p.xy, vec2f(-f.wind.y, f.wind.x));
  let t = f.wind.w;
  // gusts, then streaks, then wisps
  let gust = noise(vec2f((along - 9.*t)/210., side/90.)).g;
  let a = soft_noise(vec2f((along - 9.5*t)/61., (side + v.up*1.5)/5.3),
    vec2f(dx.x/61., (dx.y + dx.z*1.5)/5.3), vec2f(dy.x/61., (dy.y + dy.z*1.5)/5.3)).r;
  let b = soft_noise(vec2f((along - 8.*t)/23., (side*0.7 - v.up*2.)/2.9 + 0.3),
    vec2f(dx.x/23., (dx.y*0.7 - dx.z*2.)/2.9), vec2f(dy.x/23., (dy.y*0.7 - dy.z*2.)/2.9)).g;
  let c = soft_noise(vec2f((along - 7.*t)/12., (v.up*1.7 + side*0.5)/1.3),
    vec2f(dx.x/12., (dx.z*1.7 + dx.y*0.5)/1.3), vec2f(dy.x/12., (dy.z*1.7 + dy.y*0.5)/1.3)).r;
  let windy = f.wind.z;
  var much = smoothstep(0.75 - 0.55*windy, 1.15 - 0.45*windy, 0.55*gust + 0.45*a + 0.25*b);
  much *= 0.25 + 1.5*smoothstep(0.25, 0.8, 0.5*b + 0.6*c);
  let across = exp(-3.2*v.side.x*v.side.x) - 0.04;
  // a ribbon that comes toward us is long to look through
  let axis = abs(dot(d, vec3f(f.wind.xy, 0.)));
  let through = min(1./sqrt(max(1. - axis*axis, 0.02)), 4.);
  let thick = v.much*much*max(across, 0.)*v.side.y*through*v.dense.x*windy*0.36*f.touch.z;
  let alpha = (1. - exp(-thick))*gap;
  if alpha < 0.002 { discard; }
  let s = spot(v.p.xy, vec2f(0.), vec2f(0.));
  // softer than on the ground, or along a crest the light would jump from one cell of the land to the next
  let sun = lit(s.shade, v.high, s.cell*6., 0.03);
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
