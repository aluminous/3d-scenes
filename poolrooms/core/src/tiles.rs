//! The measure of everything. All that is built is a whole number of tiles long, wide and high, and stands on whole tiles.
//! So joints always meet at edges, tiles wrap around corners, and none is ever cut where a tiler would not cut it.
//! Lengths are in tiles unless a name says otherwise. `x` and `z` lie flat, `y` points up, and water stands at 0 everywhere.

/// One tile, in metres.
pub const TILE: f64 = 0.15;
/// Rooms are laid out in cells. Between two of them stands a wall as thick as [`WALL`], half of it in either cell.
pub const CELL: i32 = 16;
pub const WALL: i32 = 4;
/// What is built, lit and drawn in one piece.
pub const CHUNK: i32 = 64;
/// What is planned in one piece: a hall with its streets and side rooms.
pub const BLOCK: i32 = 256;
/// How much of the maze is there at a time. The graphics card counts tiles from 0 to this and then from 0 again.
pub const WINDOW: i32 = 512;

/// The lowest tile there is, and the first one that is too high. All that is under water fits into one word of 32 bits.
pub const LOW: i32 = -32;
pub const HIGH: i32 = 96;

/// Floors one walks on: just above the water, under some water, and one storey up.
pub const DECK: i32 = 1;
pub const WADE: i32 = -2;
pub const UPSTAIRS: i32 = 25;

/// Metres in tiles.
pub fn metres(m: f64) -> f64 {
    m / TILE
}
