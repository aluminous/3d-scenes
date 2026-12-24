// Layers of the leaf pictures, as in species.rs. Sprays of these grow...
const CYPRESS = 4;
const BLOSSOM = 5;   // drawn, not photographed: r holds shade, and g marks the wood
const FERN = 6;
const SHRUB = 7;
const MOSS = 8;
const REED = 9;
const FLOWER = 10;
const LILY = 11;
const PINE = 16;
const WILLOW = 19;
// ...and these have fallen: sheets of four by four different leaves, and a single petal
const MAPLES = 12;
const SMALL = 13;    // birch, beech, willow and others
const NEEDLES = 14;
const PETAL = 15;
const MIXED = 23;    // oak, alder and others

// The middle of one of the leaves on a sheet. It is 0.12 from there to its edge
fn on_sheet(number: i32) -> vec2f { return (vec2f(f32(number % 4), f32(3 - number / 4)) + 0.5) / 4.0; }
