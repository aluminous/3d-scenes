// Half-resolution ground-truth AO, then a small depth-aware blur.
@group(1) @binding(0) var depth_t: texture_depth_2d;
@group(1) @binding(1) var g1_t: texture_2d<f32>;

fn vpos(px: vec2i) -> vec3f { // view space, +z toward the scene
  let uv = (vec2f(px) + 0.5) * F.size.zw;
  let z = lin_depth(textureLoad(depth_t, px, 0));
  let ndc = vec2f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0) - F.jitter.xy;
  return vec3f(ndc.x * F.right.w, ndc.y * F.up.w, 1.0) * z;
}

@fragment fn fs_ao(i: FsQuad) -> @location(0) vec4f {
  let full = vec2i(F.size.xy) - 1;
  let px = min(vec2i(i.pos.xy) * 2, full);
  let d = textureLoad(depth_t, px, 0);
  if (d <= 0.0) { return vec4f(1.0, 1.0, 0.0, 0.0); }
  let p = vpos(px);
  let z = p.z;
  let packz = sqrt(min(z, 200.0) / 200.0);
  if (z > 70.0) { return vec4f(1.0, packz, 0.0, 0.0); }
  let nw = oct_dec(textureLoad(g1_t, px, 0).xy);
  let n = vec3f(dot(nw, F.right.xyz), dot(nw, F.up.xyz), dot(nw, F.fwd.xyz));
  let v = normalize(-p);
  let radius = 0.85;
  let rpx = clamp(radius / (z * F.up.w) * F.size.y * 0.5, 5.0, 110.0);
  let n1 = ign(i.pos.xy);
  let n2 = fract(n1 * 7.13 + 0.37);
  var vis = 0.0;
  let slices = AO_SLICES;
  let steps = 4;
  for (var s = 0; s < slices; s++) {
    let phi = (f32(s) + n1) * PI / f32(slices);
    let om = vec2f(cos(phi), sin(phi));
    let dir = vec3f(om, 0.0);
    let ort = dir - v * dot(dir, v);
    let axis = normalize(cross(ort, v));
    let pn = n - axis * dot(n, axis);
    let ln = max(length(pn), 1e-4);
    let sgn = sign(dot(ort, pn));
    let cn = sat(dot(pn, v) / ln);
    let na = sgn * acos(cn);
    var hz = vec2f(cos(na - PI * 0.5), cos(na + PI * 0.5));
    let low = hz;
    for (var k = 0; k < steps; k++) {
      let t = (f32(k) + n2) / f32(steps);
      let off = om * vec2f(1.0, -1.0) * max(t * t * rpx, 1.5 + f32(k));
      for (var e = 0; e < 2; e++) {
        let sg = select(-1.0, 1.0, e == 1);
        let sp = vpos(clamp(px + vec2i(round(off * sg)), vec2i(0), full));
        let dv = sp - p;
        let len = max(length(dv), 1e-4);
        let w = sat(1.0 - sq(len / radius));
        let c = mix(select(low.x, low.y, e == 1), dot(dv / len, v), w);
        if (e == 1) { hz.y = max(hz.y, c); } else { hz.x = max(hz.x, c); }
      }
    }
    let h0 = na + clamp(-acos(clamp(hz.x, -1.0, 1.0)) - na, -PI * 0.5, PI * 0.5);
    let h1 = na + clamp(acos(clamp(hz.y, -1.0, 1.0)) - na, -PI * 0.5, PI * 0.5);
    let sn = sin(na);
    let a0 = 0.25 * (cn + 2.0 * h0 * sn - cos(2.0 * h0 - na));
    let a1 = 0.25 * (cn + 2.0 * h1 * sn - cos(2.0 * h1 - na));
    vis += ln * (a0 + a1);
  }
  let a = pow(sat(vis / f32(slices)), 1.25);
  return vec4f(a, packz, 0.0, 0.0);
}

@group(1) @binding(2) var src_t: texture_2d<f32>;
@fragment fn fs_blur(i: FsQuad) -> @location(0) vec4f {
  let px = vec2i(i.pos.xy);
  let mx = vec2i(textureDimensions(src_t)) - 1;
  let c = textureLoad(src_t, px, 0).xy;
  var s = c.x;
  var w = 1.0;
  for (var j = -2; j <= 2; j++) {
    for (var k = -2; k <= 2; k++) {
      if (j == 0 && k == 0) { continue; }
      let t = textureLoad(src_t, clamp(px + vec2i(k, j), vec2i(0), mx), 0).xy;
      let ww = exp(-abs(t.y - c.y) * 900.0 * (0.2 + 0.05 / max(c.y, 0.02)) * 0.2) * (1.0 - 0.13 * f32(abs(k) + abs(j)));
      s += t.x * ww;
      w += ww;
    }
  }
  return vec4f(s / w, c.y, 0.0, 0.0);
}
