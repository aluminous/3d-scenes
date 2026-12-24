// Sunbeams: haze lit through gaps in the canopy, marched at half resolution.
@group(2) @binding(0) var g_depth: texture_depth_2d;
@group(2) @binding(1) var t_half: texture_2d<f32>;

@fragment fn fs_march(i: Full) -> @location(0) vec4f {
  let depth = textureLoad(g_depth, vec2i(i.uv * F.res.xy), 0);
  let ray = view_ray(i.uv); let len = length(ray); let d = ray / len;
  let far = min(lin_z(depth) * len, 90.0);
  let c = dot(d, F.key.xyz);
  let g = 0.68;
  let ph = (1.0 - g * g) / (4.0 * PI * pow(1.0 + g * g - 2.0 * g * c, 1.5)) * 0.8 + 0.2 / (4.0 * PI);
  let sun = F.key_col.rgb * ph * 2.4; // thin haze, lit generously
  let sky = ambient(vec3f(0.0, 1.0, 0.0)) * 0.25;
  let r = grain(i.pos.xy);
  let steps = SHAFT_STEPS;
  var l = vec3f(0.0); var tr = 1.0; var last = 0.0;
  for (var k = 0.0; k < steps; k += 1.0) {
    let a = (k + 1.0) / steps; let t1 = far * a * sqrt(a);
    let dt = t1 - last;
    let p = F.cam.xyz + d * (last + dt * r);
    last = t1;
    let puff = textureSampleLevel(t_noise, s_rep, (p.xz + p.y * 0.4 - F.wind.xy * F.cam.w * 0.6) * 0.031, 2.0).r;
    let dens = 0.0015 * exp(-max(p.y, 0.0) * 0.06) * (0.45 + 1.1 * puff);
    let s = shadow_hard(p);
    let st = exp(-dens * dt);
    l += tr * (1.0 - st) * (sun * s + sky);
    if (F.fire.w > 0.0) { let q = F.fire.xyz + vec3f(0.0, 0.5, 0.0) - p; l += tr * dens * dt * vec3f(1.0, 0.36, 0.085) * F.fire.w * 0.05 / (dot(q, q) + 0.4); }
    tr *= st;
  }
  return vec4f(l, tr);
}

// Upsample, preferring half-resolution texels at the same depth. Blended as: add rgb, scale by a.
@fragment fn fs_apply(i: Full) -> @location(0) vec4f {
  let n = vec2f(textureDimensions(t_half));
  let z0 = lin_z(textureLoad(g_depth, vec2i(i.pos.xy), 0));
  let q = i.uv * n - 0.5; let b = floor(q); let f = q - b;
  var s = vec4f(0.0); var w = 0.0;
  for (var k = 0; k < 4; k++) {
    let o = vec2f(f32(k & 1), f32(k >> 1u));
    let t = clamp(b + o, vec2f(0.0), n - 1.0);
    let z = lin_z(textureLoad(g_depth, vec2i((t + 0.5) / n * F.res.xy), 0));
    let bw = mix(1.0 - f.x, f.x, o.x) * mix(1.0 - f.y, f.y, o.y);
    let k2 = (bw + 1e-3) / (abs(1.0 / z - 1.0 / z0) * 60.0 + 0.02);
    s += textureLoad(t_half, vec2i(t), 0) * k2; w += k2;
  }
  return s / w;
}
