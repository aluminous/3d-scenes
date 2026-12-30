// After the solver: a smooth surface for drawing, then foam and wetness carried along by the flow.

@group(1) @binding(0) var t_bed: texture_2d<f32>;
@group(1) @binding(1) var t_state: texture_2d<f32>;
// cs_surface
@group(1) @binding(2) var out_surf: texture_storage_2d<rgba16float, write>;
// cs_foam
@group(1) @binding(2) var t_surf: texture_2d<f32>;
@group(1) @binding(3) var t_foam: texture_2d<f32>;     // last frame, filtered
@group(1) @binding(4) var t_drift: texture_2d<f32>;    // last frame, filtered
@group(1) @binding(5) var out_slope: texture_storage_2d<rgba16float, write>;
@group(1) @binding(6) var out_foam: texture_storage_2d<rgba16float, write>;
@group(1) @binding(7) var out_drift: texture_storage_2d<rgba16float, write>;

fn hi() -> vec2i { return vec2i(textureDimensions(t_bed)) - 1; }
fn st(p: vec2i) -> vec3f { return textureLoad(t_state, clamp(p, vec2i(0), hi()), 0).xyz; }
fn bed(p: vec2i) -> f32 { return textureLoad(t_bed, clamp(p, vec2i(0), hi()), 0).x; }
fn lev(p: vec2i) -> f32 { return textureLoad(t_surf, clamp(p, vec2i(0), hi()), 0).x; }
const FILM = 0.004;

@compute @workgroup_size(8, 8, 1)
fn cs_surface(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy);
  if (any(p > hi())) { return; }
  let c = st(p); let b = bed(p);
  var level = c.x + b;
  if (c.x <= FILM) {
    // on dry ground the level is carried over from wet neighbours, so the edge meets the sand cleanly
    var s = 0.0; var w = 0.0;
    for (var y = -2; y <= 2; y++) { for (var x = -2; x <= 2; x++) {
      let q = p + vec2i(x, y); let hq = st(q).x;
      if (hq > FILM) { let k = min(hq, 0.1) / f32(max(x * x + y * y, 1)); s += (hq + bed(q)) * k; w += k; }
    } }
    // well under the ground elsewhere, where the terrain is drawn with coarser triangles
    level = select(b - 0.8, min(s / max(w, 1e-9), b + 0.25), w > 0.0);
  }
  // velocity at the centre; faces against dry ground carry none
  let v = 0.5 * vec2f(c.y + st(p - vec2i(1, 0)).y, c.z + st(p - vec2i(0, 1)).z);
  textureStore(out_surf, p, vec4f(level, c.x, v));
}

