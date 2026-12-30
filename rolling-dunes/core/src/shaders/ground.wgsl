// The ground: sand from the shape of a dune down to the single grain.
@group(1) @binding(0) var streams_t: texture_2d<f32>;
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec3f, // from the eye to the ground
  // what changes so little from one pixel to the next that it is known well enough at the corners:
  @location(1) @interpolate(perspective, centroid) slope: vec3f, // of the ground, roughly; how high ripples are
  @location(2) @interpolate(perspective, centroid) bent: vec4f,  // `bent_there`, and how much dust hangs over it
  @location(3) @interpolate(perspective, centroid) blows: vec4f, // the wind: `gust`, and `bends`
}
const SIDE = 16u; // cells along the side of a square (`ground.rs`)
// How steep the ground is, as seen through a sieve with holes this wide
fn lean(p: vec2f, wide: f32) -> vec2f {
  var sum = vec2f(0.);
  var left = 1.;
  for (var k = 3; k >= 0; k--) {
    var w = left;
    if k > 0 { w *= within(p, k); }
    if w > 0.001 {
      let level = f.levels[k];
      let blur = log2(max(wide/level.w, 1.));
      sum += w*textureSampleLevel(slope_t, round_, (p - level.xy)*level.z + 0.5/1024., k, blur).xy;
      left -= w;
    }
  }
  return sum;
}
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) square: vec4f) -> Out { // corner, size of a cell, and how far away a larger one takes over
  // the grid, and after it the aprons along its four sides
  const W = SIDE + 1u;
  let cell = square.z;
  var g = vec2u(i%W, i/W);
  var down = 0.;
  if i >= W*W {
    let k = i - W*W;
    let end = ((k/W) & 1u)*SIDE;
    g = select(vec2u(end, k%W), vec2u(k%W, end), k < 2u*W);
    down = cell*0.7 + 0.02;
  }
  let corner = square.xy - f.eye.xy;
  var at = corner + vec2f(g)*cell;
  // before a square gives way to one with larger cells its points move to where those of the larger one are
  at -= vec2f(g & vec2u(1u))*cell*sat((length(at)/square.w - 0.85)/0.15);
  let p = square.xy + (at - corner);
  let piled = drift(p);
  var z = height_seen(p) + piled.x;
  // far away the land sinks behind the horizon, or one would see where it ends
  let beyond = max(length(at) - 9000., 0.);
  z -= beyond*beyond*6e-6;
  // how large a cell may be at this distance where the land is not even
  let wide = max(length(vec3f(at, z)), 0.5*f.ahead.w)*f.ripples.w;
  var slope = lean(p, wide) + piled.yz;
  // close by the ripples are real
  let fine = 1. - smoothstep(0.10, 0.20, length(vec3f(at, z))*f.ripples.w/f.ripples.x);
  let much = ripples_vary(p);
  let bent = bent_there(p);
  if fine > 0. {
    let dx = vec2f(wide, 0.);
    var s = spot(p, dx, dx.yx);
    s.slope += piled.yz;
    s.still.x = max(s.still.x, 0.5*piled.x);
    let r = fine*ripple_size(s, much)*ripples(rippled(p, bent), dx, dx.yx);
    z += 0.02*f.ripples.x*r.z;
    slope += r.x*f.wind.xy + r.y*vec2f(-f.wind.y, f.wind.x);
  }
  let way = vec3f(at, z - down);
  var seen_at = f.clip*vec4f(way, 1.);
  seen_at = vec4f(seen_at.xy + f.face.zw*seen_at.w, seen_at.zw);
  var blows = vec4f(0.);
  var dusty = 1.;
  if f.wind.z > 0.05 {
    let q = on_wind(p);
    let gust_ = gust(q, f.wind.w, wide);
    blows = vec4f(gust_.x, bends(moves_with(q, f.wind.w)));
    dusty = gust_.y;
  }
  return Out(seen_at, way, vec3f(slope, much), vec4f(bent, dusty), blows);
}

// ───── sand so close that one sees its grains ─────

