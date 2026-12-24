// Cascaded sun shadows. Expects `shadow_t: texture_depth_2d_array`.
fn cascade_at(p: vec3f, i: i32) -> vec3f {
  let c = F.cascades[i] * vec4f(p, 1.0);
  return vec3f(c.xy * vec2f(0.5, -0.5) + 0.5, c.z);
}
// Single tap, for fog, probes and particles. A map says nothing about points
// past its far end (z > 1), which a low sun puts well inside its outline.
fn shadow_fast(p: vec3f, first: i32) -> f32 {
  for (var i = first; i < 3; i++) {
    let c = cascade_at(p, i);
    if (all(c.xy > vec2f(0.01)) && all(c < vec3f(0.99, 0.99, 1.0))) {
      return textureSampleCompareLevel(shadow_t, samp_cmp, c.xy, i, c.z - 0.06 / F.cascade_info[i].y);
    }
  }
  return 1.0;
}
// Quarter-ish turn between the taps of a sunflower disc: the golden angle.
const TURN = mat2x2f(-0.7373689, 0.6754903, -0.6754903, -0.7373689);
fn sun_shadow(p: vec3f, n: vec3f, noise: f32) -> f32 {
  let ndl = sat(dot(n, F.sun_dir.xyz));
  let first = vec2f(cos(noise * TAU), sin(noise * TAU));
  for (var i = 0; i < 3; i++) {
    let info = F.cascade_info[i];
    let q = p + n * (info.x * (1.2 + 2.2 * (1.0 - ndl)));
    let c = cascade_at(q, i);
    let m = max(abs(c.x - 0.5), abs(c.y - 0.5));
    // dithered hand-over between cascades
    if (m > 0.485 - 0.05 * noise || c.z > 1.0) { continue; }
    let z = c.z - (0.010 + info.x * 1.2) / info.y;
    var dir = first;
    var rad = 1.6 * info.x;
#if PCSS
    // contact-hardening penumbra from the average blocker distance
    let dims = vec2f(textureDimensions(shadow_t));
    var bz = 0.0;
    var bn = 0.0;
    let sr = 0.16 / info.z;
    for (var k = 0; k < 6; k++) {
      let uv = c.xy + dir * (sqrt((f32(k) + 0.5) / 6.0) * sr);
      let d = textureLoad(shadow_t, vec2i(uv * dims), i, 0);
      if (d < z) { bz += d; bn += 1.0; }
      dir = TURN * dir;
    }
    if (bn < 0.5) { return 1.0; }
    rad = clamp((z - bz / bn) * info.y * F.sun_col.w, 1.3 * info.x, 0.22);
#endif
    let ru = rad / info.z;
    var s = 0.0;
    dir = first;
    for (var k = 0; k < SHADOW_TAPS; k++) {
      s += textureSampleCompareLevel(shadow_t, samp_cmp, c.xy + dir * (sqrt((f32(k) + 0.5) / f32(SHADOW_TAPS)) * ru), i, z);
      dir = TURN * dir;
    }
    return s / f32(SHADOW_TAPS);
  }
  return 1.0;
}
