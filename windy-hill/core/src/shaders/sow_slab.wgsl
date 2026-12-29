fn grow(U: Tile, ii: i32) {
  let id = U.tile.xy*vec2i(5, 10) + vec2i(ii % 5, ii/5);
  let C = (vec2f(id) + 0.5 + (h3(vec3i(id, 0), 3).xy - 0.5)*0.85)*SA;
  let d = distance(C, F.cam.xz);
  if d > NEAR3D || !in_sight(vec3f(C.x, h_grad(C).x, C.y), 0.8) {
    return;
  }
  var h: f32;
  var r: vec3f;
  if laid(id, SA, 3, &h, &r) < 0.5 {
    return;
  }
  let ty = mask4(C).z;
  let H = mix(0.030, 0.125, ty)*h*sstep(NEAR3D, NEAR3D*0.78, d);
  keep(U, Grown(vec4u(vec2u(id), bitcast<vec2u>(C)), vec4u(bitcast<vec2u>(vec2f(H, ty)), 0u, 0u)));
}

@compute @workgroup_size(64)
fn sow_slab(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) k: u32) {
  sow(id.x, k);
}
