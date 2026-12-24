// The rocks on the page: they have been painted already, once for each pixel (`rock.wgsl`), and only take their place in the world
@group(2) @binding(0) var t_rocks: texture_2d<f32>;

struct Seen {
  @builtin(frag_depth) z: f32,
  @location(0) c: vec4f,
  @location(1) n: vec4f,
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(vec2f(vec2u((i << 1u) & 2u, i & 2u))*2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4f) -> Seen {
  let at = vec2i(pos.xy);
  let z = textureLoad(t_far, at, 0);
  if z == 1.0 {
    discard;
  }
  let g = put(textureLoad(t_rocks, at, 0).xyz, facing(textureLoad(t_laid, at, 0).x), 1.0);
  return Seen(z, g.c, g.n);
}
