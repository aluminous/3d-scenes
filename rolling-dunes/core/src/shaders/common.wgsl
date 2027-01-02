// What all passes know. Lengths are meters from the viewpoint of the place; z is up.
struct Frame {
  clip: mat4x4f,    // for what is seen from the eye: where it is, less `eye`
  right: vec4f, up: vec4f, // from the middle of the picture to its edges
  ahead: vec4f,     // the way we look; how high above the ground the eye is
  eye: vec4f,       // where we are; how much of the view one pixel takes, in radians
  sun: vec4f,       // where it stands; how much of its disc to show
  moon: vec4f,      // the same
  lamp: vec4f,      // the one of them that casts the shadows; the tangent of its height
  wind: vec4f,      // which way it blows; how hard, 0 to 1; seconds
  levels: array<vec4f, LEVELS>, // corner; 1 / side; side of a cell. No side: not there
  windows: array<vec4f, LEVELS>, // what is shown of each: from where to where. Toward its edges the wider one takes over
  dims: vec4f,      // how much of each color a meter of air takes at the ground; the height of the dust
  ripples: vec4f,   // their length; how high they are, against what is usual; how far they have come; largest cell of the ground, against how far away it is
  look: vec4f,      // brightness; color, against what is true; share of the photo look; how strong the stars are
  white: vec4f,     // white balance; the height of the floor of the land
  size: vec4f,      // of the picture, in pixels; how thick the lifted sand is; how sharp: distance in focus, 0 for all
  sand: vec4f,      // its color; how blurred what is out of focus gets
  touch: vec4f,     // how many of the marks count; how far they reach; how much sand blows off the crests; 1 at dusk and dawn
  // of the marks; which levels of the shade have rows where the land has columns, one bit each, and 256 more if the picture is
  // made of small ones (`upscale.wgsl`); seconds for the grains that hop
  middle: vec4f,
  slide: vec4f,     // the stretch of slip face where sand slides (`slides.wgsl`): its corner; which way it goes down
  slid: vec4f,      // 1 / how wide and long that is, or 0 if there is none; seconds
  face: vec4f,      // which way the north of the moon is on the sky, right and up; how far the land is shifted for that, where the picture goes from -1 to 1
  shown: vec4f,     // how much of the light to show: less while one place fades and the next one comes; how wide those edges are, against the side of the level; 1 / how many pixels the land has
  exact: vec4f,     // how much higher the eye is than `eye.z` tells: for somebody who lies on the sand that is a lot; how high the ground is in the hollows, and how far up from there dust hangs that strong wind lifts; how much contrast to add, 0 for none
  relief: vec4f,    // how much more than in life the shape of the land shows, 0 for none
  // Where a finger went through the sand: where; seconds since; how wide
  marks: array<vec4f, MARKS>,
}
struct Light {
  sun: vec4f,       // on a sheet that faces it. In w: how bright what we see is
  glow: vec4f,      // the bright air round it
  sky: array<vec4f, 4>, // from all over, and how that leans toward x, y and z
  air: vec4f,       // the air near the horizon, all round
}
@group(0) @binding(0) var<uniform> f: Frame;
@group(0) @binding(1) var<uniform> l: Light;
@group(0) @binding(2) var smooth_: sampler;
@group(0) @binding(3) var round_: sampler;
@group(0) @binding(4) var sky_t: texture_2d_array<f32>;
@group(0) @binding(5) var into_t: texture_2d<f32>;
@group(0) @binding(6) var slope_t: texture_2d_array<f32>;
@group(0) @binding(7) var skin_t: texture_2d_array<f32>;
@group(0) @binding(8) var shade_t: texture_2d_array<f32>;
@group(0) @binding(9) var still_t: texture_2d_array<f32>;
@group(0) @binding(10) var ripple_t: texture_2d<f32>;
@group(0) @binding(11) var noise_t: texture_2d<f32>;
@group(0) @binding(12) var height_t: texture_2d_array<f32>;
@group(0) @binding(13) var tile_t: texture_2d<f32>; // `tile.wgsl`
@group(0) @binding(14) var moon_t: texture_2d<f32>; // `moon.rs`
@group(0) @binding(15) var slide_t: texture_2d<f32>; // `slides.wgsl`
@group(0) @binding(16) var finest_: sampler; // for `textureGather`

const PI = 3.14159265;
fn sat(x: f32) -> f32 { return clamp(x, 0., 1.); }
fn bright(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }

