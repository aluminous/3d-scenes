// Rigid bodies on the simulated water: buoyancy at the corners, drag towards the flow, ground and mooring.
@group(1) @binding(0) var<storage, read_write> bodies: array<Body>;
@group(1) @binding(1) var t_surf: texture_2d<f32>;   // level, depth, velocity
@group(1) @binding(2) var t_slope: texture_2d<f32>;
@group(1) @binding(3) var t_land: texture_2d<f32>;   // height, normal xz

const G = 9.81;

fn quat_mul(a: vec4f, b: vec4f) -> vec4f { return vec4f(a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz), a.w * b.w - dot(a.xyz, b.xyz)); }

@compute @workgroup_size(1)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&bodies)) { return; }
  var b = bodies[id.x];
  b.was = b.pos; b.was_rot = b.rot;
  let dt = F.misc.y;
  let ball = b.half.w > 0.5;
  let n = select(4, 1, ball);
  let h = dt / 4.0;
  let e = b.half.xyz;
  // squared radii of gyration of a box
  let gyr = select(vec3f(e.y * e.y + e.z * e.z, e.x * e.x + e.z * e.z, e.x * e.x + e.y * e.y) / 3.0, vec3f(0.4 * e.x * e.x), ball);
  var level = b.level;
  var rise: vec4f;
  for (var i = 0; i < n; i++) {
    let c = select(vec3f(f32(i & 1) * 2.0 - 1.0, 0.0, f32(i >> 1u) * 2.0 - 1.0) * e * vec3f(0.62, 0.0, 0.66), vec3f(0.0), ball);
    let p = b.pos.xyz + quat_rot(b.rot, c);
    let l = textureSampleLevel(t_surf, s_clamp, (p.xz - F.sim.xy) * F.sim.w, 0.0).x;
    rise[i] = clamp((l - level[i]) / max(dt, 1e-3), -3.0, 3.0);
    level[i] = l;
  }
  if (b.level.x == 0.0 && b.level.y == 0.0) { rise = vec4f(0.0); }
  b.level = level;
  for (var s = 0; s < 4; s++) {
    var acc = vec3f(0.0, -G, 0.0); var turn = vec3f(0.0); var wetness = 0.0; var touching = 0.0;
    for (var i = 0; i < n; i++) {
      let c = select(vec3f(f32(i & 1) * 2.0 - 1.0, 0.0, f32(i >> 1u) * 2.0 - 1.0) * e * vec3f(0.62, 0.0, 0.66), vec3f(0.0), ball);
      let r = quat_rot(b.rot, c); let p = b.pos.xyz + r;
      let uv = (p.xz - F.sim.xy) * F.sim.w;
      let w = textureSampleLevel(t_surf, s_clamp, uv, 0.0);
      let g = textureSampleLevel(t_slope, s_clamp, uv, 0.0).xy;
      let land = textureSampleLevel(t_land, s_clamp, (p.xz - F.land.xy) * F.land.w, 0.0);
      let v = b.vel.xyz + cross(b.spin.xyz, r);
      let bottom = p.y - e.y;
      let sunk = sat((w.x - bottom) / (2.0 * e.y)) * smoothstep(0.004, 0.03, w.y);
      wetness += sunk;
      let up = G * sunk / b.pos.w;
      var a = vec3f(-g.x, 1.0, -g.y) * up;
      // long hulls slide forwards more easily than sideways
      let rel = vec3f(w.z, rise[i], w.w) - v;
      let q = vec4f(-b.rot.xyz, b.rot.w);
      let d = quat_rot(q, rel) * select(vec3f(2.6, 5.0, 0.9), vec3f(2.4, 4.0, 2.4), ball);
      a += quat_rot(b.rot, d) * min(sunk / b.pos.w, 1.5);
      // the sand
      let dig = land.r - bottom;
      if (dig > 0.0) {
        let nrm = normalize(vec3f(land.g, sqrt(max(1.0 - land.g * land.g - land.b * land.b, 0.1)), land.b));
        let push = clamp(dig * 700.0 - dot(v, nrm) * 26.0, 0.0, 90.0);
        let vt = v - nrm * dot(v, nrm);
        a += nrm * push - vt * min(select(0.55, 0.10, ball) * push / max(length(vt), 0.02), 0.5 / h);
        touching = 1.0;
      }
      acc += a / f32(n);
      turn += cross(r, a) / f32(n);
      if (ball) { // it rolls with whatever carries it
        let along = select(w.zw - b.vel.xz, b.vel.xz, dig > 0.0);
        b.spin += vec4f((vec3f(along.y, 0.0, -along.x) / e.x - b.spin.xyz) * min(h * 5.0, 1.0), 0.0);
      }
    }
    if (b.home.w > 0.0) { // moored by the bow
      let r = quat_rot(b.rot, vec3f(0.0, e.y * 0.4, e.z)); let v = b.vel.xyz + cross(b.spin.xyz, r);
      let d = b.home.xyz - (b.pos.xyz + r); let len = length(d);
      if (len > b.home.w) {
        let a = d / len * min((len - b.home.w) * 9.0, 7.0) - v * 0.5;
        acc += a; turn += cross(r, a);
      }
    } else { // wanderers are drawn back to the bay
      let d = b.home.xz - b.pos.xz; let len = length(d);
      acc += vec3f(d.x, 0.0, d.y) / max(len, 0.1) * smoothstep(8.0, 22.0, len) * 0.35 * step(0.05, wetness);
    }
    b.vel = vec4f((b.vel.xyz + acc * h) * exp(-h * 0.12), 0.0);
    let q = vec4f(-b.rot.xyz, b.rot.w);
    let ang = quat_rot(b.rot, quat_rot(q, turn) / gyr);
    b.spin = vec4f((b.spin.xyz + ang * h) * exp(-h * (0.5 + 1.8 * wetness / f32(n))), 0.0);
    if (touching > 0.0 && wetness < 0.02 && length(b.vel.xyz) < 0.05) { b.vel *= 0.7; b.spin *= 0.7; }
    b.pos = vec4f(b.pos.xyz + b.vel.xyz * h, b.pos.w);
    b.rot = normalize(b.rot + quat_mul(vec4f(b.spin.xyz, 0.0), b.rot) * (0.5 * h));
  }
  // lost at sea: start again from home
  let uv = (b.pos.xz - F.sim.xy) * F.sim.w;
  let lost = any(uv < vec2f(0.03)) || any(uv > vec2f(0.97)) || abs(b.pos.y) > 9.0 || !(dot(b.pos.xyz, b.pos.xyz) < 1e6);
  if (lost) {
    b.pos = vec4f(b.home.xyz + vec3f(0.0, 0.3, 0.0), b.pos.w); b.was = b.pos;
    b.vel = vec4f(0.0); b.spin = vec4f(0.0); b.rot = vec4f(0.0, 0.0, 0.0, 1.0); b.was_rot = b.rot;
  }
  bodies[id.x] = b;
}
