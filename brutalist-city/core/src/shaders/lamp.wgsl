// The lamps of the street and of cars. The picture is cut into tiles, and each knows which of them matter to it.

struct Lamp {
    place: vec3f,       // of a car: the middle of what its headlights light
    reach: f32,         // how far from there the light goes
    light: vec3f,       // color and strength
    kind: f32,
}

/// Kinds from 4 up are the headlights of a car. The part behind the point says which way it drives.
const HEADLIGHTS = 3.5;
/// These shine downward.
const DOWNLIGHT = 2.5;

/// Pixels across a tile.
const TILE = 32;
/// A tile has a bit for every lamp, in so many numbers.
const WORDS = 13u;

@group(1) @binding(20) var<storage, read> lamps: array<Lamp>;
