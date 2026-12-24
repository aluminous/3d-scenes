// One of the starlings (`flock.wgsl` steers them)
struct Starling {
  at: vec3f,
  // where its wings are on their way up and down
  beat: f32,
  // metres a second
  way: vec3f,
  // how far it leans into its turn
  bank: f32,
}