// smooth noise in r and g, single specks in b, and soft ones in a. The picture goes round
fn noise(at: vec2f) -> vec4f { return textureSampleLevel(noise_t, round_, at, 0.); }

// How hard the wind blows somewhere over flat ground at this moment, against what it does on the whole: 1. Lulls and strong
// spells of some kilometers and minutes, gusts of some hundred meters, and smaller ones that ride on those. Each kind goes its
// own pace, so none keeps its shape. They are as strong as Stout and Zobeck (1997) measured them in a storm: 17 % off the mean
// over an hour, 14 % within five minutes. `q`: along the wind, and across; `wide`: how much a pixel takes there, in meters.
// In y: how much dust hangs low over the ground there, against the mean, as long as nobody is closer than some meters
fn gust(q: vec2f, t: f32, wide: f32) -> vec2f {
  let blur = log2(max(wide, 0.01)*256.);
  let spell = textureSampleLevel(noise_t, round_, vec2f((q.x - 10.*t)/16384., q.y/6144.), blur - 14.).r;
  // strong air runs into the weak air before it: so a gust comes all at once and dies away slowly
  let x = q.x - 9.*t;
  let large = textureSampleLevel(noise_t, round_, vec2f(x/2048., q.y/820. + 0.3), max(blur - 11., 4.)).g - 0.5;
  let runs = 650.*large;
  var sum = 1. + 1.2*(spell - 0.5) + 0.75*(textureSampleLevel(noise_t, round_, vec2f((x - runs)/2048., q.y/820. + 0.3), blur - 11.).g - 0.5);
  if wide < 128. {
    sum += 0.75*(textureSampleLevel(noise_t, round_, vec2f((q.x - runs - 8.*t)/512., q.y/192. + 0.6), blur - 9.).r - 0.5);
    sum += 0.70*(textureSampleLevel(noise_t, round_, vec2f((q.x - runs - 11.*t)/128., q.y/64. + 0.1), blur - 7.).g - 0.5);
  }
  return vec2f(sum, stirred(spell - 0.5, large));
}
// What only strong wind lifts goes on with it. A little more wind lifts a lot more
fn stirred(spell: f32, large: f32) -> f32 {
  let g = 1. + 1.4*spell + 1.4*large;
  return min(0.8*g*g*g*g*g, 4.);
}
fn dusty(q: vec2f, t: f32) -> f32 { // the same by itself
  return stirred(textureSampleLevel(noise_t, round_, vec2f((q.x - 10.*t)/16384., q.y/6144.), 0.).r - 0.5,
    textureSampleLevel(noise_t, round_, vec2f((q.x - 9.*t)/2048., q.y/820. + 0.3), 4.).g - 0.5);
}
// How much sand a wind lifts that is so fast against that on the whole. Below some speed none at all, and above that soon much
// more. With the wind set to half, it is a little too weak for that on flat ground, but not on the crests
fn lifts(fast: f32) -> f32 {
  let u = 0.9*f.wind.z*fast;
  return clamp(1.25*u*max(u*u - 0.22, 0.), 0., 3.);
}
fn on_wind(p: vec2f) -> vec2f { return vec2f(dot(p, f.wind.xy), dot(p, vec2f(-f.wind.y, f.wind.x))); }

// ───── the sky ─────

// Where in the picture of the sky a direction is: more room near the horizon
fn sky_at(d: vec3f) -> vec2f {
  let high = asin(clamp(d.z, -1., 1.));
  return vec2f(atan2(d.y, d.x + 1e-7)/(2.*PI), clamp(sqrt(sat((high + 0.105)/(PI/2. + 0.105))), 0.006, 0.994));
}
fn into(c: f32) -> vec3f { // how much light dust sends this far off its way
  return textureSampleLevel(into_t, smooth_, vec2f(sqrt(acos(clamp(c, -1., 1.))/PI), 0.5), 0.).rgb;
}
// The sky in one direction, without the sun itself
fn sky(d_: vec3f) -> vec3f {
  // the brown rim right at the horizon would show where our land ends
  let d = normalize(vec3f(d_.xy, sqrt(max(d_.z, 0.)*max(d_.z, 0.) + 0.0016)));
  let at = sky_at(d);
  var c = textureSampleLevel(sky_t, round_, at, 0, 0.).rgb;
  c += textureSampleLevel(sky_t, round_, at, 1, 0.).rgb*into(dot(d, f.sun.xyz));
  // the glow right round the sun is far more than film can hold: less of it, or the sun drowns in it
  let b = bright(c)/max(l.sun.w, 1e-9);
  c *= (1. + b*0.045)/(1. + b*0.16);
  // and round the moon no eye sees it as a long exposure does, which makes a second sun of it
  let m = textureSampleLevel(sky_t, round_, at, 2, 0.).rgb*into(dot(d, f.moon.xyz));
  let much = bright(m)*f.look.x/max(l.sun.w, 1e-9)/0.034;
  return c + m*select(1., log(1. + much)/much, much > 0.001);
}

