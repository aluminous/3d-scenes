// Grains that the wind carries along in hops, and small ones that they knock loose where they land. Each is a crystal that
// spins, and flashes when one of its faces throws the light of the lamp at us. The closer the eye is to the sand, the
// slower time goes for them, as in the films that show how sand moves. `hops.wgsl` works out where each of them is and how it
// looks from afar, `hopping.wgsl` draws them.
struct Grain {
  way: vec4f,   // where it is, seen from the eye; how much of the lamp it gets
  size: vec4f,  // its radius; that of a point out of focus, both in pixels; its radius in meters; less than 1 where it fades
  spin: vec4f,
  body: vec4f,  // its color, all over; how much of its circle it fills
  flash: vec4f, // what comes on top of that when a face catches the lamp; how far all of it reaches, in pixels. 0: it is not there
}
// Which grain number `k` is. One of four hops by itself, the others are knocked loose by it
fn own_of(k: u32) -> vec2i { return vec2i(i32(k >> 2u), 7 + i32(k & 3u)*50); }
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
  let flat_ = sand_lamp_relief(f.lamp.z); // as the ground they hop over
  let direct = l.sun.rgb*sun*flat_;
  let facing = dot(n, lamp);
  let nv = max(-dot(n, d), 0.05);
  // frosted: it shines all over, also on the side away from the lamp
  let ahead = sat(dot(d, lamp));
  var frosted = own_/PI*(direct*(1.1*max(facing, 0.) + 0.30 + 0.5*ahead*ahead) + l.glow.rgb*0.6);
  frosted += own_*(sky_from(n)*0.7*sand_relief(flat_sky()) + f.sand.rgb/PI*l.sun.rgb*max(lamp.z, 0.08)*0.5*flat_);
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
