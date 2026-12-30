// Rock: blocks with edges (`rocks.rs`) and the walls of the tableland (`walls.rs`), which this breaks further, down to the
// grain. Nothing of that is a picture laid out again and again: every chip is thrown by itself.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec4f,   // from the eye; how far down it was moved (`gone`), in meters
  @location(1) @interpolate(perspective, centroid) face: vec4f, // which way it looks; how long ago it broke, 0 to 1
  @location(2) @interpolate(flat) up: vec4f,   // which way was up when its layers were laid down; how large the block is, in meters
  @location(3) @interpolate(flat) own: u32,
  @location(4) @interpolate(perspective, centroid) light: vec4f, // how much of the sky it sees; how much of the lamp the land leaves; how high above the sand it is; how much dust hangs over that
}

// ───── chips ─────

// Chance, three numbers for each cell. Without whole numbers, whose products take phones three times as long
fn dice(c: vec3f, k: f32) -> vec3f {
  var q = fract((c + 17.31*k)*vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yxz + 33.33);
  return fract((q.xxy + q.yxx)*q.zyx);
}
struct Chip {
  deep: f32,    // how much is gone, 0 to 1 or so
  slope: vec3f, // how that changes
  edge: f32,    // how far it is to the next chip, and how much more is gone there
  step_: f32,
  own: f32,     // chance, one number for each
}
// The face that one piece has left: how that leans, and how deep it is. `at`: where in its cell it was; `r`: chance
fn piece(at: vec3f, r: vec3f, to: vec3f, far: f32, k: u32) -> vec4f {
  // many have not come off yet, and those next to each other are still one face
  if r.z < 0.45 && k > 1u { return vec4f(0., 0., 0., 0.40); }
  let lean = (at.yzx - 0.5)*1.5;
  // small ones are deepest in their middle, as where glass breaks; what is left between large ones is worn round
  let bowl = select(0.30, -0.12, k == 1u);
  return vec4f(0.5*lean + 2.*bowl*to, 0.35 + 0.65*r.x - dot(lean, to)*0.5 - bowl*far);
}
// Where rock breaks, one piece after the other comes off. Each leaves a face of its own: nearly flat, turned a little, not
// as deep as the next one. The nearest is looked for among 8 cells, which now and then misses it: one more broken edge.
// `px`: what a pixel covers
fn chip(p: vec3f, k: u32, px: f32) -> Chip {
  let i = floor(p);
  let t = p - i;
  let k_ = f32(k);
  let side = select(vec3f(-1.), vec3f(1.), t > vec3f(0.5));
  var a = 9.;
  var b = 9.;
  var to = vec3f(0.);
  var to2 = vec3f(1.);
  var who = vec3f(0.);
  var who2 = vec3f(0.);
  for (var n = 0u; n < 8u; n++) {
    let c = vec3f(f32(n & 1u), f32((n >> 1u) & 1u), f32(n >> 2u))*side;
    let d = c + 0.08 + 0.84*dice(i + c, k_) - t;
    let far = dot(d, d);
    let nearer = far < a;
    let second = !nearer && far < b;
    to2 = select(select(to2, d, second), to, nearer);
    who2 = select(select(who2, c, second), who, nearer);
    b = select(select(b, far, second), a, nearer);
    to = select(to, d, nearer);
    who = select(who, c, nearer);
    a = select(a, far, nearer);
  }
  let r = dice(i + who, k_ + 9.);
  let one = piece((to + t - who - 0.08)/0.84, r, to, a, k);
  let two = piece((to2 + t - who2 - 0.08)/0.84, dice(i + who2, k_ + 9.), to2, b, k);
  let over = to2 - to;
  let edge = (b - a)/max(2.*length(over), 0.01);
  // the step from one to the next is not upright
  let wide = max(0.10, 1.5*px);
  let t_ = sat(1. - edge/wide);
  let more = two.w - one.w;
  return Chip(one.w, one.xyz + over/max(length(over), 0.01)*more*t_*0.5/wide, edge, more, r.y);
}
// In which space the chips are thrown: along its layers they are wide, across them thin
fn laid(p: vec3f, up: vec3f, size: f32) -> vec3f { return (p + up*dot(p, up)*0.8)/size; }
fn unlaid(g: vec3f, up: vec3f, size: f32) -> vec3f { return (g + up*dot(g, up)*0.8)/size; }
fn shift(own: u32, k: u32) -> vec3f { return 64.*dice(vec3f(vec3u(own, own >> 10u, own >> 20u) & vec3u(1023u)), f32(k)); }

// The highest two bits of the number of a wall tell what it is made of: 1 thick dark layers, 2 pale ones, 3 thin ones
fn is_wall(own: u32) -> bool { return own >= 0x40000000u; }

