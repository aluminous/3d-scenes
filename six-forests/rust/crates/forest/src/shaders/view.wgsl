// Between the picture and the world
#include frame
// What lies at uv and depth z, relative to the camera
fn place(uv: vec2f, z: f32) -> vec3f {
  let q = F.inv * vec4f(uv * 2.0 - 1.0, z, 1.0);
  return q.xyz / q.w;
}
fn look(uv: vec2f) -> vec3f { return normalize(place(uv, 0.5)); }
// The texel under uv. Half-size passes look exactly between two texels; the nudge makes them all pick the same one
fn texel(uv: vec2f, size: vec2f) -> vec2i { return vec2i(clamp(floor(uv * size + 0.001), vec2f(0.0), size - 1.0)); }
