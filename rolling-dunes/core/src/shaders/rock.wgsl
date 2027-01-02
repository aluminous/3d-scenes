// Rock: blocks with edges (`rocks.rs`) and the walls of the tableland (`walls.rs`), which this breaks further, down to the
// grain. Nothing of that is a picture laid out again and again: every chip is thrown by itself.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec4f,   // from the eye; how far down it was moved (`gone`), in meters
  @location(1) @interpolate(perspective, centroid) face: vec4f, // which way it looks; how long ago it broke, 0 to 1
  @location(2) @interpolate(perspective, centroid) more: vec2f, // how large a block is, or how far above the next seam a point on a wall lies, in meters; how much a wall is broken into blocks there
  @location(3) @interpolate(flat) own: vec2u, // its number; which way was up when its layers were laid down, and see `vs_change`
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
fn shift(own_: u32, k: u32) -> vec3f {
  let own = select(own_, own_ & 0x1fffu, is_wall(own_));
  return 64.*dice(vec3f(vec3u(own, own >> 10u, own >> 20u) & vec3u(1023u)), f32(k));
}

// The highest two bits of the number of a wall, and the next one of its blocks (`Corner` in `rocks.rs`)
fn is_wall(own: u32) -> bool { return own >= 0x40000000u; }
fn of_wall(own: u32) -> bool { return (own >> 29u) == 1u; }
// The blocks of a wall are there only near the eye: from here to there they sink into it
fn sunk(far: f32) -> f32 { return smoothstep(55., 85., far); }
// A stone that lies by itself sinks into the sand before the forms of the rock begin that do without it (`loose` in `rocks.rs`)
fn sunk_stone(own: u32, far: f32) -> f32 {
  if (own >> 28u) != 1u || ((own >> 20u) & 255u) == 255u { return 0.; }
  let until = f32((own >> 20u) & 255u)*8.;
  return smoothstep(0.7*until, until, far);
}
// How far above the first corner of its triangle its layers end, and others begin
fn seam(own: u32) -> f32 { return (f32((own >> 13u) & 0xffffu) - 32768.)*0.001; }

const LARGE = 0.55; // of a block, or of five meters
const DEEP = 0.25;  // of the size of a chip
const EVEN = 0.65;  // so much less of that across a face along a layer, where rock parts smoothly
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
// In `more`: how much a wall is broken there, and whether blocks hide it
struct Between { at: vec3f, soft: vec4f, more: vec2f }
fn between(t: Triangle, w: vec3f) -> Between {
  let bits = select(0u, t.all_.y >> 16u, is_wall(t.all_.z));
  let ma = vec2f(f32(bits & 15u)/15., f32((bits >> 12u) & 1u));
  let mb = vec2f(f32((bits >> 4u) & 15u)/15., f32((bits >> 13u) & 1u));
  let mc = vec2f(f32((bits >> 8u) & 15u)/15., f32((bits >> 14u) & 1u));
  let a = bitcast<vec3f>(t.a.xyz);
  let b = bitcast<vec3f>(t.b.xyz);
  let c = bitcast<vec3f>(t.c.xyz);
  let sa = unpack4x8snorm(t.a.w);
  let sb = unpack4x8snorm(t.b.w);
  let sc = unpack4x8snorm(t.c.w);
  if w.x > 0. && w.y > 0. && w.z > 0. { return Between(a*w.x + b*w.y + c*w.z, sa*w.x + sb*w.y + sc*w.z, ma*w.x + mb*w.y + mc*w.z); }
  // the two on this side; at a corner one of them has no share
  let not_a = w.x == 0.;
  let not_b = !not_a && w.y == 0.;
  let p = select(a, b, not_a);
  let sp = select(sa, sb, not_a);
  let mp = select(ma, mb, not_a);
  let wp = select(w.x, w.y, not_a);
  let q = select(c, b, !not_a && !not_b);
  let sq = select(sc, sb, !not_a && !not_b);
  let mq = select(mc, mb, !not_a && !not_b);
  let wq = select(w.z, w.y, !not_a && !not_b);
  if before(q, p) { return Between(q*wq + p*wp, sq*wq + sp*wp, mq*wq + mp*wp); }
  return Between(p*wp + q*wq, sp*wp + sq*wq, mp*wp + mq*wq);
}
// A triangle that is not cut may stand elsewhere, too, as the land goes round: so many lands away
fn elsewhere(part: vec3f, which: u32) -> vec2f {
  return part.z*vec2f(f32(i32(which << 28u) >> 28u), f32(i32(which << 24u) >> 28u));
}
// Which way was up when its layers were laid down, and how large a block is, in tens of meters. For a wall only two numbers of
// that are there
fn up_there(t: Triangle) -> vec4f {
  let v = unpack4x8snorm(t.all_.y);
  if is_wall(t.all_.z) { return vec4f(v.xy, sqrt(max(1. - dot(v.xy, v.xy), 0.)), 0.5); }
  return vec4f(normalize(v.xyz), v.w);
}
// Where that is, how much of the sky it sees, and which way chips go in. `far`: nobody sees chips smaller than so much of the
// way from there to the eye
struct Place { at: vec3f, open: f32, soft: vec3f, down: f32, over: f32, broken: f32 }
fn place(t: Triangle, w: vec3f, up: vec4f, eye: vec3f, far: f32, least: f32) -> Place {
  let here = between(t, w);
  let soft = here.soft;
  var p = here.at;
  var in_ = soft.xyz;
  let away = distance(p, eye);
  let px = max(far*away, least);
  var deep = gone(p, up.xyz, up.w*10., t.all_.z, px);
  var over = 0.;
  if is_wall(t.all_.z) {
    over = dot(p - bitcast<vec3f>(t.a.xyz), up.xyz) - seam(t.all_.z);
    // What lies flat goes up and down only slowly. All the rest is painted (`top`): where the lamp only just gets over it, a step
    // that its picture shows with other corners would throw a shade that is not there
    if soft.z > 0.3 && px < 0.3 {
      let flat_ = lies_flat(normalize(soft.xyz).z);
      if flat_ > 0. { deep = mix(deep, 0.10 - 0.10*broad(p).z, flat_); }
    }
    // behind blocks it makes room for them
    deep += 0.10*here.more.y*(1. - sunk(away));
  } else {
    in_ -= EVEN*dot(in_, up.xyz)*up.xyz;
    if of_wall(t.all_.z) {
      // which way it comes out, and how far (`of_wall` in `rocks.rs`)
      let turn = f32((t.all_.z >> 20u) & 15u)*(2.*PI/16.);
      let way = normalize(vec3f(cos(turn), sin(turn), f32((t.all_.z >> 24u) & 3u) - 1.));
      p -= way*0.08*f32((t.all_.z >> 14u) & 63u)*sunk(away);
    } else {
      p.z -= 20.*up.w*sunk_stone(t.all_.z, away);
    }
  }
  return Place(p - 1.75*in_*deep, soft.w, soft.xyz, 1.75*soft.z*deep, over, here.more.x);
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

fn corner(part: vec3f, which: u32) -> Out {
  let t = rock[which >> 12u];
  let w = shares(part, which);
  let up = up_there(t);
  let by = vec3f(elsewhere(part, which)/f.levels[0].z, 0.);
  var to = place(t, w, up, f.eye.xyz - by, 0.7*f.eye.w, 0.);
  to.at += by;
  // a wall is round from one triangle to the next, a block has edges
  var face = unpack4x8snorm(t.all_.x);
  var size = up.w*10.;
  if is_wall(t.all_.z) {
    face = vec4f(to.soft, face.w);
    size = to.over;
  }
  let way = to.at - f.eye.xyz;
  // close to the sand it matters how high that is right here
  let corners = vec4f((vec4u(t.all_.w) >> vec4u(0u, 8u, 16u, 24u)) & vec4u(255u));
  var high = dot(corners.xyz, w)*0.5;
  if corners.w == 0. { high = to.at.z - height(to.at.xy) - drift(to.at.xy).x; }
  var seen_at = f.clip*vec4f(way, 1.);
  seen_at = vec4f(seen_at.xy + f.face.zw*seen_at.w, seen_at.zw);
  return Out(seen_at, vec4f(way, to.down), vec4f(normalize(face.xyz), face.w), vec2f(size, to.broken), vec2u(t.all_.z, pack4x8snorm(vec4f(up.xyz, 0.))),
    vec4f(sat(to.open), shade(to.at.xy, high), high, dusty(on_wind(to.at.xy), f.wind.w)));
}

@vertex fn vs(@location(0) part: vec3f, @location(1) which: u32) -> Out { return corner(part, which); }
// Of a rock that goes over from one kind into another. Which one that is, and whether it is the old kind, has come along with
// `part.z`
@vertex fn vs_change(@location(0) part: vec3f, @location(1) which: u32) -> Out {
  let code = floor(part.z*0.5);
  var out = corner(vec3f(part.xy, part.z - 2.*code), which);
  out.own.y |= u32(code) << 24u;
  return out;
}

// The same as the lamp sees it
@vertex fn vs_dark(@location(0) part: vec3f, @location(1) which: u32) -> @builtin(position) vec4f {
  let t = rock[which >> 12u];
  let p = place(t, shares(part, which), up_there(t), d.eye.xyz - vec3f(elsewhere(part, which)*d.more.x, 0.), 0., d.more.y).at;
  let q = p + vec3f(elsewhere(part, which)*d.more.x, 0.) - d.from_.xyz;
  // what stands before all that it shows counts as if it stood where that begins
  return vec4f(dot(q, d.right.xyz)*d.right.w, dot(q, d.up.xyz)*d.up.w, max(dot(q, d.to.xyz)*d.to.w, 0.), 1.);
}
// As `From_lamp`; then the side of the land, and how small a chip can be; and where the eye is
struct Lamp { from_: vec4f, right: vec4f, up: vec4f, to: vec4f, more: vec4f, eye: vec4f }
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
}