const GRAIN = 0.00035; // a large grain, in meters
const HEAP = GRAIN*40.; // the side of the picture of them (`tile.rs`)
const TILE = 2048.;  // its points
const DEEP = GRAIN*1.6; // from the lowest point in it to the highest
const GLITTER = 0.012; // of so many grains a face throws the lamp at us, at best
struct Pile {
  n: vec3f,     // which way the face looks that we see
  even: f32,    // 0 where the picture of the heap mixes it with the next one
  open: f32,    // how much of the sky it sees
  sun: f32,     // how much of the lamp its neighbors leave
  under: f32,   // 1 where it is so far under the middle of the grain that we would look past it, into the dark
  kind: Stuff,
}
fn heap(at: vec2f, k: f32) -> f32 { return textureSampleLevel(tile_t, round_, at, k).b; }
// Where a look along `d` meets the heap that comes to the ground `way` from the eye
struct Hit {
  at: vec2f,  // in the picture of the heap
  t: f32,     // how deep in it, 0 to 1
  m: vec4f,   // what the picture tells there
  one: vec4f, // and at the nearest of its points: that is a single grain
  own: vec2i, // which one
}
// `up`: which way the ground looks there; `big`: how much larger the grains are than usual
fn hit(way: vec2f, d: vec3f, up: vec3f, px: f32, relief: f32, big: f32) -> Hit {
  let side = HEAP*big;
  let k = log2(max(px/side*TILE, 1.));
  let start = fract(f.eye.xy/side) + way/side;
  let deep = DEEP/HEAP*relief;
  let onto = dot(d, up);
  let run = (d.xy - up.xy*onto)/max(-onto, 0.10)*deep;
  // the steeper we look down, the fewer steps it takes
  let steps = clamp(ceil(length(run)*(HEAP/GRAIN)*3.6), 4., 16.);
  var t = 0.;
  var next = 0.;
  for (var i = 1.; i <= steps; i += 1.) {
    next = i/steps;
    if 1. - next < heap(start + run*next, k) { break; }
    t = next;
  }
  // closer and closer to where we meet it
  for (var i = 0; i < 4; i++) {
    let half_ = 0.5*(t + next);
    if 1. - half_ < heap(start + run*half_, k) { next = half_; } else { t = half_; }
  }
  t = next;
  // a little farther in, or it could still be the one before
  let at = start + run*t + run/max(length(run), 1e-5)*(0.8/TILE);
  let one = textureLoad(tile_t, vec2i(fract(at)*TILE), 0);
  return Hit(at, t, textureSampleLevel(tile_t, round_, at, k), one, grain_at(at, one, side));
}
fn grain_at(at: vec2f, one: vec4f, side: f32) -> vec2i {
  return vec2i(vec2f(round(one.a*255.), 0.) + (floor(f.eye.xy/side) + floor(at))*vec2f(256., 1.));
}
// Wind sorts sand on its ripples: coarse grains roll and are pushed, and stay on the crests, where they are 50 to 80 of a
// hundred, against 10 to 20 in the troughs (Sharp 1963). Heavy dark ore stays there as well, between them.
// `crest`: 1 on a crest, 0 in a trough
const COARSE = 1.7; // so much larger they are
fn is_coarse(own: vec2i, crest: f32) -> bool { return hash(own, 84u) < mix(0.10, 0.68, crest); }
fn pile(way: vec2f, d: vec3f, up: vec3f, px: f32, relief: f32, crest: f32) -> Pile {
  // do we look at a coarse grain? They lie on top of the others
  let side = HEAP*COARSE;
  let first = fract(f.eye.xy/side) + way/side;
  let lean = d.xy/max(-dot(d, up), 0.2)*(0.5*DEEP*relief/side);
  let a = first;
  let b = first + lean;
  let own_a = grain_at(a, textureLoad(tile_t, vec2i(fract(a)*TILE), 0), side);
  let own_b = grain_at(b, textureLoad(tile_t, vec2i(fract(b)*TILE), 0), side);
  if is_coarse(own_a, crest) || is_coarse(own_b, crest) {
    let h = hit(way, d, up, px, relief, COARSE);
    if is_coarse(h.own, crest) { return grain(h, up, px/COARSE, relief, false); }
  }
  let h = hit(way, d, up, px, relief, 1.);
  return grain(h, up, px, relief, h.one.a < 8.5/255. || hash(h.own, 85u) < 0.05*crest*crest);
}
fn grain(h: Hit, up: vec3f, px: f32, relief: f32, dark: bool) -> Pile {
  let k = log2(max(px/HEAP*TILE, 1.));
  let deep = DEEP/HEAP*relief;
  let at = h.at;
  let t = h.t;
  let m = h.m;
  let one = h.one;
  let own = h.own;
  // seen from the side it is a ball, too, though the picture knows only its upper half
  let under = max(m.b - (1. - t), 0.)*deep*HEAP/GRAIN;
  let a = three(own, 81u);
  let b = three(own, 82u);
  let tx = normalize(vec3f(1. - up.x*up.x, -up.x*up.yz));
  let ty = cross(up, tx);
  var g = m.xy*2. - 1.;
  g += (a.xy - 0.5)*0.3;
  g *= min(1., 0.98/max(length(g), 1e-4));
  var o: Pile;
  o.n = tx*g.x + ty*g.y + up*sqrt(max(1. - dot(g, g), 0.));
  // do the neighbors stand in the light?
  let l = vec3f(dot(f.lamp.xyz, tx), dot(f.lamp.xyz, ty), dot(f.lamp.xyz, up));
  let flat_ = max(length(l.xy), 0.05);
  let high = 1. - t;
  var most = -1.;
  for (var i = 1; i <= 6; i++) {
    let s = GRAIN/HEAP*0.13*f32(i*i + i);
    most = max(most, heap(at + l.xy/flat_*s, k) - high - s*(l.z/flat_)/deep);
  }
  o.even = 1. - smoothstep(0.012, 0.045, distance(one.xy, m.xy));
  o.under = smoothstep(0.02, 0.30, under);
  o.sun = (1. - smoothstep(-0.02, 0.10, most))*(1. - o.under);
  o.open = sat(0.62 + 1.7*(high - heap(at, k + 5.6)));
  o.kind = stuff(b, dark);
  return o;
}

