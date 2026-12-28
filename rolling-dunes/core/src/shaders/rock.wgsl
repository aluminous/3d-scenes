// Rock: blocks with edges (`rocks.rs`), which this breaks further, down to its grain. Nothing of that is a picture laid
// out again and again: every chip is thrown by itself.
struct Out {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(perspective, centroid) way: vec3f,   // from the eye
  @location(1) @interpolate(flat) face: vec4f, // which way it looks; how long ago it broke, 0 to 1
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

const LARGE = 0.55; // of a block, or of five meters
const DEEP = 0.25;  // of the size of a chip
// How much is gone from a block here: the first two sizes of chips
// `px`: nobody sees what is smaller
fn gone(p: vec3f, up: vec3f, size: f32, own: u32, px: f32) -> f32 {
  let s = LARGE*min(size, 5.);
  if DEEP*s < px { return 0.; }
  var sum = chip(laid(p, up, s) + shift(own, 1u), 1u, 0.).deep - 0.35;
  if 0.36*DEEP*s > px { sum += 0.36*(chip(laid(p, up, s*0.36) + shift(own, 2u), 2u, 0.).deep - 0.35); }
  return DEEP*s*sum;
}

// A triangle, as `rocks.rs` packs it: three corners with their place and `soft`; then face, up, own, and how high they are.
// All of it in plain vectors, which every driver knows how to read
struct Triangle { a: vec4u, b: vec4u, c: vec4u, all_: vec4u }
@group(1) @binding(0) var<storage, read> rock: array<Triangle>;

// How much of each corner a point has. `which`: the number of the triangle, and for each of its sides into how many pieces it
// goes, less one. Where that is fewer than the triangle has, points move to the next one that its neighbor has, too
fn shares(part: vec2f, which: u32) -> vec3f {
  let w = vec3f(1. - part.x - part.y, part);
  let many = vec3f(vec3u(which, which >> 4u, which >> 8u) & vec3u(15u)) + 1.;
  if w.z < 1e-4 {
    let k = round(w.y*many.x)/many.x;
    return vec3f(1. - k, k, 0.);
  }
  if w.x < 1e-4 {
    let k = round(w.z*many.y)/many.y;
    return vec3f(0., 1. - k, k);
  }
  if w.y < 1e-4 {
    let k = round(w.x*many.z)/many.z;
    return vec3f(k, 0., 1. - k);
  }
  return w;
}
// Where that is, and how much of the sky it sees. `far`: nobody sees chips smaller than so much of the way from there to the eye
struct Place { at: vec3f, open: f32 }
fn place(t: Triangle, w: vec3f, up: vec4f, eye: vec3f, far: f32, least: f32) -> Place {
  let soft = unpack4x8snorm(t.a.w)*w.x + unpack4x8snorm(t.b.w)*w.y + unpack4x8snorm(t.c.w)*w.z;
  let p = bitcast<vec3f>(t.a.xyz)*w.x + bitcast<vec3f>(t.b.xyz)*w.y + bitcast<vec3f>(t.c.xyz)*w.z;
  let deep = gone(p, normalize(up.xyz), up.w*10., t.all_.z, max(far*distance(p, eye), least));
  return Place(p - 1.75*soft.xyz*deep, soft.w);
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

@vertex fn vs(@location(0) part: vec2f, @location(1) which: u32) -> Out {
  let t = rock[which >> 12u];
  let w = shares(part, which);
  let up = unpack4x8snorm(t.all_.y);
  let to = place(t, w, up, f.eye.xyz, 0.7*f.eye.w, 0.);
  let face = unpack4x8snorm(t.all_.x);
  let way = to.at - f.eye.xyz;
  // close to the sand it matters how high that is right here
  let corners = vec4f((vec4u(t.all_.w) >> vec4u(0u, 8u, 16u, 24u)) & vec4u(255u));
  var high = dot(corners.xyz, w)*0.25;
  if corners.w == 0. { high = to.at.z - height(to.at.xy) - drift(to.at.xy).x; }
  var seen_at = f.clip*vec4f(way, 1.);
  seen_at = vec4f(seen_at.xy + f.face.zw*seen_at.w, seen_at.zw);
  return Out(seen_at, way, vec4f(normalize(face.xyz), face.w), vec4f(normalize(up.xyz), up.w*10.), t.all_.z,
    vec4f(sat(to.open), shade(to.at.xy, high), high, dusty(on_wind(to.at.xy), f.wind.w)));
}

// The same as the lamp sees it
@vertex fn vs_dark(@location(0) part: vec2f, @location(1) which: u32) -> @builtin(position) vec4f {
  let t = rock[which >> 12u];
  // what looks away from the lamp has something before it that does not
  if dot(unpack4x8snorm(t.all_.x).xyz, d.to.xyz) > 0.12 { return vec4f(0., 0., -1., 1.); }
  let p = place(t, shares(part, which), unpack4x8snorm(t.all_.y), vec3f(0.), 0., 0.05).at;
  let to = (p - d.middle.xyz)*d.middle.w;
  return vec4f(dot(to, d.right.xyz), dot(to, d.up.xyz), 0.5 + 0.5*dot(to, d.to.xyz), 1.);
}
struct Lamp { middle: vec4f, right: vec4f, up: vec4f, to: vec4f }
@group(0) @binding(0) var<uniform> d: Lamp;

// ───── what it looks like ─────

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let far = length(v.way);
  let d = v.way/far;
  let p = v.way + f.eye.xyz;
  let across = far*f.eye.w;
  // a face seen from the side shows less
  let px = across/sqrt(max(abs(dot(v.face.xyz, d)), 0.12));
  let up = v.up.xyz;
  let lamp = f.lamp.xyz;
  let n0 = v.face.xyz;
  let wall = 1. - abs(dot(n0, up)); // 1 on a face across the layers
  // chips of ever smaller size, as far as a pixel shows them
  var g = vec3f(0.);
  var hollow = 0.;
  var crack = 0.;
  var tone = 0.;
  var fresh = 0.;
  var s = LARGE*min(v.up.w, 5.);
  var much = DEEP;
  // the small ones do not follow straight lines
  let bent = p + 0.03*vec3f(sin(p.y*4.3 + 1.3*sin(p.z*3.1)), sin(p.z*3.7 + 1.4*sin(p.x*2.3)), sin(p.x*4.9 + 1.2*sin(p.y*3.9)));
  for (var k = 1u; k <= 6u; k++) {
    let shown = 1. - smoothstep(0.07, 0.32, px/s);
    if shown <= 0. || s < 0.004 { break; }
    let c = chip(laid(select(p, bent, k > 2u), up, s) + shift(v.own, k), k, px/s);
    g += shown*much*unlaid(c.slope, up, s)*s;
    hollow += shown*(c.deep - 0.45)*0.5;
    // where one ends and the next begins there is a step, and dirt in its corner
    let thin = 0.07 + 2.*px/s;
    let line = (1. - smoothstep(0., thin, c.edge))*0.07/thin*shown;
    crack = max(crack, line*sat(0.10 - 2.*c.step_ + 0.28*step(0.80, c.own)));
    tone += shown*(c.own - 0.5)*0.55;
    fresh = max(fresh, shown*step(0.975, c.own)*f32(k == 2u));
    s *= 0.36;
    much *= 1.12;
  }
  // thin layers, some of them softer: they stand back a little
  let bend = 0.10*sin(p.x*0.9 + 2.*sin(p.y*0.7)) + 0.05*sin(p.y*3.1 + p.x*2.3);
  let w = dot(p, up) + bend;
  let layer = thin_layers(w, px);
  g += up*layer.y*wall;
  hollow += layer.x*wall*0.5;

  let gritty = grit(p, up, n0, px);
  let grain = gritty.w;
  g -= gritty.xyz;

  var n = normalize(n0 + g - n0*dot(n0, g));

  // ───── its color ─────
  // desert varnish: a skin of iron and manganese, nearly black, on what has lain still for long. Where a piece broke off, and
  // where sand flies against it, which it does up to about a meter, the brown sandstone shows
  let rubbed = 1. - smoothstep(0.2, 1.3, v.light.z + 0.5*tone);
  // water that ran down has left streaks
  let along = dot(p, normalize(vec3f(n0.y, -n0.x, 0.) + vec3f(1e-5, 0., 0.)));
  let blur = log2(max(px*256., 0.001));
  let run = textureSampleLevel(noise_t, round_, vec2f(along/7.3, p.z/57.), blur - 2.9).r + 0.6*textureSampleLevel(noise_t, round_, vec2f(along/2.63, p.z/23. + 0.4), blur - 1.4).g - 0.8;
  let patch_ = textureSampleLevel(noise_t, round_, vec2f(dot(p, vec3f(0.8, 0.5, 0.3)), dot(p, vec3f(-0.4, 0.7, -0.6)))/19., blur - 4.2).rg - 0.5;
  let old = sat(v.face.w*1.1 + 0.25*tone + 0.9*patch_.x + 1.1*run*wall - 0.5*hollow - 0.75*fresh)*(1. - 0.55*rubbed);
  let band = layer.z;
  let raw = mix(vec3f(0.185, 0.105, 0.062), vec3f(0.27, 0.165, 0.098), sat(0.5 + band + 0.35*tone + 0.8*patch_.y));
  let skin = mix(vec3f(0.060, 0.043, 0.036), vec3f(0.094, 0.063, 0.048), sat(0.5 + tone + 0.5*band));
  var color = mix(raw, skin, smoothstep(0.15, 0.75, old));
  color *= 0.86 + 0.28*grain;
  color *= 1. - 0.45*crack;
  // sand lies wherever it finds hold
  let level = n.z + 0.35*(grain - 0.5);
  let lies = smoothstep(0.80, 0.97, level)*(1. - smoothstep(-0.10, 0.35, v.light.x - 0.75 - 0.6*hollow))*0.85;
  // in the corners of steps, which see little of the sky, so much that it fills what is rough
  let fills = smoothstep(0.62, 0.86, n0.z)*(1. - smoothstep(0.40, 0.66, v.light.x - 0.35*hollow - 0.30*patch_.x));
  let drift = 1. - smoothstep(0.02, 0.22, v.light.z - 0.22*(tone + hollow + 0.4) - 0.10*n.z);
  let sandy = max(max(lies, fills), drift);
  n = normalize(mix(n, normalize(n0 + vec3f(0., 0., 0.6)), 0.85*fills));
  color = mix(color, f.sand.rgb*(0.92 + 0.16*grain), sandy);

  // ───── the light ─────
  let open = v.light.x*(1. - 0.5*sat(hollow))*(1. - 0.6*crack);
  let from_ = p + n0*(0.06 + 0.10*min(v.up.w, 3.)*0.5);
  var sun = v.light.y;
  let facing = dot(n, lamp);
  // what looks away gets nothing of it anyway
  if sun > 0. && facing > -0.25 { sun *= beside_rock(from_, across); }
  let m = max(facing, 0.);
  let v_n = max(dot(n, -d), 0.03);
  var c = color/PI*l.sun.rgb*m*sun;
  // the skin shines a little
  let hv = normalize(lamp - 0.999*d);
  let a2 = 0.30;
  let nh = max(dot(n, hv), 0.);
  let q = nh*nh*(a2 - 1.) + 1.;
  let fres = 0.04 + 0.96*pow(1. - sat(dot(hv, lamp)), 5.);
  c += l.sun.rgb*sun*fres*a2/(PI*q*q)*0.25*sat(m*3.)*(1. - sandy)*(0.15 + 0.35*old);
  c += color/PI*l.glow.rgb*sat(facing*0.8 + 0.2)*sun;
  let dome = max(l.sky[0].rgb + 0.667*(l.sky[1].rgb*n.x + l.sky[2].rgb*n.y + l.sky[3].rgb*n.z), vec3f(0.));
  let sheet = f.sand.rgb/PI*(l.sun.rgb*max(lamp.z, 0.08)*0.8 + l.glow.rgb*0.3 + PI*(l.sky[0].rgb + 0.667*l.sky[3].rgb));
  // light comes back from the sand, and from the rock around, which gives little
  let low = 1./(1. + max(v.light.z, 0.)*0.08);
  let bounce = sheet*(0.5 - 0.5*n.z)*(0.40 + 0.60*open)*low + sheet*0.14*(1. - open);
  c += color*(dome*open + bounce);
  c += dome*open*0.04*pow(1. - v_n, 4.)*2.*(1. - sandy);

  let hazy = smoothstep(1., 3., far);
  let left = mix(vec3f(1.), left_after(v.way + f.eye.xyz, far, v.light.w), hazy);
  c = c*left + air_at(v.at.xy)*(1. - left);
  return vec4f(max(c, vec3f(0.)), 1./far);
}

// Thin layers in the rock: how far each stands back, how that changes with height, and how light it is
fn thin_layers(w: f32, px: f32) -> vec3f {
  var out = vec3f(0.);
  var size = 0.42;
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
