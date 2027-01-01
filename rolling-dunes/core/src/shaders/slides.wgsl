// Sand that slides down a slip face (`slides.rs`): over the sand that rests lies a layer that runs. How fast it runs depends
// on how thick it is and how steep the slope, and it comes to rest where it is too thin for that. On its way it takes sand
// along where that lies too steep, and leaves some where the slope is gentle. A slide begins where the wind has heaped up too
// much. All in small squares, side by side along the edge (x), and from a little before it down the slope (y).
struct Slides {
  size: vec4f, // how many squares each way; how long their sides are; seconds in a step
  lamp: vec4f, // which way the lamp stands, along and down; the tangent of its height; what is left of old slides after this step
  heaps: array<vec4f, HEAPS>, // where the wind lets sand fall: the middle; how wide; how much a second at most
}
@group(0) @binding(0) var<uniform> s: Slides;
@group(0) @binding(1) var smooth_: sampler;
@group(0) @binding(2) var round_: sampler;
@group(0) @binding(3) var noise_t: texture_2d<f32>;
@group(0) @binding(4) var base_t: texture_2d<f32>; // how the dune itself sinks along and down, and what of that are small waves
// How much higher the sand at rest is than the dune by itself; how thick what runs over it is; how fast that is; how new
@group(0) @binding(5) var sand_t: texture_2d<f32>;
// How fast it runs for each unit of slope; what begins to run in this step; how fast; how high all of the sand is
@group(1) @binding(0) var push_t: texture_2d<f32>;

const G = 8.3;       // what pulls it down, less what the slope holds
const RUNS = 0.565;  // on a gentler slope a layer of any thickness comes to rest
const FREE = 0.86;   // on a steeper one even the thinnest runs
const THICK = 0.013; // how thick a layer must be to run in between
const BREAKS = 0.675; // steeper than that no sand at rest stays there
const EVEN = 0.628;  // on this slope what runs neither takes sand along nor leaves any
const LOOSE = 0.02;  // deeper sand is packed more closely, and holds better
const DEEPEST = 0.07;

fn sat(x: f32) -> f32 { return clamp(x, 0., 1.); }
fn sand(at: vec2i) -> vec4f { return textureLoad(sand_t, clamp(at, vec2i(0), vec2i(s.size.xy) - 1), 0); }
fn high(at: vec2i) -> f32 { let c = sand(at); return c.x + c.y; }
fn base(at: vec2f) -> vec4f { return textureSampleLevel(base_t, smooth_, at/s.size.xy, 0.); }
fn noise(at: vec2f) -> vec4f { return textureSampleLevel(noise_t, round_, at, 0.); }
// Grains do not hold equally well everywhere. `q`: in meters
fn rough(q: vec2f) -> f32 {
  let a = noise(q/vec2f(6.7, 21.)).r + noise(q/vec2f(10.3, 34.) + 0.4).g - 1.;
  return 0.07*a + 0.055*(noise(q/vec2f(1.43, 3.3) + 0.7).r - 0.5);
}

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1., 0., 1.);
}

@fragment fn fs_push(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let i = vec2i(at.xy);
  let cell = s.size.z;
  let dt = s.size.w;
  let c = sand(i);
  let left = sand(i + vec2i(-1, 0));
  let right = sand(i + vec2i(1, 0));
  let above = sand(i + vec2i(0, -1));
  let below = sand(i + vec2i(0, 1));
  let sinks = base(at.xy).xy;
  // how steep the sand is on top, over three squares
  let a = high(i + vec2i(-1, -1));
  let b = high(i + vec2i(1, -1));
  let e = high(i + vec2i(-1, 1));
  let g = high(i + vec2i(1, 1));
  let l = left.x + left.y;
  let r = right.x + right.y;
  let u = above.x + above.y;
  let d = below.x + below.y;
  let slope = sinks + vec2f(a + 2.*l + e - b - 2.*r - g, a + 2.*u + b - e - 2.*d - g)/(8.*cell);
  let steep = max(length(slope), 0.05);
  // and how steep what rests is toward the lower ones of its neighbors: a break in it eats its way up
  let down = vec2f(max(max(sinks.x + (c.x - right.x)/cell, (c.x - left.x)/cell - sinks.x), 0.),
    max(max(sinks.y + (c.x - below.x)/cell, (c.x - above.x)/cell - sinks.y), 0.));
  let under = length(down);

  let uneven = rough(at.xy*cell);
  let runs = RUNS*(1. + uneven);
  let stops = -THICK*log(clamp((steep - runs)/(FREE - runs), 0.002, 0.98));
  var fast = sqrt(G*c.y)*clamp(0.65*c.y/stops - 0.45, 0., 3.);
  // no faster than such steps can follow
  fast = min(fast, min(1., 0.2*steep*cell*cell/(max(c.y, 1e-4)*dt)));

  let holds = 2.5*max(-c.x - LOOSE, 0.);
  let loose = sat((c.x + DEEPEST)/0.05);
  let breaks = loose*clamp((under - BREAKS*(1. + 0.5*uneven) - holds)*0.5, 0., 0.12)*dt;
  let takes = c.y*clamp((under - EVEN*(1. + 0.4*uneven) - holds)*6., -1.5, 1.5*loose)*dt*sat(fast*10.);
  let rests = select(0., min(c.y, (c.y + 0.002)*dt/0.3), c.y < 0.98*stops);
  return vec4f(fast/steep, max(breaks + takes - rests, -c.y), fast, c.x + c.y);
}

