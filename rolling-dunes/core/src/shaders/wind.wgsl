// Wind and sand on a grid (`wind.rs`). One step is made of all of these, one after the other. Lengths are in meters.
struct Now {
  // from a point one row against the wind, and one column to the side; the wind comes in from `shift` columns to the side there
  row: vec2i, side: vec2i,
  shift: f32,
  way: f32,      // from one row to the next along the wind
  cell: f32,
  dt: f32,
  strength: f32,
  reach: f32,    // until the wind carries all it can
  creep: f32,    // of grains that roll down
  round_: f32,   // 1 if the land goes round
  wide: f32,     // how many points there are from left to right
  finer: f32,    // how many of its points go into one of the wider land, and where its first point lies there (`cs_around`)
  corner: vec2f,
  fade: f32,     // on its way sand loses its redness: after so many meters 63 % of it
}
@group(0) @binding(0) var<uniform> n: Now;
@group(1) @binding(0) var a_t: texture_2d<f32>;
@group(1) @binding(1) var b_t: texture_2d<f32>;
@group(1) @binding(2) var c_t: texture_2d<f32>;
@group(1) @binding(3) var d_t: texture_2d<f32>;
@group(2) @binding(0) var to_one: texture_storage_2d<r32float, write>;
@group(2) @binding(1) var to_two: texture_storage_2d<rg32float, write>;
@group(2) @binding(2) var to_four: texture_storage_2d<rgba32float, write>;

// How the pressure of the wind answers to the ground: with its height, and with its slope toward the wind. Three numbers
// that, summed over ever larger points, come to 3.6 |k| for a wave of height, and 1.9 |k| for its slope
const LIFT = 1.68;
const LEAN = vec2f(0.72, 0.86);
const THRESHOLD = 0.55; // the pressure at which sand starts to move, against that on flat ground
const POCKET = 0.249;   // behind a crest the air stands still up to a line that falls by this much: 14 degrees
const FRONT = 0.8;      // before a wall it does so below a line that rises by this much: from about 1.2 heights away
const REPOSE = 0.637;   // the slope at which sand comes to rest: 32.5 degrees
const LOOK = 8;         // so many rows against the wind are looked at in one step
const TURNED = 2.;      // so many square meters of sand that went by have exchanged all of the uppermost layer,
const TOP = 0.3;        // which is so thick

fn on(p: vec2i, size: vec2i) -> vec2i {
  return select(clamp(p, vec2i(0), size - 1), (p + size) % size, n.round_ > 0.5);
}
// Where the wind has been `rows` rows before, between two points: the first of them, and how much the second counts
struct Before { first: vec2i, part: f32 }
fn upwind(p: vec2i, rows: i32) -> Before {
  let k = f32(rows)*n.shift;
  let whole = floor(k);
  return Before(p + n.row*rows + n.side*i32(whole), k - whole);
}
// How much of what the wind does there happens. c: 0 where the land stays as it is, up to 1
fn alive(p: vec2i) -> f32 { return textureLoad(c_t, p, 0).x; }
fn a_at(p: vec2i, rows: i32, size: vec2i) -> f32 {
  let f = upwind(p, rows);
  return mix(textureLoad(a_t, on(f.first, size), 0).x, textureLoad(a_t, on(f.first + n.side, size), 0).x, f.part);
}

// The ground with the pockets of still air filled up. a: what it was in the step before; b: sand and rock; c: what the wider
// land says about the edges
@compute @workgroup_size(8, 8) fn cs_roof(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let size = vec2i(textureDimensions(a_t));
  let land = textureLoad(b_t, p, 0).xy;
  var roof = land.x + land.y;
  let drop = n.way*POCKET;
  roof = max(roof, a_at(p, 1, size) - drop);
  roof = max(roof, a_at(p, 2, size) - 2.*drop);
  roof = max(roof, a_at(p, 3, size) - 3.*drop);
  roof = max(roof, a_at(p, 4, size) - 4.*drop);
  roof = max(roof, a_at(p, 5, size) - 5.*drop);
  roof = max(roof, a_at(p, 6, size) - 6.*drop);
  roof = max(roof, a_at(p, 7, size) - 7.*drop);
  roof = max(roof, a_at(p, 8, size) - 8.*drop);
  // sand is never that steep, so this is for rock alone (Tsoar 1983: sand comes to lie at some distance from a cliff, and
  // climbs what is less steep)
  let rise = n.way*FRONT;
  roof = max(roof, a_at(p, -1, size) - rise);
  roof = max(roof, a_at(p, -2, size) - 2.*rise);
  roof = max(roof, a_at(p, -4, size) - 4.*rise);
  let edge = min(min(p.x, p.y), min(size.x - 1 - p.x, size.y - 1 - p.y));
  if n.round_ < 0.5 && edge < LOOK { roof = max(roof, textureLoad(c_t, p, 0).x); }
  textureStore(to_one, p, vec4f(roof, 0., 0., 0.));
}

