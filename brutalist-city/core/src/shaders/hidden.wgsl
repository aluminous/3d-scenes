// How far one can see in every part of the picture, in tiles of two sizes. Whatever is farther away than that is hidden there.

/// Pixels across a small tile and a large one.
const SMALL = 8u;
const LARGE = 32u;

/// How many tiles there are across the picture and up.
fn tiles(size: u32) -> vec2u {
    return (vec2u(frame.size) + size - 1u) / size;
}

/// The list has all small tiles first, then the large ones.
fn number_of_tile(at: vec2u, size: u32) -> u32 {
    let small = tiles(SMALL);
    if size == SMALL {
        return at.y * small.x + at.x;
    }
    return small.x * small.y + at.y * tiles(LARGE).x + at.x;
}
