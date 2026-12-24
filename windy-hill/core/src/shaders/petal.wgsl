// Something that flies in the wind (`drift.wgsl` moves it)
struct Petal {
  at: vec3f,
  // seconds until it is gone. 0: it lies somewhere, unseen
  left: f32,
  // metres a second
  way: vec3f,
  // 0 petal of a poppy, 1 of a daisy, 2 seed, 3 blade of grass, 4 leaf; 8 more: it floats on the tarn
  kind: u32,
}