// ───── the air between us and a thing ─────

// How much air there is along a line, against the same length at the ground. Dust thins out with height
fn air_along(from_z: f32, to_z: f32, far: f32, thick: f32) -> f32 {
  let a = (from_z - f.white.w)/thick;
  let b = (to_z - f.white.w)/thick;
  let d = b - a;
  if abs(d) < 0.001 { return far*exp(-a); }
  return far*(exp(-a) - exp(-b))/d;
}
// `more`: how much of the dust that the wind lifts right here hangs over that place, against the mean (`gust`)
fn left_after(p: vec3f, far: f32, more: f32) -> vec3f {
  // dust from all over the desert, and that
  let wide = air_along(f.eye.z, p.z, far, f.dims.w);
  let low = air_along(f.eye.z - f.exact.y, max(p.z - f.exact.y, -10.), far, f.exact.z)*f.size.z*more;
  return exp(-f.dims.rgb*wide - low);
}
fn air_color(d: vec3f) -> vec3f {
  let c = sky(normalize(vec3f(d.xy, max(d.z, 0.015))));
  // close to the sun the short way through the air does not shine as the whole sky does
  let b = bright(c)/max(l.sun.w, 1e-9);
  return c*(1. + 0.02*b)/(1. + 0.20*b);
}

// The same for what lies under this pixel of the land. `haze.wgsl` works it out for all of the picture
fn air_at(pixel: vec2f) -> vec3f {
  let uv = pixel*f.shown.zw;
  return textureSampleLevel(sky_t, smooth_, (select(uv, uv.yx, f.size.y > f.size.x)*(SKY_SIZE - 1.) + 0.5)/SKY_SIZE, 3, 0.).rgb;
}

// What the sky alone sends back from flat open ground, over its color
fn flat_sky() -> vec3f { return max(l.sky[0].rgb + 0.667*l.sky[3].rgb, vec3f(1e-9)); }
// How much more, or less, of the light from all over to show on ground that gets `all_` of it, so that one sees its shape.
// Under a low sun in dust all slopes get nearly the same, and the sky is so much brighter that the picture leaves them no
// room. Eyes settle on the land by itself, and so do painters. Here what a slope gets against flat ground counts several
// times. `middle`: what gets so much against flat ground stays as it is
fn relief(all_: vec3f, middle: f32, much: f32) -> vec3f {
  return pow(max(all_/flat_sky(), vec3f(0.30))/middle, vec3f(2.*f.relief.x*much));
}
// That for sand. While the sun shines on it nothing gets brighter, or its shadows would fade
fn sand_middle() -> f32 {
  let sky = bright(flat_sky());
  return mix(1., 0.86, smoothstep(0.4, 0.9, sky/(sky + bright(l.sun.rgb)*max(f.lamp.z, 0.)/PI)));
}
fn sand_relief(all_: vec3f) -> vec3f { return relief(all_, sand_middle(), 1.); }

// The same for sand in the light of the sun or the moon, `facing` being how much it is turned to it. From high above that makes
// all slopes alike, too, but the lower it stands the more of their shape shows by itself. By day flat ground is nearly as
// bright as a picture can be, which leaves no room above it. By night it takes less, as a little light is much in the dark
fn sand_lamp_relief(facing: f32) -> f32 {
  let high = max(f.lamp.z, 0.05);
  let night = f.look.w;
  return pow(clamp(facing/high, 0.25, 2.)/mix(1.12, 1.03, night), f.relief.x*mix(2.5, 1.3, night)*smoothstep(0.20, 0.65, high));
}