const LARGE = 0.55; // of a block, or of five meters
const DEEP = 0.25;  // of the size of a chip
// How much is gone from a block here: the first two sizes of chips
// `px`: nobody sees what is smaller
fn gone(p: vec3f, up: vec3f, size: f32, own: u32, px: f32) -> f32 {
  let s = select(LARGE*min(size, 5.), 1.3, is_wall(own));
  if DEEP*s < px { return 0.; }
  // now and then `chip` misses the nearest one, and the next would leave a hole
  var sum = clamp(chip(laid(p, up, s) + shift(own, 1u), 1u, 0.).deep, 0., 1.) - 0.35;
  if 0.36*DEEP*s > px { sum += 0.36*(clamp(chip(laid(p, up, s*0.36) + shift(own, 2u), 2u, 0.).deep, 0., 1.) - 0.35); }
  return DEEP*s*sum;
}

// A triangle, as `rocks.rs` packs it: three corners with their place and `soft`; then face, up, own, and how high they are.
// All of it in plain vectors, which every driver knows how to read
struct Triangle { a: vec4u, b: vec4u, c: vec4u, all_: vec4u }
@group(1) @binding(0) var<storage, read> rock: array<Triangle>;

// How much of each corner a point has. `which`: the number of the triangle, and for each of its sides into how many pieces it
// goes, less one. Where that is fewer than the triangle has, points move to the next one that its neighbor has, too
fn shares(part: vec3f, which: u32) -> vec3f {
  let w = vec3f(1. - part.x - part.y, part.xy);
  if part.z == 1. { return w; }
  let many = vec3f(vec3u(which, which >> 4u, which >> 8u) & vec3u(15u)) + 1.;
  if w.z < 1e-4 {
    let k = round(w.y*many.x);
    return vec3f(many.x - k, k, 0.)/many.x;
  }
  if w.x < 1e-4 {
    let k = round(w.z*many.y);
    return vec3f(0., many.y - k, k)/many.y;
  }
  if w.y < 1e-4 {
    let k = round(w.x*many.z);
    return vec3f(k, 0., many.z - k)/many.z;
  }
  return w;
}
// Whether one point comes before the other, in an order that is the same for all triangles
fn before(a: vec3f, b: vec3f) -> bool {
  return a.x < b.x || (a.x == b.x && (a.y < b.y || (a.y == b.y && a.z < b.z)));
}
// Where that is between the corners, and how it is `soft` there. Neighbors have to agree on what lies on their common side to
// the last digit, or light falls through between them. So both work it out from the same two corners in the same order
struct Between { at: vec3f, soft: vec4f }
fn between(t: Triangle, w: vec3f) -> Between {
  let a = bitcast<vec3f>(t.a.xyz);
  let b = bitcast<vec3f>(t.b.xyz);
  let c = bitcast<vec3f>(t.c.xyz);
  let sa = unpack4x8snorm(t.a.w);
  let sb = unpack4x8snorm(t.b.w);
  let sc = unpack4x8snorm(t.c.w);
  if w.x > 0. && w.y > 0. && w.z > 0. { return Between(a*w.x + b*w.y + c*w.z, sa*w.x + sb*w.y + sc*w.z); }
  // the two on this side; at a corner one of them has no share
  let not_a = w.x == 0.;
  let not_b = !not_a && w.y == 0.;
  let p = select(a, b, not_a);
  let sp = select(sa, sb, not_a);
  let wp = select(w.x, w.y, not_a);
  let q = select(c, b, !not_a && !not_b);
  let sq = select(sc, sb, !not_a && !not_b);
  let wq = select(w.z, w.y, !not_a && !not_b);
  if before(q, p) { return Between(q*wq + p*wp, sq*wq + sp*wp); }
  return Between(p*wp + q*wq, sp*wp + sq*wq);
}
// A triangle that is not cut may stand elsewhere, too, as the land goes round: so many lands away
fn elsewhere(part: vec3f, which: u32) -> vec2f {
  return part.z*vec2f(f32(i32(which << 28u) >> 28u), f32(i32(which << 24u) >> 28u));
}
// Where that is, how much of the sky it sees, and which way chips go in. `far`: nobody sees chips smaller than so much of the way from there to the eye
struct Place { at: vec3f, open: f32, soft: vec3f, down: f32 }
fn place(t: Triangle, w: vec3f, up: vec4f, eye: vec3f, far: f32, least: f32) -> Place {
  let here = between(t, w);
  let soft = here.soft;
  let p = here.at;
  let px = max(far*distance(p, eye), least);
  var deep = gone(p, normalize(up.xyz), up.w*10., t.all_.z, px);
  if is_wall(t.all_.z) && soft.z > 0.3 && px < 0.12 {
    let flat_ = lies_flat(normalize(soft.xyz).z);
    if flat_ > 0. {
      let on = top(p.xy, vec2f(broad(p), narrow(p)), soft.w, px, 0.11);
      deep = mix(deep, min(on.low, on.sand), flat_);
    }
  }
  return Place(p - 1.75*soft.xyz*deep, soft.w, soft.xyz, 1.75*soft.z*deep);
}
// Only what the shade of the land takes to work out (`spot`)
fn shade(p: vec2f, high: f32) -> f32 {
  var sum = vec2f(0.);
  var cell = 0.;
  var left = 1.;
  for (var k = 3; k >= 0; k--) {
    var w = left;
    if k > 0 { w *= within(p, k); }
    if w > 0.001 {
      let at = (p - f.levels[k].xy)*f.levels[k].z;
      let turned = ((u32(f.middle.z) >> u32(k)) & 1u) == 1u;
      sum += w*textureSampleLevel(shade_t, round_, select(at, at.yx, turned) + 0.5/1024., k, 0.).xy;
      cell += w*f.levels[k].w;
      left -= w;
    }
  }
  return lit(sum, high, cell);
}

