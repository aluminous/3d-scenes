// Parallax: what a flat picture looks like when its height map (the alpha of the texture) has real depth
struct Relief {
  uv: vec2f,  // where the view ray meets the surface
  sun: f32,   // 0 where a higher spot keeps the sun off
}
struct March {
  layer: i32,
  uv: vec2f, ux: vec2f, uy: vec2f,  // texture coordinates at the top, and how they run across the screen
  into: vec2f,     // how far they shift while the view ray goes down to the bottom,
  steps: vec2f,    // in at least and at most so many steps
  to_sun: vec2f,   // how far they shift while a ray towards the sun rises by the full height
  probes: vec3f,   // looks for shade at one, two and three times x of that, where the ray is y as high; z: how sharp
  strength: f32,
}
fn relief(t: texture_2d_array<f32>, s: sampler, m: March) -> Relief {
  // Heights come from one copy of the picture, however slanted the view: many cheap looks instead of a few good ones.
  // A smaller copy than the colours, so that the relief follows leaves and stones and not every crumb
  let size = vec2f(textureDimensions(t));
  let across = m.ux * size;
  let down = m.uy * size;
  let lod = max(0.25 * log2(max(dot(across, across) * dot(down, down), 1e-12)), 0.0) + 1.5;
  let steps = clamp(ceil(length(m.into * size) * exp2(-lod) / 2.0), m.steps.x, m.steps.y);
  var stride = m.into / steps;
  var sink = 1.0 / steps;
  var uv = m.uv;
  var ray = 1.0;
  while (ray > 0.001 && textureSampleLevel(t, s, uv, m.layer, lod).a < ray) {
    uv += stride;
    ray -= sink;
  }
  if (ray < 1.0) { // passed the surface with the last step: close in on where that was
    for (var i = 0; i < 4; i++) {
      stride *= 0.5;
      sink *= 0.5;
      let back = i == 0 || textureSampleLevel(t, s, uv, m.layer, lod).a >= ray;
      uv += select(stride, -stride, back);
      ray += select(-sink, sink, back);
    }
  }
  var sun = 1.0;
  for (var i = 1; i < 4; i++) {
    let k = f32(i) * m.probes.x;
    let above = textureSampleLevel(t, s, uv + m.to_sun * k, m.layer, lod).a - ray - k * m.probes.y;
    sun = min(sun, 1.0 - saturate(above * m.probes.z) * m.strength);
  }
  return Relief(uv, sun);
}