// The light of flying sand along `d`, if so much of the lamp comes to it. Grains send light onward, and dust among them
// even more so
fn flying(d: vec3f, sun: f32) -> vec3f {
  let g = 0.72;
  let ahead = (1. - g*g)/pow(1. + g*g - 2.*g*dot(d, f.lamp.xyz), 1.5)/(4.*PI);
  let flat_ = sand_lamp_relief(f.lamp.z); // as the ground below
  let bounce = f.sand.rgb/PI*l.sun.rgb*max(f.lamp.z, 0.08)*0.4*flat_;
  let light = l.sun.rgb*sun*(0.20 + 0.85*ahead)*flat_ + l.glow.rgb*0.12 + (l.sky[0].rgb + 0.35*l.sky[3].rgb)*0.9*sand_relief(flat_sky()) + bounce;
  return f.sand.rgb*vec3f(1.6, 2.1, 2.7)*light;
}

// ───── the land ─────

struct Spot {
  slope: vec2f,
  open: f32,   // how much of the sky is to be seen
  shade: vec2f, // how far above us all of the light passes; how far off is what keeps it away
  still: vec2f, // how far above us the wind passes, and less than 0 where it comes to the ground; how fast it is (`speeds.rs`)
  cell: f32,
  skin: vec3f, // how red the sand is (`coat`), how thick it lies: 1 hides what is below; and that is 0 stone or 1 clay
}
// Whether a pixel, which reaches this far both ways, takes less than a point of a picture, `point` meters wide. Then there is
// nothing to be averaged, and the graphics card should not try to: that takes it several times as long
fn magnified(dx: vec2f, dy: vec2f, point: f32) -> bool { return max(dot(dx, dx), dot(dy, dy)) < point*point; }
fn add(s: ptr<function, Spot>, p: vec2f, dx: vec2f, dy: vec2f, k: i32, w: f32) {
  let level = f.levels[k];
  let at = (p - level.xy)*level.z;
  if magnified(dx, dy, level.w) {
    (*s).slope += w*textureSampleLevel(slope_t, round_, at + 0.5/1024., k, 0.).xy;
  } else {
    (*s).slope += w*textureSampleGrad(slope_t, round_, at + 0.5/1024., k, dx*level.z, dy*level.z).xy;
  }
  let skin = textureSampleLevel(skin_t, round_, at + 0.25/1024., k, 0.);
  (*s).open += w*skin.x;
  (*s).skin += w*skin.yzw;
  let turned = ((u32(f.middle.z) >> u32(k)) & 1u) == 1u;
  (*s).shade += w*textureSampleLevel(shade_t, round_, select(at, at.yx, turned) + 0.5/1024., k, 0.).xy;
  (*s).still += w*textureSampleLevel(still_t, round_, at + 0.5/512., k, 0.).xy;
  (*s).cell += w*level.w;
}
fn within(p: vec2f, k: i32) -> f32 { // 1 inside the window of a square of the land, 0 at its edge
  let w = f.windows[k];
  let edge = min(min(p.x - w.x, p.y - w.y), min(w.z - p.x, w.w - p.y))*f.levels[k].z;
  return select(0., smoothstep(0., f.shown.y, edge), f.levels[k].z > 0.);
}
fn spot(p: vec2f, dx: vec2f, dy: vec2f) -> Spot {
  var s = Spot(vec2f(0.), 0., vec2f(0.), vec2f(0.), 0., vec3f(0.));
  var left = 1.;
  for (var k = 3; k >= 1; k--) {
    let w = within(p, k)*left;
    if w > 0.001 {
      add(&s, p, dx, dy, k, w);
      left -= w;
    }
  }
  if left > 0.001 { add(&s, p, dx, dy, 0, left); }
  return s;
}

// The height of the ground, just as `land.rs` works it out: a smooth surface that passes near the points of the grid.
// `less`: what to take off. Close to what is there, what is left keeps all of its digits.
fn height_on(p: vec2f, k: i32, less: f32) -> f32 {
  let at = (p - f.levels[k].xy)/f.levels[k].w;
  let i = floor(at + 0.5);
  let t = at - i;
  let w = array<vec2f, 3>(0.5*(0.5 - t)*(0.5 - t), 0.75 - t*t, 0.5*(0.5 + t)*(0.5 + t));
  let first = vec2i(i) - 1;
  var sum = 0.;
  for (var y = 0; y < 3; y++) {
    for (var x = 0; x < 3; x++) {
      sum += w[x].x*w[y].y*(textureLoad(height_t, (first + vec2i(x, y)) & vec2i(1023), k, 0).r - less);
    }
  }
  return sum;
}
fn height(p: vec2f) -> f32 { return height_over(p, 0.); }
// The same against the eye
fn height_seen(p: vec2f) -> f32 { return height_over(p, f.eye.z) - f.exact.x; }
fn height_over(p: vec2f, less: f32) -> f32 {
  var sum = 0.;
  var left = 1.;
  for (var k = 3; k >= 1; k--) {
    let w = within(p, k)*left;
    if w > 0. {
      sum += w*height_on(p, k, less);
      left -= w;
    }
  }
  if left > 0. { sum += left*height_on(p, 0, less); }
  return sum;
}