// What is finer here than in the land around. a: the roof; c: that of the wider land
@compute @workgroup_size(8, 8) fn cs_fine(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let size = vec2i(textureDimensions(a_t));
  let far = vec2f(min(p, size - 1 - p))/(0.06*f32(min(size.x, size.y)));
  let much = smoothstep(0., 1., far.x)*smoothstep(0., 1., far.y);
  textureStore(to_one, p, vec4f((textureLoad(a_t, p, 0).x - textureLoad(c_t, p, 0).x)*much, 0., 0., 0.));
}

// What the wider land knows about the air here: its roof, how much harder the wind presses. Smooth between its points.
// a: the roof there; b: the pressure, at half the size; c: the same as this for the land around that
fn wide(p: vec2i) -> vec2f {
  let size = vec2i(textureDimensions(a_t));
  let at = on(p, size);
  var press = b_up(at);
  if n.round_ < 0.5 { press += textureLoad(c_t, at, 0).y; }
  return vec2f(textureLoad(a_t, at, 0).x, press);
}
@compute @workgroup_size(8, 8) fn cs_around(@builtin(global_invocation_id) id: vec3u) {
  let at = n.corner + vec2f(id.xy)/n.finer;
  let near = floor(at + 0.5);
  let t = at - near;
  let i = vec2i(near);
  let w0 = 0.5*(0.5 - t)*(0.5 - t);
  let w1 = 0.75 - t*t;
  let w2 = 0.5*(0.5 + t)*(0.5 + t);
  let r0 = w0.x*wide(i + vec2i(-1, -1)) + w1.x*wide(i + vec2i(0, -1)) + w2.x*wide(i + vec2i(1, -1));
  let r1 = w0.x*wide(i + vec2i(-1, 0)) + w1.x*wide(i) + w2.x*wide(i + vec2i(1, 0));
  let r2 = w0.x*wide(i + vec2i(-1, 1)) + w1.x*wide(i + vec2i(0, 1)) + w2.x*wide(i + vec2i(1, 1));
  textureStore(to_four, id.xy, vec4f(w0.y*r0 + w1.y*r1 + w2.y*r2, 0., 0.));
}

// Half the size
fn four(x: vec4f) -> f32 { return dot(x, vec4f(0.125, 0.375, 0.375, 0.125)); }
@compute @workgroup_size(8, 8) fn cs_down(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy)*2;
  let size = vec2i(textureDimensions(a_t));
  let x0 = on(p - 1, size);
  let x1 = on(p, size);
  let x2 = on(p + 1, size);
  let x3 = on(p + 2, size);
  let r0 = vec4f(textureLoad(a_t, vec2i(x0.x, x0.y), 0).x, textureLoad(a_t, vec2i(x1.x, x0.y), 0).x, textureLoad(a_t, vec2i(x2.x, x0.y), 0).x, textureLoad(a_t, vec2i(x3.x, x0.y), 0).x);
  let r1 = vec4f(textureLoad(a_t, vec2i(x0.x, x1.y), 0).x, textureLoad(a_t, vec2i(x1.x, x1.y), 0).x, textureLoad(a_t, vec2i(x2.x, x1.y), 0).x, textureLoad(a_t, vec2i(x3.x, x1.y), 0).x);
  let r2 = vec4f(textureLoad(a_t, vec2i(x0.x, x2.y), 0).x, textureLoad(a_t, vec2i(x1.x, x2.y), 0).x, textureLoad(a_t, vec2i(x2.x, x2.y), 0).x, textureLoad(a_t, vec2i(x3.x, x2.y), 0).x);
  let r3 = vec4f(textureLoad(a_t, vec2i(x0.x, x3.y), 0).x, textureLoad(a_t, vec2i(x1.x, x3.y), 0).x, textureLoad(a_t, vec2i(x2.x, x3.y), 0).x, textureLoad(a_t, vec2i(x3.x, x3.y), 0).x);
  textureStore(to_one, id.xy, vec4f(four(vec4f(four(r0), four(r1), four(r2), four(r3))), 0., 0., 0.));
}

