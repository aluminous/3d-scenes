// The ground: sand from the shape of a dune down to the single grain, and rock.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec3f, // from the eye to the ground
  @location(1) @interpolate(perspective, centroid) slope: vec2f, // of the ground, roughly
}
const SIDE = 32u; // cells along the side of a square (`ground.rs`)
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
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) square: vec4f) -> Out {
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
  let last = 2.*cell/f.ripples.w;
  let far = max(length(at), 0.5*f.ahead.w);
  at -= vec2f(g & vec2u(1u))*cell*sat((far/last - 0.85)/0.15);
  let p = square.xy + (at - corner);
  let wide = far*f.ripples.w; // the largest cell at this distance
  var z = height(p) - f.eye.z;
  var slope = lean(p, wide);
  // close by the ripples are real
  let fine = 1. - smoothstep(0.10, 0.20, length(vec3f(at, z))*f.ripples.w/f.ripples.x);
  if fine > 0. {
    let dx = vec2f(wide, 0.);
    let s = spot(p, dx, dx.yx);
    let r = fine*ripple_size(s, p)*ripples(p, dx, dx.yx);
    z += 0.02*f.ripples.x*r.z;
    slope += r.x*f.wind.xy + r.y*vec2f(-f.wind.y, f.wind.x);
  }
  let way = vec3f(at, z - down);
  var seen_at = f.clip*vec4f(way, 1.);
  seen_at = vec4f(seen_at.xy + f.face.zw*seen_at.w, seen_at.zw);
  return Out(seen_at, way, slope);
}

// ───── sand so close that one sees its grains ─────

const GRAIN = 0.0004; // meters from one to the next
const HEAP = GRAIN*40.; // the side of the picture of them (`tile.rs`)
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
// What a look along `d` meets that comes to the ground `way` from the eye. `up`: which way the ground looks there
fn pile(way: vec2f, d: vec3f, up: vec3f, px: f32, relief: f32) -> Pile {
  let k = log2(max(px/HEAP*1024., 1.));
  let start = fract(f.eye.xy/HEAP) + way/HEAP;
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
  let at = start + run*t + run/max(length(run), 1e-5)*(0.8/1024.);
  let m = textureSampleLevel(tile_t, round_, at, k);
  // seen from the side it is a ball, too, though the picture knows only its upper half
  let under = max(m.b - (1. - t), 0.)*deep*HEAP/GRAIN;
  let one = textureLoad(tile_t, vec2i(fract(at)*1024.), 0);
  let own = vec2i(vec2f(round(one.a*255.), 0.) + (floor(f.eye.xy/HEAP) + floor(at))*vec2f(256., 1.));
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
    let s = GRAIN/HEAP*0.16*f32(i*i + i);
    most = max(most, heap(at + l.xy/flat_*s, k) - high - s*(l.z/flat_)/deep);
  }
  o.even = 1. - smoothstep(0.012, 0.045, distance(one.xy, m.xy));
  o.under = smoothstep(0.03, 0.42, under);
  o.sun = (1. - smoothstep(-0.02, 0.10, most))*(1. - o.under);
  o.open = sat(0.62 + 1.7*(high - heap(at, k + 4.6)));
  o.kind = stuff(b);
  return o;
}

