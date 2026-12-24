//! The painted map of the land.
use grow::world::{BCELL, BIOMES, BN, HALF, World};

const SNOW: f64 = 240.0;
const WATER: [f64; 3] = [52.0, 104.0, 112.0];

/// A square picture, `size` pixels and `span` metres across, as red, green, blue, alpha.
pub fn paint(world: &World, size: usize, span: f64) -> Vec<u8> {
    let countries = BIOMES.map(|biome| rgb(biome.color));
    let metres = |pixel: usize| (pixel as f64 / size as f64 - 0.5) * span;
    let mut picture = Vec::with_capacity(size * size * 4);
    for row in 0..size {
        for column in 0..size {
            let (x, z) = (metres(column), metres(row));
            let h = world.height_at(x, z);
            let color = if h < 0.0 {
                WATER.map(|c| c * (1.0 + h * 0.09).clamp(0.35, 1.0))
            } else {
                land(world, &countries, x, z, h)
            };
            picture.extend(color.map(|c| c.round().clamp(0.0, 255.0) as u8));
            picture.push(255);
        }
    }
    picture
}

/// "#rrggbb" as three numbers from 0 to 255.
fn rgb(hex: &str) -> [f64; 3] {
    let all = u32::from_str_radix(&hex[1..], 16).expect("a colour like #5a6b3c");
    [16, 8, 0].map(|shift| f64::from(all >> shift & 255))
}

/// Each country in its own colour, darker under trees, white on the heights, lit from the north-west.
fn land(world: &World, countries: &[[f64; 3]; 6], x: f64, z: f64, h: f64) -> [f64; 3] {
    let slope = world.height_at(x - 4.0, z - 4.0) - world.height_at(x + 4.0, z + 4.0);
    let light = (1.0 + slope * 0.055).clamp(0.45, 1.45);
    let shade = 1.0 - 0.32 * canopy(world, x, z);
    let snow = ((h - 85.0) / 50.0).clamp(0.0, 1.0);
    let mut sum = [0.0; 3];
    for (i, country) in countries.iter().enumerate() {
        let share = world.bio_at(x, z, i);
        for (total, c) in sum.iter_mut().zip(country) {
            *total += c * share;
        }
    }
    sum.map(|c| (c * shade * (1.0 - snow) + SNOW * snow) * light)
}

/// How densely the trees stand, 0 to 1.
fn canopy(world: &World, x: f64, z: f64) -> f64 {
    let cell = |metres: f64| (((metres + HALF) / BCELL).round() as usize).min(BN - 1);
    f64::from(world.bb[(cell(z) * BN + cell(x)) * 4 + 2]) / 255.0
}
