// Three flocks of birds that circle above the lake
#include common

fn flight(t: f32, flock: f32) -> vec3f {
  let a = t * 0.045 + flock * 2.1;
  let r = 150.0 + flock * 90.0;
  let height = 62.0 + flock * 20.0 + sin(a * 3.1) * 11.0;
  return vec3f(cos(a) * r + sin(a * 2.3) * 70.0, height, sin(a) * r + cos(a * 1.7) * 80.0);
}
struct Bird { @builtin(position) pos: vec4f }
@vertex fn vs_bird(@location(0) at: vec3f, @location(1) seed: vec4f) -> Bird {
  let flock = floor(seed.w * 3.0);
  let t = F.time + seed.x * 1.6;
  let middle = flight(t, flock);
  let ahead = normalize(flight(t + 0.4, flock) - middle);
  let side = normalize(cross(vec3f(0.0, 1.0, 0.0), ahead));
  let up = cross(ahead, side);
  let place = middle + side * (seed.y - 0.5) * 26.0 + up * (seed.z - 0.5) * 9.0
    + side * sin(F.time * 0.7 + seed.w * 30.0) * 1.4;
  // Beats its wings hard for a while, then almost glides
  let effort = 0.4 + 0.6 * smoothstep(-0.3, 0.4, sin(F.time * 0.6 + seed.z * 20.0));
  let beat = sin(F.time * (8.0 + seed.x * 3.0) + seed.y * 20.0) * effort;
  let p = at * 1.15;
  let span = abs(p.x);
  let lift = span * beat * 0.75 - span * span * beat * 0.2;
  return Bird(F.view_proj * vec4f(place + side * p.x + up * (p.y + lift) + ahead * p.z, 1.0));
}
@fragment fn fs_bird() -> @location(0) vec4f {
  return vec4f(0.03 * (F.amb[3].rgb * 2.0 + F.amb[2].rgb * 0.5 + F.sun * 0.12), 1.0);
}
