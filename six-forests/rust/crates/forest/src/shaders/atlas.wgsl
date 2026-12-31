// Layers of the leaf pictures. Sprays grow, LEAF_FERN and so on: see `Leaf` in species.rs. LEAF_BLOSSOM is drawn, not photographed:
// r holds shade, and g marks the wood. These have fallen: sheets of four by four different leaves, and a single petal
const MAPLES = 12;
const SMALL = 13;    // birch, beech, willow and others
const NEEDLES = 14;
const PETAL = 15;
const MIXED = 23;    // oak, alder and others

// The middle of one of the leaves on a sheet. It is 0.12 from there to its edge
fn on_sheet(number: i32) -> vec2f { return (vec2f(f32(number % 4), f32(3 - number / 4)) + 0.5) / 4.0; }