// A flash that falls on less than a pixel would come and go with every move: not much more than film can hold, unless it
// is out of focus and lights up a whole disc, `soft` pixels wide
fn limit(c: vec3f, soft: f32) -> f32 { return 0.6/(1. + 3.2*soft*soft)*bright(c)*f.look.x/l.sun.w; }
// The light from a grain. `color`: of all sand here, and `around` it; `sun`: how much of the lamp comes down to the
// heap; `shine`: how much of what its faces throw at us, blurred over `soft` pixels
fn grain_light(g: Pile, d: vec3f, up: vec3f, color: vec3f, around: vec3f, sun: f32, open: f32, shine: f32, soft: f32) -> vec3f {
  let lamp = f.lamp.xyz;
  let own = color*g.kind.color;
  let facing = dot(g.n, lamp);
  let direct = l.sun.rgb*sun*g.sun*max(facing, 0.);
  // frosted ones are bright where they face the lamp
  var c = own/PI*direct*(1. - 0.75*g.kind.clear)*1.15;
  // clear ones gather the light on the side opposite to it
  let beyond = -dot(g.n - up*dot(g.n, up), normalize(lamp - up*dot(lamp, up)));
  let inside = 0.05 + g.kind.clear*(0.10 + 1.1*smoothstep(0.15, 0.85, beyond));
  c += own/PI*l.sun.rgb*sun*(0.3 + 0.7*g.sun)*inside*(0.4 + 0.6*g.open);
  // the sky and the grains around
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*g.n.x + l.sky[2].rgb*g.n.y + l.sky[3].rgb*g.n.z), vec3f(0.));
  let sheet = around/PI*(l.sun.rgb*sun*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  c += own*(dome*open*g.open + sheet*(1. - open*g.open)*0.55)*(1. - 0.4*g.kind.clear);
  c += own/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*open*g.open;
  // its faces are mirrors, some better than others
  let hv = normalize(lamp - 0.999*d);
  let a2 = g.kind.rough*g.kind.rough;
  let nh = max(dot(g.n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let nv = max(dot(g.n, -d), 0.05);
  let nl = max(facing, 0.);
  let less = 0.5/mix(2.*nl*nv, nl + nv, g.kind.rough);
  let fres = 0.045 + 0.955*pow(1. - sat(dot(hv, lamp)), 5.);
  // not along its edges: there would be dots that come and go
  let flash = direct*fres*a2/(PI*q*q)*less;
  c += flash/(1. + limit(flash, soft))*shine*g.even;
  let up_ = reflect(d, g.n);
  let sky_ = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*up_.x + l.sky[2].rgb*up_.y + l.sky[3].rgb*up_.z), vec3f(0.));
  c += sky_*open*g.open*(0.045 + 0.6*pow(1. - nv, 5.))*(1. - 0.7*g.kind.rough);
  return c*mix(vec3f(1.), vec3f(0.34, 0.22, 0.15), g.under);
}

