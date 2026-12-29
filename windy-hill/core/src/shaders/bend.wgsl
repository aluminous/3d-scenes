// Works out how the wind bends each flower near us. `bloom.wgsl` draws them
struct Bloom {
  // x, z, height, chance
  a: vec4f,
  // size, tint, how far open
  b: vec3f,
  bent: u32,
}
@group(1) @binding(0) var<storage, read_write> flowers: array<Bloom>;

@compute @workgroup_size(64)
fn bend(@builtin(global_invocation_id) id: vec3u) {
  // the last 64 may be more than there are
  if id.x < arrayLength(&flowers) {
    let f = flowers[id.x].a;
    flowers[id.x].bent = pack2x16snorm(sway(f.xy, f.w)*0.5);
  }
}
