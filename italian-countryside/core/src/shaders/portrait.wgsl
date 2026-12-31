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

struct VO {
  @builtin(position) pos: vec4f,
  @location(0) uv: vec2f,
  @location(1) nrm: vec4f, // w: occlusion
  @location(2) tone: f32,
  @location(3) @interpolate(flat) layer: u32,
};

@vertex fn vs(@location(0) p: vec3f, @location(1) n: vec4f, @location(2) uv: vec2f, @location(3) mat: vec4f) -> VO {
  let q = vec3f(dot(p, V.right.xyz), p.y - V.size.x, dot(p, V.to.xyz)) / V.size.y;
  return VO(vec4f(q.x, q.y, 0.5 + q.z * 0.24, 1.0), uv, vec4f(n.xyz, mat.x), 0.66 + 0.68 * fract(mat.z * 7.13), u32(mat.w * 255.0 + 0.5) & 15u);
}

struct Out { @location(0) c: vec4f, @location(1) n: vec4f };

@fragment fn fs_leaf(i: VO) -> Out {
  let c = textureSample(t_leaf, samp, i.uv, i.layer);
  if (c.a < 0.35) { discard; }
  return Out(vec4f(c.rgb * sqrt(i.tone), 1.0), vec4f(normalize(i.nrm.xyz) * 0.5 + 0.5, i.nrm.w));
}

@fragment fn fs_solid(i: VO) -> Out {
  let c = textureSample(t_mat, samp, i.uv * 16.0, i.layer);
  return Out(vec4f(c.rgb, 1.0), vec4f(normalize(i.nrm.xyz) * 0.5 + 0.5, i.nrm.w));
}
