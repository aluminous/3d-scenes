// Shadow maps: the city as the sun sees it.
const PERIOD = 4096.0;
struct Light {
  view: mat4x4f,
  sun: vec3f,
  /// The eye, within the tile, when the map was planned.
  eye: vec3f,
}
@group(0) @binding(0) var<uniform> light: Light;

@vertex
fn cast_shadow(@builtin(vertex_index) vertex: u32, @location(0) g: u32) -> @builtin(position) vec4f {
  let q = table[first_row(g) + vertex * 2u];
  // relief on a wall that is turned from the sun lies in that wall's own shadow
  let facing = q.w >> 24u;
  if facing > 0u {
    let a = f32(facing - 1u) / 126.0 * 6.2831853;
    if dot(vec2f(sin(a), cos(a)), light.sun.xz) < 0.08 {
      return vec4f(2.0, 2.0, 2.0, 1.0);
    }
  }
  let p = light.view * vec4f(bitcast<vec3f>(q.xyz) + tile_of(g, light.eye), 1.0);
  return vec4f(p.x, -p.y, (p.z + p.w) * 0.5, p.w);
}
