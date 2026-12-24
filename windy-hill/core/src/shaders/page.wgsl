// The last passes work on the finished picture. Each binds only the textures it reads
struct V {
  @builtin(position) pos: vec4f,
  @location(0) U: vec2f,
}
@group(1) @binding(0) var t_col: texture_2d<f32>;
@group(1) @binding(1) var t_nrm: texture_2d<f32>;
@group(1) @binding(2) var t_dep: texture_depth_multisampled_2d;
@group(1) @binding(3) var t_src: texture_2d<f32>;
@group(1) @binding(4) var t_glow: texture_2d<f32>;
@group(1) @binding(5) var t_rays: texture_2d<f32>;
@group(1) @binding(6) var t_soft: texture_2d<f32>;
@group(1) @binding(7) var t_veil: texture_3d<f32>;

// one triangle over the whole page
@vertex
fn vs(@builtin(vertex_index) i: u32) -> V {
  let p = vec2f(vec2u((i << 1u) & 2u, i & 2u));
  return V(clip(vec4f(p*2.0 - 1.0, 0.0, 1.0)), p);
}

fn depth_at(u: vec2f) -> f32 {
  let p = clamp(vec2i(floor(u*F.res.xy)), vec2i(0), vec2i(F.res.xy) - 1);
  return textureLoad(t_dep, p, 0);
}

// metres in front of the camera
fn lin(z: f32) -> f32 {
  return 2.0*F.misc.x*F.misc.y/(F.misc.y + F.misc.x - (z*2.0 - 1.0)*(F.misc.y - F.misc.x));
}
