// Everything that falls or drifts. Nothing is simulated: each drop, flake or leaf is a formula of time. A compute pass
// works them all out once, leaves away those that cannot be seen and lists the rest, and they are drawn from that list.
#include haze
#include behind

// ---- from seeds to a list
struct Speck {            // ten words, read back as vertex attributes
  middle: array<f32, 4>,  // relative to the camera; then shape.z
  right: vec2u,           // half floats from here on. From the middle to the right edge; how much it covers
  up: vec2u,              // from the middle to the upper edge; shape.x
  color: vec2u,           // colour; shape.y
}
struct List {             // what an indirect draw wants to know, and how many seeds to go through
  vertices: u32,
  shown: atomic<u32>,
  first_vertex: u32,
  first_instance: u32,
  seeds: u32,
}
@group(1) @binding(0) var<storage, read> seeds: array<vec4f>;
@group(1) @binding(1) var<storage, read_write> specks: array<Speck>;
@group(1) @binding(2) var<storage, read_write> list: List;

// A flat piece of picture somewhere in the air, relative to the camera
struct Patch { middle: vec3f, right: vec3f, up: vec3f }

// Whether any corner of a patch can be in the picture
fn in_view(p: Patch) -> bool {
  let m = F.vp * vec4f(p.middle, 1.0);
  let r = F.vp * vec4f(p.right, 0.0);
  let u = F.vp * vec4f(p.up, 0.0);
  // how far inside the left, right, lower and upper edge the innermost corner is
  let inside = vec4f(m.w + m.x, m.w - m.x, m.w + m.y, m.w - m.y)
    + abs(vec4f(r.w + r.x, r.w - r.x, r.w + r.y, r.w - r.y))
    + abs(vec4f(u.w + u.x, u.w - u.x, u.w + u.y, u.w - u.y));
  return all(inside > vec4f(0.0)) && m.z + abs(r.z) + abs(u.z) > 0.0;
}
fn halves(v: vec3f, w: f32) -> vec2u { return vec2u(pack2x16float(v.xy), pack2x16float(vec2f(v.z, w))); }
// Puts a patch on the list. `shape` is for the fragment shader; its z keeps full precision.
// The order changes from frame to frame, but that only shows where two of them overlap
fn show(p: Patch, color: vec3f, alpha: f32, shape: vec3f) {
  let i = atomicAdd(&list.shown, 1u);
  let middle = array(p.middle.x, p.middle.y, p.middle.z, shape.z);
  specks[i] = Speck(middle, halves(p.right, alpha), halves(p.up, shape.x), halves(color, shape.y));
}

// Light a drop or flake sends to the eye. `wide` is how much sun it scatters every way, `forward` and `narrow` how
// strongly and how narrowly it throws it on
fn lit(P: vec3f, canopy: f32, wide: f32, forward: f32, narrow: f32) -> vec3f {
  let e = normalize(P - F.cam);
  var c = F.amb[2].rgb * (1.0 - 0.55 * canopy) * 0.85
    + (F.amb[0].rgb + F.amb[1].rgb + F.amb[4].rgb + F.amb[5].rgb) * 0.07
    + F.flash * vec3f(0.8, 0.9, 1.2) * (0.5 + 0.5 * max(dot(-e, F.flash_dir), 0.0));
  c += F.sun * sun_tap(P) * cloud_shadow(P) * terrain_shadow(P) * (wide + forward * pow(max(dot(e, F.l), 0.0), narrow));
  if (F.lamp_on > 0.01) { c += lamps(P, e); }
  return c;
}
fn lamps(P: vec3f, e: vec3f) -> vec3f {
  var sum = 0.0;
  for (var i = 0; i < 4; i++) {
    let l = F.lamp[i].xyz - P;
    let q = dot(l, l);
    if (q < 200.0) {
      let ahead = max(dot(e, normalize(l)), 0.0);
      sum += F.lamp[i].w * pow(1.0 - q / 200.0, 2.0) / (q + 0.3) * (0.10 + 0.5 * pow(ahead, 4.0));
    }
  }
  return vec3f(1.0, 0.52, 0.2) * F.lamp_on * sum;
}
// Where rain falls as snow, 0 to 1
fn cold(p: vec2f) -> f32 { return max(biome_a(p).a, smoothstep(70.0, 105.0, height_at(p))); }
// Radius in metres to which the lens blurs a point at distance d
fn blur(d: f32) -> f32 { return min(F.coc_k * abs(d - F.focus) / max(d, 0.05), F.res.y * 0.03) * F.pix * d; }

// A rounded streak from p back along its path for as long as the shutter is open, turned to face the camera. `w` is
// half its width; `long` tells how many times that it is stretched
struct Streak { area: Patch, long: f32 }
fn streak(p: vec3f, v: vec3f, w: f32) -> Streak {
  let seen = v - F.cam_v; // as the moving camera sees it
  let speed = length(seen);
  let u = seen / max(speed, 1e-4);
  let f = p - F.cam;
  let n = cross(u, f);
  let l = length(n);
  let side = select(vec3f(1.0, 0.0, 0.0), n / l, l > 1e-5);
  let up = -normalize(cross(f, side) + vec3f(0.0, 1e-6, 0.0));
  let trail = speed * F.shut;
  let area = Patch(f - u * trail * 0.5, side * w, up * w - u * trail * 0.5);
  return Streak(area, trail * l / max(length(f), 1e-4) * 0.5 / w);
}

// ---- from the list to the picture
struct Listed {  // a `Speck`, unpacked by the vertex fetch
  @location(0) middle: vec4f,
  @location(1) right: vec4f,
  @location(2) up: vec4f,
  @location(3) color: vec4f,
}
struct Sprite {
  @builtin(position) pos: vec4f,
  @location(0) q: vec2f,                         // -1 to 1 from edge to edge
  @location(1) p: vec3f,                         // relative to the camera
  @location(2) @interpolate(flat) color: vec4f,  // and how much it covers
  @location(3) @interpolate(flat) shape: vec3f,
}
@vertex fn vs_speck(@builtin(vertex_index) i: u32, s: Listed) -> Sprite {
  var corners = array(
    vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
    vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
  let q = corners[i];
  let p = s.middle.xyz + s.right.xyz * q.x + s.up.xyz * q.y;
  let c = F.vp * vec4f(p, 1.0);
  let shape = vec3f(s.up.w, s.color.w, s.middle.w);
  return Sprite(vec4f(c.x, -c.y, c.zw), q, p, vec4f(s.color.rgb, s.right.w), shape);
}
fn hidden(v: Sprite) -> bool { return length(v.p) > scene_distance(v.pos) + 0.02; }
fn cover(color: vec3f, a: f32) -> vec4f {
  if (a < 0.002) { discard; }
  return vec4f(color * a, a);
}
// shape.x: `Streak.long`
@fragment fn fs_streak(v: Sprite) -> @location(0) vec4f {
  if (hidden(v)) { discard; }
  let r = length(vec2f(v.q.x, max(abs(v.q.y) * (v.shape.x + 1.0) - v.shape.x, 0.0)));
  return cover(v.color.rgb, v.color.a * max(1.0 - r * r, 0.0));
}
