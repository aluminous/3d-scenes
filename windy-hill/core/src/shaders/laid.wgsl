// What the first pass over the rocks has noted at every pixel (`lay.wgsl`), and how far away that is
@group(3) @binding(0) var t_laid: texture_2d<u32>;
@group(3) @binding(1) var t_far: texture_depth_2d;

// the normal of the rock there
fn facing(note: u32) -> vec3f {
  let e = vec2f(vec2u(note, note >> 12u) & vec2u(4095u))/4095.0*2.0 - 1.0;
  let up = 1.0 - abs(e.x) - abs(e.y);
  return normalize(vec3f(e - select(vec2f(-1.0), vec2f(1.0), e >= vec2f(0.0))*max(-up, 0.0), up));
}