// Chips of ever smaller size, from number `first` on, as far as a pixel shows them. `s`: how large the first ones are; `even`:
// how much less the large ones count
struct Chips { g: vec3f, hollow: f32, crack: f32, tone: f32, fresh: f32 }
fn chips(p: vec3f, up: vec3f, own: u32, px: f32, s_: f32, first: u32, even: f32) -> Chips {
  var o_ = Chips(vec3f(0.), 0., 0., 0., 0.);
  var s = s_;
  var much = 1.;
  // the small ones do not follow straight lines
  let bent = p + 0.03*vec3f(sin(p.y*4.3 + 1.3*sin(p.z*3.1)), sin(p.z*3.7 + 1.4*sin(p.x*2.3)), sin(p.x*4.9 + 1.2*sin(p.y*3.9)));
  for (var k = first; k <= 6u; k++) {
    let shown = 1. - smoothstep(0.07, 0.32, px/s);
    if shown <= 0. || s < 0.004 { break; }
    let c = chip(laid(select(p, bent, k > 2u), up, s) + shift(own, k), k, px/s);
    let there = shown*(1. - even*select(0.35, 1., k <= 3u));
    o_.g += there*much*unlaid(c.slope, up, s)*s;
    o_.hollow += there*(c.deep - 0.45)*0.5;
    // where one ends and the next begins there is a step, and dirt in its corner
    let thin = 0.07 + 2.*px/s;
    let line = (1. - smoothstep(0., thin, c.edge))*0.07/thin*shown;
    o_.crack = max(o_.crack, line*sat(0.10 - 2.*c.step_ + 0.28*step(0.80, c.own))*(1. - 0.8*even));
    o_.tone += there*(c.own - 0.5)*0.55;
    o_.fresh = max(o_.fresh, shown*step(0.975, c.own)*f32(k == 2u));
    s *= 0.36;
    much *= 1.12;
  }
  return o_;
}

fn soft_noise(at: vec2f, blur: f32) -> vec2f { return textureSampleLevel(noise_t, round_, at, blur).rg; }