// How much of the lamp is to be seen from `high` above the ground. The shade is that of its lowest edge (`shadows.rs`): that
// far up all of it can be seen, and the farther away what hides it, the longer it takes until none can
fn lit(shade: vec2f, high: f32, cell: f32) -> f32 {
  return 1. - smoothstep(0., 1.5*DISC*shade.y + 0.36*cell*max(f.lamp.w, 0.12), shade.x - high);
}

// Ripples: slope along the wind and across it, height from -1 to 1, and what of the first is lost to the size of a pixel.
// They repeat after some meters, so two parts of the picture take turns.
struct Rippled { at: vec2f, first: f32, second: f32 } // where in the picture; which part of it, and how much of the next one
fn ripple_tile() -> f32 { return f.ripples.x*512./10.9; }
// How they are bent there, and which part of the picture has its turn. That changes only over many meters
fn bent_there(p: vec2f) -> vec3f {
  // smooth curves: a picture of noise has kinks, and in ripples one sees them
  let u = p*0.0144/f.ripples.x;
  let bend = vec2f(sin(u.y*1.1 + 1.7*sin(u.x*0.7)), sin(u.x*0.9 + 1.3*sin(u.y*0.8 + 2.)))
    + 0.35*vec2f(sin(u.y*3.1 + 1.9*sin(u.x*1.3)), sin(u.x*2.7 + 1.1*sin(u.y*2.2)));
  let k = 9. + 2.2*sin(u.x*0.45 + 1.4*sin(u.y*0.31)) + 2.2*sin(u.y*0.38 + 1.2*sin(u.x*0.27 + 1.));
  return vec3f(bend*5.*f.ripples.x, k);
}
fn rippled(p: vec2f, bent: vec3f) -> Rippled {
  let tile = ripple_tile();
  let turn = mat2x2f(f.wind.x, -f.wind.y, f.wind.y, f.wind.x)*(1./tile);
  let k = bent.z;
  return Rippled(turn*(p + bent.xy) - vec2f(f.ripples.z/tile, 0.), floor(k), smoothstep(0.42, 0.58, fract(k)));
}
const PART = vec2f(0.37, 0.61);
fn ripples(w: Rippled, dx: vec2f, dy: vec2f) -> vec4f {
  let turn = mat2x2f(f.wind.x, -f.wind.y, f.wind.y, f.wind.x)*(1./ripple_tile());
  let gx = turn*dx;
  let gy = turn*dy;
  var r = vec4f(0.);
  if magnified(gx, gy, 1./512.) {
    if w.second < 1. { r += (1. - w.second)*textureSampleLevel(ripple_t, round_, w.at + PART*w.first, 0.); }
    if w.second > 0. { r += w.second*textureSampleLevel(ripple_t, round_, w.at + PART*(w.first + 1.), 0.); }
  } else {
    if w.second < 1. { r += (1. - w.second)*textureSampleGrad(ripple_t, round_, w.at + PART*w.first, gx, gy); }
    if w.second > 0. { r += w.second*textureSampleGrad(ripple_t, round_, w.at + PART*(w.first + 1.), gx, gy); }
  }
  return vec4f(r.xy, r.w, max(r.z - r.x*r.x, 0.));
}
// How much of them can be told apart, where a pixel reaches this far both ways: 1 all, 0 nothing. Those hardly wider than two
// pixels would make rings with the rows of pixels, like one fence behind another
fn ripples_clear(dx: vec2f, dy: vec2f) -> f32 {
  return 1. - smoothstep(0.36, 0.56, max(abs(dot(dx, f.wind.xy)), abs(dot(dy, f.wind.xy)))/f.ripples.x);
}
// How high they stand here: not on slip faces, not where the air is still
fn ripples_vary(p: vec2f) -> f32 { return 0.55 + 0.9*noise(p/23. + 0.7).g; }
// Nor where there is hardly any sand
fn ripple_size(s: Spot, much: f32) -> f32 {
  let steep = length(s.slope);
  return f.ripples.y*much*(1. - smoothstep(0.42, 0.56, steep))*(1. - 0.8*smoothstep(0.02, 0.6, s.still.x))*smoothstep(0.01, 0.12, s.skin.y);
}

