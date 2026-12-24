// A bolt of lightning, hidden by hills and trees in front of it
#include frame
#include behind
struct Bolt { @builtin(position) pos: vec4f, @location(0) p: vec3f }
@vertex fn vs_bolt(@location(0) p: vec3f) -> Bolt { return Bolt(F.view_proj * vec4f(p, 1.0), p - F.cam); }
@fragment fn fs_bolt(v: Bolt) -> @location(0) vec4f {
  if (length(v.p) > scene_distance(v.pos)) { discard; }
  return vec4f(vec3f(0.75, 0.85, 1.3) * 26.0 * F.bolt, 0.0);
}
