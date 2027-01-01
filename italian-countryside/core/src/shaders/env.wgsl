// Low-resolution sky for reflections, and the ambient light as spherical harmonics.
@group(1) @binding(0) var t_sky: texture_2d<f32>;
@group(1) @binding(1) var out_env: texture_storage_2d_array<rgba16float, write>;
@group(1) @binding(2) var<storage, read_write> sh: array<vec4f, 9>;

fn sky(d: vec3f) -> vec3f { return clouded(textureSampleLevel(t_sky, s_rep, sky_uv(d), 0.0).rgb, d, 0.04); }

@compute @workgroup_size(8, 8, 1)
fn cs_env(@builtin(global_invocation_id) id: vec3u) {
  let n = vec2f(textureDimensions(out_env).xy);
  textureStore(out_env, id.xy, 0, vec4f(sky(env_dir((vec2f(id.xy) + 0.5) / n)), 1.0));
}

@compute @workgroup_size(1)
fn cs_sh() {
  var a: array<vec3f, 9>;
  let nu = 48; let nv = 32;
  // what the land sends back up: sunlit grass, dry stalks and pale tracks, less of it straight down, where it is shaded
  var zenith = vec3f(0.0);
  for (var i = 0; i < 16; i++) { zenith += sky(env_dir(vec2f((f32(i) + 0.5) / 16.0, 0.62))) / 16.0; }
  let e = F.sun_col.rgb * max(F.sun.y, 0.0) / PI + zenith;
  for (var j = 0; j < nv; j++) {
    let y = -1.0 + 2.0 * (f32(j) + 0.5) / f32(nv);
    let r = sqrt(1.0 - y * y);
    for (var i = 0; i < nu; i++) {
      let az = (f32(i) + 0.5) / f32(nu) * TAU;
      let d = vec3f(r * sin(az), y, -r * cos(az));
      var l = e * mix(vec3f(0.135, 0.140, 0.062), vec3f(0.060, 0.062, 0.030), -y);
      if (y >= 0.0) { l = sky(d); }
      a[0] += l * 0.282095;
      a[1] += l * (0.488603 * d.y); a[2] += l * (0.488603 * d.z); a[3] += l * (0.488603 * d.x);
      a[4] += l * (1.092548 * d.x * d.y); a[5] += l * (1.092548 * d.y * d.z);
      a[6] += l * (0.315392 * (3.0 * d.z * d.z - 1.0)); a[7] += l * (1.092548 * d.x * d.z);
      a[8] += l * (0.546274 * (d.x * d.x - d.y * d.y));
    }
  }
  let w = 4.0 * PI / f32(nu * nv);
  for (var k = 0; k < 9; k++) {
    // cosine lobe, divided by pi
    let band = select(select(0.25, 0.6667, k < 4), 1.0, k == 0);
    sh[k] = vec4f(a[k] * w * band, 0.0);
  }
}
