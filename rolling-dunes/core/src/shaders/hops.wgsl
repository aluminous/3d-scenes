// Grains that the wind carries along in hops, and small ones that they knock loose where they land. Each is a crystal that
// spins, and flashes when one of its faces throws the light of the lamp at us. The closer the eye is to the sand, the
// slower time goes for them, as in the films that show how sand moves. Drawn over the finished picture (`final.wgsl`).
struct Hop {
  @builtin(position) at: vec4f,
  @location(0) q: vec2f, // from its middle, in pixels
  @location(1) @interpolate(flat) own: vec2i,
  @location(2) @interpolate(flat) spin: vec4f,
  @location(3) @interpolate(flat) way: vec4f, // where it is, seen from the eye; how much of the lamp it gets
  @location(4) @interpolate(flat) size: vec4f, // its radius; that of a point out of focus, both in pixels; its radius in meters
  @location(5) @interpolate(flat) body: vec4f, // its color, all over; how much of its circle it fills
  @location(6) @interpolate(flat) flash: vec3f, // what comes on top of that when a face catches the lamp
}
struct Seen { body: vec3f, flash: vec3f, there: f32 }

fn sky_from(d: vec3f) -> vec3f { // very softly
  return max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*d.x + l.sky[2].rgb*d.y + l.sky[3].rgb*d.z), vec3f(0.));
}
fn lobe(c: f32, rough: f32) -> f32 { // how much of a narrow light goes this far off its way
  let a = rough*rough;
  let q = c*c*(a - 1.) + 1.;
  return a/(PI*q*q);
}
// What a grain sends along `d`, `q` radii from its middle to the right and up. `wide`: how large it is, in millimeters
fn look(own: vec2i, spin: vec4f, d: vec3f, q: vec2f, sun: f32, wide: f32) -> Seen {
  let right = normalize(vec3f(d.y, -d.x, 1e-5));
  let above = cross(right, d);
  let sides = sides(own, wide);
  let o = turn_back(spin, right*q.x + above*q.y - d*2.)/sides;
  let e = turn_back(spin, d)/sides;
  let old = worn(own, wide);
  let s = strike(own, o, e, old);
  if s.far <= s.near { return Seen(vec3f(0.), vec3f(0.), 0.); }
  var of_ = stuff(three(own, 82u), hash(own, 83u) < 0.012);
  // what is worn is frosted, too
  of_.clear *= 1. - old;
  of_.rough = max(of_.rough, 0.10 + 0.3*old);
  let n = normalize(turn(spin, s.face/sides));
  let lamp = f.lamp.xyz;
  let own_ = f.sand.rgb*of_.color;
  let direct = l.sun.rgb*sun;
  let facing = dot(n, lamp);
  let nv = max(-dot(n, d), 0.05);
  // frosted: it shines all over, also on the side away from the lamp
  let ahead = sat(dot(d, lamp));
  var frosted = own_/PI*(direct*(1.1*max(facing, 0.) + 0.30 + 0.5*ahead*ahead) + l.glow.rgb*0.6);
  frosted += own_*(sky_from(n)*0.7 + f.sand.rgb/PI*l.sun.rgb*max(lamp.z, 0.08)*0.5);
  // clear: one looks through it, bent at both faces
  let into_ = refract(d, n, 1./1.54);
  let back = normalize(turn(spin, leave(own, o + e*s.near, turn_back(spin, into_)/sides, old)/sides));
  var out_ = refract(into_, -back, 1.54);
  var kept = 0.9;
  if dot(out_, out_) < 0.5 { out_ = reflect(into_, -back); kept = 0.75; }
  let floor_ = f.sand.rgb/PI*(l.sun.rgb*max(lamp.z, 0.08) + PI*l.sky[0].rgb);
  let tint = mix(vec3f(1.), min(own_*2.6, vec3f(1.)), 0.75);
  let clear = kept*tint*mix(floor_, sky_from(out_), smoothstep(-0.15, 0.15, out_.z));
  // the lamp itself, in the mirror of a face and through the grain
  let hv = normalize(lamp - 0.999*d);
  let fres = 0.045 + 0.955*pow(1. - sat(dot(hv, lamp)), 5.);
  var flash = direct*step(0., facing)*fres*lobe(max(dot(n, hv), 0.), of_.rough)*0.25/nv;
  flash += direct*of_.clear*kept*tint*lobe(max(dot(out_, lamp), 0.), 0.11)*0.7;
  let shine = sky_from(reflect(d, n))*(0.045 + 0.6*pow(1. - nv, 5.));
  return Seen(mix(frosted, clear, of_.clear*0.85) + shine, flash, 1.);
}
fn spiral(i: i32, all_: i32, turned: f32) -> vec2f {
  let a = f32(i)*2.39996 + turned;
  return sqrt((f32(i) + 0.5)/f32(all_))*vec2f(cos(a), sin(a));
}
// The ground where grains land: the land and its ripples (as in `ground.wgsl`)
struct Floor { z: f32, s: Spot }
fn ground_at(p: vec2f) -> Floor {
  let far = max(distance(p, f.eye.xy), 0.5*f.ahead.w);
  let wide = far*f.ripples.w;
  let dx = vec2f(wide, 0.);
  let s = spot(p, dx, dx.yx);
  let fine = 1. - smoothstep(0.10, 0.20, wide/f.ripples.x);
  var z = height(p);
  if fine > 0. { z += fine*ripple_size(s, p)*0.02*f.ripples.x*ripples(p, dx, dx.yx).z; }
  return Floor(z, s);
}
const NOWHERE = vec4f(0., 0., -1., 1.);
const SQUARES = 5;
@vertex fn vs_hop(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Hop {
  var o: Hop;
  o.at = NOWHERE;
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
  let blows = 0.55*lifts(gust(vec2f(dot(start, wind), dot(start, side)), f.wind.w, 0.01))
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
  let way = vec3f(p, z) - f.eye.xyz;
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
  o.own = own + vec2i(0, i32(knocked)*50);
  let sun = lit(from_.s.shade, z - from_.z, from_.s.cell);
  // what one sees of it from afar
  var body = vec4f(0.);
  var flash = vec3f(0.);
  for (var j = 0; j < 10; j++) {
    let c = look(o.own, o.spin, d, spiral(j, 10, 0.5), sun, wide);
    body += vec4f(c.body, 1.)*c.there;
    flash += c.flash;
  }
  o.body = vec4f(body.rgb/max(body.a, 1.), body.a/10.);
  o.flash = flash/max(body.a, 1.);
  // it is lost in the haze only far away
  // and one right before the eye would hide everything
  let fade = (1. - smoothstep(2., 5., up))*select(1., smoothstep(0.4, 0.7, far/f.size.w), f.size.w > 0.);
  o.body.a *= fade;
  o.flash *= fade;
  let glow = bright(o.flash)/max(l.sun.w, 1e-9)*radius*radius;
  let reach = radius + soft + 1.5 + min(sqrt(glow)*0.6, 0.02*f.size.y);
  let q = (vec2f(f32(i & 1u), f32(i >> 1u))*2. - 1.)*reach;
  let right = normalize(vec3f(d.y, -d.x, 1e-5));
  o.at = f.clip*vec4f(way + (right*q.x + cross(right, d)*q.y)*px, 1.);
  o.q = q;
  o.way = vec4f(way, sun);
  o.size = vec4f(radius, soft, r, fade);
  return o;
}
@fragment fn fs_hop(v: Hop) -> @location(0) vec4f {
  let radius = v.size.x;
  let soft = v.size.y;
  let far = length(v.way.xyz);
  let d = v.way.xyz/far;
  let uv = v.at.xy/f.size.xy;
  let behind = picture(uv);
  // is there ground before it?
  let free = select(1., sat((1./max(behind.a, 1e-6) - far)/v.size.z*0.5 + 0.7), behind.a > 0.);
  let off = length(v.q);
  // far away or out of focus: a disc
  let wide = sqrt(radius*radius + soft*soft);
  let edge = min(radius, soft) + 0.75;
  let much = min(radius*radius/(wide*wide + 0.3), 1.);
  var cover = much*v.body.a*(1. - smoothstep(wide - edge, wide + edge, off));
  var body = v.body.rgb;
  var flash = v.flash;
  let sharp = smoothstep(1.2, 2.6, radius/(soft + 0.6))*smoothstep(1.5, 3., radius)*(1. - smoothstep(4., 9., soft));
  if sharp > 0. && off < radius + soft + 1.5 {
    var sum = vec4f(0.);
    var more = vec3f(0.);
    // so many that they lie about a pixel apart: the edge of a grain would show as stripes, once for each look. Where that
    // would be too many, each pixel has its own
    let looks = clamp(i32(2.4*(soft + 0.6)*(soft + 0.6)), 8, 64);
    let turned = select(0.5, 2.*PI*fract(52.98*fract(dot(floor(v.at.xy), vec2f(0.0671, 0.00584)))), looks == 64);
    for (var i = 0; i < looks; i++) {
      let c = look(v.own, v.spin, d, (v.q + spiral(i, looks, turned)*(soft + 0.6))/radius, v.way.w, v.size.z*2000.);
      sum += vec4f(c.body, 1.)*c.there;
      // a flash is so bright that one look of many would do for white, and its blurred edge would come in steps
      more += c.flash/(1. + bright(c.flash)*f.look.x/l.sun.w*(0.25 + 0.15*min(soft, 4.)));
    }
    let n = max(sum.a, 1.);
    body = mix(body, sum.rgb/n, sharp);
    flash = mix(flash, more/n, sharp);
    cover = mix(cover, sum.a/f32(looks)*v.size.w, sharp);
  }
  cover *= free;
  // the glare round a flash
  let all_ = v.flash*radius*radius*v.body.a*free;
  let halo = all_*0.010/(off*off + 6. + 2.*soft*soft)*sat(1. - off/(radius + soft + 1.5 + 0.02*f.size.y));
  // over a grain that covers the whole pixel this is its light, and else what it adds to the light from behind
  let own = develop(body + flash + halo, uv, v.at.xy);
  let more = develop(behind.rgb + flash*cover + halo, uv, v.at.xy) - develop(behind.rgb, uv, v.at.xy);
  return vec4f(own*cover + max(more, vec3f(0.))*(1. - cover), cover);
}