@vertex fn vs(@location(0) part: vec3f, @location(1) which: u32) -> Out {
  let t = rock[which >> 12u];
  let w = shares(part, which);
  let up = unpack4x8snorm(t.all_.y);
  let by = vec3f(elsewhere(part, which)/f.levels[0].z, 0.);
  var to = place(t, w, up, f.eye.xyz - by, 0.7*f.eye.w, 0.);
  to.at += by;
  // a wall is round from one triangle to the next, a block has edges
  var face = unpack4x8snorm(t.all_.x);
  if is_wall(t.all_.z) { face = vec4f(to.soft, face.w); }
  let way = to.at - f.eye.xyz;
  // close to the sand it matters how high that is right here
  let corners = vec4f((vec4u(t.all_.w) >> vec4u(0u, 8u, 16u, 24u)) & vec4u(255u));
  var high = dot(corners.xyz, w)*0.5;
  if corners.w == 0. { high = to.at.z - height(to.at.xy) - drift(to.at.xy).x; }
  var seen_at = f.clip*vec4f(way, 1.);
  seen_at = vec4f(seen_at.xy + f.face.zw*seen_at.w, seen_at.zw);
  return Out(seen_at, vec4f(way, to.down), vec4f(normalize(face.xyz), face.w), vec4f(normalize(up.xyz), up.w*10.), t.all_.z,
    vec4f(sat(to.open), shade(to.at.xy, high), high, dusty(on_wind(to.at.xy), f.wind.w)));
}

// The same as the lamp sees it
@vertex fn vs_dark(@location(0) part: vec3f, @location(1) which: u32) -> @builtin(position) vec4f {
  let t = rock[which >> 12u];
  let p = place(t, shares(part, which), unpack4x8snorm(t.all_.y), vec3f(0.), 0., d.more.y).at;
  let q = p + vec3f(elsewhere(part, which)*d.more.x, 0.) - d.from_.xyz;
  // what stands before all that it shows counts as if it stood where that begins
  return vec4f(dot(q, d.right.xyz)*d.right.w, dot(q, d.up.xyz)*d.up.w, max(dot(q, d.to.xyz)*d.to.w, 0.), 1.);
}
// As `From_lamp`; then the side of the land, and how small a chip can be
struct Lamp { from_: vec4f, right: vec4f, up: vec4f, to: vec4f, more: vec4f }
@group(0) @binding(0) var<uniform> d: Lamp;

// ───── what it looks like ─────

// What the surface is like at a point
struct Look {
  n: vec3f,      // the way it looks
  hollow: f32,   // how much deeper it lies than round about, more or less
  crack: f32,    // 1 in a crack
  tone: f32,     // some is a little lighter and some darker
  rubbed: f32,   // how much flying sand has rubbed off
  color: vec3f,
  old: f32,      // how much of the dark skin there is
  grain: f32,
  sand: f32,     // how much of it lies in cracks and on ledges
}

// Chips of ever smaller size, from number `first` on, as far as a pixel shows them. `s`: how large the first ones are
struct Chips { g: vec3f, hollow: f32, crack: f32, tone: f32, fresh: f32 }
fn chips(p: vec3f, up: vec3f, own: u32, px: f32, s_: f32, first: u32, much_: f32) -> Chips {
  var o_ = Chips(vec3f(0.), 0., 0., 0., 0.);
  var s = s_;
  var much = much_;
  // the small ones do not follow straight lines
  let bent = p + 0.03*vec3f(sin(p.y*4.3 + 1.3*sin(p.z*3.1)), sin(p.z*3.7 + 1.4*sin(p.x*2.3)), sin(p.x*4.9 + 1.2*sin(p.y*3.9)));
  for (var k = first; k <= 6u; k++) {
    let shown = 1. - smoothstep(0.07, 0.32, px/s);
    if shown <= 0. || s < 0.004 { break; }
    let c = chip(laid(select(p, bent, k > 2u), up, s) + shift(own, k), k, px/s);
    o_.g += shown*much*unlaid(c.slope, up, s)*s;
    o_.hollow += shown*(c.deep - 0.45)*0.5;
    // where one ends and the next begins there is a step, and dirt in its corner
    let thin = 0.07 + 2.*px/s;
    let line = (1. - smoothstep(0., thin, c.edge))*0.07/thin*shown;
    o_.crack = max(o_.crack, line*sat(0.10 - 2.*c.step_ + 0.28*step(0.80, c.own)));
    o_.tone += shown*(c.own - 0.5)*0.55;
    o_.fresh = max(o_.fresh, shown*step(0.975, c.own)*f32(k == 2u));
    s *= 0.36;
    much *= 1.12;
  }
  return o_;
}

