// Froxel fog: light shafts from the shadow maps, probe ambient, lamp halos.
@group(1) @binding(0) var shadow_t: texture_depth_2d_array;
@group(1) @binding(1) var gi0: texture_3d<f32>;
@group(1) @binding(2) var gi1: texture_3d<f32>;
@group(1) @binding(3) var gi2: texture_3d<f32>;
@group(1) @binding(4) var prev_t: texture_3d<f32>;
@group(1) @binding(5) var out_t: texture_storage_3d<rgba16float, write>;
struct Lamps { info: vec4f, col: vec4f, pos: array<vec4f, 32> };
@group(1) @binding(6) var<uniform> lamps: Lamps;

//#include shadow_lib
//#include gi_lib

fn slice_z(k: f32) -> f32 { return FOG_NEAR * pow(FOG_FAR / FOG_NEAR, k); }
fn hg(c: f32, g: f32) -> f32 { return (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5)); }

@compute @workgroup_size(4, 4, 4)
fn cs_scatter(@builtin(global_invocation_id) id: vec3u) {
  let dim = textureDimensions(out_t);
  if (any(id >= dim)) { return; }
  let fd = vec3f(dim);
  let fr = F.time.z % 64.0;
  let j = fract(vec3f(fr * 0.7548776662, fr * 0.5698402910, fr * 0.6180339887) + hash21(vec2f(id.xy) + f32(id.z) * 17.0));
  let uv = (vec2f(id.xy) + mix(vec2f(0.5), j.xy, 0.85)) / fd.xy;
  let z = slice_z((f32(id.z) + j.z) / fd.z);
  let ray = view_ray(uv);
  let p = F.cam.xyz + ray * z;
  let dir = normalize(ray);

  // ground mist, thinner with height, drifting in patches
  let h = max(p.y - F.fog.z, 0.0);
  let np = p.xz * 0.035 + vec2f(p.y * 0.05) - F.wind.xy * F.time.x * 0.010;
  let n = textureSampleLevel(noise_tex, samp_rep, np, 1.0).x * 0.65 + textureSampleLevel(noise_tex, samp_rep, np * 2.7 + 0.4, 1.0).x * 0.35;
  var dens = F.fog.x * (exp(-h * F.fog.y) * (0.35 + 1.5 * smoothstep(0.25, 0.80, n)) + 0.10);
  dens *= 1.0 - 0.72 * smoothstep(0.0, 26.0, offshore(p.xz)); // a breeze keeps the water clear

  let c = dot(dir, F.sun_dir.xyz);
  let ph = mix(hg(c, F.fog.w), hg(c, 0.12), 0.42);
  let s = shadow_fast(p, 0);
  var L = F.sun_col.rgb * (s * ph);
  L += gi_mean(p) * F.misc.x * 0.58;
  if (F.env.w > 0.001) {
    for (var k = 0; k < i32(lamps.info.x); k++) {
      let dl = lamps.pos[k].xyz - p;
      let d2 = dot(dl, dl);
      let rr = lamps.pos[k].w * lamps.pos[k].w;
      if (d2 < rr) { L += lamps.col.rgb * F.env.w * sq(1.0 - sq(d2 / rr)) / (d2 + 0.12) * 0.09 * (1.0 - 0.5 * F.env.y); } // rain washes the dust out
    }
  }
  var o = vec4f(L * dens, dens);

  // reproject last frame's volume
  let uvc = (vec2f(id.xy) + 0.5) / fd.xy;
  let pc = F.cam.xyz + view_ray(uvc) * slice_z((f32(id.z) + 0.5) / fd.z);
  let q = F.prev_view_proj * vec4f(pc, 1.0);
  if (q.w > FOG_NEAR && F.misc.z > 0.5) {
    let pu = vec3f(to_uv(q), log(q.w / FOG_NEAR) / log(FOG_FAR / FOG_NEAR));
    if (all(pu > vec3f(0.0)) && all(pu < vec3f(1.0))) {
      let old = textureSampleLevel(prev_t, samp, pu, 0.0);
      o = mix(o, old, 0.90);
    }
  }
  textureStore(out_t, id, o);
}

@group(1) @binding(0) var in_t: texture_3d<f32>;
@group(1) @binding(1) var acc_t: texture_storage_3d<rgba16float, write>;
@compute @workgroup_size(8, 8, 1)
fn cs_integrate(@builtin(global_invocation_id) id: vec3u) {
  let dim = textureDimensions(acc_t);
  if (id.x >= dim.x || id.y >= dim.y) { return; }
  let fd = vec3f(dim);
  let len = length(view_ray((vec2f(id.xy) + 0.5) / fd.xy));
  var acc = vec3f(0.0);
  var T = 1.0;
  var z0 = 0.0;
  for (var k = 0u; k < dim.z; k++) {
    let z1 = slice_z((f32(k) + 1.0) / fd.z);
    let ds = (z1 - z0) * len;
    let s = textureLoad(in_t, vec3u(id.xy, k), 0);
    let t = exp(-s.a * ds);
    acc += T * (s.rgb - s.rgb * t) / max(s.a, 1e-6);
    T *= t;
    textureStore(acc_t, vec3u(id.xy, k), vec4f(acc, T));
    z0 = z1;
  }
}