@compute @workgroup_size(8, 8, 1)
fn cs_foam(@builtin(global_invocation_id) id: vec3u) {
  let p = vec2i(id.xy); let top = hi();
  if (any(p > top)) { return; }
  let n = vec2f(top + 1); let dx = F.sim.z / n.x; let dt = F.misc.y;
  let c = st(p); let l = st(p - vec2i(1, 0)); let u = st(p - vec2i(0, 1));
  let h = c.x; let b = bed(p);
  let v = 0.5 * vec2f(c.y + l.y, c.z + u.z); let speed = length(v);

  var g = vec2f(0.0);
  let nw = lev(p + vec2i(-1, -1)); let ne = lev(p + vec2i(1, -1)); let sw = lev(p + vec2i(-1, 1)); let se = lev(p + vec2i(1, 1));
  g.x = ne - nw + 2.0 * (lev(p + vec2i(1, 0)) - lev(p - vec2i(1, 0))) + se - sw;
  g.y = sw - nw + 2.0 * (lev(p + vec2i(0, 1)) - lev(p - vec2i(0, 1))) + se - ne;
  g /= 8.0 * dx;

  // breaking: water piling up faster than a gentle wave would lift it, or a steep moving front
  let squeeze = max(-(c.y - l.y + c.z - u.z) / dx, 0.0);
  let rise = squeeze * h / sqrt(9.81 * max(h, 0.05));
  let front = max(-dot(g, v) / max(speed, 0.05), 0.0);
  // a crest does not give way everywhere at once
  let at = F.sim.xy + (vec2f(p) + 0.5) * dx;
  let hold = textureSampleLevel(t_noise, s_rep, at * vec2f(0.043, 0.018) + vec2f(0.0, F.cam.w * 43.0 / LAP), 0.0).r * 0.75
           + textureSampleLevel(t_noise, s_rep, at * vec2f(0.17, 0.09) - vec2f(0.0, F.cam.w * 78.0 / LAP), 0.0).b * 0.35;
  let ease = 0.72 + 1.15 * smoothstep(0.42, 0.68, hold);
  var brk = smoothstep(0.10 * ease, 0.40 * ease, rise) * smoothstep(0.03, 0.10, h)
          + smoothstep(0.22 * ease, 0.62 * ease, front) * smoothstep(0.3, 1.2, speed) * smoothstep(0.03, 0.12, h);
  // water thrown against rock
  let gb = vec2f(bed(p + vec2i(1, 0)) - bed(p - vec2i(1, 0)), bed(p + vec2i(0, 1)) - bed(p - vec2i(0, 1))) / (2.0 * dx);
  let rock = smoothstep(0.45, 1.0, length(gb));
  let hit = max(dot(v, gb), 0.0) * rock * smoothstep(0.02, 0.15, h);
  brk = min(brk + smoothstep(0.35, 1.6, hit), 1.0);
  // the thin leading edge of the swash is always frothy
  let edge = smoothstep(0.05, 0.015, h) * step(FILM, h) * smoothstep(0.5, 1.4, speed);

  // follow the flow back
  let from_uv = (vec2f(p) + 0.5 - v * dt / dx) / n;
  let old = textureSampleLevel(t_foam, s_clamp, from_uv, 0.0);
  let here = textureLoad(t_foam, p, 0);
  let wet = step(FILM, h);
  let churn = max(old.w * exp(-dt * 1.7), brk);
  let fresh = min(old.x * exp(-dt * 1.05) + dt * (brk * 6.0 + edge * 1.6), 1.0);
  let lost = old.x * (1.0 - exp(-dt * 1.05));
  let aged = min(old.y * exp(-dt * mix(0.36, 0.13, smoothstep(0.6, 0.05, h))) + lost * 0.58, 1.0);
  // left behind on the sand it soaks away
  let stay = here * vec4f(exp(-dt * 2.2), exp(-dt * 0.8), 1.0, exp(-dt * 6.0));
  var o = mix(stay, vec4f(fresh, aged, 1.0, churn), wet);
  // a mirror film drains in seconds, damp sand dries over a minute
  let fade = mix(0.012, 0.085, smoothstep(0.55, 0.75, here.z));
  // One frame dries it by less than the texture can tell apart, so go down a whole step now and then.
  let rnd = hash3(vec3u(id.xy, bitcast<u32>(F.cam.w))).x;
  o.z = max(wet, max(floor((here.z - dt * fade) * 2048.0 + rnd) / 2048.0, 0.0));
  textureStore(out_foam, p, o);

  // which way and how hard a crest throws itself forward
  textureStore(out_slope, p, vec4f(g, v / max(speed, 0.1) * brk * smoothstep(0.15, 0.6, h)));

  // How far the water here has travelled, in two overlapping generations, so foam texture can ride the
  // flow and be renewed without a visible jump. Jets over a rock would draw it out into smooth bands: there it lags.
  let ph = generations(F.cam.w); let was = generations(F.cam.w - dt);
  let ride = v * mix(1.0, min(1.0, 0.5 / max(speed, 0.01)), rock);
  var d = textureSampleLevel(t_drift, s_clamp, (vec2f(p) + 0.5 - ride * dt / dx) / n, 0.0) + vec4f(ride, ride) * dt;
  d = vec4f(select(d.xy, vec2f(0.0), ph.x < was.x), select(d.zw, vec2f(0.0), ph.y < was.y));
  textureStore(out_drift, p, d);
}
