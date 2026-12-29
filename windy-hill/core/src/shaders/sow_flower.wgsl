fn grow(U: Tile, ii: i32) {
  let r = rnd3(vec3i(ii + 31337, U.tile.x + 4096, U.tile.y*8 + 32768 + U.tile.z));
  let p = (vec2f(U.tile.xy) + r.xy)*U.lod.x;
  if abs(p.x) > HALF - 4.0 || abs(p.y) > HALF - 4.0 {
    return;
  }
  let hg = h_grad(p);
  let d = eye_to(p, hg.x);
  var win = 1.0 - sstep(U.lod.z*0.85, U.lod.z, d);
  if U.lod.y < 0.01 {
    // closer than that they are real flowers
    win *= sstep(6.0, 6.9, d);
  } else {
    win *= sstep(U.lod.y*0.85, U.lod.y + 0.01, d);
  }
  if win < 0.02 || !in_sight(vec3f(p.x, hg.x, p.y), 1.6) {
    return;
  }
  let a = nz(p/31.0);
  let b = nz(p/12.0 + 0.21);
  let red = sstep(0.50, 0.64, a.z*0.6 + b.x*0.4);
  let wht = sstep(0.57, 0.72, a.x*0.55 + b.z*0.45);
  var kind = select(select(select(-1, 1, r.z > 1.0 - wht*0.45), 0, r.z < red*0.75), -1, U.lod.y < 0.01 && ii >= 220);
  // the poppy field
  let dr = sstep(9.5, 9.5*0.45, distance(p, POPPIES));
  if U.lod.y < 0.01 && kind < 0 && dr > 0.0 && fract(r.z*7.13) < dr*0.85 {
    kind = select(1, 0, fract(r.z*31.7) < 0.66);
  }
  if kind < 0 {
    return;
  }
  let mk = mask_at(p);
  if mk.x < 1.5 || mk.y < 0.4 || bare(p, hg) {
    return;
  }
  let s = rnd3(vec3i(ii + 555, U.tile.x + 9, U.tile.y + U.tile.z*64 + 777));
  let w = sway(p, s.z);
  let h = (0.34 + 0.30*s.x)*(0.7 + 0.6*nz(p/3.3).x)*win*(1.0 + 0.35*dr);
  let c = vec3f(p.x, hg.x + h, p.y) + vec3f(w.x, -dot(w, w)*0.5, w.y)*h;
  let sz = max(U.lod.w*(0.7 + 0.6*s.y), d*F.right.w/F.mist.z*1.1)*win;
  let poppy = mix(vec3f(0.90, 0.24, 0.12), vec3f(0.97, 0.55, 0.14), step(0.68, s.y));
  let daisy = mix(vec3f(0.98, 0.97, 0.92), vec3f(0.98, 0.86, 0.30), step(0.80, s.y));
  let lit = shadow_at(c)*mix(0.3, 1.0, cloud_shade_v(p));
  let color = pack_color(light(select(daisy, poppy, kind == 0), lit));
  keep(U, Grown(vec4u(bitcast<vec3u>(c), bitcast<u32>(sz)), vec4u(color, bitcast<vec2u>(vec2f(f32(kind), s.z*6.28)), 0u)));
}

@compute @workgroup_size(64)
fn sow_flower(@builtin(workgroup_id) id: vec3u, @builtin(local_invocation_index) k: u32) {
  sow(id.x, k);
}
