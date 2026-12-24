// Group 1 for everything that draws the solid world, with G-buffer packing and wind.

struct Inst { pos: vec4f, rot: vec4f, tint: vec4f }; // position + scale, quaternion, colour + seed

@group(1) @binding(0) var<storage, read> insts: array<Inst>;
@group(1) @binding(1) var<storage, read> visible: array<u32>;
@group(1) @binding(2) var t_mat: texture_2d_array<f32>;     // normal xy, height, tint
@group(1) @binding(3) var t_leaf: texture_2d_array<f32>;    // colour (gamma 2), coverage
@group(1) @binding(4) var t_leaf_n: texture_2d_array<f32>;  // normal xy, translucency, gloss
@group(1) @binding(5) var t_land: texture_2d<f32>;          // height, normal xz, hollow
@group(1) @binding(6) var t_cover: texture_2d<f32>;         // soil, rock, canopy shade, reef
@group(1) @binding(7) var t_surf: texture_2d<f32>;          // water: level, depth, velocity
@group(1) @binding(8) var t_foam: texture_2d<f32>;          // water: fresh foam, old foam, wetness, churn
@group(1) @binding(9) var<storage, read> marks: array<f32>; // footprints: height offset in metres
@group(1) @binding(10) var<storage, read> bodies: array<Body>;

const CLS_SOLID = 0u;
const CLS_LEAF = 1u;
const CLS_SAND = 2u;
const CLS_CLOTH = 3u;

struct GOut {
  @location(0) albedo: vec4f,   // colour (gamma 2), ambient occlusion
  @location(1) nrm: vec4f,      // octahedral normal, roughness, class
  @location(2) extra: vec4f,    // light let through, wetness, glow, open sky
  @location(3) vel: vec2f,
};

fn gpack(albedo: vec3f, ao: f32, n: vec3f, rough: f32, cls: u32, through: f32, wet: f32, glow: f32, open: f32, vel: vec2f) -> GOut {
  return GOut(vec4f(sqrt(sat3(albedo)), ao), vec4f(oct_enc(n), rough, f32(cls) / 3.0), vec4f(through, wet, glow, open), vel);
}

// Marks small things on the move, so that the temporal filter does not smear them over what they uncover.
// They never glow, so the last step of that channel is free to say it.
fn mark_flier(g: GOut) -> GOut { var o = g; o.extra.z = 1.0 / 255.0; return o; }

fn land_uv(p: vec2f) -> vec2f { return (p - F.land.xy) * F.land.w; }
fn sim_uv(p: vec2f) -> vec2f { return (p - F.sim.xy) * F.sim.w; }
fn in_sim(p: vec2f) -> f32 {
  let q = abs(sim_uv(p) - 0.5) * 2.0;
  return smoothstep(1.0, 0.96, max(q.x, q.y));
}

// How a gust moves a point of a plant.
//   a.z branch sway, a.w leaf flutter, b.x how far the whole plant leans here, b.y phase
fn sway(p: vec3f, root: vec3f, a: vec4f, b: vec4f, seed: f32, t: f32) -> vec3f {
  let g = gust(root.xz, t);
  let w = F.wind.z * 0.1;
  let force = w * (0.30 + 0.95 * g);
  let dir = vec3f(F.wind.x, 0.0, F.wind.y);
  let ph = (b.y + seed) * TAU;
  let lean = b.x * b.x * force * (0.75 + 0.25 * sin(t * 1.15 + seed * 19.0));
  var d = dir * lean;
  d.y -= lean * lean * 0.18;
  let br = a.z * force;
  d += br * vec3f(sin(t * 1.9 + ph), 0.65 * sin(t * 2.3 + ph * 1.7), cos(t * 1.6 + ph * 1.3)) * 0.16 + dir * (br * 0.22);
  let fl = a.w * w * (0.35 + 0.9 * g);
  let q = p * 3.1 + ph;
  d += fl * vec3f(sin(t * 6.3 + q.x + q.y), sin(t * 7.9 + q.z * 1.3), cos(t * 5.6 + q.y + q.z)) * 0.045;
  return d;
}

// Directions in space along which a texture's u and v grow, from derivatives: what turns a slope in the texture into
// a tilt of the normal.
fn uv_frame(n: vec3f, wpos: vec3f, uv: vec2f) -> mat2x3f {
  let dp1 = dpdx(wpos); let dp2 = dpdy(wpos);
  let du1 = dpdx(uv); let du2 = dpdy(uv);
  let p2 = cross(dp2, n); let p1 = cross(n, dp1);
  let t = p2 * du1.x + p1 * du2.x;
  let b = p2 * du1.y + p1 * du2.y;
  let inv = inverseSqrt(max(max(dot(t, t), dot(b, b)), 1e-20));
  return mat2x3f(t * inv, b * inv);
}

// Tilt a surface normal by the slopes of a relief.
fn bump(n: vec3f, wpos: vec3f, uv: vec2f, m: vec2f) -> vec3f { return normalize(n + uv_frame(n, wpos, uv) * m); }

// Triplanar detail with explicit gradients, so it can sit inside a branch.
// Returns the normal offset and the blended texel.
fn tri(layer: i32, p: vec3f, dx: vec3f, dy: vec3f, n: vec3f, s: f32) -> array<vec4f, 2> {
  var w = pow(abs(n), vec3f(5.0)); w /= w.x + w.y + w.z;
  let x = textureSampleGrad(t_mat, s_aniso, p.zy * s, layer, dx.zy * s, dy.zy * s);
  let y = textureSampleGrad(t_mat, s_aniso, p.xz * s + 0.31, layer, dx.xz * s, dy.xz * s);
  let z = textureSampleGrad(t_mat, s_aniso, p.xy * s + 0.67, layer, dx.xy * s, dy.xy * s);
  let nx = x.xy * 2.0 - 1.0; let ny = y.xy * 2.0 - 1.0; let nz = z.xy * 2.0 - 1.0;
  let d = vec3f(0.0, nx.y, nx.x) * w.x + vec3f(ny.x, 0.0, ny.y) * w.y + vec3f(nz.x, nz.y, 0.0) * w.z;
  return array<vec4f, 2>(vec4f(d, 0.0), x * w.x + y * w.y + z * w.z);
}