// From where one no longer tells grains apart, some faces still throw the lamp right at us. How much more light than all
// of them together do they send from here? 1 on the whole. `half_`: how a face must lean for that; `share`: of the grains
// that have such a face; `less`: `limit` of the light of all of them
fn glitter(p: vec2f, dx: vec2f, dy: vec2f, half_: vec2f, share: f32, less: f32) -> f32 {
  let level = log2(max(max(length(dx), length(dy))*1.4/GRAIN, 1.));
  let turned = dx.x*dy.y - dx.y*dy.x;
  var sum = 0.;
  for (var j = 0; j < 2; j++) {
    // squares of two sizes take turns, larger than a pixel
    let k = i32(level) + j;
    let w = select(1. - fract(level), fract(level), j == 1);
    let e = GRAIN*exp2(f32(k));
    let cell = vec2i(floor(p/e));
    let n_ = stir(cell, 100u + u32(k));
    let a = thirds(n_);
    // it goes out when we move on, and others light up
    let lean = half_/0.13 + a.xy*8.;
    let other = bitcast<vec2u>(vec2i(floor(lean)));
    let m_ = (n_ ^ (other.x*0x8da6b343u) ^ (other.y*0xd8163841u))*0x5bd1e995u;
    let b = thirds(m_ ^ (m_ >> 15u));
    // most are faint, and a few brilliant
    let r = 2.*(fract(lean) - 0.5);
    let near_ = max(1. - dot(r, r), 0.);
    let now_ = 11.46*near_*near_*a.z*a.z;
    // how many of them are there? (Poisson)
    let many = share*exp2(2.*f32(k));
    let up_to = exp(-many)*vec4f(1., 1. + many, 1. + many + many*many*0.5, 1. + many + many*many*(0.5 + many/6.));
    let n = dot(step(up_to, vec4f(b.x)), vec4f(1.));
    // a dot as large as a pixel
    let off = (vec2f(cell) + 0.15 + 0.7*b.yz)*e - p;
    let q = vec2f(off.x*dy.y - off.y*dy.x, off.y*dx.x - off.x*dx.y)/turned;
    let peak = n/many*now_*e*e/max(abs(turned), 1e-12)/2.24;
    sum += w*mix(peak/(1. + less*peak)*exp(-1.4*dot(q, q)), 1., smoothstep(1., 40., many));
  }
  return sum;
}

// Furrows of a finger: what they add to the slope, and to the color
fn marks(p: vec2f) -> vec3f {
  let count = i32(f.touch.x);
  if count == 0 || distance(p, f.middle.xy) > f.touch.y { return vec3f(0.); }
  var out = vec3f(0.);
  var most = 0.;
  for (var i = 0; i < count; i++) {
    let m = f.marks[i];
    let w = m.w;
    var to = p - m.xy;
    var age = m.z;
    // a line from the point before, if the finger came from there
    if i > 0 {
      let b = f.marks[i - 1];
      let line = m.xy - b.xy;
      let long = dot(line, line);
      if b.z - m.z < 0.4 && long < w*w*400. && long > 0. {
        let t = sat(dot(p - b.xy, line)/long);
        to = p - b.xy - line*t;
        age = mix(b.z, m.z, t);
      }
    }
    // the wind fills it again
    let left = exp(-age*(0.02 + 0.20*f.wind.z));
    let far = length(to);
    let q = far/w;
    let near_ = left/(1. + q*q);
    if near_ > most && q < 3. {
      most = near_;
      // down in the middle, up along the rims
      let g = exp(-q*q);
      let rise = 1.5*q*g - 2.2*(q - 1.45)*exp(-4.*(q - 1.45)*(q - 1.45));
      out = vec3f(to/max(far, 1e-5)*rise*left*0.8, -0.10*g*left);
    }
  }
  return out;
}

fn specks(at: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  if magnified(dx, dy, 1./256.) { return textureSampleLevel(noise_t, round_, at, 0.); }
  return textureSampleGrad(noise_t, round_, at, dx, dy);
}

// Sand that has slid, and what slides right now (`slides.wgsl`)
const STREAK = vec2f(0.61, 6.7); // the side of the picture of the streaks in it, across and along, in meters
struct Slid {
  slope: vec2f, // what it adds to that of the dune
  sun: f32,     // how much of the lamp the sand around leaves
  runs: f32,    // how fast it is, in meters a second
  color: f32,   // how much lighter it is
  inside: f32,  // 1 where we know all that, 0 elsewhere
}
fn slid(p: vec2f, dx: vec2f, dy: vec2f, wide: f32) -> Slid {
  var o = Slid(vec2f(0.), 1., 0., 0., 0.);
  if f.slid.x == 0. { return o; }
  let down = f.slide.zw;
  let turn = mat2x2f(down.y, down.x, -down.x, down.y);
  let q = turn*(p - f.slide.xy); // along the edge, and down
  let at = q*f.slid.xy;
  o.inside = smoothstep(0., 1., min(min(at.x, 1. - at.x)*16., min(at.y, 1. - at.y)*10.));
  if o.inside == 0. { return o; }
  let m = textureSampleLevel(slide_t, smooth_, at, 0.);
  // it is made of streaks that run along with it. Two pictures of them take turns, or they would be drawn out more and more
  o.runs = max(m.z - 1., 0.);
  let new_ = min(m.z, 1.);
  let gx = turn*dx/STREAK;
  let gy = turn*dy/STREAK;
  var streaks = vec2f(0.);
  if new_ > 0.02 {
    let still = textureSampleGrad(noise_t, round_, q/STREAK, gx, gy).rg;
    var moves = vec2f(0.);
    let much = smoothstep(0.01, 0.10, o.runs);
    if much > 0. {
      for (var i = 0; i < 2; i++) {
        let t = f.slid.z/1.2 + 0.5*f32(i);
        let n = floor(t);
        let gone = t - n;
        let own = three(vec2i(i32(n) & 63, i), 71u).xy;
        let w = 1. - abs(2.*gone - 1.);
        moves += w*textureSampleGrad(noise_t, round_, (q - vec2f(0., o.runs*1.2*(gone - 0.5)))/STREAK + own, gx, gy).rg;
      }
    }
    streaks = mix(still, moves, much) - 0.5;
  }
  let fine = 1. - smoothstep(0.15, 0.6, wide);
  let slope = m.xy*fine + vec2f(0.22*streaks.x, 0.)*new_;
  o.slope = o.inside*(slope*turn);
  o.sun = mix(1., m.w, o.inside);
  o.color = o.inside*new_*(0.03 + 0.25*streaks.y);
  return o;
}

