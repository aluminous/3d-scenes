// Horizon-based ambient occlusion at half resolution, then a blur that stops at edges.
@group(1) @binding(0) var g_depth: texture_depth_2d;
@group(1) @binding(1) var g_nrm: texture_2d<f32>;
@group(1) @binding(2) var t_in: texture_2d<f32>;

fn pos_at(px: vec2i) -> vec3f {
  let q = clamp(px, vec2i(0), vec2i(F.res.xy) - 1);
  return world_at((vec2f(q) + 0.5) * F.res.zw, textureLoad(g_depth, q, 0)) - F.cam.xyz;
}

@fragment fn fs_ao(i: Full) -> @location(0) vec4f {
  let px = vec2i(i.uv * F.res.xy);
  let d = textureLoad(g_depth, px, 0);
  if (d <= 0.0) { return vec4f(1.0); }
  let z = lin_z(d);
  let p = world_at((vec2f(px) + 0.5) * F.res.zw, d) - F.cam.xyz;
  let n = oct_dec(textureLoad(g_nrm, px, 0).xy);
  let radius = clamp(0.35 + z * 0.04, 0.35, 9.0);
  let rpx = clamp(radius / z / (F.up.w * 2.0) * F.res.y, 4.0, 90.0);
  let rn = grain(i.pos.xy);
  let rn2 = fract(rn * 7.31 + 0.37);
  var occ = 0.0;
  let dirs = 4.0; let steps = 4.0;
  for (var a = 0.0; a < dirs; a += 1.0) {
    let th = (a + rn) / dirs * TAU;
    let dir = vec2f(cos(th), sin(th));
    var top = 0.12;
    for (var s = 0.0; s < steps; s += 1.0) {
      let t = (s + rn2 + 0.25) / steps;
      let q = pos_at(px + vec2i(dir * (t * t * rpx + 1.0)));
      let v = q - p; let l2 = dot(v, v);
      let c = dot(v, n) * inverseSqrt(l2 + 1e-6);
      let fall = sat(1.0 - l2 / (radius * radius));
      top = max(top, mix(0.12, c, fall));
    }
    occ += top - 0.12;
  }
  let ao = sat(1.0 - occ / dirs * 1.25);
  return vec4f(ao, 0.0, 0.0, 1.0);
}

@fragment fn fs_blur(i: Full) -> @location(0) vec4f {
  let n = vec2i(textureDimensions(t_in));
  let px = vec2i(i.pos.xy);
  let z0 = lin_z(textureLoad(g_depth, vec2i(i.uv * F.res.xy), 0));
  var s = 0.0; var w = 0.0;
  for (var y = -2; y <= 1; y++) { for (var x = -2; x <= 1; x++) {
    let q = clamp(px + vec2i(x, y), vec2i(0), n - 1);
    let z = lin_z(textureLoad(g_depth, vec2i((vec2f(q) + 0.5) / vec2f(n) * F.res.xy), 0));
    let k = exp(-abs(z - z0) / (0.02 * z0 + 0.02));
    s += textureLoad(t_in, q, 0).r * k; w += k;
  } }
  return vec4f(s / max(w, 1e-4), 0.0, 0.0, 1.0);
}
