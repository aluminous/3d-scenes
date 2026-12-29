fn grow(U: Tile, ii: i32) {
  let r = rnd3(vec3i(ii + 4242, U.tile.x + 4096, U.tile.y*8 + 32768));
  let p = (vec2f(U.tile.xy) + r.xy)*U.lod.x;
  if abs(p.x) > HALF - 3.0 || abs(p.y) > HALF - 3.0 {
    return;
  }
  let hg = h_grad(p);
  let d = eye_to(p, hg.x);
  let root = vec3f(p.x, hg.x, p.y);
  if d > U.lod.z || !in_sight(root, 0.5) {
    return;
  }
  let mk = mask4(p);
  if mk.y < 0.06 {
    return;
  }
  let w = rough_path(p, mk);
  if w < 0.62 {
    return;
  }
  let zone = max(sstep(2.3, 1.0, w), sstep(1.5, 0.2, mk.y))*0.85 + 0.5*sstep(0.62, 0.72, nz(p/7.0).z);
  if r.z > zone*sstep(0.36, 0.50, nz(p/5.0 + 0.4).x) {
    return;
  }
  if w < 1.4 && on_slab(p) > 0.3 {
    return;
  }
  let s = rnd3(vec3i(ii + 99, U.tile.x + 31, U.tile.y + 817));
  let pick = nz(p/6.0 + 0.7).x + (s.x - 0.5)*0.25;
  let kind = select(select(2u, 1u, pick < 0.62), 0u, pick < 0.45);
  let sz = (0.75 + 0.6*s.y)*sstep(U.lod.z, U.lod.z*0.75, d);
  let lit = shadow_at(root + vec3f(0.0, 0.08, 0.0))*mix(0.25, 1.0, cloud_shade_v(p));
  let number = u32(ii) | (u32(U.tile.x + 2048) << 8u) | (u32(U.tile.y + 2048) << 20u);
  let push_ = pack2x16float(wind_at(p).xy + stirred(p).xy);
  keep(U, Grown(vec4u(bitcast<vec3u>(root), number), vec4u(bitcast<u32>(sz), push_, kind, bitcast<u32>(lit))));
}

@compute @workgroup_size(64)
fn sow_weed(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) k: u32) {
  sow(id.x, k);
}
