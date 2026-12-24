// Sunlight gathered by ripples: photons are refracted through the finest wave patch and counted
// where they land on a floor a little over a metre down.
@group(1) @binding(0) var t_slope: texture_2d_array<f32>;
@group(1) @binding(1) var<storage, read_write> bins: array<atomic<u32>>;
// the last step reads the bins through another bind group
@group(1) @binding(0) var<storage, read> counts: array<u32>;
@group(1) @binding(1) var out: texture_storage_2d_array<rgba16float, write>;

const TILE = 9.0;
const DEPTH = 1.1;

@compute @workgroup_size(8, 8, 1)
fn cs_clear(@builtin(global_invocation_id) id: vec3u) { atomicStore(&bins[id.y * M + id.x], 0u); }

fn down(l: vec3f, s: vec2f) -> vec2f {
  let r = refract(-l, normalize(vec3f(-s.x, 1.0, -s.y)), 1.0 / 1.33);
  return r.xz / max(-r.y, 0.2);
}

@compute @workgroup_size(8, 8, 1)
fn cs_splat(@builtin(global_invocation_id) id: vec3u) {
  let n = f32(M) * 2.0;
  let uv = (vec2f(id.xy) + 0.5) / n;
  let s = textureSampleLevel(t_slope, s_rep, uv, 0, 0.0).xy * 1.35;
  let l = normalize(vec3f(F.key.x, max(F.key.y, 0.25), F.key.z));
  let q = fract(uv + (down(l, s) - down(l, vec2f(0.0))) * DEPTH / TILE) * f32(M) - 0.5;
  let i = vec2i(floor(q)); let f = fract(q);
  for (var k = 0; k < 4; k++) {
    let o = vec2i(k & 1, k >> 1);
    let w = mix(1.0 - f.x, f.x, f32(o.x)) * mix(1.0 - f.y, f.y, f32(o.y));
    let c = vec2u((i + o + i32(M)) % i32(M));
    atomicAdd(&bins[c.y * M + c.x], u32(w * 256.0 + 0.5));
  }
}

@compute @workgroup_size(8, 8, 1)
fn cs_resolve(@builtin(global_invocation_id) id: vec3u) {
  var s = 0.0;
  for (var y = 0u; y < 3u; y++) { for (var x = 0u; x < 3u; x++) {
    let p = (id.xy + vec2u(x, y) + M - 1u) % M;
    s += f32(counts[p.y * M + p.x]) * f32((2u - (max(x, 1u) - min(x, 1u))) * (2u - (max(y, 1u) - min(y, 1u))));
  } }
  // four photons land on a texel of a flat sea
  textureStore(out, id.xy, 0, vec4f(s / (16.0 * 256.0 * 4.0), 0.0, 0.0, 1.0));
}
