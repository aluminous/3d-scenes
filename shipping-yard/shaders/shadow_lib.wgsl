// Cascaded sun shadows. Expects `shadow_t: texture_depth_2d_array`.
fn cascade_at(p: vec3f, i: i32) -> vec3f {
  let c = F.cascades[i] * vec4f(p, 1.0);
  return vec3f(c.xy * vec2f(0.5, -0.5) + 0.5, c.z);
}
// Single tap, for fog, probes and particles.
fn shadow_fast(p: vec3f, first: i32) -> f32 {
  for (var i = first; i < 3; i++) {
    let c = cascade_at(p, i);
    if (all(c.xy > vec2f(0.01)) && all(c.xy < vec2f(0.99))) {
      return textureSampleCompareLevel(shadow_t, samp_cmp, c.xy, i, c.z - 0.06 / F.cascade_info[i].y);
    }
  }
  return 1.0;
}
fn sun_shadow(p: vec3f, n: vec3f, noise: f32) -> f32 {
  let ndl = sat(dot(n, F.sun_dir.xyz));
  for (var i = 0; i < 3; i++) {
    let info = F.cascade_info[i];
    let q = p + n * (info.x * (1.2 + 2.2 * (1.0 - ndl)));
    let c = cascade_at(q, i);
    let m = max(abs(c.x - 0.5), abs(c.y - 0.5));
    // dithered hand-over between cascades
    if (m > 0.485 - 0.05 * noise) { continue; }
    let z = c.z - (0.010 + info.x * 1.2) / info.y;
    let phi = noise * TAU;
    var rad = 1.6 * info.x;
#if PCSS
    // contact-hardening penumbra from the average blocker distance
    let dims = vec2f(textureDimensions(shadow_t));
    var bz = 0.0;
    var bn = 0.0;
    let sr = 0.16 / info.z;
    for (var k = 0; k < 6; k++) {
      let r = sqrt((f32(k) + 0.5) / 6.0) * sr;
      let a = f32(k) * 2.39996 + phi;
      let uv = c.xy + vec2f(cos(a), sin(a)) * r;
      let d = textureLoad(shadow_t, vec2i(uv * dims), i, 0);
      if (d < z) { bz += d; bn += 1.0; }
    }
    if (bn < 0.5) { return 1.0; }
    rad = clamp((z - bz / bn) * info.y * F.sun_col.w, 1.3 * info.x, 0.22);
#endif
    let ru = rad / info.z;
    var s = 0.0;
    for (var k = 0; k < SHADOW_TAPS; k++) {
      let r = sqrt((f32(k) + 0.5) / f32(SHADOW_TAPS)) * ru;
      let a = f32(k) * 2.39996 + phi;
      s += textureSampleCompareLevel(shadow_t, samp_cmp, c.xy + vec2f(cos(a), sin(a)) * r, i, z);
    }
    return s / f32(SHADOW_TAPS);
  }
  return 1.0;
}