// A flash that falls on less than a pixel would come and go with every move: not much more than film can hold, unless it
// is out of focus and lights up a whole disc, `soft` pixels wide
fn limit(c: vec3f, soft: f32) -> f32 { return 0.6/(1. + 3.2*soft*soft)*bright(c)*f.look.x/l.sun.w; }
// The light from a grain. `color`: of all sand here; `sun`: how much of the lamp comes down to the heap; `shine`: how much
// of what its faces throw at us, blurred over `soft` pixels
fn grain_light(g: Pile, d: vec3f, up: vec3f, color: vec3f, sun: f32, open: f32, shine: f32, soft: f32) -> vec3f {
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
  let sheet = f.sand.rgb/PI*(l.sun.rgb*sun*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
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
    let a = three(cell, 100u + u32(k));
    // it goes out when we move on, and others light up
    let lean = half_/0.13 + a.xy*8.;
    let b = three(cell + vec2i(floor(lean))*vec2i(7919, 6007), 120u + u32(k));
    let r = 2.*length(fract(lean) - 0.5);
    // most are faint, and a few brilliant
    let now_ = 3.82*max(1. - r*r, 0.)*max(1. - r*r, 0.)*3.*a.z*a.z;
    // how many of them are there?
    let many = share*exp2(2.*f32(k));
    var chance = exp(-many);
    var up_to = chance;
    var n = 0.;
    for (var i = 1.; i < 6.; i += 1.) {
      if b.x < up_to { break; }
      n = i;
      chance *= many/i;
      up_to += chance;
    }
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

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let at = v.way + f.eye.xyz;
  let p = at.xy;
  let far = length(v.way);
  let d = v.way/far;
  let px = far*f.eye.w; // what a pixel covers, across
  // the piece of ground under this pixel, worked out: what the graphics card says is wrong along the edges of patches
  let up = normalize(vec3f(-v.slope, 1.));
  let onto = min(dot(up, d), -0.035);
  let r_ = f.right.xyz/f.right.w;
  let u_ = f.up.xyz/f.up.w;
  let dx = px*(r_ - d*dot(up, r_)/onto).xy;
  let dy = px*(u_ - d*dot(up, u_)/onto).xy;
  let wide = max(sqrt(length(dx)*length(dy)), px);
  let lamp = f.lamp.xyz;
  let s = spot(p, dx, dy);
  let soft = select(0., blurred(1./far), f.size.w > 0.);

  // what lies here
  let big = noise(p/310.).rg;
  let mid = noise(p/37.).rg;
  let small = textureSampleGrad(noise_t, round_, p/5.3, dx/5.3, dy/5.3);
  let steep = length(s.slope);
  let stone = 1. - smoothstep(0.25, 0.6, s.sand + 0.35*(mid.r - 0.5) + 0.5*(small.r - 0.5));

  // ripples
  var slope = s.slope;
  let size = ripple_size(s, p);
  let r = ripples(p, dx, dy);
  let rs = r.xy*size;
  slope += rs.x*f.wind.xy + rs.y*vec2f(-f.wind.y, f.wind.x);
  var rough = r.w*size*size + 0.02; // spread of the slopes in a pixel, squared
  var color = f.sand.rgb;
  // coarse, darker grains gather on the crests of ripples; the sand is not the same all over the desert
  color *= 1. + (0.10*r.z*size - 0.02)*vec3f(0.6, 0.9, 1.1);
  color *= mix(vec3f(0.90, 0.86, 0.82), vec3f(1.08, 1.12, 1.16), sat(big.r*0.6 + mid.g*0.4));

  // specks: many grains in a pixel become one color, as they do in life
  var s1 = 0.5;
  let s2 = textureSampleGrad(noise_t, round_, p.yx*2.17, dx.yx*2.17, dy.yx*2.17).a;
  let far_off = 1. - smoothstep(0.02, 0.08, wide);
  // 0: every grain can be told from the next; 1: none, because they are too small, or blurred behind what is in focus
  let whole = max(smoothstep(0.00013, 0.00036, wide), smoothstep(0.7*GRAIN, 1.6*GRAIN, px*soft)*step(f.size.w, far));
  if whole > 0. && far_off > 0. { s1 = textureSampleGrad(noise_t, round_, p*13.1, dx*13.1, dy*13.1).b; }
  color *= 1. + (1.1*(s1 - 0.5)*whole + 0.16*(s2 - 0.5))*far_off;

  // where sand slides
  let new_ = slid(p, dx, dy, wide);
  slope += new_.slope;
  color *= 1. + new_.color;
  // tongues of sand that came down other slip faces
  let down = s.slope/max(steep, 0.001);
  let face = smoothstep(0.50, 0.60, steep)*s.sand*(1. - new_.inside);
  if face > 0. {
    let across = vec2f(dot(p, vec2f(-down.y, down.x)), dot(p, down));
    let t = noise(vec2f(across.x/7., across.y/90.)).rg - 0.5 + 0.35*(noise(vec2f(across.x/1.9, across.y/31.)).gr - 0.5);
    slope += face*0.16*t.x*vec2f(-down.y, down.x)*(1. - smoothstep(0.3, 2., wide));
    color *= 1. + face*0.10*t.y;
  }

  if stone > 0. {
    let bed = at.z*0.42 + 1.6*noise(p/90.).r + 0.5*small.r;
    let band = textureSampleLevel(noise_t, round_, vec2f(bed*0.11, 0.3), log2(max(wide*0.42*0.11*256., 1.))).r;
    let rock_c = mix(vec3f(0.055, 0.042, 0.038), vec3f(0.17, 0.115, 0.085), sat(band*1.5 - 0.3))*(0.7 + 0.6*small.g);
    color = mix(color, rock_c, stone);
    // lumps of two sizes; the texture says how much of them a pixel still shows
    let q = p/29. + 0.3;
    let large = textureSampleGrad(noise_t, round_, q, dx/29., dy/29.).g;
    let o = vec2f(0.012, 0.);
    let lumps = vec2f(small.r - textureSampleGrad(noise_t, round_, p/5.3 + o, dx/5.3, dy/5.3).r,
      small.r - textureSampleGrad(noise_t, round_, p/5.3 + o.yx, dx/5.3, dy/5.3).r)*9.;
    let cliffs = vec2f(large - textureSampleGrad(noise_t, round_, q + o, dx/29., dy/29.).g,
      large - textureSampleGrad(noise_t, round_, q + o.yx, dx/29., dy/29.).g)*11.;
    slope += stone*(1.65*lumps + 2.*cliffs);
    rough = mix(rough, 0.12, stone);
  }

  let mark = marks(p);
  slope += mark.xy;
  color *= 1. + mark.z;
  // the light
  let n = normalize(vec3f(-slope, 1.));
  let sun = lit(s.shade, 0., s.cell, 0.012)*new_.sun;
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
    let w = rippled(p);
    let from_ = w.at + PART*(w.first + round(w.second));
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
  let mean = l.sun.rgb*shadow*fres*a2/(PI*q*q)*0.25*sat(m*3.)*(1. - stone*0.5);
  let less = limit(mean, soft);
  var some = 1.;
  let many = GLITTER*a2*a2/(q*q);
  // the faces of a single grain are soon smaller than a pixel
  let tiny = max(whole, smoothstep(0.11*GRAIN, 0.22*GRAIN, px));
  if tiny > 0. && wide < 0.08 {
    // grains that roll flash and go out
    let hu = hv/max(hv.z, 0.2) + select(0., f.slid.z, new_.runs > 0.03);
    some = 0.;
    // most of them are not quite flat. The few that are one sees from farther away
    let most = 0.85*(1. - smoothstep(0.0015, 0.006, wide));
    let few = 0.15*smoothstep(0.0008, 0.002, wide)*(1. - smoothstep(0.03, 0.08, wide));
    if most > 0. { some += most*glitter(p, dx, dy, hu.xy, many, less*most); }
    if few > 0. { some += few*glitter(p, dx, dy, hu.xy, many*0.01, less*few); }
    some += 1. - most - few;
    some = min(mix(1., some, 1. - stone), 200.);
  }
  let shine = mean*some;
  c += shine;
  // the glow round the sun, softer
  let half_lit = 1. - smoothstep(-0.30, 0.30, s.shade.x/max(s.shade.y, 0.5*s.cell));
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*half_lit;
  // the sky, and light from other sand
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  let sheet = f.sand.rgb/PI*(l.sun.rgb*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // what we see of the sand around is lit where it faces the lamp
  let bounce = sheet*((1. - s.open)*0.9 + 0.35*(1. - n.z));
  c += color*(dome*s.open + bounce);
  if whole < 1. {
    let g = pile(v.way.xy, d, n, px, 1.);
    let own = 1.2*grain_light(g, d, n, color, shadow, s.open, 1. - tiny, soft) + shine*tiny;
    c = mix(own, c, whole);
  }

  // what is not the same in the next picture, though we do not move
  var changes = max(abs(mark.z), new_.runs);

  // sand on its way over the ground. Close to the eye there is too little of it to see
  let exposed = (1. - smoothstep(0., 0.5, s.still.x))*(1. - smoothstep(0.45, 0.6, steep))*smoothstep(0.3, 1.5, far);
  if f.wind.z > 0.05 && exposed > 0. {
    let q = on_wind(p);
    let gx = on_wind(dx);
    let gy = on_wind(dy);
    let t = f.wind.w;
    // the wind is fastest where the land ends that it was driven up by
    let near_ = sat(-s.still.x);
    let wide_ = max(length(dx), length(dy));
    let blown = lifts(gust(q, t, wide_))*(0.25 + 0.75*near_*near_)*exposed;
    if blown > 0.01 {
      // it runs in streamers, narrow ones about a meter apart that wander. None lasts for long, and they are not equally fast:
      // each time for some seconds they run on, while others come up between them
      let pace = 3.2 + 5.5*noise(q/vec2f(170., 90.) + 0.2).r + 1.5*near_;
      let bent = 3.*(noise(vec2f((q.x - 3.*t)/52., q.y/29.)).g - 0.5);
      var sum = 0.;
      var all_ = 0.;
      for (var i = 0; i < 2; i++) {
        let turn = t/4. + 0.5*f32(i);
        let n = floor(turn);
        let gone = turn - n;
        let w = 1. - abs(2.*gone - 1.);
        let own = three(vec2i(i32(n) & 63, i), 62u);
        let run = q.x - pace*4.*(gone - 0.5);
        // of two sizes that have no common measure, or one would see them come again and again side by side
        let a = textureSampleGrad(noise_t, round_, vec2f(run/42., (q.y + bent)/6.1) + own.xy, gx/vec2f(42., 6.1), gy/vec2f(42., 6.1)).r;
        let b = textureSampleGrad(noise_t, round_, vec2f(run/71., (q.y + bent)/16.7) + own.yz, gx/vec2f(71., 16.7), gy/vec2f(71., 16.7)).g;
        sum += w*(0.6*a + 0.65*b - 0.625);
        all_ += w*w;
      }
      // far away one no longer tells one from the next
      let much = blown*(0.06 + 1.1*mix(smoothstep(0.03, 0.32, sum/sqrt(all_)), 0.2, smoothstep(0.25, 1.5, wide_)));
      // along the ground one looks through more of it
      let thick = 1. - exp(-much*0.34/max(-d.z*2. + 0.10, 0.10));
      c = mix(c, flying(d, sun), thick*0.8);
      changes = max(changes, thick);
    }
  }

  // the air of a few steps does nothing
  let hazy = smoothstep(1., 3., far);
  if hazy > 0. {
    let left = mix(vec3f(1.), left_after(at, far), hazy);
    c = c*left + air_color(d)*(1. - left);
  }
  // less than 0 says that it changes
  return vec4f(max(c, vec3f(0.)), select(1., -1., changes > 0.01 && f.middle.z >= 256.)/far);
}
