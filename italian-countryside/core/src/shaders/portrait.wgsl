// Pictures of a tree from one side, as it is seen from far away.

struct View {
  right: vec4f,
  to: vec4f,    // towards the eye
  size: vec4f,  // height of the middle, half the side of the picture
};
@group(0) @binding(0) var<uniform> V: View;
@group(0) @binding(1) var t_leaf: texture_2d_array<f32>;
@group(0) @binding(2) var t_mat: texture_2d_array<f32>;
@group(0) @binding(3) var samp: sampler;
@group(0) @binding(4) var t_leaf_n: texture_2d_array<f32>;

struct VO {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) nrm: vec4f, // w: occlusion
  @location(2) tone: f32,
  @location(3) @interpolate(flat) layer: u32,
  @location(4) at: vec3f,
};

@vertex fn vs(@location(0) p: vec3f, @location(1) n: vec4f, @location(2) uv: vec2f, @location(3) mat: vec4f) -> VO {
  let q = vec3f(dot(p, V.right.xyz), p.y - V.size.x, dot(p, V.to.xyz)) / V.size.y;
  return VO(vec4f(q.x, q.y, 0.5 + q.z * 0.24, 1.0), uv, vec4f(n.xyz, mat.x), 0.66 + 0.68 * fract(mat.z * 7.13), u32(mat.w * 255.0 + 0.5) & 15u, p);
}

struct Out { @location(0) c: vec4f, @location(1) n: vec4f };

@fragment fn fs_leaf(i: VO) -> Out {
  let c = textureSample(t_leaf, samp, i.uv, i.layer);
  let m = textureSample(t_leaf_n, samp, i.uv, i.layer).xy * 2.0 - 1.0;
  // every leaf faces another way: where the picture's right and its down are
  let px = dpdx(i.at); let py = dpdy(i.at); let ux = dpdx(i.uv); let uy = dpdy(i.uv);
  let right = normalize((px * uy.y - py * ux.y) * sign(ux.x * uy.y - ux.y * uy.x) + vec3f(1e-9, 0.0, 0.0));
  let down = normalize((py * ux.x - px * uy.x) * sign(ux.x * uy.y - ux.y * uy.x) + vec3f(0.0, -1e-9, 0.0));
  if (c.a < 0.35) { discard; }
  let n = normalize(normalize(i.nrm.xyz) + (right * m.x - down * m.y) * 0.9);
  return Out(vec4f(c.rgb * sqrt(i.tone), 1.0), vec4f(n * 0.5 + 0.5, i.nrm.w));
}

@fragment fn fs_solid(i: VO) -> Out {
  let c = textureSample(t_mat, samp, i.uv * 16.0, i.layer);
  // as grey as the bark is near by, see things.wgsl, and darker, as a crown stands round it
  let b = c.rgb * c.rgb;
  let grey = mix(b, vec3f(dot(b, vec3f(0.2126, 0.7152, 0.0722))), 0.55) * vec3f(0.80, 0.70, 0.62) * mix(0.55, 1.15, c.a) * 0.62;
  return Out(vec4f(sqrt(grey), 1.0), vec4f(normalize(i.nrm.xyz) * 0.5 + 0.5, i.nrm.w * 0.7));
}