// Between the points of the next smaller picture
fn b_up(p: vec2i) -> f32 {
  let size = vec2i(textureDimensions(b_t));
  let c = p >> vec2u(1u);
  let o = c + (p & vec2i(1))*2 - 1;
  let i = on(c, size);
  let j = on(o, size);
  return mix(mix(textureLoad(b_t, i, 0).x, textureLoad(b_t, vec2i(j.x, i.y), 0).x, 0.25),
    mix(textureLoad(b_t, vec2i(i.x, j.y), 0).x, textureLoad(b_t, j, 0).x, 0.25), 0.25);
}
// How much harder than on flat ground the wind presses, as far as waves about so long do that. a: the land at this size. In
// x with waves in between, as in all but the finest; in y as there
fn press(p: vec2i, lean: f32, more: f32) -> f32 {
  let size = vec2i(textureDimensions(a_t));
  let h = n.way*n.wide/f32(size.x);
  let skew = n.way/n.cell;
  let here = textureLoad(a_t, p, 0).x;
  let before = a_at(p, 1, size);
  let before2 = a_at(p, 2, size);
  let behind = a_at(p, -1, size);
  let behind2 = a_at(p, -2, size);
  return (-LIFT*more*pow(skew, -0.7)*(before - 2.*here + behind) - 0.5*LEAN.x*pow(skew, -1.2)*(behind2 - 2.*behind + 2.*before - before2)
    + lean*LEAN.y*0.5*(behind - before))/h;
}
// b: the sum of all that is wider
@compute @workgroup_size(8, 8) fn cs_top(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_one, id.xy, vec4f(press(vec2i(id.xy), 0., 1.), 0., 0., 0.));
}
@compute @workgroup_size(8, 8) fn cs_up(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_one, id.xy, vec4f(b_up(vec2i(id.xy)) + press(vec2i(id.xy), 0., 1.), 0., 0., 0.));
}
@compute @workgroup_size(8, 8) fn cs_last(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_one, id.xy, vec4f(b_up(vec2i(id.xy)) + press(vec2i(id.xy), 1., 1.75), 0., 0., 0.));
}

// How much sand such a wind can carry, and how much there is. a: the roof; b: how much harder it presses, at half the size;
// c: what the wider land adds to that; d: sand and rock
@compute @workgroup_size(8, 8) fn cs_full(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let land = textureLoad(d_t, p, 0).xy;
  var more = b_up(p);
  if n.round_ < 0.5 { more += textureLoad(c_t, p, 0).y; }
  let still = 1. - min((textureLoad(a_t, p, 0).x - land.x - land.y)/(0.15*min(n.cell, 2.)), 1.);
  let press = clamp(n.strength*(1. + more), 0., 4.)*still;
  textureStore(to_two, p, vec4f(max(press - THRESHOLD, 0.)*sqrt(press), land.x, 0., 0.));
}

// The wind picks up and drops: how much sand goes by. a: that of the step before; b: how much it could be, and how much there is
fn pick(q: f32, p: vec2i, rows: i32, size: vec2i) -> f32 {
  let f = upwind(p, rows);
  let air = mix(textureLoad(b_t, on(f.first, size), 0).xy, textureLoad(b_t, on(f.first + n.side, size), 0).xy, f.part);
  let hurry = n.way/n.reach;
  return min((q + hurry*air.x)/(1. + hurry), q + air.y*n.way/n.dt);
}
@compute @workgroup_size(8, 8) fn cs_flux(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let size = vec2i(textureDimensions(a_t));
  var q = a_at(p, 6, size);
  q = pick(q, p, 5, size);
  q = pick(q, p, 4, size);
  q = pick(q, p, 3, size);
  q = pick(q, p, 2, size);
  q = pick(q, p, 1, size);
  q = pick(q, p, 0, size);
  textureStore(to_one, p, vec4f(q, 0., 0., 0.));
}

