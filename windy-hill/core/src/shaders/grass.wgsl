// Blades of grass, tall, or short as turf. `sow_grass` and `sow_turf` have worked out the rest
override TURF: bool = false;

struct V {
  @builtin(position) pos: vec4f,
  @location(0) C: vec3f,
  @location(1) U: vec2f,
  @location(2) @interpolate(flat) N: vec3f,
}

// 64 blades to an instance, 16 numbers for the corners of each
@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) lot: u32) -> V {
  let g = grown[field.first + lot*64u + (vi >> 4u)];
  let root = bitcast<vec3f>(g.a.xyz);
  let size = unpack2x16float(g.a.w);
  let lean = unpack2x16float(g.b.x);
  let ways = unpack4x8snorm(g.b.y);
  let corner = vi & 15u;
  let t = f32(corner >> 1u)/f32(field.joints);
  // two corners at each joint, one at the tip
  let side = select(f32(corner & 1u)*2.0 - 1.0, 0.0, corner == 2u*field.joints);
  let l2 = dot(lean, lean);
  // how far over and how far up, for a blade a metre tall
  var bend: vec2f;
  if TURF {
    bend = vec2f(t*t, t*(1.0 - 0.22*l2*t));
  } else {
    let tip = t*t/sqrt(1.0 + l2*0.8);
    bend = vec2f(0.24, 1.24)*t*(1.0 - t) + tip;
  }
  let thin = 1.0 - pow(t, select(1.7, 1.6, TURF))*0.86;
  let P = root + vec3f(lean.x*bend.x, bend.y, lean.y*bend.x)*size.x + vec3f(ways.z, 0.0, ways.w)*side*size.y*thin;
  let ramp = select(sstep(0.02, 0.85, t), sstep(0.0, 0.8, t), TURF);
  var out: V;
  out.pos = clip(F.vp*vec4f(P, 1.0));
  out.C = mix(unpack_color(g.b.z), unpack_color(g.b.w), ramp);
  out.U = vec2f(side, distance(root, F.cam.xyz));
  out.N = vec3f(ways.x, sqrt(max(0.0, 1.0 - dot(ways.xy, ways.xy))), ways.y);
  return out;
}

@fragment
fn fs(frag: V) -> GBuf {
  let e = sstep(0.55, 0.95, abs(frag.U.x))*sstep(9.0, 2.0, frag.U.y);
  return put(frag.C*(1.0 - 0.42*e), frag.N, 0.0);
}