// The ground between the dunes, where the wind has blown away all sand. Far from rock that is down to where the ground water
// keeps it damp: grey clay and silt, with crusts of gypsum and salt that dry up and break into plates. Before the tableland it
// is hard rock with what has come down from there: a pavement of stones that sand and wind have left behind, dark with varnish
struct Bare {
  much: f32,    // 0 where sand hides it, 1 where it lies open
  color: vec3f,
  slope: vec2f, // what the plates add to it
}
// `thick`: how thick the sand lies there, in meters; `wide`: how much of it a pixel covers; `clay`: 1, or 0 for stone
fn bare(p: vec2f, thick: f32, wide: f32, clay: f32) -> Bare {
  var o = Bare(0., vec3f(0.), vec2f(0.));
  if thick > 0.6 { return o; }
  // thin sand lies in sheets with ragged edges, a little longer along the wind, wherever the ground is lower
  let q = on_wind(p);
  let large = noise(vec2f(q.x/230., q.y/120.)).r;
  let some = noise(vec2f(q.x/61., q.y/37.) + 0.3).rg;
  let small = noise(vec2f(q.x/14.7, q.y/8.3)).rg;
  let tiny = noise(vec2f(q.x/2.9, q.y/1.7)).rg;
  let low = 0.40*(large - 0.60) + 0.22*(some.x - 0.5) + 0.12*(small.x - 0.5) + 0.06*(tiny.x - 0.5);
  let soft = 0.015 + 0.05*sat(wide/6.);
  o.much = 1. - smoothstep(-soft, soft, thick - 0.05 + low);
  if o.much == 0. { return o; }
  if clay < hash(vec2i(floor(p/0.4)), 93u)*0.98 + 0.01 { return stony(o.much, p, wide, vec4f(large, some.x, small.x, tiny.x)); }
  // grey all over; darker where it is damp, and paler where salt has come up with the water and dried
  let salt = 0.55*some.y + 0.22*small.y + 0.23*tiny.y;
  o.color = vec3f(0.300, 0.276, 0.236)*(1. + 0.9*(salt - 0.5) + 0.5*(large - 0.5));
  o.color = mix(o.color, vec3f(0.47, 0.445, 0.40), 0.6*smoothstep(0.54, 0.74, salt));
  // plates about a meter wide, with raised edges; not everywhere
  let near_ = (1. - smoothstep(0.05, 0.25, wide))*smoothstep(0.30, 0.55, 0.6*some.x + 0.4*small.x);
  if near_ > 0. {
    // bent by sines: the picture of noise has corners that would show from close by
    var g = p/1.1;
    g += 0.55*sin(g.yx*0.41 + 1.9*sin(g*0.23 + vec2f(0., 1.)) + vec2f(0., 2.));
    g += 0.16*sin(g.yx*1.9 + 1.7*sin(g*1.3 + vec2f(1., 0.)) + vec2f(0.5, 3.));
    g += 0.05*sin(g.yx*6.1 + 1.9*sin(g*4.3) + vec2f(2., 0.7));
    g += 0.014*sin(g.yx*19. + 2.1*sin(g*13.) + vec2f(1., 4.));
    let cell = floor(g);
    var one = vec4f(9.); // the nearest middle: which way, how far
    var two = 9.;
    for (var y = -1; y <= 1; y++) {
      for (var x = -1; x <= 1; x++) {
        let c = cell + vec2f(f32(x), f32(y));
        let to = c + 0.15 + 0.7*three(vec2i(c), 91u).xy - g;
        let far = length(to);
        if far < one.z { two = one.z; one = vec4f(to, far, hash(vec2i(c), 92u)); } else if far < two { two = far; }
      }
    }
    let edge = two - one.z;
    let rim = smoothstep(0.16, 0.03, edge);
    let gap = smoothstep(0.035, 0.0, edge);
    o.slope = near_*(-one.xy/max(one.z, 0.01)*0.30*rim*(1. - gap) + 0.05*(vec2f(one.w, fract(one.w*7.)) - 0.5));
    o.color *= 1. + near_*(0.16*(one.w - 0.5) + 0.20*rim*(1. - gap) - 0.35*gap);
  }
  return o;
}

