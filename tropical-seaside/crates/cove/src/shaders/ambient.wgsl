// Ambient light: the environment projected to spherical harmonics.
@group(1) @binding(0) var t_env: texture_2d<f32>;
@group(1) @binding(1) var<storage, read_write> sh: array<vec4f, 9>;

@compute @workgroup_size(1)
fn cs_sh() {
  var a: array<vec3f, 9>;
  let nu = 40; let nv = 24;
  for (var j = 0; j < nv; j++) {
    let y = -1.0 + 2.0 * (f32(j) + 0.5) / f32(nv);
    let r = sqrt(1.0 - y * y);
    for (var i = 0; i < nu; i++) {
      let az = (f32(i) + 0.5) / f32(nu) * TAU;
      let d = vec3f(r * sin(az), y, -r * cos(az));
      var l: vec3f;
      if (y >= 0.0) { l = textureSampleLevel(t_env, s_rep, pano_uv(d), 2.0).rgb; }
      else {
        // light bounced up from sunlit sand and shallow water, dimmer straight below in the shade
        let e = F.key_col.rgb * max(F.key.y, 0.0) / PI + textureSampleLevel(t_env, s_rep, vec2f(0.5, 0.35), 5.0).rgb;
        l = e * mix(vec3f(0.34, 0.31, 0.25), vec3f(0.12, 0.115, 0.095), -y);
      }
      a[0] += l * 0.282095;
      a[1] += l * (0.488603 * d.y); a[2] += l * (0.488603 * d.z); a[3] += l * (0.488603 * d.x);
      a[4] += l * (1.092548 * d.x * d.y); a[5] += l * (1.092548 * d.y * d.z);
      a[6] += l * (0.315392 * (3.0 * d.z * d.z - 1.0)); a[7] += l * (1.092548 * d.x * d.z);
      a[8] += l * (0.546274 * (d.x * d.x - d.y * d.y));
    }
  }
  let w = 4.0 * PI / f32(nu * nv);
  let band = array<f32, 9>(1.0, 0.6667, 0.6667, 0.6667, 0.25, 0.25, 0.25, 0.25, 0.25); // cosine lobe, divided by pi
  for (var k = 0; k < 9; k++) { sh[k] = vec4f(a[k] * w * band[k], 0.0); }
}