// What runs from one square to the next, whose numbers follow. `sinks`: of the dune between them
fn across(c: vec4f, k: vec2f, next: vec4f, k_next: vec2f, sinks: f32) -> f32 {
  let slope = sinks + (c.x + c.y - next.x - next.y)/s.size.z;
  return slope*select(k_next.x*max(next.y + k_next.y, 0.), k.x*max(c.y + k.y, 0.), slope > 0.);
}
@fragment fn fs_flow(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let i = vec2i(at.xy);
  let last = vec2i(s.size.xy) - 1;
  let cell = s.size.z;
  let dt = s.size.w;
  let c = sand(i);
  let k = textureLoad(push_t, i, 0);
  var gain = 0.;
  let l = clamp(i + vec2i(-1, 0), vec2i(0), last);
  let r = clamp(i + vec2i(1, 0), vec2i(0), last);
  let u = clamp(i + vec2i(0, -1), vec2i(0), last);
  let d = clamp(i + vec2i(0, 1), vec2i(0), last);
  gain += across(sand(l), textureLoad(push_t, l, 0).xy, c, k.xy, base(at.xy - vec2f(0.5, 0.)).x);
  gain -= across(c, k.xy, sand(r), textureLoad(push_t, r, 0).xy, base(at.xy + vec2f(0.5, 0.)).x);
  gain += across(sand(u), textureLoad(push_t, u, 0).xy, c, k.xy, base(at.xy - vec2f(0., 0.5)).y);
  gain -= across(c, k.xy, sand(d), textureLoad(push_t, d, 0).xy, base(at.xy + vec2f(0., 0.5)).y);
  let runs = max(c.y + k.y + gain*dt/cell, 0.);
  var rests = (c.x - k.y)*s.lamp.w;
  let q = at.xy*cell;
  for (var j = 0; j < 8; j++) {
    let heap = s.heaps[j];
    if heap.w > 0. {
      let to = (q - heap.xy)/vec2f(heap.z, heap.z*0.5);
      rests += heap.w*dt*exp(-dot(to, to))*(1. + 5.*rough(q));
    }
  }
  let moves = sat(runs*300.)*sat(k.z*20.);
  return vec4f(rests, runs, mix(c.z, k.z*sat(runs*300.), 0.2), max(c.w*s.lamp.w, moves));
}

// What the ground needs to know: which way the sand leans on top, along and down; how new it is, 0 to 1, and how fast it runs on
// top of that; how much of the lamp comes past the sand around
@fragment fn fs_look(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let by = 1./s.size.xy;
  let m = at.xy*by;
  let near_ = vec4f(textureSampleLevel(push_t, smooth_, m + vec2f(-0.75, 0.)*by, 0.).a,
    textureSampleLevel(push_t, smooth_, m + vec2f(0.75, 0.)*by, 0.).a,
    textureSampleLevel(push_t, smooth_, m + vec2f(0., -0.75)*by, 0.).a,
    textureSampleLevel(push_t, smooth_, m + vec2f(0., 0.75)*by, 0.).a);
  let base_ = base(at.xy);
  let slope = vec2f(near_.y - near_.x, near_.w - near_.z)/(1.5*s.size.z) - base_.zw;
  let here = textureLoad(push_t, vec2i(at.xy), 0);
  // how much higher the light passes over the dune with every meter
  let climb = s.lamp.z + dot(base_.xy, s.lamp.xy);
  var sun = 1.;
  for (var i = 1; i <= 8; i++) {
    let far = s.size.z*(0.75*f32(i) + 0.17*f32(i*i));
    let there = textureSampleLevel(push_t, smooth_, m + s.lamp.xy*far/s.size.z*by, 0.).a;
    let over = there - here.a - far*climb;
    sun = min(sun, 1. - smoothstep(-0.25, 1., over/(0.004 + 0.03*far)));
  }
  let c = sand(vec2i(at.xy));
  return vec4f(slope, c.w + c.z, sun);
}