// Stones side by side, the large ones thinly spread, with sand between them. `n`: noise of four sizes
fn stony(much: f32, p: vec2f, wide: f32, n: vec4f) -> Bare {
  var o = Bare(much, vec3f(0.), vec2f(0.));
  // here more of them, there fewer
  let many = sat(0.62 + 1.1*(n.x - 0.5) + 1.3*(n.y - 0.5) + 0.8*(n.z - 0.5) + 0.5*(n.w - 0.5));
  let sand = f.sand.rgb*0.80;
  let stone = mix(vec3f(0.120, 0.074, 0.054), vec3f(0.215, 0.128, 0.086), sat(0.5 + 2.*(n.z - 0.5) + n.w - 0.5));
  var color = mix(sand, stone, 0.80*many);
  var slope = vec2f(0.);
  // each by itself, in three sizes
  var size = 0.62;
  for (var k = 0u; k < 3u; k++) {
    let seen = 1. - smoothstep(0.10, 0.45, wide/size);
    if seen <= 0. { size *= 0.36; continue; }
    let g = p/size + vec2f(f32(k)*17.3, f32(k)*5.1);
    let cell = vec2i(floor(g));
    var best = vec4f(0.); // which way it slopes, how high it is there, and its own number
    for (var i = 0; i < 4; i++) {
      let c = cell + select(vec2i(0), vec2i(sign(fract(g) - 0.5)), vec2<bool>((i & 1) == 1, (i & 2) == 2));
      let a = three(c, 101u + k);
      if a.z > many*select(0.92, 0.30, k == 0u) { continue; }
      let b = three(c, 111u + k);
      let wide_ = 0.20 + 0.26*b.x;
      let turn = b.y*6.283;
      let to = g - vec2f(c) - 0.5 - 0.42*(a.xy - 0.5);
      let at = vec2f(to.x*cos(turn) + to.y*sin(turn), to.y*cos(turn) - to.x*sin(turn))*vec2f(1., 1.25 + 0.5*b.z)/wide_;
      // not quite round: the corners are worn
      let far = pow(pow(abs(at.x), 2.8) + pow(abs(at.y), 2.8), 1./2.8);
      let high = 1. - far;
      if high > best.z*1.0 && far < 1. {
        let out = at/max(length(at), 1e-3)*smoothstep(0.35, 0.95, far)*1.5;
        best = vec4f(vec2f(out.x*cos(turn) - out.y*sin(turn), out.x*sin(turn) + out.y*cos(turn)), high, b.z);
      }
    }
    if best.z > 0. {
      let on = seen*smoothstep(0., 0.10, best.z);
      color = mix(color, stone*(0.65 + 0.9*best.w), on);
      slope = mix(slope, best.xy, on);
    }
    size *= 0.36;
  }
  o.color = color;
  o.slope = slope;
  return o;
}

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let at = v.way + f.eye.xyz;
  let p = at.xy;
  let far = length(v.way);
  let d = v.way/far;
  let px = far*f.eye.w; // what a pixel covers, across
  // the piece of ground under this pixel, worked out: what the graphics card says is wrong along the edges of patches
  let up = normalize(vec3f(-v.slope.xy, 1.));
  let onto = min(dot(up, d), -0.035);
  let r_ = f.right.xyz/f.right.w;
  let u_ = f.up.xyz/f.up.w;
  let dx = px*(r_ - d*dot(up, r_)/onto).xy;
  let dy = px*(u_ - d*dot(up, u_)/onto).xy;
  let wide = max(sqrt(length(dx)*length(dy)), px);
  let lamp = f.lamp.xyz;
  var s = spot(p, dx, dy);
  // beside rock it lies higher, and out of the wind
  let piled = drift(p);
  s.slope += piled.yz;
  s.still.x = max(s.still.x, 0.5*piled.x);
  let soft = select(0., blurred(1./far), f.size.w > 0.);

  // what lies here
  let steep = length(s.slope);

  // ripples
  var slope = s.slope;
  let size = ripple_size(s, v.slope.z);
  let waves = rippled(p, v.bent.xyz);
  var r: vec4f;
  if px < 3.*f.ripples.x {
    r = ripples(waves, dx, dy);
  } else {
    // where a pixel holds some of them nothing is left but how rough they make the ground: the mean of all
    let all_ = textureSampleLevel(ripple_t, round_, vec2f(0.5), 9.);
    r = vec4f(all_.xy, all_.w, max(all_.z - all_.x*all_.x, 0.));
  }
  let rs = r.xy*size;
  slope += rs.x*f.wind.xy + rs.y*vec2f(-f.wind.y, f.wind.x);
  var rough = r.w*size*size + 0.02; // spread of the slopes in a pixel, squared
  // what is on its way with the wind is paler than what has lain still for long
  let sand = f.sand.rgb*coat(s.skin.x);
  var color = sand;
  // coarse grains gather on the crests of ripples, and dark ore with them. The coarser, the darker: light goes farther through
  // each grain before it comes out
  color *= 1. - vec3f(0.085, 0.10, 0.10)*r.z*min(size, 1.4);

  // specks: many grains in a pixel become one color, as they do in life
  var s1 = 0.5;
  var s2 = 0.5;
  let far_off = 1. - smoothstep(0.02, 0.08, wide);
  if far_off > 0. { s2 = specks(p.yx*2.17, dx.yx*2.17, dy.yx*2.17).a; }
  // 0: every grain can be told from the next; 1: none, because they are too small, or blurred behind what is in focus
  let whole = max(smoothstep(0.00013, 0.00036, wide), smoothstep(0.7*GRAIN, 1.6*GRAIN, px*soft)*step(f.size.w, far));
  if whole > 0. && far_off > 0. { s1 = specks(p*13.1, dx*13.1, dy*13.1).b; }
  color *= 1. + (1.1*(s1 - 0.5)*whole + 0.16*(s2 - 0.5))*far_off;

  // where there is no sand
  let ground = bare(p, s.skin.y*1.275 + max(piled.x, 0.), wide, s.skin.z);
  if ground.much > 0. {
    color = mix(color, ground.color*(1. + 0.5*(color/sand - 1.)), ground.much);
    slope += ground.slope*ground.much;
  }

  // where sand slides
  let new_ = slid(p, dx, dy, wide);
  slope += new_.slope;
  color *= 1. + new_.color;
  // tongues of sand that came down other slip faces
  let down = s.slope/max(steep, 0.001);
  let face = smoothstep(0.50, 0.60, steep)*(1. - new_.inside);
  if face > 0. {
    let across = vec2f(dot(p, vec2f(-down.y, down.x)), dot(p, down));
    let t = noise(vec2f(across.x/7., across.y/90.)).rg - 0.5 + 0.35*(noise(vec2f(across.x/1.9, across.y/31.)).gr - 0.5);
    slope += face*0.16*t.x*vec2f(-down.y, down.x)*(1. - smoothstep(0.3, 2., wide));
    color *= 1. + face*0.10*t.y;
  }

  let mark = marks(p);
  slope += mark.xy;
  color *= 1. + mark.z;
  // the light
  let n = normalize(vec3f(-slope, 1.));
  let open = s.open*piled.w;
  var sun = lit(s.shade, max(piled.x, 0.), s.cell)*new_.sun;
  if sun > 0. { sun *= beside_rock(at, vec3f(0.), px); }
  var ripple_shade = 1.;
  let near_ = (1. - smoothstep(0.10, 0.25, wide/f.ripples.x))*min(size, 1.); // no shadow takes more than all
  if near_ > 0.02 && sun > 0. && lamp.z > 0. {
    // the crests of ripples throw shadows
    let h0 = r.z;
    let amp = 0.02*f.ripples.x*size;
    let run = normalize(lamp.xy + vec2f(1e-5, 0.));
    // the ground itself leans, too
    let climb = (f.lamp.w - dot(s.slope, run))/amp;
    var most = -1.;
    let from_ = waves.at + PART*(waves.first + round(waves.second));
    let by = vec2f(dot(run, f.wind.xy), dot(run, vec2f(-f.wind.y, f.wind.x)))/ripple_tile();
    let level = log2(max(wide, f.ripples.x*0.03)/ripple_tile()*512.);
    for (var i = 1; i <= 7; i++) {
      let t = f.ripples.x*0.115*f32(i);
      most = max(most, textureSampleLevel(ripple_t, round_, from_ + by*t, level).w - h0 - t*climb);
    }
    ripple_shade = 1. - near_*smoothstep(-0.12, 0.32, most);
  }
  let facing = dot(n, lamp);
  // some of a rough surface always looks at the lamp
  let spread = sqrt(rough)*length(lamp.xy);
  let m = 0.5*(facing + sqrt(facing*facing + 0.64*spread*spread*spread));
  let v_n = max(dot(n, -d), 0.03);
  // sand throws light back, most where one looks along it
  let to_lamp = dot(-d, lamp);
  let back = 1. + 0.28*(1. - v_n)*max(to_lamp, 0.) + 0.18*(1. - v_n)*(1. - v_n);
  let shadow = sun*ripple_shade;
  var c = color/PI*l.sun.rgb*m*back*shadow;
  // light that shines through the edges toward us
  let through = pow(sat(-to_lamp), 3.)*(1. - v_n)*(1. - v_n);
  c += color*0.10*through*l.sun.rgb*sun*0.6;
  // the shine of the faces of many grains
  let hv = normalize(lamp - 0.999*d);
  let a2 = clamp(0.30 + rough*2., 0.09, 0.9);
  let nh = max(dot(n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let fres = 0.04 + 0.96*pow(1. - sat(dot(hv, lamp)), 5.);
  let mean = l.sun.rgb*shadow*fres*a2/(PI*q*q)*0.25*sat(m*3.);
  let less = limit(mean, soft);
  var some = 1.;
  let many = GLITTER*a2*a2/(q*q);
  // the faces of a single grain are soon smaller than a pixel
  let tiny = max(whole, smoothstep(0.11*GRAIN, 0.22*GRAIN, px));
  if tiny > 0. && wide < 0.08 && mean.g > 0. {
    // grains that roll flash and go out
    let hu = hv/max(hv.z, 0.2) + select(0., f.slid.z, new_.runs > 0.03);
    // most of them are not quite flat. The few that are one sees from farther away
    let few = smoothstep(0.0018, 0.009, wide);
    let much = mix(0.88, 0.15, few)*(1. - smoothstep(0.03, 0.08, wide));
    some = min(1. - much + much*glitter(p, dx, dy, hu.xy, many*exp(-4.6*few), less*much), 200.);
  }
  let shine = mean*some*(1. - 0.85*ground.much);
  c += shine;
  // the glow round the sun, softer
  let half_lit = 1. - smoothstep(0., 0.2, s.shade.x/max(s.shade.y, 0.5*s.cell));
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*half_lit;
  // the sky, and light from other sand
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  let sheet = sand/PI*(l.sun.rgb*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // what we see of the sand around is lit where it faces the lamp
  // but rock gives little back
  let bounce = sheet*((1. - s.open)*0.9*piled.w + 0.25*(1. - piled.w) + 0.35*(1. - n.z));
  c += color*(dome*open + bounce);
  if whole < 1. {
    let crest = mix(0.12, smoothstep(-0.6, 0.8, r.z), min(size, 1.));
    let g = pile(v.way.xy, d, n, px, 1. - 0.6*ground.much, crest*(1. - ground.much));
    let own = 1.2*grain_light(g, d, n, color, sand, shadow, open, 1. - tiny, soft) + shine*tiny;
    c = mix(own, c, whole);
  }

  // what is not the same in the next picture, though we do not move
  var changes = max(abs(mark.z), new_.runs);

  // sand on its way over the ground. Close to the eye there is too little of it to see
  // Behind an edge it goes over into what the air carries off (`smoke.wgsl`)
  let exposed = (1. - smoothstep(0., 0.9, s.still.x))*(1. - smoothstep(0.45, 0.6, steep)*smoothstep(0.25, 0.6, s.still.x))
    *smoothstep(0.3, 1.5, far);
  if f.wind.z > 0.05 && exposed > 0. {
    let q = on_wind(p);
    let t = f.wind.w;
    let blown = lifts(v.blows.x*s.still.y)*exposed;
    if blown > 0.01 {
      // It is a layer on the ground, some 20 cm high and thinner toward the top. A look along the ground is in it for a long
      // way, and so goes through one streamer after the other: that is what makes them soft
      let low = max(-onto, 0.02);
      let way = on_wind(d.xy)*0.08/low;
      let blur = max(0.03/low, 4.*px);
      let from_ = moves_with(q, t);
      let bent = v.blows.yzw;
      let runs = 0.25*(running(from_ - 0.13*way, bent, blur) + running(from_ - 0.47*way, bent, blur)
        + running(from_ - 0.98*way, bent, blur) + running(from_ - 2.08*way, bent, blur));
      let thick = 1. - exp(-blown*carries(runs, blur)*DENSE*f.touch.z/(low + 0.03));
      c = mix(c, flying(d, sun), thick);
      changes = max(changes, thick);
    }
  }

  // the air of a few steps does nothing
  let hazy = smoothstep(1., 3., far);
  if hazy > 0. {
    let left = mix(vec3f(1.), left_after(at, far, v.bent.w), hazy);
    c = c*left + air_at(v.at.xy)*(1. - left);
  }
  // less than 0 says that it changes
  return vec4f(max(c, vec3f(0.)), select(1., -1., changes > 0.01 && f.middle.z >= 256.)/far);
}