// What the coat of iron does to the color of sand, against that of all of it. It takes green and blue light, and little red.
// `red`: the root of how thick it is, as light goes into a coat and out again (Kubelka and Munk). How much: from pictures of
// the Liwa from above, where the reddest sand has 1.4 times the red against green of the palest, and half as much light
const COAT = 0.58*vec3f(0.25, 1.25, 1.35);
fn coat(red: f32) -> vec3f { return exp(COAT*(0.55 - red)); }

// ───── the picture ─────

// How wide a point gets that lies out of focus, in pixels. `near_`: 1 / how far away it is
fn blurred(near_: f32) -> f32 { return min(f.sand.w*abs(near_*f.size.w - 1.), 0.022*f.size.y); }

fn film(x_: vec3f) -> vec3f { // a soft toe and a long shoulder
  let much = max(x_.r, max(x_.g, x_.b));
  // the glow round the sun keeps its color for longer than the curve would let it
  let more = max(much, 1.1);
  let x = x_*(1.1 + 0.55*log(1. + (more - 1.1)/0.55))/more;
  let one = clamp(x*(2.51*x + 0.03)/(x*(2.43*x + 0.59) + 0.14), vec3f(0.), vec3f(1.));
  // each color by itself turns bright orange into yellow, all together keep it orange
  let m = max(max(x.r, x.g), max(x.b, 1e-6));
  let all_ = x/m*clamp(m*(2.51*m + 0.03)/(m*(2.43*m + 0.59) + 0.14), 0., 1.);
  // and what is far too bright becomes white
  return mix(mix(one, all_, 0.6), vec3f(1.), 0.95*smoothstep(1.2, 4., log(much + 1e-6)));
}
// What becomes of light on its way to the picture. `uv`: where, from 0 to 1; `at`: in pixels
fn develop(light: vec3f, uv: vec2f, at: vec2f) -> vec3f {
  // brightness as the eye or the camera settles on it
  var c = light*f.white.rgb*f.look.x/l.sun.w;
  // after sunset the photos are pinker than the light was
  c *= mix(vec3f(1.), vec3f(1.22, 0.90, 1.02), f.touch.w*f.look.z);
  let grey = bright(c);
  let photo = f.look.z;
  c = max(mix(vec3f(grey), c, f.look.y), vec3f(0.));
  // by night eyes see little color, and most of that is blue
  let night = f.look.w;
  let dim = bright(c);
  c = mix(c, vec3f(0.50, 0.84, 1.36)*dim, 0.88*night*(1. - smoothstep(0.3, 1.5, dim)));
  // the edges of a lens get less light
  let e = (uv - 0.5)*vec2f(min(f.size.x/f.size.y, 1.), min(f.size.y/f.size.x, 1.));
  c *= 1. - photo*0.55*dot(e, e);
  // more contrast, or less: what is as bright as the middle of the picture stays as it is, and the sun stays the sun
  if f.exact.w != 0. { c *= pow(clamp(bright(c), 1e-4, 1.)/mix(0.18, 0.035, night), f.exact.w); }
  // on a screen that can be brighter than white the curve sees less than all of what is bright
  let by = above(c);
  c /= by;
  // the photo look: shadows a little violet, bright parts like peach
  let deep = pow(c/0.2 + 1e-5, vec3f(1.22))*0.2;
  let graded = film(deep*vec3f(1.05, 0.975, 1.0)*1.15);
  let plain = film(c);
  c = mix(plain, graded, photo);
  let y = bright(c);
  c += photo*(1. - night)*(mix(vec3f(0.010, -0.002, 0.016), vec3f(0.012, 0.002, -0.004), smoothstep(0.05, 0.6, y)))*smoothstep(0., 0.1, y);
  c = brighter(pow(max(c, vec3f(0.)), vec3f(1./2.2)), by)*f.shown.x;
  // noise against bands, and a trace of grain
  let t = u32(f.wind.w*30.) & 1023u;
  let r = hash(vec2i(at), t) + hash(vec2i(at), t + 5000u) - 1.;
  return c + r*(1. + photo*0.8)/255.;
}
