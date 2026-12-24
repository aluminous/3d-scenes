// Rocks, trunks and things made by hand in a shadow map: only their shape counts
@vertex
fn vs(@location(0) P: vec3f, @location(3) i0: vec4f, @location(4) i1: vec4f, @location(5) i2: vec4f, @location(6) i3: vec4f) -> @builtin(position) vec4f {
  return clip(F.vp*(mat4x4f(i0, i1, i2, vec4f(i3.xyz, 1.0))*vec4f(P*i3.w, 1.0)));
}
