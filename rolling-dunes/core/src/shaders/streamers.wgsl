// Sand that the wind drives over the ground, seen from above (`streamers.rs`): how much of it is in the air over each point
// of a piece that goes round at its edges, and moves along with the wind near the ground.
struct Now { dt: f32, time: f32, none: vec2f }
@group(0) @binding(0) var<uniform> n: Now;
@group(0) @binding(1) var round_: sampler;
@group(0) @binding(2) var noise_t: texture_2d<f32>;
@group(0) @binding(3) var sand_t: texture_2d<f32>;
const SIDE = vec2f(32., 16.); // in meters, along the wind and across, as in `running.wgsl`

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i & 1u)*4. - 1., f32(i >> 1u)*4. - 1., 0., 1.);
}
// The air runs round these hills, the faster the steeper they are. They are drawn out along the wind, and there are two kinds
// that drift through each other, so that no eddy lasts. All speeds here fit the time after which the clock of the wind
// begins again
fn hills(q: vec2f) -> f32 {
  let at = vec2f(q.x, 2.*q.y);
  let x = n.time/SIDE.x;
  return textureSampleLevel(noise_t, round_, at - vec2f(x, 0.), 2.5).r
    + textureSampleLevel(noise_t, round_, at + vec2f(0.875*x + 0.37, 0.61), 2.5).g;
}
@fragment fn fs_run(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let q = at.xy/vec2f(textureDimensions(sand_t));
  let e = vec2f(1./64., 1./128.);
  let along = hills(q + vec2f(0., e.y)) - hills(q - vec2f(0., e.y));
  let across = hills(q - vec2f(e.x, 0.)) - hills(q + vec2f(e.x, 0.));
  let speed = vec2f(24.*along, 7.*across);
  let before = textureSampleLevel(sand_t, round_, q - speed*n.dt/SIDE, 0.).r;
  // Where fast air comes down to the ground it lifts sand, in long narrow stripes. Such places run ahead of the sand, and it
  // stays up for two seconds or so: that draws it out into threads. The stripes lean a little to both sides, or those of
  // one kind would begin side by side
  let x = 1.5*n.time/SIDE.x;
  let fast = textureSampleLevel(noise_t, round_, vec2f(q.x + 2.*q.y - 2.*x + 0.11, 9.*q.y), 1.).r
    + textureSampleLevel(noise_t, round_, vec2f(q.x - 2.*q.y + x + 0.53, 7.*q.y + 0.29), 1.).g - 1.;
  let lifted = clamp((fast - 0.08)/0.3, 0., 1.5);
  return vec4f(mix(lifted, before, exp(-n.dt/1.8)), 0., 0., 1.);
}
@fragment fn fs_half(@builtin(position) at: vec4f) -> @location(0) vec4f {
  // right between four points
  return textureSampleLevel(sand_t, round_, at.xy*2./vec2f(textureDimensions(sand_t)), 0.);
}
