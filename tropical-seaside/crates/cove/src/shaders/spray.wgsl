// Droplets and mist thrown up by breaking water. Dead particles look for a churning cell to start from.
struct Drop { pos: vec3f, life: f32, vel: vec3f, size: f32 };
@group(1) @binding(0) var<storage, read_write> drops: array<Drop>;
@group(1) @binding(1) var t_surf: texture_2d<f32>;
@group(1) @binding(2) var t_foam: texture_2d<f32>;
@group(1) @binding(3) var t_slope: texture_2d<f32>;

@compute @workgroup_size(64)
fn cs(@builtin(global_invocation_id) id: vec3u) {
  let i = id.x;
  if (i >= arrayLength(&drops)) { return; }
  let dt = min(F.misc.y, 0.05);
  var d = drops[i];
  let mist = (i & 3u) == 0u;
  if (d.life > 0.0) {
    let wind = vec3f(F.wind.x, 0.0, F.wind.y) * F.wind.z * 0.6;
    let k = select(0.55, 3.2, mist);
    d.vel += (vec3f(0.0, select(-9.81, -1.3, mist), 0.0) + (wind - d.vel) * k) * dt;
    d.pos += d.vel * dt;
    d.life -= dt * select(0.75, 0.62, mist);
    if (mist) { d.size += dt * 0.55; }
    let s = textureSampleLevel(t_surf, s_clamp, (d.pos.xz - F.sim.xy) * F.sim.w, 0.0);
    if (d.pos.y < s.x - 0.05 && d.vel.y < 0.0) { d.life = 0.0; }
    drops[i] = d;
    return;
  }
  let r = hash3(vec3u(i, u32(F.misc.x), 3u)); let r2 = hash3(vec3u(i, u32(F.misc.x), 9u)); let r3 = hash3(vec3u(i, u32(F.misc.x), 17u));
  // look mostly where the visitor can see
  let near = F.cam.xz + F.fwd.xz * 30.0 + (r.xy - 0.5) * 95.0;
  let p = select(F.sim.xy + r.xy * F.sim.z, near, r3.z < 0.7);
  let uv = (p - F.sim.xy) * F.sim.w;
  if (any(uv < vec2f(0.02)) || any(uv > vec2f(0.98))) { return; }
  let foam = textureSampleLevel(t_foam, s_clamp, uv, 0.0);
  let g = textureSampleLevel(t_slope, s_clamp, uv, 0.0);
  let s = textureSampleLevel(t_surf, s_clamp, uv, 0.0);
  let throw_ = length(g.zw);
  let speed = length(s.zw);
  let power = throw_ * smoothstep(0.6, 2.6, speed) * smoothstep(0.10, 0.45, s.y);
  if (power * 0.55 < r.z) { return; }
  let dir = s.zw / max(speed, 0.1);
  // steep rock turns the rush of water upwards
  let up = mix(1.0, 2.5, smoothstep(0.35, 1.0, length(g.xy))) * (0.5 + speed * 0.55);
  let side = vec2f(-dir.y, dir.x) * (r2.x - 0.5) * 1.3;
  let v2 = dir * speed * (0.55 + 0.7 * r2.y) + side;
  d.vel = vec3f(v2.x, up * (0.25 + r2.z * r2.z * 1.15), v2.y) * select(1.0, 0.55, mist);
  d.pos = vec3f(p.x, s.x + 0.05, p.y) + vec3f(r3.x - 0.5, r3.y * 0.4, r3.y - 0.5) * 0.25;
  d.life = 0.55 + 0.45 * r3.x;
  d.size = select(0.010 + 0.022 * r3.y * r3.y, 0.16 + 0.22 * r3.y, mist);
  drops[i] = d;
}