// What that takes and brings, and what rolls down. a: how much goes by; b: sand and rock
fn roll(here: vec3f, there: vec3f, share: f32, c: f32) -> f32 { // ground, sand, flux
  let drop = here.x - there.x;
  let much = min(share*0.5*(here.z + there.z) + 0.04, 0.2/c)*c*drop;
  return clamp(much, -0.24*there.y, 0.24*here.y);
}
fn spot(p: vec2i, size: vec2i) -> vec3f {
  let i = on(p, size);
  let land = textureLoad(b_t, i, 0).xy;
  return vec3f(land.x + land.y, land.x, textureLoad(a_t, i, 0).x);
}
@compute @workgroup_size(8, 8) fn cs_move(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let size = vec2i(textureDimensions(a_t));
  let land = textureLoad(b_t, p, 0).xy;
  let here = spot(p, size);
  var change = (a_at(p, 1, size) - here.z)*n.dt/n.way;
  // sideways most
  let c = n.dt*n.creep/(n.cell*n.cell);
  let across = abs(vec2f(n.side));
  let share = across + 0.3*(1. - across);
  change -= roll(here, spot(p + vec2i(1, 0), size), share.x, c) + roll(here, spot(p - vec2i(1, 0), size), share.x, c);
  change -= roll(here, spot(p + vec2i(0, 1), size), share.y, c) + roll(here, spot(p - vec2i(0, 1), size), share.y, c);
  textureStore(to_two, p, vec4f(max(land.x + change*alive(p), 0.), land.y, 0., 0.));
}

// Sand slides down wherever the ground is steeper than it can lie, the steepest way. Between each four points of the grid that
// is found once, so no way is better than another, and what leaves a point comes to its neighbors. On a long slope that takes
// many steps from cell to cell, so first it is done over longer ways. a point: sand, ground
fn falls(a: vec2f, b: vec2f) -> f32 { // from b to a; bare rock above has nothing to give, however steep it is
  return select(0., b.y - a.y, select(a.x, b.x, b.y > a.y) > 0.01);
}
fn some(much: f32, a: vec2f, b: vec2f) -> f32 { // no more than there is where it comes from
  return clamp(0.5*much, -0.2*a.x, 0.2*b.x);
}
// How much goes from b to a, from d to c, from c to a, and from d to b. a b above, c d below
fn corner(a: vec2f, b: vec2f, c: vec2f, d: vec2f, far: f32) -> vec4f {
  let by = vec4f(falls(a, b), falls(c, d), falls(a, c), falls(b, d));
  let g = 0.5*vec2f(by.x + by.y, by.z + by.w);
  let steep = length(g);
  let to = g/max(steep, 1e-6)*0.42*max(steep - REPOSE*n.cell*far, 0.);
  // Points that are high and low by turns have no slope between any four of them, so that would let them grow for ever. They
  // are leveled however low they are. Any wider shape has next to nothing of it
  let turns = select(0., 0.008, far == 1. && min(min(a.x, b.x), min(c.x, d.x)) > 0.01)*(a.y + d.y - b.y - c.y);
  let there = vec4f(by != vec4f(0.));
  return vec4f(some(to.x - turns, a, b), some(to.x + turns, c, d), some(to.y - turns, a, c), some(to.y + turns, b, d))*there;
}
fn grain(p: vec2i, size: vec2i) -> vec2f {
  let land = textureLoad(b_t, on(p, size), 0).xy;
  return vec2f(land.x, land.x + land.y);
}
fn slid(p: vec2i, s: i32) -> vec4f {
  let size = vec2i(textureDimensions(b_t));
  let far = f32(s);
  let a = grain(p + vec2i(-s, -s), size);
  let b = grain(p + vec2i(0, -s), size);
  let c = grain(p + vec2i(s, -s), size);
  let d = grain(p + vec2i(-s, 0), size);
  let e = grain(p, size);
  let g = grain(p + vec2i(s, 0), size);
  let h = grain(p + vec2i(-s, s), size);
  let i = grain(p + vec2i(0, s), size);
  let j = grain(p + vec2i(s, s), size);
  let f0 = corner(a, b, d, e, far);
  let f1 = corner(b, c, e, g, far);
  let f2 = corner(d, e, h, i, far);
  let f3 = corner(e, g, i, j, far);
  let come = f3.x + f3.z - f0.y - f0.w + f1.y - f1.z - f2.x + f2.w;
  return vec4f(max(e.x + come*alive(p), 0.), e.y - e.x, 0., 0.);
}
@compute @workgroup_size(8, 8) fn cs_slide(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_two, id.xy, slid(vec2i(id.xy), 1));
}
@compute @workgroup_size(8, 8) fn cs_slide_2(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_two, id.xy, slid(vec2i(id.xy), 2));
}
@compute @workgroup_size(8, 8) fn cs_slide_4(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_two, id.xy, slid(vec2i(id.xy), 4));
}
@compute @workgroup_size(8, 8) fn cs_slide_8(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_two, id.xy, slid(vec2i(id.xy), 8));
}
@compute @workgroup_size(8, 8) fn cs_slide_16(@builtin(global_invocation_id) id: vec3u) {
  textureStore(to_two, id.xy, slid(vec2i(id.xy), 16));
}