// A block. `px`: what a pixel covers; `c`, `gritty`: its chips and its grains; `on`: what it is like on what lies flat
fn block(p: vec3f, up: vec3f, n0: vec3f, own: u32, age: f32, high: f32, px: f32, c: Chips, gritty: vec4f, on: Lying) -> Look {
  let wall = 1. - abs(dot(n0, up)); // 1 on a face across the layers
  var g = DEEP*c.g + vec3f(on.g, 0.);
  // thin layers, some of them softer: they stand back a little
  let bend = 0.10*sin(p.x*0.9 + 2.*sin(p.y*0.7)) + 0.05*sin(p.y*3.1 + p.x*2.3);
  let h = dot(p, up);
  let s = sheets(p, h, up, 1.7, px);
  let much = length(s.g);
  let layer = thin_layers(s.at + bend, px*much, min(s.thick, 0.42), 3)*max(1., 1.3*s.much);
  g += s.g*(min(much, 1.6)/much)*layer.y*wall;
  let hollow = c.hollow + layer.x*wall*0.5 + 0.5*s.foot*wall;
  g -= gritty.xyz*(1. - 0.55*on.lies);

  // ───── its color ─────
  // desert varnish: a skin of iron and manganese, nearly black, on what has lain still for long. Where a piece broke off, and
  // where sand flies against it, which it does up to about a meter, the brown sandstone shows
  let rubbed = 1. - smoothstep(0.2, 1.3, high + 0.5*c.tone);
  // water that ran down has left streaks
  let along = dot(p, normalize(vec3f(n0.y, -n0.x, 0.) + vec3f(1e-5, 0., 0.)));
  let blur = log2(max(px*256., 0.001));
  let run = soft_noise(vec2f(along/7.3, p.z/57.), blur - 2.9).x + 0.6*soft_noise(vec2f(along/2.63, p.z/23. + 0.4), blur - 1.4).y - 0.8;
  let patch_ = soft_noise(vec2f(dot(p, vec3f(0.8, 0.5, 0.3)), dot(p, vec3f(-0.4, 0.7, -0.6)))/19., blur - 4.2) - 0.5;
  var old = sat(age*1.1 + 0.25*c.tone + 0.9*patch_.x + 1.1*run*wall - 0.5*hollow - 0.75*c.fresh)*(1. - 0.55*rubbed);
  let band = layer.z;
  var raw = mix(vec3f(0.210, 0.104, 0.060), vec3f(0.315, 0.170, 0.097), sat(0.5 + band + 0.35*c.tone + 0.8*patch_.y));
  var skin = mix(vec3f(0.076, 0.048, 0.038), vec3f(0.126, 0.075, 0.054), sat(0.5 + c.tone + 0.5*band));
  if of_wall(own) {
    // the same as the wall that it stands in
    old = sat(0.24 + 0.54*age + 0.2*c.tone + has_skin(p, dot(p, up), 0.) + 0.5*run*wall - 0.3*hollow - 0.25*c.fresh + 0.60*on.lies)*(1. - 0.6*rubbed);
    let s = stone(sat(0.5 + 0.8*band + 0.3*c.tone + 0.5*on.tone), f32((own >> 28u) & 1u), 0.);
    raw = s.raw;
    skin = s.skin;
  }
  let color = mix(raw, skin, smoothstep(0.15, 0.75, old));
  return Look(normalize(n0 + g - n0*dot(n0, g)), hollow, c.crack, c.tone, rubbed, color, old);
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
// Smooth chance of two sizes, seen from above, and in xy how it changes
fn broad(p: vec3f) -> vec3f { return turned_cloud(vec3f(p.xy, 31.7), vec2f(-0.323, 0.946), vec2f(1./2.9, 0.)).xyw; }
fn narrow(p: vec3f) -> vec3f { return turned_cloud(vec3f(p.xy, 17.3), vec2f(-0.904, -0.427), vec2f(1./0.83, 0.)).xyw; }

// Chance, one number for each of the four
fn dice4(v: vec4f) -> vec4f {
  var q = fract(v*0.1031);
  q *= q + 33.33;
  q *= q + q;
  return fract(q);
}
// Lines across one way, no two of them equally far apart: how far it is to the next one, which way (1 or -1), its number, and
// the number of the strip between two of them
fn line_(v: f32, k: f32) -> vec4f {
  let i = floor(v);
  let r = 0.62*dice4(vec4f(i - 1., i, i + 1., 0.) + k*57. + 300.).xyz + vec3f(-1., 0., 1.);
  let t = v - i;
  // before the one of this cell, or behind it
  let before_ = t < r.y;
  let a = t - select(r.y, r.x, before_);
  let b = select(r.z, r.y, before_) - t;
  let strip = i - select(0., 1., before_);
  return select(vec4f(b, 1., strip + 1., strip), vec4f(a, -1., strip, strip), a < b);
}
// What lies flat is one layer of rock. Long joints cut it, all of them more or less the same way, and from one to the next go
// others, which are younger. Wind and frost have taken one thin sheet after the other off it, and sand lies where it is low.
// `rough`: how what has chipped off shifts all edges; `full`: 1 where so little of the sky is seen that sand gathers. What is
// too small to be seen from afar leaves behind how low it lies on the average, or no sand would find hold there
struct Top {
  low: f32,   // how far the rock lies below where it would be, in meters, and where the sand begins there
  sand: f32,
  g: vec2f,   // how that changes
  line: f32,  // 1 in a joint; then how far down it goes there before there is sand, and where in it that is: which way across
  deep: f32,  // its middle lies, how far that is, and how far its side is from there
  way: vec4f,
  tone: f32,
  foot: f32,  // 1 right at the foot of a step
}
fn top(p: vec2f, a: vec3f, b: vec3f, rough: f32, open: f32, full: f32, px: f32) -> Top {
  var o_ = Top(0., 0., vec2f(0.), 0., 0., vec4f(1., 0., 0., 0.), 0., 0.);
  // ───── joints, large and small ─────
  for (var k = 0; k < 2; k++) {
    let small = k == 1;
    let see = shown(px, select(0.20, 0.07, small));
    let drop = select(0.20, 0.03, small);
    o_.low += (1. - see)*0.25*drop;
    if see <= 0. { continue; }
    let n = select(vec2f(0.891, 0.454), vec2f(0.616, -0.788), small);
    let size = select(vec2f(2.7, 4.1), vec2f(1.25, 1.7), small);
    let bent = select(0.30*a.z + 0.05*b.z, 0.13*a.z - 0.07*b.z, small);
    let one = line_((dot(p, n) + bent)/size.x, f32(k)*3. + 1.);
    // those that go across are others in each strip, and run askew
    let r = dice4(vec4f(one.w, one.w + 71., one.z + 143., one.z + 211.) + f32(k)*400. + 500.);
    let m = normalize(vec2f(-n.y, n.x) + n*(r.x - 0.5)*1.1);
    let two = line_((dot(p, m) - 0.8*bent)/(size.y*(0.55 + 0.9*r.y)), one.w + f32(k)*3. + 2.);
    let far = vec2f(one.x*size.x, two.x*size.y*(0.55 + 0.9*r.y));
    // the one that is closer
    let across = far.y < far.x;
    let near = max(min(far.x, far.y) + select(0.09, 0.035, small)*rough, 0.);
    let way = select(n*one.y, m*two.y, across);
    // each plate has come off down to its own depth, and between two there is a step
    let own = dice4(vec4f(one.w*13. + two.w, one.w*13. + two.w + select(0., two.y, across) + select(one.y*13., 0., across),
      one.w*31. + two.z, one.z) + vec4f(0., 0., 7., 9.) + f32(k)*90. + 700.);
    let mine = drop*own.x*own.x*own.x;
    let other = drop*own.y*own.y*own.y;
    let wide = select(0.05, 0.025, small) + 0.6*px;
    let e = sat(near/wide);
    let half = 0.5*(mine - other);
    o_.low += see*(mine - half*(1. - e*e*(3. - 2.*e)));
    o_.g -= see*way*half*6.*e*(1. - e)/wide;
    o_.foot = max(o_.foot, see*sat(20.*half)*(1. - smoothstep(0., 0.02 + 2.*half + px, near)));
    o_.tone += see*(own.x - 0.5)*select(0.25, 0.3, small);
    // few joints stand open, most are only a line, and some have not come through yet
    let chance = select(r.w, own.z, across);
    let gap = select(0.13, 0.016, small)*sat(3.2*chance - 2.2)*sat(0.8 + 1.1*b.z) + 0.004;
    let there = smoothstep(0.22, 0.34, chance)*see;
    if there > 0. {
      // its edges are worn round
      let round_ = select(0.055, 0.02, small) + px;
      let f_ = sat(1. - (near - gap)/round_);
      o_.g += there*way*0.9*f_*f_*step(gap, near);
      // one that is thinner than a pixel does not fill it
      let in_ = there*(1. - smoothstep(gap, gap + 0.008 + px, near))*(gap + 0.012)/(gap + 0.012 + 0.6*px);
      if in_ > o_.line {
        o_.line = in_;
        o_.deep = 0.02 + 0.30*fract(chance*37.);
        o_.way = vec4f(way, near, gap);
      }
    }
  }
  // ───── sheets: their edges run as the lines on a map that show how high it is ─────
  let high = 2.3*(1.15*a.z + 0.55*b.z) + 0.30*rough + 6.;
  let k = floor(high);
  let slope = 2.3*(1.15*a.xy + 0.55*b.xy);
  let steep = max(length(slope), 0.4);
  // so far up the slope from the last edge, in meters
  let from_ = (high - k)/steep;
  let wide = 0.022 + px;
  let e = sat(from_/wide);
  let thick = 0.034;
  let see = shown(px, 0.10);
  o_.low += thick*mix(8. - high, 8.5 - k - e*e*(3. - 2.*e), see);
  // here they break off in a step, and there they thin out
  let breaks = smoothstep(0., 0.6, 1.7*b.x + 0.5*b.y)*0.35;
  o_.g += breaks*see*slope/steep*thick*6.*e*(1. - e)/wide;
  o_.foot = max(o_.foot, 2.*breaks*see*(1. - smoothstep(0., 0.045 + px, (1. - high + k)/steep)));
  o_.tone += see*0.35*(fract(k*0.618) - 0.5);
  // the more, the less wind gets there
  o_.sand = 0.265 - 0.08*a.z - max(0.45*sat(0.42 - open), 0.17*full);
  return o_;
}

// All that is on it. From so far away that its joints cannot be seen only the sand is left
struct Lying {
  lies: f32,  // how much this lies flat, and 0 where nobody asks
  g: vec2f,
  tone: f32,
  sand: f32,  // how much of it there is, and how deep it lies
  bed: f32,
  joint: f32, // 1 in a joint; how much of the lamp and of the sky gets down there
  lamp: f32,
  sky: f32,
}
fn lying(p: vec3f, lies: f32, rough: f32, grain: f32, open: f32, full: f32, px: f32) -> Lying {
  let on = top(p.xy, broad(p)*shown(px, 2.9), narrow(p)*shown(px, 0.83), rough, open, full, px);
  // the wind draws the edges of the sand out into tongues, and beyond them only some grains are left
  let along = vec2f(dot(p.xy, f.wind.xy), dot(p.xy, vec2f(-f.wind.y, f.wind.x)))/vec2f(11., 2.6);
  let tongue = soft_noise(along, log2(max(px*100., 1.))).x - 0.5;
  let bed = on.low + 0.016*rough + 0.10*tongue + 0.012*(grain - 0.5) - on.sand;
  // from afar as much of it as all patches together
  let wide = 0.2*min(px, 0.1) + 0.12*(1. - shown(px, 0.20));
  let sand = lies*max(smoothstep(-0.004 - wide, 0.010 + wide, bed), 0.40*smoothstep(-0.035, 0.005, bed + 0.05*(grain - 0.5))*shown(px, 0.20));
  if px > 0.12 { return Lying(0., vec2f(0.), 0., sand, bed, 0., 1., 1.); }
  // sand on the ground of a joint lies in the shade of its side
  let joint = lies*on.line*(1. - sand);
  let across = dot(on.way.xy, f.lamp.xy);
  let side = (on.way.w + select(-on.way.z, on.way.z, across > 0.))/max(abs(across), 0.02);
  let lamp = 1. - joint*(1. - smoothstep(0.7, 1.3, side*max(f.lamp.z, 0.05)/on.deep));
  let sky = (1. - joint*0.7*on.deep/(on.deep + 0.08))*(1. - 0.6*lies*on.foot*(1. - sand));
  return Lying(lies, lies*on.g, lies*on.tone, sand, bed, joint, lamp, sky);
}

// Lines as `line_` has them, seen along that way (`s` is 1) or against it (-1): how far it is back to the last one, on to the
// next one, and to the one after that; and the number of the strip between the first two
fn strip(v: f32, k: f32, s: f32) -> vec4f {
  let i = floor(v);
  let c = vec4f(-1., 0., 1., 2.)*s;
  let r = (0.62*dice4(i + c + k*57. + 300.) + c - (v - i))*s;
  let ahead = r.y > 0.;
  return vec4f(select(-r.y, -r.x, ahead), select(r.z, r.y, ahead), select(r.w, r.z, ahead), i - select(0., 1., ahead == (s > 0.)));
}
// ───── joints of a wall, from farther away ─────

// What stands steep breaks along its joints. So a wall is not round, as its triangles are, but made of blocks: all those that
// this surface goes through stand there whole, and what is seen of them are the faces beyond which no other one stands
struct Met {
  t: f32,      // how far out that face is, in meters
  hit: vec3f,  // 1 for the way in which it looks: along one of the two sets of joints, or across the layers
  in_: vec3f,  // how far back and how far out the block goes along these
  out_: vec3f,
  who: vec3f,  // its three numbers
  s: vec3f,    // whether out is along these (1) or against them (-1), and how much
  a: vec3f,
  sizes: vec3f,
  pack: vec2f, // the numbers of the layers it lies in, thick and thin
}
const JOINT_A = vec2f(0.891, 0.454);
const JOINT_B = vec2f(-0.530, 0.848);
// `q`: where, the third across the layers; `n0`: which way the surface looks; `bent`: joints are not quite straight; `fine`: 1
// if all layers there are thin
fn met(q: vec3f, n0: vec3f, bent: vec3f, fine: f32) -> Met {
  let m = vec3f(dot(n0.xy, JOINT_A), dot(n0.xy, JOINT_B), n0.z);
  let s = select(vec3f(-1.), vec3f(1.), m > vec3f(0.));
  let a = abs(m) + 1e-3;
  // Some packs of layers are all one, and joints in them are far apart; others are thin, and their blocks small. Those are
  // the ones that wear into a slope
  let h = q.z + bent.z;
  let pack = strip(h/5.3, 7., s.z)*vec4f(vec3f(5.3), 1.);
  let kind = dice4(vec4f(0., 11., 23., 37.) + pack.w + 900.);
  let thin = max(fine, step(0.55, kind.x + 2.*max(n0.z - 0.22, 0.)));
  let bed = mix(9., 0.55 + 0.8*kind.y, thin);
  let one = strip(h/bed, pack.w + 13., s.z)*vec4f(vec3f(bed), 1.);
  let w = vec4f(min(pack.xyz, one.xyz), select(pack.w, one.w, thin > 0.5));
  // one set of joints goes on through a whole pack, the other ends at the next layer
  let size = vec2f(mix(2.6, 1.3, thin) + 2.2*kind.z, mix(3.2, 1.5, thin) + 2.6*kind.w);
  let u = strip((dot(q.xy, JOINT_A) + bent.x)/size.x, 5.*pack.w + 1., s.x);
  let v = strip((dot(q.xy, JOINT_B) + bent.y)/size.y, 3.*w.w + 2., s.y);
  let sizes = vec3f(size, bed);
  var in_ = vec3f(u.x*size.x, v.x*size.y, w.x);
  var out_ = vec3f(u.y*size.x, v.y*size.y, w.y);
  var next = vec3f(u.z*size.x, v.z*size.y, w.z);
  var who = vec3f(u.w, v.w, w.w);
  // the one above belongs to other joints
  let above = select(1e3, out_.z/a.z, out_.z*a.z > in_.x*a.x + in_.y*a.y);
  var t = 0.;
  var hit = vec3f(0.);
  for (var k = 0; k < 3; k++) {
    let to = vec3f(out_.xy/a.xy, above);
    t = min(to.x, min(to.y, to.z));
    hit = select(vec3f(0.), vec3f(1.), to <= vec3f(t));
    // does this surface go through the one behind that face, too?
    if k == 2 || hit.z > 0. || dot(out_*hit, a) > dot(in_*(1. - hit), a) { break; }
    in_ = mix(in_, -out_, hit);
    out_ = mix(out_, next, hit);
    next += hit*sizes;
    who += hit*s;
  }
  return Met(t, hit, in_, out_, who, s, a, sizes, vec2f(pack.w, w.w));
}
// What it looks like there. `m`: that block
struct Side {
  n: vec3f,
  corner: f32, // 1 deep in a corner between two of them
  crack: f32,
  own: vec3f,  // chance, three numbers for each
}
fn side(m: Met, px: f32) -> Side {
  let own = dice(m.who, 31.);
  // the face ends at these, there and here. Is it an edge? Then it is worn round
  let to = m.out_ - m.t*m.a + 99.*m.hit;
  let from_ = m.in_ + m.t*m.a + 99.*m.hit;
  let i = m.in_*m.a;
  let edge = select(vec3f(0.), vec3f(1.), m.out_*m.a > i.yzx + i.zxy);
  let round_ = saturate(1. - to/(0.04 + 0.20*own.x + px))*edge;
  // or a corner, because the one beside it stands farther out?
  let whole = dot((m.in_ + m.out_)*m.hit, m.a);
  let beyond = saturate((dot(m.in_, m.a) + 0.8*m.sizes*m.a - whole)/0.5)*(1. - m.hit)*(1. - smoothstep(vec3f(0.), vec3f(0.5, 0.5, 0.35), from_));
  // joints: a few stand open
  let far = min(to, from_);
  let line = select(m.who, m.who + m.s, to < from_);
  let open = dice(vec3f(line.x + 0.37*m.pack.x, line.y + 0.71*m.pack.y, line.z), 59.);
  let gap = 0.004 + 0.05*saturate(3.*open - 2.);
  let c = (1. - smoothstep(gap, gap + 0.01 + px, far))*gap/(gap + 0.5*px)*smoothstep(vec3f(0.30), vec3f(0.55), open);
  let turned = m.s*(m.hit + 0.9*round_*round_) + 0.26*(dice(m.who.yzx, 47.) - 0.5);
  return Side(normalize(vec3f(JOINT_A*turned.x + JOINT_B*turned.y, turned.z)), max(beyond.x, max(beyond.y, beyond.z)), max(c.x, max(c.y, c.z)), own);
}

// Whether its layers are thin, and whether they are pale. `over`: how far above the next seam a point lies
fn seams(own: u32, over: f32) -> vec2f {
  let kind = own >> 30u;
  let above = step(0., over);
  return vec2f(select(select(0., above, kind == 1u), 1. - above, kind == 2u), select(0., above, kind == 3u));
}
fn bent_joints(q: vec3f) -> vec3f { return turned_cloud(q, vec2f(0.829, 0.559), vec2f(1./6.4, 1./2.1)).w*vec3f(0.42, -0.30, 0.25); }

// The color of the rock of a wall, without its skin and with it. `tint`: how light it is, 0 to 1; `fine`, `pale`: whether its
// layers are thin, and whether they are pale
struct Stone { raw: vec3f, skin: vec3f }
fn stone(tint: f32, fine: f32, pale: f32) -> Stone {
  var raw = mix(vec3f(0.225, 0.104, 0.058), vec3f(0.345, 0.176, 0.096), tint);
  var skin = mix(vec3f(0.084, 0.050, 0.039), vec3f(0.144, 0.081, 0.057), tint);
  raw = mix(raw, mix(vec3f(0.170, 0.084, 0.058), vec3f(0.350, 0.195, 0.118), tint), fine);
  skin = mix(skin, mix(vec3f(0.080, 0.049, 0.039), vec3f(0.165, 0.094, 0.066), tint), fine);
  raw = mix(raw, mix(vec3f(0.34, 0.212, 0.133), vec3f(0.48, 0.328, 0.214), tint), pale);
  skin = mix(skin, mix(vec3f(0.140, 0.087, 0.061), vec3f(0.225, 0.142, 0.097), tint), pale);
  return Stone(raw, skin);
}
// How well a wall has kept its skin: whole stretches of it have lost that not long ago, and patches of them. `uneven`: chance
fn has_skin(p: vec3f, h: f32, uneven: f32) -> f32 {
  return 0.95*cloud(vec3f(p.xy/83., h/41.) + 91.3).w + 0.45*(turned_cloud(p + 211., vec2f(0.878, -0.479), vec2f(1./23., 1./13.)).w + 0.6*uneven);
}

// A wall. It is all one, so nothing here may hang on a single triangle
// `down`: how far down this point was moved; `over`: how far above the next seam it lies; `broken`: how much of it is made of
// blocks; `far`: how far away it is; and the rest as for a block
fn wall(p: vec3f, up: vec3f, n0: vec3f, own: u32, age: f32, high: f32, px: f32, down: f32, over: f32, broken: f32, far: f32,
  c: Chips, gritty: vec4f, on: Lying) -> Look {
  let steep = 1. - abs(dot(n0, up));
  let h = dot(p, up);
  let q = vec3f(p.xy, h);
  // ───── hollows, where the wind took out grain after grain: broad ones that lie along the layers ─────
  let bent = q + vec3f(0., 0., 0.9*sin(p.x*0.21 + 1.7*sin(p.y*0.17)));
  let a = turned_cloud(bent, vec2f(0.829, 0.559), vec2f(1./6.4, 1./2.1));
  var b = vec4f(0.);
  if px < 0.42 { b = turned_cloud(bent + 31.7, vec2f(-0.323, 0.946), vec2f(1./2.7, 1./0.93))*shown(px, 0.93); }
  var e = vec4f(0.);
  if px < 0.12 { e = turned_cloud(bent + 17.3, vec2f(-0.904, -0.427), vec2f(1./1.06, 1./0.37))*shown(px, 0.37); }
  let deep = 0.62*a.w + 0.40*b.w + 0.18*e.w;
  let r = sat((deep - 0.03)/0.33);
  let pit = r*r*(3. - 2.*r);
  let falls = 6.*r*(1. - r)/0.33; // how fast that gets deeper
  let to = 0.62*a.xyz + 0.40*b.xyz + 0.18*e.xyz;
  var g = 0.42*steep*(falls + 0.4)*(vec3f(to.xy, 0.) + up*to.z);
  // ───── what it is made of: thick dark layers, or thin ones, or pale ones ─────
  let seam_ = own >> 30u;
  let above = smoothstep(-0.05 - px, 0.05 + px, over + 0.38*b.w + 0.16*e.w);
  let pale = select(0., above, seam_ == 3u);
  let fine = select(select(0., above, seam_ == 1u), 1. - above, seam_ == 2u);
  // ───── layers: some packs of them are thin, others are all one ─────
  let pack = cloud(vec3f(p.xy/170., h/8.3) + 5.7).w;
  let thin = 0.35 + 1.5*sat(1.5*pack + 0.30);
  let bend = 0.75*cloud(vec3f(p.xy/21., h/14.)).w + 0.35*a.w + 0.2*b.w;
  var layer = thin_layers(h + bend, px, select(2.3, 1.3, fine > 0.5), 1);
  var slopes = up*layer.y;
  if px < 0.22 {
    var s = Sheets(h, up, 0.40, 0., 0.);
    if fine < 0.5 { s = sheets(p, h, up, select(1.7, 2.5, pale > 0.5), px); }
    let much = length(s.g);
    let few = thin_layers(s.at + bend, px*much, s.thick, 2)*select(1., s.much*(1. + 0.4*pale)/thin, s.much > 0.);
    layer += vec3f(few.x + 0.5*s.foot/thin, 0., few.z);
    slopes += s.g*(min(much, 1.6)/much)*few.y;
  }
  g += 1.6*slopes*steep*thin;
  // ───── and what has chipped off: little where a layer still lies as it was laid down ─────
  let lies = lies_flat(n0.z);
  // as much as on the blocks beside it, if there are any
  let beside = (1. - sunk(far))*max(lies, smoothstep(0.3, 0.7, broken));
  g += mix(mix(0.13, 0.08, pale), DEEP, beside)*c.g + vec3f(on.g, 0.);
  g -= gritty.xyz*mix(0.60, 0.45, lies);
  // ───── blocks, where they are not there themselves ─────
  var n1 = n0;
  var corner = 0.;
  var cracks = 0.;
  var tone = 0.;
  var fresh = 0.; // where something broke off not long ago
  let part = smoothstep(0.3, 0.7, broken)*sunk(far)*(1. - lies)*shown(px, 0.9);
  if part > 0. {
    let at = vec3f(p.xy, h + down);
    let m = side(met(at, vec3f(n0.xy, dot(n0, up)), bent_joints(at), seams(own, over).x), px);
    n1 = normalize(mix(n0, m.n, 0.15*part));
    corner = 0.5*m.corner*part;
    cracks = m.crack*part;
    tone = 0.6*(m.own.x - 0.5)*part;
  }
  let hollow = 0.6*c.hollow + layer.x*steep*0.75*thin + 1.1*pit*steep + 0.9*corner;
  // ───── ledges ─────
  if on.lies > 0. {
    // layers that end on a slope: each is a low step. Between two joints it has gone back by itself, its edge is broken, and
    // here and there it is worn down
    let leans = length(n0.xy);
    let t = (h + down + 0.10*b.w + 0.08*e.w + 0.06*c.hollow + 0.45*on.tone)/0.23;
    let r = fract(t);
    let own_ = hash(vec2i(i32(floor(t)), 3), 47u);
    let holds = sat(0.30 + 1.5*b.w + 1.3*e.w + 0.9*(own_ - 0.5));
    let wide = clamp((0.20 + 0.30*own_)*leans/max(n0.z, 0.3), 0.02, 0.6);
    let up_ = smoothstep(1. - wide - 0.03, 1. - 0.6*wide, r)*holds*smoothstep(0.10, 0.25, leans)*shown(px, 0.10);
    g += lies*vec3f(n0.xy/max(leans, 1e-3)*(1.1*up_ - 0.5*leans*(1. - up_)*smoothstep(0.10, 0.25, leans)*shown(px, 0.26)), 0.);
    fresh = max(fresh, lies*up_);
  }

  // ───── its color ─────
  let rubbed = 1. - smoothstep(0.3, 2.2, high + 0.8*c.tone);
  // water that ran down has left dark streaks, and beside them the rock is paler
  let runs = p + 0.13*e.w;
  var wet = turned_cloud(runs, vec2f(0.540, 0.841), vec2f(1./2.1, 1./39.)).w;
  if px < 0.27 { wet += 0.55*turned_cloud(runs + 7.1, vec2f(-0.754, 0.657), vec2f(1./0.61, 1./13.)).w*shown(px, 0.61); }
  let run = smoothstep(-0.06, 0.34, wet) - 0.40;
  let old = sat(0.54*age + 0.12*c.tone + has_skin(p, h, b.w) + 0.38*run*steep - 0.30*pit*steep + 0.80*lies - 0.9*fresh + 0.35*broken)*(1. - 0.6*rubbed);
  let tint = sat(0.5 + 0.55*layer.z*thin + 0.25*c.tone + 0.40*pack + 0.5*on.tone + 0.5*tone);
  let made_of = stone(tint, fine, pale);
  let color = mix(made_of.raw, made_of.skin, smoothstep(0.10, 0.80, old));
  let crack = max(0.7*c.crack*smoothstep(-0.05, 0.45, b.w), cracks)*(1. - on.sand);
  return Look(normalize(n1 + g - n1*dot(n1, g)), hollow, crack, c.tone, rubbed, color, old);
}

const ROCK_MIDDLE = 0.62;
const ROCK_MUCH = 0.5;
fn looks(v: Out) -> vec4f {
  let far = length(v.way.xyz);
  let d = v.way.xyz/far;
  let p = v.way.xyz + f.eye.xyz;
  let dx = dpdx(v.way.xy);
  let dy = dpdy(v.way.xy);
  let across = far*f.eye.w;
  let up = unpack4x8snorm(v.own.y).xyz;
  let wall_ = is_wall(v.own.x);
  let lamp = f.lamp.xyz;
  let n0 = normalize(v.face.xyz);
  // a face seen from the side shows less
  let px = across/sqrt(max(abs(dot(n0, d)), 0.12));
  let stands = wall_ || of_wall(v.own.x);
  let flat_ = select(smoothstep(0.86, 0.98, abs(dot(n0, up))), lies_flat(n0.z), stands);
  let cut = chips(p, up, v.own.x, px, select(LARGE*min(v.more.x, 5.), 1.3, wall_), select(1u, 2u, wall_), EVEN*flat_);
  let gritty = grit(p, up, n0, px);
  // sand gathers where little of the sky is seen, so much that it fills what is rough
  let blur = log2(max(px*256., 0.001));
  let uneven = soft_noise(vec2f(dot(p, vec3f(0.8, 0.5, 0.3)), dot(p, vec3f(-0.4, 0.7, -0.6)))/19., blur - 4.2).x - 0.5;
  let full = 1. - smoothstep(0.40, 0.66, v.light.x - 0.30*uneven);
  var on = Lying(0., vec2f(0.), 0., 0., 0., 0., 1., 1.);
  if stands && flat_ > 0. { on = lying(p, flat_, cut.hollow, gritty.w, v.light.x, full, px); }
  var s: Look;
  if wall_ {
    s = wall(p, up, n0, v.own.x, v.face.w, v.light.z, px, v.way.w, v.more.x, v.more.y, far, cut, gritty, on);
  } else {
    s = block(p, up, n0, v.own.x, v.face.w, v.light.z, px, cut, gritty, on);
  }
  // on what lies flat `lying` has told where it is
  let steps = select(0.85, smoothstep(0.25, 0.60, n0.z)*(1. - 0.85*flat_), stands);
  let grain = gritty.w;
  var n = s.n;
  var color = s.color*(0.86 + 0.28*grain)*(1. - 0.45*s.crack);
  // sand lies wherever it finds hold
  let level = n.z + 0.35*(grain - 0.5);
  let lies = smoothstep(0.80, 0.97, level)*(1. - smoothstep(-0.10, 0.35, v.light.x - 0.75 - 0.6*s.hollow))*steps;
  // in the corners of steps, too
  let fills = smoothstep(0.62, 0.86, n0.z)*(1. - smoothstep(0.40, 0.66, v.light.x - 0.35*s.hollow - 0.30*uneven))*(1. - 0.85*select(0., flat_, stands));
  let drift = 1. - smoothstep(0.02, 0.22, v.light.z - 0.22*(s.tone + s.hollow + 0.4) - 0.10*n.z);
  let sandy = max(max(max(lies, fills), drift), max(on.sand, on.joint));
  // where it lies deep enough it has ripples, as the sand below
  var wave = vec3f(0.);
  let clear = ripples_clear(dx, dy);
  if on.bed > 0.004 && clear > 0. {
    let r = clear*ripples(rippled(p.xy, bent_there(p.xy)), dx, dy);
    wave = vec3f(f.wind.xy*r.x + vec2f(-f.wind.y, f.wind.x)*r.y, r.z)*min(f.ripples.y, 1.)*smoothstep(0.004, 0.05, on.bed);
  }
  let bed = normalize(vec3f(n0.xy, n0.z + 0.6) - vec3f(wave.xy, 0.)*(n0.z + 0.6));
  n = normalize(mix(n, bed, max(0.85*fills, max(on.sand, on.joint))));
  color = mix(color, f.sand.rgb*(0.92 + 0.16*grain - 0.09*wave.z), sandy);

  // ───── the light ─────
  let open = v.light.x*(1. - 0.5*sat(s.hollow))*(1. - 0.6*s.crack)*on.sky;
  let from_ = p + n0*select(0.06 + 0.05*min(v.more.x, 3.), 0.10, wall_);
  var sun = v.light.y*on.lamp;
  // The flatter it comes in, the more of what is uneven lies in the shade of the rest, and the less of that there is to see:
  // on the rough faces of blocks sooner than on the wall
  let grazes = dot(n0, lamp);
  let facing = mix(grazes, dot(n, lamp), 0.3 + 0.7*smoothstep(0., select(0.70, 0.45, wall_), grazes));
  // what looks away gets nothing of it anyway
  if sun > 0. && facing > -0.25 {
    // the lamp cuts the chips of a wall otherwise than the eye does: what is so close to a point may be that point itself
    let itself = select(vec3f(0.), 0.04*n0 + 0.2*lamp, wall_);
    // all of it together gets no more than a smooth face would
    let even = max(grazes + 0.04, 0.);
    let less = max(1. - even/0.55, 0.);
    let all_ = even/(even + 0.04*less*less + 1e-5);
    // where the lamp only just gets over a face, that would lie in the shade of its own steps in the lamp's picture
    sun *= all_*beside_rock(from_ + itself, n0*(1. + 2.2*sat(1. - 2.5*grazes)), across);
  }
  let m = max(facing, 0.);
  let v_n = max(dot(n, -d), 0.03);
  var c = color/PI*l.sun.rgb*m*sun*mix(1., sand_lamp_relief(m), sandy);
  // the skin shines a little
  let hv = normalize(lamp - 0.999*d);
  let a2 = 0.30;
  let nh = max(dot(n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let fres = 0.04 + 0.96*pow(1. - sat(dot(hv, lamp)), 5.);
  c += l.sun.rgb*sun*fres*a2/(PI*q*q)*0.25*sat(m*3.)*(1. - sandy)*(0.12 + 0.24*s.old);
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*sun;
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  // light comes back from the sand, and from the rock around, which gives little. A wall that looks away from the lamp throws
  // its own shadow before its foot, and only from beyond that much comes back: the lower the lamp, the farther away that is
  let high = max(v.light.z, 0.);
  var beyond = 1.;
  if wall_ || of_wall(v.own.x) {
    let foot = (high + 14.)*length(lamp.xy)/max(lamp.z, 0.05)*sat(0.5 - 2.*dot(n0.xy, lamp.xy));
    beyond = (high + 2.)/sqrt((high + 2.)*(high + 2.) + foot*foot);
  } else {
    beyond = 1./(1. + high*0.08);
  }
  let sunny = l.sun.rgb*max(lamp.z, 0.08)*0.8*beyond + l.glow.rgb*0.3;
  let sheet = f.sand.rgb/PI*(sunny + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // rock is dark, but what looks away from the lamp has the lit walls before it, and a low lamp shines straight on those. Some
  // of it finds its way into every niche
  let across_ = max(sat(0.55 - 0.65*dot(n0.xy, lamp.xy)), 0.25)*sat(lamp.z*8.);
  let rocks = vec3f(0.170, 0.088, 0.056)*(l.sun.rgb/PI*0.5*across_ + l.sky[0].rgb);
  let bounce = sheet*(0.5 - 0.5*n.z)*(0.40 + 0.60*open) + rocks*(1. - open)*max(sqrt(open), 0.4*(1. - s.crack))*1.3;
  // its walls get about half of what flat ground does
  // by brightness only: red light from the sand below would else make the shaded sides glow red
  let all_ = dome*open + bounce;
  let even = flat_sky()/bright(flat_sky());
  c += color*all_*mix(relief(even*bright(dome), ROCK_MIDDLE, ROCK_MUCH), sand_relief(even*bright(all_)), sandy);
  c += dome*open*0.04*pow(1. - v_n, 4.)*2.*(1. - sandy);

  let hazy = smoothstep(1., 3., far);
  let left = mix(vec3f(1.), left_after(p, far, v.light.w), hazy);
  c = c*left + air_at(v.at.xy)*(1. - left);
  return vec4f(max(c, vec3f(0.)), 1./far);
}
@fragment fn fs(v: Out) -> @location(0) vec4f { return looks(v); }
// A rock that changes is there twice, and each part of a pixel shows one of both
struct Some { @location(0) color: vec4f, @builtin(sample_mask) parts: u32 }
@fragment fn fs_change(v: Out) -> Some {
  let code = (v.own.y >> 24u) - 1u;
  let come = dot(o.come, vec4f(vec4u(code >> 1u) == vec4u(0u, 1u, 2u, 3u)));
  // in no order that anybody sees, and in another one each time, as many pictures make one
  let r = fract(52.9829189*fract(dot(v.at.xy + 5.588238*floor(64.*fract(997.*come)), vec2f(0.06711056, 0.00583715))));
  let parts = dot(vec4u(fract(r + vec4f(0., 0.5, 0.25, 0.75)) < vec4f(come)), vec4u(1u, 2u, 4u, 8u));
  return Some(looks(v), select(parts, parts ^ 15u, (code & 1u) == 1u));
}

// ───── layers within layers ─────

// Rivers have laid down this sand, in dunes that moved along under water. Before each of them it slid down, sheet upon sheet,
// and the next dune cut off its top. So a thick layer is made of sets, each of them some hands to some meters thick, and in
// most of these the sheets lie aslant: all of them more or less the way the rivers went, steep above, and flatter toward
// their foot. Where the water was fast and shallow they lie flat
struct Sheets {
  at: f32,    // how far this is up across them, in meters
  g: vec3f,   // how fast that grows along each way
  thick: f32, // how thick the thickest are
  foot: f32,  // 1 right where a set begins
  much: f32,  // how much one sees of them where they lie aslant, and else 0
}
// `h`: how high it is across the layers; `size`: how thick a set is
fn sheets(p: vec3f, h: f32, up: vec3f, size: f32, px: f32) -> Sheets {
  // sets are not equally thick everywhere: they lie side by side as spoons do
  let v = (h + 0.40*sin(p.x*0.131 + 1.9*sin(p.y*0.083)) + 0.17*sin(p.y*0.31 + 1.3*sin(p.x*0.17)))/size;
  let i = floor(v);
  let r = 0.62*dice4(vec4f(i - 1., i, i + 1., 0.) + 640.).xyz + vec3f(-1., 0., 1.);
  let t = v - i;
  let first = t < r.y;
  let from_ = select(r.y, r.x, first);
  let thick = (select(r.z, r.y, first) - from_)*size;
  let high = (t - from_)*size;
  let own = dice4(vec4f(0., 31., 67., 103.) + i - select(0., 1., first) + 520.);
  let foot = (1. - smoothstep(0., 0.05 + px, high))*0.05/(0.05 + px);
  if own.y > 0.72 { return Sheets(h, up, 0.71, foot, 0.); }
  let way = 0.35 + 1.2*(own.x - 0.5);
  let to = normalize(cross(vec3f(-sin(way), cos(way), 0.), up));
  let steep = 0.34 + 0.26*own.z;
  let root = sqrt(max(high/thick, 0.03));
  let across = dot(p.xy, vec2f(-sin(way), cos(way)))/2.3 + own.w*50.;
  return Sheets(dot(p, to)*steep + 2.*thick*root + 0.22*sin(across), to*steep + up/root, 0.36, foot, 1. + 0.8*own.w);
}

// Thin layers in the rock: how far each stands back, how that changes across them, and how light it is. `thick`: how thick
// the thickest are; `many`: of how many sizes there are some
fn thin_layers(w: f32, px: f32, thick: f32, many: i32) -> vec3f {
  var out = vec3f(0.);
  var size = thick;
  for (var k = 0; k < many; k++) {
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
  // from afar all of it is one even tone
  if px > 0.25 { return vec4f(0., 0., 0., 0.5); }
  let x = normalize(cross(up, vec3f(0.31, 0.95, 0.05)));
  let y = cross(up, x);
  let a = vec3f(dot(p, x), dot(p, y), dot(p, up));
  let w = abs(vec3f(dot(n, x), dot(n, y), dot(n, up)));
  var at = a.xy;
  var u = x;
  var v = y;
  if w.x > w.y && w.x > w.z { at = a.yz; u = y; v = up; } else if w.y > w.z { at = a.xz; v = up; }
  let blur = log2(max(px*256., 0.001));
  let turn = vec2f(0.8*at.x + 0.6*at.y, 0.8*at.y - 0.6*at.x)/3.1;
  let s = textureSampleLevel(noise_t, round_, turn, blur - 1.63);
  // how that goes up along both ways
  let e1 = max(0.024, px);
  let s1 = vec2f(textureSampleLevel(noise_t, round_, turn + vec2f(e1/3.1, 0.), blur - 1.63).r, textureSampleLevel(noise_t, round_, turn + vec2f(0., e1/3.1), blur - 1.63).r) - s.r;
  let much = 1. - smoothstep(0.12, 0.25, px);
  var g = vec2f(0.8*s1.x - 0.6*s1.y, 0.6*s1.x + 0.8*s1.y)/e1*0.20*much;
  var light = 0.5 + 0.7*(s.g - 0.5)*much;
  // and the same again, finer
  if px < 0.05 {
    let few = 1. - smoothstep(0.025, 0.05, px);
    let to = at.yx/0.517;
    let t = textureSampleLevel(noise_t, round_, to, blur + 0.95);
    let e2 = max(0.004, px);
    let t1 = vec2f(textureSampleLevel(noise_t, round_, to + vec2f(e2/0.517, 0.), blur + 0.95).g, textureSampleLevel(noise_t, round_, to + vec2f(0., e2/0.517), blur + 0.95).g) - t.g;
    g += t1.yx/e2*0.040*few;
    light += 0.7*(t.b - 0.5)*(1. - smoothstep(0.002, 0.02, px)) + 0.3*(t.r - 0.5)*few;
  }
  return vec4f(u*g.x + v*g.y, light);
}
