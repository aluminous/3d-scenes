// A land from above while the wind is still at work on it (`map.rs`).
struct Map {
  size: vec2f,    // of the picture, in pixels
  middle: vec2f,  // what lies in the middle of it, in cells
  scale: f32,     // cells to a pixel
  cell: f32,      // in meters
  share: f32,     // how much of the work is done
  light: f32,
  floor: f32,     // how high the flat ground between the dunes lies, in meters
  tall: f32,      // how high the walls of the tableland are, in meters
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
// Smooth between the points of a row, `t` cells from the middle one: how deep the sand is, how high the ground below it lies, and
// how the surface rises to the right, in meters to a cell
fn row(i: vec2i, t: f32) -> vec3f {
  let a = on(i - vec2i(1, 0));
  let b = on(i);
  let c = on(i + vec2i(1, 0));
  let land = 0.5*(0.5 - t)*(0.5 - t)*a + (0.75 - t*t)*b + 0.5*(0.5 + t)*(0.5 + t)*c;
  let rise = (t - 0.5)*a - 2.*t*b + (t + 0.5)*c;
  return vec3f(land, rise.x + rise.y);
}
// The same between all points, and how the surface rises upward
fn at(q: vec2f) -> vec4f {
  let near = floor(q + 0.5);
  let t = q - near;
  let i = vec2i(near);
  let a = row(i - vec2i(0, 1), t.x);
  let b = row(i, t.x);
  let c = row(i + vec2i(0, 1), t.x);
  let land = 0.5*(0.5 - t.y)*(0.5 - t.y)*a + (0.75 - t.y*t.y)*b + 0.5*(0.5 + t.y)*(0.5 + t.y)*c;
  let rise = (t.y - 0.5)*a - 2.*t.y*b + (t.y + 0.5)*c;
  return vec4f(land, rise.x + rise.y);
}

// What comes to the eye from a point. `top`: whether that is on top of a wall, 0 to 1
fn light(q: vec2f, top: f32) -> vec3f {
  let here = at(q);
  let n = normalize(vec3f(-here.zw/m.cell, 1.));
  // a low sun, and the light of the sky
  let sun = max(dot(n, normalize(vec3f(-0.75, 0.42, 0.42))), 0.);
  let sky = 0.5 + 0.5*n.z;
  let rock = 1. - smoothstep(0.05 + 1.5*top, 0.6 + 3.*top, here.x);
  let stone = mix(vec3f(0.12, 0.085, 0.07), vec3f(0.27, 0.25, 0.215), step(here.y, m.floor + 0.1));
  let own = mix(vec3f(0.62, 0.31, 0.13), stone, rock);
  return own*(sun*vec3f(2.3, 1.75, 1.15) + sky*vec3f(0.16, 0.17, 0.22));
}
fn high(i: vec2i) -> f32 {
  let land = on(i);
  return land.x + land.y;
}

@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f {
  let q = m.middle + (p.xy - 0.5*m.size)*vec2f(1., -1.)*m.scale;
  // On top of a wall the wind leaves some sand in single points, one row of them beside the other. They do not count
  let i = vec2i(floor(q + 0.5));
  let far = i32(m.tall/m.cell + 0.5);
  let across = min(high(i - vec2i(far, 0)), high(i + vec2i(far, 0)));
  let along = min(high(i - vec2i(0, far)), high(i + vec2i(0, far)));
  let top = smoothstep(0.08*m.tall, 0.2*m.tall, on(i).y - min(across, along));
  // A wall that runs askew to the points of the land goes from one to the next in steps, which are lit and dark by turns. The
  // mean of four spots makes them even
  let d = 0.65*max(m.scale, 1.);
  var c = 0.25*(light(q + vec2f(d, d), top) + light(q + vec2f(d, -d), top)
    + light(q + vec2f(-d, d), top) + light(q + vec2f(-d, -d), top));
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