// How red the sand is that goes by, from 0, what has been on its way for ages, to 1, what has lain still since long before.
// Loose sand lies on top of the old one; a dune turns its own sand over again and again while it wanders.
// a: how red it was in the step before; b: how much goes by; c: how much sand there was, how much of it is loose, how red that
// is, and how red the surface is; d: in y how red the old sand is
fn goes(p: vec2i, rows: i32, size: vec2i) -> f32 {
  let f = upwind(p, rows);
  return mix(textureLoad(b_t, on(f.first, size), 0).x, textureLoad(b_t, on(f.first + n.side, size), 0).x, f.part);
}
struct Load { much: f32, red: f32 }
fn load(l: Load, p: vec2i, rows: i32, size: vec2i, stays: f32) -> Load {
  let f = upwind(p, rows);
  let i = on(f.first + n.side*i32(step(0.5, f.part)), size);
  let much = goes(p, rows, size);
  // what it picks up here is loose sand as long as there is some
  let up = max(much - l.much, 0.);
  let bed = textureLoad(c_t, i, 0);
  let deep = max(1. - bed.y/max(up*n.dt/n.way, 1e-6), 0.);
  let taken = mix(bed.z, textureLoad(d_t, i, 0).y, deep);
  let red = select(l.red, (l.red*min(l.much, much) + taken*up)/max(much, 1e-6)*stays, much > 1e-4);
  return Load(much, red);
}
@compute @workgroup_size(8, 8) fn cs_load(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let size = vec2i(textureDimensions(a_t));
  let stays = exp(-n.way/n.fade);
  let f = upwind(p, 6);
  let i = on(f.first, size);
  let j = on(f.first + n.side, size);
  let w = vec2f(1. - f.part, f.part)*(vec2f(textureLoad(b_t, i, 0).x, textureLoad(b_t, j, 0).x) + 1e-5);
  var l = Load(w.x + w.y, dot(w, vec2f(textureLoad(a_t, i, 0).x, textureLoad(a_t, j, 0).x))/(w.x + w.y));
  l = load(l, p, 5, size, stays);
  l = load(l, p, 4, size, stays);
  l = load(l, p, 3, size, stays);
  l = load(l, p, 2, size, stays);
  l = load(l, p, 1, size, stays);
  l = load(l, p, 0, size, stays);
  textureStore(to_one, p, vec4f(l.red, 0., 0., 0.));
}
// Takes note of what a step has taken and brought. a: how red the sand is that goes by; b: how much; c: as above; d: the land now
@compute @workgroup_size(8, 8) fn cs_note(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let sand = textureLoad(d_t, p, 0).x;
  let bed = textureLoad(c_t, p, 0);
  let came = textureLoad(a_t, p, 0).x;
  let more = sand - bed.x;
  let new_ = max(more, 0.);
  let red = mix(bed.z, came, new_/max(bed.y + new_, 1e-6));
  // the uppermost sand is what goes by; what does not go by lies as it was left
  let turned = 1. - exp(-(textureLoad(b_t, p, 0).x*n.dt/TURNED + new_/TOP));
  textureStore(to_four, p, vec4f(sand, max(bed.y + more, 0.), red, mix(bed.w, came, turned)));
}
// How red the surface is, and how red that is which lies still from here on. c and d as above
@compute @workgroup_size(8, 8) fn cs_left(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  let bed = textureLoad(c_t, p, 0);
  textureStore(to_two, p, vec4f(bed.w, mix(textureLoad(d_t, p, 0).y, bed.z, 1. - exp(-0.5*bed.y)), 0., 0.));
}
