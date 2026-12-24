// Grass, flowers and paving grow in square tiles. Only their numbers are sent; where everything stands is worked out from them.
struct Tile {
  // which one, which ring of detail
  tile: vec4i,
  // metres across, from and to what distance it is drawn, half width of a blade
  lod: vec4f,
  // height of a blade, how many joints it has
  lod2: vec4f,
}
@group(2) @binding(0) var<storage, read> tiles: array<Tile>;

// The first instance of a draw carries the number of its tile
fn tile_of(instance: u32) -> Tile {
  return tiles[instance >> 14u];
}

fn number_in(instance: u32) -> i32 {
  return i32(instance & 16383u);
}