fn soft_noise(at: vec2f, blur: f32) -> vec2f { return textureSampleLevel(noise_t, round_, at, blur).rg; }

// A block. `px`: what a pixel covers
fn block(p: vec3f, up: vec3f, n0: vec3f, own: u32, size: f32, age: f32, high: f32, px: f32) -> Look {
  let wall = 1. - abs(dot(n0, up)); // 1 on a face across the layers
  let c = chips(p, up, own, px, LARGE*min(size, 5.), 1u, DEEP);
  var g = c.g;
  // thin layers, some of them softer: they stand back a little
  let bend = 0.10*sin(p.x*0.9 + 2.*sin(p.y*0.7)) + 0.05*sin(p.y*3.1 + p.x*2.3);
  let layer = thin_layers(dot(p, up) + bend, px, 0.42);
  g += up*layer.y*wall;
  let hollow = c.hollow + layer.x*wall*0.5;
  let gritty = grit(p, up, n0, px);
  g -= gritty.xyz;

  // ───── its color ─────
  // desert varnish: a skin of iron and manganese, nearly black, on what has lain still for long. Where a piece broke off, and
  // where sand flies against it, which it does up to about a meter, the brown sandstone shows
  let rubbed = 1. - smoothstep(0.2, 1.3, high + 0.5*c.tone);
  // water that ran down has left streaks
  let along = dot(p, normalize(vec3f(n0.y, -n0.x, 0.) + vec3f(1e-5, 0., 0.)));
  let blur = log2(max(px*256., 0.001));
  let run = soft_noise(vec2f(along/7.3, p.z/57.), blur - 2.9).x + 0.6*soft_noise(vec2f(along/2.63, p.z/23. + 0.4), blur - 1.4).y - 0.8;
  let patch_ = soft_noise(vec2f(dot(p, vec3f(0.8, 0.5, 0.3)), dot(p, vec3f(-0.4, 0.7, -0.6)))/19., blur - 4.2) - 0.5;
  let old = sat(age*1.1 + 0.25*c.tone + 0.9*patch_.x + 1.1*run*wall - 0.5*hollow - 0.75*c.fresh)*(1. - 0.55*rubbed);
  let band = layer.z;
  let raw = mix(vec3f(0.185, 0.105, 0.062), vec3f(0.27, 0.165, 0.098), sat(0.5 + band + 0.35*c.tone + 0.8*patch_.y));
  let skin = mix(vec3f(0.060, 0.043, 0.036), vec3f(0.094, 0.063, 0.048), sat(0.5 + c.tone + 0.5*band));
  let color = mix(raw, skin, smoothstep(0.15, 0.75, old));
  return Look(normalize(n0 + g - n0*dot(n0, g)), hollow, c.crack, c.tone, rubbed, color, old, gritty.w, 0.);
}

// Smooth noise in space: how it changes along each way, and in w its number, -1 to 1. It begins anew after 256 cells
fn cloud(p: vec3f) -> vec4f {
  let i = floor(p);
  let t = p - i;
  let u = t*t*(3. - 2.*t);
  let du = 6.*t*(1. - t);
  let at = (i.xy + i.z*vec2f(37., 17.) + 1.)/256.;
  // four corners at once, below and above
  let a = textureGather(2, noise_t, finest_, at);
  let b = textureGather(2, noise_t, finest_, at + vec2f(37., 17.)/256.);
  // along z first
  let c = mix(a, b, u.z);
  let up = b - a;
  let x0 = c.z - c.w;
  let x1 = c.y - c.x;
  let y0 = mix(c.w, c.z, u.x);
  let y1 = mix(c.x, c.y, u.x);
  let z = mix(mix(up.w, up.z, u.x), mix(up.x, up.y, u.x), u.y);
  return 2.*vec4f(du.x*mix(x0, x1, u.y), du.y*(y1 - y0), du.z*z, mix(y0, y1, u.y) - 0.5);
}
// The same turned by an angle, or no two sizes of it should run the same way. `turn`: its cosine and sine; `much`: 1 / the
// size of a cell across and up
fn turned_cloud(p: vec3f, turn: vec2f, much: vec2f) -> vec4f {
  let c = cloud(vec3f(p.x*turn.x - p.y*turn.y, p.x*turn.y + p.y*turn.x, p.z)*much.xxy);
  return vec4f(c.x*turn.x + c.y*turn.y, c.y*turn.x - c.x*turn.y, c.z, c.w)*vec4f(much.xxy, 1.);
}
fn shown(px: f32, size: f32) -> f32 { return 1. - smoothstep(0.12, 0.45, px/size); }

