// Where each of the grains is that hop, and how it looks from afar (`hop.wgsl`).
// The ground where grains land: the land, the sand piled up beside rocks and the ripples (as in `ground.wgsl`), against the eye.
// `piled`: how much of that is such sand, above the land that throws shadows
struct Floor { z: f32, piled: f32, s: Spot }
fn ground_at(p: vec2f) -> Floor {
  let far = max(distance(p, f.eye.xy), 0.5*f.ahead.w);
  let wide = far*f.ripples.w;
  let dx = vec2f(wide, 0.);
  var s = spot(p, dx, dx.yx);
  let piled = drift(p);
  s.slope += piled.yz;
  s.still.x = max(s.still.x, 0.5*piled.x);
  let fine = 1. - smoothstep(0.10, 0.20, wide/f.ripples.x);
  var z = height_seen(p) + piled.x;
  if fine > 0. { z += fine*ripple_size(s, ripples_vary(p))*0.02*f.ripples.x*ripples(rippled(p, bent_there(p)), dx, dx.yx).z; }
  return Floor(z, max(piled.x, 0.), s);
}
@group(1) @binding(0) var<storage, read_write> grains: array<Grain>;
const SQUARES = 5;
@compute @workgroup_size(64) fn cs(@builtin(global_invocation_id) id: vec3u) {
  let k = id.x;
  if k < arrayLength(&grains) { grains[k] = hop(k); }
}
fn hop(k: u32) -> Grain {
  var o: Grain;
  let own = vec2i(i32(k >> 2u), 7);
  // each has its place in a square that goes along with us, small ones for what is close and large ones for the rest. When
  // the eye goes up, the grains of the smallest become those of the next larger one that there was not yet
  let up = f.ahead.w;
  let least = ceil(log2(2.4*up));
  let j = f32(own.x%SQUARES);
  let square = exp2(j + f32(SQUARES)*ceil((least - j)/f32(SQUARES)));
  let h = three(own, 21u);
  let g = three(own, 22u);
  // it starts steeply, the wind takes it along, and it comes down at 14 degrees
  let long = mix(0.035, 0.34, h.z*h.z);
  let high = 0.103*long;
  let last = sqrt(high*0.8155); // on earth
  let time = f.middle.w/last + g.x*7.;
  let n = floor(time);
  let t = time - n;
  let hop = vec2i(own.x, i32(n));
  let wind = f.wind.xy;
  let side = vec2f(-wind.y, wind.x);
  let gone = (0.347 + 0.653*t)*t;
  let ahead = normalize(f.ahead.xy + vec2f(1e-5, 0.));
  let middle = f.eye.xy + 0.42*square*ahead;
  let sway = long*0.3*(mix(hash(hop, 23u), hash(hop + vec2i(0, 1), 23u), t) - 0.5);
  let there = vec2f(h.x*square + long*(n + gone) - dot(middle, wind), h.y*square + sway - dot(middle, side));
  let near_ = there - round(there/square)*square;
  let inside = max(abs(near_.x), abs(near_.y))/square;
  let knocked = k & 3u;
  if inside > 0.48 || (knocked > 0u && (t > 0.5 || square > 12.*up)) { return o; }
  var p = middle + wind*near_.x + side*near_.y;
  let start = p - wind*long*gone;
  let from_ = ground_at(start);
  // it rests for a while where there is little wind, and none hops behind a crest
  let blows = 0.55*lifts(from_.s.still.y*gust(vec2f(dot(start, wind), dot(start, side)), f.wind.w, 0.01).x)
    *(1. - smoothstep(0.3, 0.7, from_.s.still.x));
  if hash(hop, 24u) + 0.04 > blows { return o; }
  var z = 0.;
  // as large as those on the ground (`tile.rs`)
  let some = three(own, 26u);
  var wide = 0.19*exp(0.61*(some.x + some.y + some.z + g.y - 2.));
  if knocked == 0u {
    z = mix(from_.z, ground_at(start + wind*long).z, t) + 4.*high*t*(1. - t);
  } else {
    // where it has just come down, others jump up
    let e = three(hop, 24u + knocked);
    let short = 0.0015 + 0.011*e.x*e.x;
    let low = short*mix(0.25, 0.7, e.y);
    let u = t*last/sqrt(low*0.8155);
    if u >= 1. || e.z > 0.75 { return o; }
    let turn_ = (e.z/0.75 - 0.5)*2.6;
    p = start + (wind*cos(turn_) + side*sin(turn_))*short*u;
    z = from_.z + 4.*low*u*(1. - u);
    wide *= 0.6;
  }
  let way = vec3f(p - f.eye.xy, z);
  let far = length(way);
  let d = way/far;
  let px = far*f.eye.w;
  if dot(way, f.ahead.xyz) < 0.2*up { return o; }
  let seen_at = f.clip*vec4f(way, 1.);
  if max(abs(seen_at.x), abs(seen_at.y)) > 1.15*seen_at.w { return o; }
  let r = 0.0005*wide;
  let radius = r/px;
  let soft = select(0., min(f.sand.w*abs(f.size.w/far - 1.), 0.045*f.size.y), f.size.w > 0.);
  // in life they turn some hundred times in a second. Slower, one sees each face come round
  let axis = normalize(three(own + vec2i(0, i32(knocked)), 25u) - 0.5 + 1e-4);
  let a = 3.14159265*(mix(12., 65., g.z)*f.middle.w*select(-1., 1., h.y > 0.5) + 3.*f32(knocked));
  o.spin = vec4f(axis*sin(a), cos(a));
  var sun = lit(from_.s.shade, z - from_.z + from_.piled, from_.s.cell);
  if sun > 0. { sun *= beside_rock(vec3f(p, z + f.eye.z), vec3f(0.), px); }
  // what one sees of it from afar
  var body = vec4f(0.);
  var flash = vec3f(0.);
  for (var j = 0; j < 10; j++) {
    let c = look(own_of(k), o.spin, d, spiral(j, 10, 0.5), sun, wide);
    body += vec4f(c.body, 1.)*c.there;
    flash += c.flash;
  }
  o.body = vec4f(body.rgb/max(body.a, 1.), body.a/10.);
  flash /= max(body.a, 1.);
  // it is lost in the haze only far away
  // and one right before the eye would hide everything
  let fade = (1. - smoothstep(2., 5., up))*select(1., smoothstep(0.4, 0.7, far/f.size.w), f.size.w > 0.);
  o.body.a *= fade;
  flash *= fade;
  // out of focus, most are so thin that nobody sees them
  let seen = o.body.a*radius*radius/(radius*radius + soft*soft + 0.3)*(1. + bright(flash)*f.look.x/l.sun.w);
  if seen < 0.003 { return o; }
  let glow = bright(flash)/max(l.sun.w, 1e-9)*radius*radius;
  let reach = radius + soft + 1.5 + min(sqrt(glow)*0.6, 0.02*f.size.y);
  o.flash = vec4f(flash, reach);
  o.way = vec4f(way, sun);
  o.size = vec4f(radius, soft, r, fade);
  return o;
}
