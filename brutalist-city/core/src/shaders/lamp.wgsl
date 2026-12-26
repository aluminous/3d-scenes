// The lamps of the street and of cars. The picture is cut into tiles, and each knows which of them matter to it.

/// Kinds from 4 up are the headlights of a car. The part behind the point says which way it drives.
const HEADLIGHTS = 3.5;
/// These shine downward.
const DOWNLIGHT = 2.5;

/// Pixels across a tile.
const TILE = 32;
/// A tile has a bit for every lamp, in so many numbers.
const WORDS = 13u;

/// Two for each lamp. First its place, or of a car the middle of what its headlights light, and how far from there the light goes.
/// Then its color with its strength, and its kind.
@group(1) @binding(20) var<storage, read> lamps: array<vec4f>;