// How much it lies flat, by how far up it looks
fn lies_flat(up: f32) -> f32 { return smoothstep(0.66, 0.88, up); }
// Smooth chance of two sizes, which `wall` works out in any case
fn broad(p: vec3f) -> f32 { return turned_cloud(vec3f(p.xy, 31.7), vec2f(-0.323, 0.946), vec2f(1./2.7, 0.)).w; }
fn narrow(p: vec3f) -> f32 { return turned_cloud(vec3f(p.xy, 17.3), vec2f(-0.904, -0.427), vec2f(1./1.06, 0.)).w; }

// Cracks that cut what lies flat into plates: how far it is to the next one, in cells, and which way; chance, one number for
// this plate and one for that beyond the crack. Among the nearest four only, as with `chip`
struct Plate { far: f32, way: vec2f, own: f32, next: f32 }
fn plate(p: vec2f, k: f32) -> Plate {
  let i = floor(p);
  let t = p - i;
  let side = select(vec2f(-1.), vec2f(1.), t > vec2f(0.5));
  var a = 9.;
  var b = 9.;
  var to = vec2f(0.);
  var to2 = vec2f(1.);
  var own = 0.;
  var next = 0.;
  for (var n = 0u; n < 4u; n++) {
    let c = vec2f(f32(n & 1u), f32(n >> 1u))*side;
    let r = dice(vec3f(i + c, k), 3.);
    let d = c + 0.19 + 0.62*r.xy - t;
    let far = dot(d, d);
    let nearer = far < a;
    let second = !nearer && far < b;
    to2 = select(select(to2, d, second), to, nearer);
    next = select(select(next, r.z, second), own, nearer);
    b = select(select(b, far, second), a, nearer);
    to = select(to, d, nearer);
    own = select(own, r.z, nearer);
    a = select(a, far, nearer);
  }
  let over = to2 - to;
  let long = max(length(over), 0.01);
  return Plate(0.5*(b - a)/long, over/long, own, next);
}
// What lies flat is one layer of rock, cut into plates. Each has broken off down to a layer of its own, and sand has filled
// what lies low. `uneven`: see `broad`; `open`: how much of the sky is to be seen; `soft`: how much broader steps are, or the
// corners of triangles would make a saw of them
struct Top {
  low: f32,  // how far the rock lies below where it would be, in meters, and where the sand begins there
  sand: f32,
  g: vec2f,  // how that changes
  line: f32, // 1 in a crack too narrow for sand
  tone: f32,
}
fn top(p: vec2f, uneven: vec2f, open: f32, px: f32, soft: f32) -> Top {
  var o_ = Top(0., 0., vec2f(0.), 0., 0.);
  let q = vec2f(0.8*p.x + 0.6*p.y, 0.8*p.y - 0.6*p.x) + 0.22*uneven;
  for (var k = 0; k < 2; k++) {
    let small = k == 1;
    let size = select(3.7, 1.15, small);
    let see = shown(px, select(0.24, 0.09, small));
    if see <= 0. { continue; }
    let c = plate(q*vec2f(1., 1.45)/size, f32(k) + 5.);
    let far = 0.8*c.far*size;
    let way = vec2f(0.8*c.way.x - 0.6*c.way.y*1.45, 0.6*c.way.x + 0.8*c.way.y*1.45);
    // the next one lies higher or lower, and between them it goes up in a short, steep step
    let drop = select(0.30, 0.055, small);
    let mine = drop*c.own*c.own;
    let other = drop*c.next*c.next;
    let wide = select(0.11, 0.045, small) + 0.6*px + soft;
    let e = sat(far/wide);
    let half = 0.5*(mine - other);
    let up_ = e*e*(3. - 2.*e);
    // some cracks are broad, others only a line, and their edges are worn round. Some plates still hold together
    let torn = fract((c.own + c.next)*7.31);
    let broad_ = select(0.015 + 0.17*sat(1.6*torn - 0.75), 0.03*sat(torn - 0.5), small);
    let round_ = select(0.17, 0.06, small) + px + 0.5*soft;
    let into_ = 1. - sat((far - broad_)/round_);
    let deep = select(0.24, 0.05, small)*smoothstep(0.30, 0.45, torn);
    o_.low += see*(mine - half*(1. - up_) + deep*into_*into_);
    o_.g -= see*way*(half*6.*e*(1. - e)/wide - deep*2.*into_/round_*step(broad_, far));
    o_.line = max(o_.line, see*(1. - smoothstep(broad_, broad_ + 0.02 + px, far))*select(1., 0.6, small)*smoothstep(0.30, 0.45, torn));
    o_.tone += see*(c.own - 0.5)*select(0.5, 0.35, small);
  }
  // the more, the less wind gets there
  o_.sand = 0.21 - 0.30*uneven.x - 0.10*uneven.y - 0.60*sat(0.45 - open);
  return o_;
}

