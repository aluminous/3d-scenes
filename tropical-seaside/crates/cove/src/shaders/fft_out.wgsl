// Turn the transformed lines into textures: displacement, and slopes with their spread.
@group(1) @binding(0) var<storage, read> data: array<vec4f>;
@group(1) @binding(1) var out_d: texture_storage_2d_array<rgba16float, write>; // x, height, z, squeeze
@group(1) @binding(2) var out_s: texture_storage_2d_array<rgba16float, write>; // slope x, slope z, squared slope, foam
fn tile(c: u32) -> f32 { return array<f32, 3>(9.0, 41.0, 211.0)[c]; }
fn at(p: vec2u, c: u32) -> vec4f { let q = p % vec2u(N); return data[(c * N + q.y) * N + q.x]; }
@compute @workgroup_size(8, 8, 3)
fn main(@builtin(global_invocation_id) id: vec3u) {
  let c = id.z; let e = 2.0 * tile(c) / f32(N);
  let d = at(id.xy, c);
  let s = vec2f(at(id.xy + vec2u(1u, 0u), c).z - at(id.xy + vec2u(N - 1u, 0u), c).z,
                at(id.xy + vec2u(0u, 1u), c).z - at(id.xy + vec2u(0u, N - 1u), c).z) / e;
  textureStore(out_d, id.xy, i32(c), vec4f(d.x, d.z, d.y, d.w));
  textureStore(out_s, id.xy, i32(c), vec4f(s, dot(s, s), d.w));
}
