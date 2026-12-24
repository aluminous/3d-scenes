// Copies probes into filterable volumes, filling probes that sit inside solid
// geometry from their open neighbours so nothing leaks dark. The nearest ones
// count; deep inside, light has come a long way and is weaker.
@group(1) @binding(0) var<storage, read> probes: array<vec4f>;
@group(1) @binding(1) var o0: texture_storage_3d<rgba16float, write>;
@group(1) @binding(2) var o1: texture_storage_3d<rgba16float, write>;
@group(1) @binding(3) var o2: texture_storage_3d<rgba16float, write>;

@compute @workgroup_size(4, 4, 4)
fn cs_copy(@builtin(global_invocation_id) id: vec3u) {
  let dim = vec3u(F.gi_dim.xyz);
  if (any(id >= dim)) { return; }
  let at = (id.x + dim.x * (id.y + dim.y * id.z)) * 4u;
  var r = probes[at];
  var g = probes[at + 1u];
  var b = probes[at + 2u];
  if (probes[at + 3u].x < 0.5) {
    r = vec4f(0.0); g = vec4f(0.0); b = vec4f(0.0);
    var w = 0.0;
    var s = 0;
    while (w == 0.0 && s < 3) {
      s++;
      for (var z = -1; z <= 1; z++) { for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
        let q = vec3i(id) + vec3i(x, y, z) * s;
        if (any(q < vec3i(0)) || any(q >= vec3i(dim))) { continue; }
        let u = vec3u(q);
        let k = (u.x + dim.x * (u.y + dim.y * u.z)) * 4u;
        let f = probes[k + 3u].x / f32(x * x + y * y + z * z + 1);
        if (f == 0.0) { continue; }
        r += probes[k] * f; g += probes[k + 1u] * f; b += probes[k + 2u] * f;
        w += f;
      } } }
    }
    let i = 1.0 / (max(w, 1e-4) * f32(s * s));
    r *= i; g *= i; b *= i;
  }
  textureStore(o0, id, r);
  textureStore(o1, id, g);
  textureStore(o2, id, b);
}
