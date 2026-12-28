// A land from above while the wind is still at work on it (`map.rs`).
struct Map {
  size: vec2f,    // of the picture, in pixels
  middle: vec2f,  // what lies in the middle of it, in cells
  scale: f32,     // cells to a pixel
  cell: f32,      // in meters
  share: f32,     // how much of the work is done
  light: f32,
  floor: vec4f,   // how high the flat ground between the dunes lies
}
@group(0) @binding(0) var<uniform> m: Map;
@group(0) @binding(1) var land_t: texture_2d<f32>;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  let p = vec2f(vec2u((i << 1u) & 2u, i & 2u));
  return vec4f(p*2. - 1., 0., 1.);
}

fn on(p: vec2i) -> vec2f {
  let n = vec2i(textureDimensions(land_t));
  return textureLoad(land_t, ((p % n) + n) % n, 0).xy;
}
// Smooth between the points: sand, ground
fn at(q: vec2f) -> vec2f {
  let near = floor(q + 0.5);
  let t = q - near;
  let i = vec2i(near);
  let a = 0.5*(0.5 - t)*(0.5 - t);
  let b = 0.75 - t*t;
  let c = 0.5*(0.5 + t)*(0.5 + t);
  let r0 = a.x*on(i + vec2i(-1, -1)) + b.x*on(i + vec2i(0, -1)) + c.x*on(i + vec2i(1, -1));
  let r1 = a.x*on(i + vec2i(-1, 0)) + b.x*on(i) + c.x*on(i + vec2i(1, 0));
  let r2 = a.x*on(i + vec2i(-1, 1)) + b.x*on(i + vec2i(0, 1)) + c.x*on(i + vec2i(1, 1));
  let r = a.y*r0 + b.y*r1 + c.y*r2;
  return vec2f(r.x, r.x + r.y);
}

@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let q = m.middle + (p.xy - 0.5*m.size)*vec2f(1., -1.)*m.scale;
  let d = max(m.scale, 1.)*0.75;
  let here = at(q);
  let dx = at(q + vec2f(d, 0.)).y - at(q - vec2f(d, 0.)).y;
  let dy = at(q + vec2f(0., d)).y - at(q - vec2f(0., d)).y;
  let n = normalize(vec3f(-vec2f(dx, dy)/(2.*d*m.cell), 1.));
  // a low sun, and the light of the sky
  let sun = max(dot(n, normalize(vec3f(-0.75, 0.42, 0.42))), 0.);
  let sky = 0.5 + 0.5*n.z;
  let rock = 1. - smoothstep(0.05, 0.6, here.x);
  let stone = mix(vec3f(0.12, 0.085, 0.07), vec3f(0.27, 0.25, 0.215), step(here.y - here.x, m.floor.x + 0.1));
  let own = mix(vec3f(0.62, 0.31, 0.13), stone, rock);
  var c = own*(sun*vec3f(2.3, 1.75, 1.15) + sky*vec3f(0.16, 0.17, 0.22));
  // darker toward the edges, as through a lens
  let r = (p.xy - 0.5*m.size)/max(m.size.x, m.size.y);
  c *= 1. - 1.1*dot(r, r);
  c = pow(c/(c + 0.62)*1.35, vec3f(1./2.2));
  // how far it is
  let y = m.size.y - p.y;
  let thick = max(2., m.size.y*0.003);
  if y < thick { c = mix(c*0.45, vec3f(1., 0.86, 0.68), step(p.x, m.size.x*m.share)); }
  return vec4f(c*m.light, 1.);
}
