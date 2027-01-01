// The rock wall at the waterfall.

struct VO { @builtin(position) pos: vec4f, @location(0) world: vec3f, @location(1) nrm: vec4f, @location(2) prev: vec3f };

@vertex fn vs(@location(0) p: vec3f, @location(1) n: vec4f) -> VO {
  return VO(F.vp * vec4f(p, 1.0), p, n, (F.vp_prev * vec4f(p, 1.0)).xyw);
}

struct Light { vp: mat4x4f };
@group(2) @binding(0) var<uniform> L: Light;
@vertex fn vs_shadow(@location(0) p: vec3f) -> @builtin(position) vec4f { return L.vp * vec4f(p, 1.0); }

@fragment fn fs(i: VO) -> GOut {
  let dx3 = dpdx(i.world) * F.jitter.w; let dy3 = dpdy(i.world) * F.jitter.w;
  let foot = max(length(dx3), length(dy3));
  var n = normalize(i.nrm.xyz);
  // broken rock has edges
  let facet = normalize(cross(dx3, dy3) + n * 1e-6);
  n = normalize(mix(n, facet * sign(dot(facet, n)), 0.55));
  let q = vec2f(i.world.x + i.world.z * 0.4, i.world.y);
  let n1 = textureSampleLevel(t_noise, s_rep, q * 0.021, max(log2(foot * 0.021 * 512.0), 0.0));
  let n2 = textureSampleLevel(t_noise, s_rep, q * 0.13 + 0.31, max(log2(foot * 0.13 * 512.0), 0.0));
  var r = rock_at(i.world, n, dx3, dy3, n1, n2, 1.0);
  // where it comes out of the ground, moss and herbs climb up a little way
  let ground = spline(t_near, near_uv(i.world.xz + i.nrm.xz * 0.8));
  let low = smoothstep(2.6, 0.3, i.world.y - ground + (n2.r - 0.5) * 3.6 + (n1.b - 0.5) * 2.0) * smoothstep(0.35, 0.10, foot * 0.2);
  r.m.c = mix(r.m.c, mix(vec3f(0.034, 0.056, 0.014), vec3f(0.092, 0.118, 0.032), n2.g), low * 0.9); r.m.rough = mix(r.m.rough, 0.95, low);
  let ao = mix(i.nrm.w, max(i.nrm.w, 0.80), low);
  let side = steep_basis(n);
  n = normalize(n + (side[0] * r.m.n.x + side[1] * r.m.n.y) * 1.15);
  let grown = smoothstep(0.35, 0.7, n.y);
  // thin threads of water find their way down beside the fall, white where they run over an edge
  let s = i.world.x - F.lip.x; let down = F.lip.y - i.world.y;
  let near = smoothstep(17.0, 4.0, abs(abs(s) - F.lip.w - 4.0)) * smoothstep(0.5, 5.0, down);
  if (near > 0.0) {
    let wander = (textureSampleLevel(t_noise, s_rep, vec2f(s * 0.004, i.world.y * 0.016), 1.0).b - 0.5) * 9.0 + (n2.r - 0.5) * 2.0;
    let u = s + wander;
    let spot = textureSampleLevel(t_noise, s_rep, vec2f(u * 0.045, 0.61 + i.world.y * 0.0012), max(log2(foot * 0.045 * 512.0), 0.0)).b;
    let run = textureSampleLevel(t_noise, s_rep, vec2f(u * 0.33, i.world.y * 0.045 + F.cam.w * 0.42), max(log2(foot * 0.33 * 512.0), 0.0)).r;
    let run2 = textureSampleLevel(t_noise, s_rep, vec2f(u * 0.71 + 0.3, i.world.y * 0.10 + F.cam.w * 0.77), max(log2(foot * 0.71 * 512.0), 0.0)).b;
    let thread = smoothstep(0.60, 0.74, spot + 0.10 * (near - 1.0));
    let white = thread * smoothstep(0.62, 1.05, run * 0.7 + run2 * 0.7 + 0.35 * sat(n.y) - 0.10 * sat(-n.y));
    let c = mix(r.m.c * mix(1.0, 0.45, thread), vec3f(0.66, 0.70, 0.71), white * 0.85);
    return g_out(c, ao * mix(r.m.ao, 1.0, white), n, mix(r.m.rough, 0.35, thread), CLS_SOLID, 0.0, max(r.wet, thread), 0.62, velocity_of(i.pos.xy, i.prev));
  }
  return g_out(r.m.c, ao * r.m.ao, n, r.m.rough, CLS_SOLID, 0.25 * grown, r.wet, mix(0.62, 0.95, sat(n.y)), velocity_of(i.pos.xy, i.prev));
}
