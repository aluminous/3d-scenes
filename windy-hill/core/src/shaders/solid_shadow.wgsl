// Rocks, trunks and things made by hand in a shadow map: only their shape counts
@vertex
fn vs(@location(0) P: vec3f, @location(3) i0: vec4f, @location(4) i1: vec4f, @location(5) i2: vec4f, @location(6) i3: vec4f) -> @builtin(position) vec4f {
  let p = P*i3.w;
  return clip(F.vp*vec4f(i0.xyz*p.x + i1.xyz*p.y + i2.xyz*p.z + i3.xyz, 1.0));
}