// A wall. It is all one, so nothing here may hang on a single triangle
// `down`: how far down this point was moved; `open`: how much of the sky it sees
fn wall(p: vec3f, up: vec3f, n0: vec3f, own: u32, age: f32, high: f32, px: f32, down: f32, open: f32) -> Look {
  let steep = 1. - abs(dot(n0, up));
  let kind = own >> 30u;
  let h = dot(p, up);
  let q = vec3f(p.xy, h);
  // ───── hollows, where the wind took out grain after grain: broad ones that lie along the layers ─────
  let bent = q + vec3f(0., 0., 0.9*sin(p.x*0.21 + 1.7*sin(p.y*0.17)));
  let a = turned_cloud(bent, vec2f(0.829, 0.559), vec2f(1./6.4, 1./2.1));
  let b = turned_cloud(bent + 31.7, vec2f(-0.323, 0.946), vec2f(1./2.7, 1./0.93))*shown(px, 0.93);
  var e = vec4f(0.);
  if px < 0.12 { e = turned_cloud(bent + 17.3, vec2f(-0.904, -0.427), vec2f(1./1.06, 1./0.37))*shown(px, 0.37); }
  let deep = 0.62*a.w + 0.40*b.w + 0.18*e.w;
  let r = sat((deep - 0.03)/0.33);
  let pit = r*r*(3. - 2.*r);
  let falls = 6.*r*(1. - r)/0.33; // how fast that gets deeper
  let to = 0.62*a.xyz + 0.40*b.xyz + 0.18*e.xyz;
  var g = 0.42*steep*(falls + 0.4)*(vec3f(to.xy, 0.) + up*to.z);
  // ───── layers: some packs of them are thin, others are all one ─────
  let pack = cloud(vec3f(p.xy/170., h/8.3) + 5.7).w;
  let thin = 0.35 + 1.5*sat(1.5*pack + 0.30);
  let bend = 0.75*cloud(vec3f(p.xy/21., h/14.)).w + 0.35*a.w + 0.2*b.w;
  let layer = thin_layers(h + bend, px, select(2.3, 1.3, kind == 3u));
  g += 1.6*up*layer.y*steep*thin;
  // ───── and what has chipped off: little where a layer still lies as it was laid down ─────
  let lies = lies_flat(n0.z);
  let c = chips(p, up, own, px, 1.3, 2u, select(0.13, 0.08, kind == 2u)*(1. - 0.6*lies));
  g += c.g;
  let gritty = grit(p, up, n0, px);
  g -= gritty.xyz*(1. - 0.35*lies);
  let hollow = 0.6*c.hollow + layer.x*steep*0.75*thin + 1.1*pit*steep;
  // ───── tops and ledges ─────
  var on = Top(0., 9., vec2f(0.), 0., 0.);
  var sand = 0.;
  if lies > 0. && px < 0.12 {
    on = top(p.xy, vec2f(broad(p), narrow(p)), open, px, 0.);
    g += vec3f(on.g, 0.)*lies;
    sand = lies*smoothstep(-0.006 - 0.2*px, 0.012 + 0.2*px, on.low + 0.05*c.hollow + 0.02*(gritty.w - 0.5) - on.sand);
    // layers that end on a slope: each is a low step. They lie as they did before anything broke off
    let leans = length(n0.xy);
    let t = (h + down + 0.10*b.w)/0.23;
    let r = fract(t);
    let own_ = hash(vec2i(i32(floor(t)), 3), 47u);
    let wide = clamp(0.42*leans/max(n0.z, 0.3), 0.02, 0.6);
    let up_ = smoothstep(1. - wide - 0.02, 1. - 0.8*wide, r)*step(0.25, own_)*smoothstep(0.10, 0.25, leans)*shown(px, 0.10);
    g += lies*vec3f(n0.xy/max(leans, 1e-3)*(1.4*up_ - 0.6*leans*(1. - up_)*smoothstep(0.10, 0.25, leans)), 0.);
  }

  // ───── its color ─────
  let rubbed = 1. - smoothstep(0.3, 2.2, high + 0.8*c.tone);
  // water that ran down has left dark streaks, and beside them the rock is paler
  let run = 0.8*turned_cloud(p, vec2f(0.540, 0.841), vec2f(1./2.3, 1./41.)).w
    + 0.7*turned_cloud(p + 7.1, vec2f(-0.754, 0.657), vec2f(1./0.71, 1./17.)).w*shown(px, 0.71);
  let patch_ = turned_cloud(p + 211., vec2f(0.878, -0.479), vec2f(1./23., 1./13.)).w + 0.6*b.w;
  // whole stretches have lost their skin not long ago
  let region = cloud(vec3f(p.xy/83., h/41.) + 91.3).w;
  let old = sat(0.54*age + 0.12*c.tone + 0.95*region + 0.45*patch_ + 0.38*run*steep - 0.30*pit*steep + 0.25*lies)*(1. - 0.6*rubbed);
  let tint = sat(0.5 + 0.55*layer.z*thin + 0.25*c.tone + 0.40*pack + 0.5*on.tone);
  var raw = mix(vec3f(0.205, 0.092, 0.050), vec3f(0.320, 0.160, 0.086), tint);
  var skin = mix(vec3f(0.072, 0.042, 0.032), vec3f(0.128, 0.070, 0.048), tint);
  if kind == 2u {
    raw = mix(vec3f(0.33, 0.205, 0.128), vec3f(0.47, 0.320, 0.208), tint);
    skin = mix(vec3f(0.135, 0.083, 0.058), vec3f(0.215, 0.135, 0.092), tint);
  } else if kind == 3u {
    raw = mix(vec3f(0.150, 0.072, 0.050), vec3f(0.33, 0.180, 0.108), tint);
    skin = mix(vec3f(0.068, 0.041, 0.033), vec3f(0.150, 0.084, 0.058), tint);
  }
  let color = mix(raw, skin, smoothstep(0.10, 0.80, old));
  let dark = max(0.7*c.crack, lies*on.line*0.8)*(1. - sand);
  return Look(normalize(n0 + g - n0*dot(n0, g)), hollow, dark, c.tone, rubbed, color, old, gritty.w, sand);
}

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let far = length(v.way.xyz);
  let d = v.way.xyz/far;
  let p = v.way.xyz + f.eye.xyz;
  let across = far*f.eye.w;
  let up = v.up.xyz;
  let lamp = f.lamp.xyz;
  let n0 = normalize(v.face.xyz);
  // a face seen from the side shows less
  let px = across/sqrt(max(abs(dot(n0, d)), 0.12));
  var s: Look;
  var steps = 1.;
  if is_wall(v.own) {
    s = wall(p, up, n0, v.own, v.face.w, v.light.z, px, v.way.w, v.light.x);
    steps = smoothstep(0.25, 0.60, n0.z);
  } else {
    s = block(p, up, n0, v.own, v.up.w, v.face.w, v.light.z, px);
  }
  var n = s.n;
  var color = s.color*(0.86 + 0.28*s.grain)*(1. - 0.45*s.crack);
  // sand lies wherever it finds hold
  let level = n.z + 0.35*(s.grain - 0.5);
  let lies = smoothstep(0.80, 0.97, level)*(1. - smoothstep(-0.10, 0.35, v.light.x - 0.75 - 0.6*s.hollow))*0.85*steps;
  // in the corners of steps, which see little of the sky, so much that it fills what is rough
  let blur = log2(max(px*256., 0.001));
  let uneven = soft_noise(vec2f(dot(p, vec3f(0.8, 0.5, 0.3)), dot(p, vec3f(-0.4, 0.7, -0.6)))/19., blur - 4.2).x - 0.5;
  let fills = smoothstep(0.62, 0.86, n0.z)*(1. - smoothstep(0.40, 0.66, v.light.x - 0.35*s.hollow - 0.30*uneven));
  let drift = 1. - smoothstep(0.02, 0.22, v.light.z - 0.22*(s.tone + s.hollow + 0.4) - 0.10*n.z);
  let sandy = max(max(max(lies, fills), drift), s.sand);
  n = normalize(mix(n, normalize(n0 + vec3f(0., 0., 0.6)), max(0.85*fills, s.sand)));
  color = mix(color, f.sand.rgb*(0.92 + 0.16*s.grain), sandy);

  // ───── the light ─────
  let open = v.light.x*(1. - 0.5*sat(s.hollow))*(1. - 0.6*s.crack);
  let from_ = p + n0*select(0.06 + 0.05*min(v.up.w, 3.), 0.10, is_wall(v.own));
  var sun = v.light.y;
  let facing = dot(n, lamp);
  // what looks away gets nothing of it anyway
  if sun > 0. && facing > -0.25 { sun *= beside_rock(from_, n0, across); }
  let m = max(facing, 0.);
  let v_n = max(dot(n, -d), 0.03);
  var c = color/PI*l.sun.rgb*m*sun;
  // the skin shines a little
  let hv = normalize(lamp - 0.999*d);
  let a2 = 0.30;
  let nh = max(dot(n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let fres = 0.04 + 0.96*pow(1. - sat(dot(hv, lamp)), 5.);
  c += l.sun.rgb*sun*fres*a2/(PI*q*q)*0.25*sat(m*3.)*(1. - sandy)*(0.15 + 0.35*s.old);
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*sun;
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  // light comes back from the sand, and from the rock around, which gives little. A wall that looks away from the lamp throws
  // its own shadow before its foot, and only from beyond that much comes back: the lower the lamp, the farther away that is
  let high = max(v.light.z, 0.);
  var beyond = 1.;
  if is_wall(v.own) {
    let foot = (high + 14.)*length(lamp.xy)/max(lamp.z, 0.05)*sat(0.5 - 2.*dot(n0.xy, lamp.xy));
    beyond = (high + 2.)/sqrt((high + 2.)*(high + 2.) + foot*foot);
  } else {
    beyond = 1./(1. + high*0.08);
  }
  let sunny = l.sun.rgb*max(lamp.z, 0.08)*0.8*beyond + l.glow.rgb*0.3;
  let sheet = f.sand.rgb/PI*(sunny + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // rock is dark, but what looks away from the lamp has the lit walls before it, and a low lamp shines straight on those
  let across_ = sat(0.55 - 0.65*dot(n0.xy, lamp.xy))*sat(lamp.z*8.);
  let rocks = vec3f(0.170, 0.088, 0.056)*(l.sun.rgb/PI*0.5*across_ + l.sky[0].rgb);
  let bounce = sheet*(0.5 - 0.5*n.z)*(0.40 + 0.60*open) + rocks*(1. - open)*sqrt(open)*1.3;
  c += color*(dome*open + bounce);
  c += dome*open*0.04*pow(1. - v_n, 4.)*2.*(1. - sandy);

  let hazy = smoothstep(1., 3., far);
  let left = mix(vec3f(1.), left_after(p, far, v.light.w), hazy);
  c = c*left + air_at(v.at.xy)*(1. - left);
  return vec4f(max(c, vec3f(0.)), 1./far);
}

// Thin layers in the rock: how far each stands back, how that changes with height, and how light it is. `thick`: how thick
// the thickest are
fn thin_layers(w: f32, px: f32, thick: f32) -> vec3f {
  var out = vec3f(0.);
  var size = thick;
  for (var k = 0; k < 3; k++) {
    let shown = 1. - smoothstep(0.07, 0.30, px/size);
    if shown > 0. {
      let t = w/size;
      let i = floor(t);
      let a = hash(vec2i(i32(i), k), 21u);
      let b = hash(vec2i(i32(i) + 1, k), 21u);
      let r = t - i;
      // from one to the next in a short step
      let e = 0.30;
      let u = sat((r - 1. + e)/e);
      out += shown*vec3f((b - a)*u*u*(3. - 2.*u) + a - 0.5, (b - a)*6.*u*(1. - u)/e*0.16, (mix(a, b, u) - 0.5)*0.8);
    }
    size *= 0.31;
  }
  return out;
}

// Grains of sand that hold together, and how rough that is. Looked at from the side that shows most. In w: how light
fn grit(p: vec3f, up: vec3f, n: vec3f, px: f32) -> vec4f {
  let x = normalize(cross(up, vec3f(0.31, 0.95, 0.05)));
  let y = cross(up, x);
  let a = vec3f(dot(p, x), dot(p, y), dot(p, up));
  let w = abs(vec3f(dot(n, x), dot(n, y), dot(n, up)));
  var at = a.xy;
  var u = x;
  var v = y;
  if w.x > w.y && w.x > w.z { at = a.yz; u = y; v = up; } else if w.y > w.z { at = a.xz; v = up; }
  let blur = log2(max(px*256., 0.001));
  let turn = vec2f(0.8*at.x + 0.6*at.y, 0.8*at.y - 0.6*at.x);
  let s = textureSampleLevel(noise_t, round_, turn/3.1, blur - 1.63);
  let t = textureSampleLevel(noise_t, round_, at.yx/0.517, blur + 0.95);
  // how that goes up along both ways
  let e1 = max(0.024, px);
  let e2 = max(0.004, px);
  let s1 = vec2f(textureSampleLevel(noise_t, round_, (turn + vec2f(e1, 0.))/3.1, blur - 1.63).r, textureSampleLevel(noise_t, round_, (turn + vec2f(0., e1))/3.1, blur - 1.63).r) - s.r;
  let t1 = vec2f(textureSampleLevel(noise_t, round_, (at.yx + vec2f(e2, 0.))/0.517, blur + 0.95).g, textureSampleLevel(noise_t, round_, (at.yx + vec2f(0., e2))/0.517, blur + 0.95).g) - t.g;
  let g1 = vec2f(0.8*s1.x - 0.6*s1.y, 0.6*s1.x + 0.8*s1.y)/e1*0.20;
  let g2 = t1.yx/e2*0.040;
  let g = g1 + g2;
  let light = 0.5 + 0.7*(s.g - 0.5) + 0.7*(t.b - 0.5)*(1. - smoothstep(0.002, 0.02, px)) + 0.3*(t.r - 0.5);
  return vec4f(u*g.x + v*g.y, light);
}
