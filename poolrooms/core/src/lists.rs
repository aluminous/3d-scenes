//! What a chunk looks like to rays: lists of numbers for the graphics card. `world.wgsl` reads them.

use crate::finish::*;
use crate::solid::{stack, Solid};
use crate::tiles::*;

const SIDE: i32 = CHUNK;
/// Columns in the window that the graphics card knows, and chunks along its side.
pub const COLUMNS: u64 = (WINDOW * WINDOW) as u64;
pub const ACROSS: i32 = WINDOW / CHUNK;
/// Bytes of all lists together: the columns, what else is in them, and the coarse ones.
pub const BYTES: u64 = (COLUMNS + COLUMNS / 2 + COLUMNS / 64) * 16;
/// Places where light is known: 16 x 16 x 32 for each chunk, 24 bytes each.
pub const PROBES: usize = 16 * 16 * 32;
pub const PROBE_BYTES: u64 = PROBES as u64 * 24;
/// For a place within a wall.
const NOTHING: u32 = u32::MAX;
/// Every column has two paints: one for what is lower than this, and one for the rest.
pub const HALFWAY: i32 = 22;
/// What rays know of a paint is the colour of these, one after the other, and that many there are for all paints.
const PARTS: [Role; 4] = [Role::Floor, Role::Wall, Role::Ceiling, Role::PoolFloor];
pub const BOUNCES: usize = PAINTS as usize * PARTS.len();

pub struct Lists {
    /// Four words for each column, the lowest tile first.
    columns: Vec<[u32; 4]>,
    /// Two for each: what glows in it, and its two paints, see [`HALFWAY`].
    extras: Vec<[u32; 2]>,
    /// For 8 x 8 columns at a time: where any of them is solid.
    coarse: Vec<[u32; 4]>,
    /// The light at the start: none, or [`NOTHING`].
    pub dark: Vec<[u32; 6]>,
    /// The places where there can be light, for `spread`.
    pub open: Vec<u32>,
}

fn words(bits: u128) -> [u32; 4] {
    std::array::from_fn(|i| (bits >> (32 * i)) as u32)
}

/// Which of the places for chunks in the window is that of this one.
pub fn slot([x, z]: [i32; 2]) -> usize {
    (z.rem_euclid(ACROSS) * ACROSS + x.rem_euclid(ACROSS)) as usize
}

impl Lists {
    pub fn new(solid: &Solid) -> Self {
        let [x0, z0] = solid.at;
        let each = || (0..SIDE * SIDE).map(|i| (x0 + i % SIDE, z0 + i / SIDE));
        let columns: Vec<u128> = each().map(|(x, z)| solid.column(x, z)).collect();
        let extras = each().map(|(x, z)| extra(solid, x, z)).collect();
        let coarse = (0..64)
            .map(|i| {
                let (bx, bz) = (i % 8 * 8, i / 8 * 8);
                let any = (0..64).fold(0, |a, k| a | columns[((bz + k / 8) * SIDE + bx + k % 8) as usize]);
                words(any)
            })
            .collect();
        let mut dark = vec![[NOTHING; 6]; PROBES];
        let mut open = Vec::new();
        for (i, dark) in dark.iter_mut().enumerate() {
            let [x, z, y] = [i & 15, i >> 4 & 15, i >> 8].map(|n| n as i32 * 4);
            // it is where the corners of eight tiles meet, and takes the first that is not solid
            let free = (0..8).find(|k| {
                let [a, b, c] = [k & 1, k >> 1 & 1, k >> 2 & 1].map(|n| n - 1);
                let y = LOW + y + b;
                y >= LOW && solid.column(x0 + x + a, z0 + z + c) & stack(y, y + 1) == 0
            });
            if let Some(k) = free {
                *dark = [0; 6];
                open.push(i as u32 | (k as u32) << 13);
            }
        }
        Self { columns: columns.into_iter().map(words).collect(), extras, coarse, dark, open }
    }

    /// The parts of the list and where in it they go, in bytes, for a chunk in this slot.
    pub fn parts(&self, slot: usize) -> [(u64, &[u8]); 3] {
        let (slot, each) = (slot as u64, (SIDE * SIDE) as u64);
        [
            (slot * each * 16, bytemuck::cast_slice(&self.columns)),
            ((COLUMNS + slot * each / 2) * 16, bytemuck::cast_slice(&self.extras)),
            ((COLUMNS + COLUMNS / 2 + slot * each / 64) * 16, bytemuck::cast_slice(&self.coarse)),
        ]
    }
}

fn extra(solid: &Solid, x: i32, z: i32) -> [u32; 2] {
    let column = solid.column(x, z);
    let paint = |from: i32, to: i32| {
        let air = !column & stack(from, to);
        if air == 0 {
            0
        } else {
            u32::from(solid.paint_at([x, LOW + air.trailing_zeros() as i32, z]))
        }
    };
    let mut two = [paint(LOW, HALFWAY) << 24, paint(HALFWAY, HIGH) << 24];
    let mut found = 0;
    let mut y = LOW;
    while y < HIGH && found < 2 {
        let of = solid.cover_at([x, y, z]);
        let Cover::Light(glow) = cover(of) else {
            y += 1;
            continue;
        };
        let end = (y..HIGH).find(|&y| solid.cover_at([x, y, z]) != of).unwrap_or(HIGH);
        two[found] |= (u32::from(glow) + 1) | ((y - LOW) as u32) << 8 | ((end - LOW) as u32) << 16;
        found += 1;
        y = end;
    }
    two
}

/// What shaders know about finishes: `Tables` in `common.wgsl`.
pub fn tables() -> Vec<[f32; 4]> {
    let mut all = COLOURS.to_vec();
    all.extend(LAYOUTS);
    all.extend(GLOWS);
    for paint in paints() {
        for role in PARTS {
            let skin = paint.skins[role as usize];
            let [r, g, b, _] = COLOURS[skin.colour as usize];
            let [u, v, _, joint] = LAYOUTS[skin.layout as usize];
            let share = 1. - (1. - joint / u) * (1. - joint / v);
            all.push([r, g, b, 0.].map(|c| c * (1. - share) + JOINT * share));
        }
    }
    all
}
/// How much light the joints send back.
pub const JOINT: f32 = 0.4;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::{self, tests::fields};
    use crate::solid::cuboid;

    #[test]
    fn shaders_know_the_same_tables() {
        let (parts, size) = fields(&shaders::bake(), "Tables");
        let all = [0, COLOURS.len(), LAYOUTS.len(), GLOWS.len(), BOUNCES];
        let begins = all.iter().scan(0, |at, n| {
            *at += n * 16;
            Some(*at)
        });
        assert_eq!(parts.iter().map(|p| p.1).chain([size]).collect::<Vec<_>>(), begins.collect::<Vec<_>>());
        assert_eq!(size, tables().len() * 16);
    }

    #[test]
    fn rays_find_what_is_there() {
        let mut s = Solid::new([64, -128]);
        s.carve(cuboid([66, 1, -126], [100, 20, -100]), 5);
        s.carve(cuboid([66, 25, -126], [100, 40, -100]), 9);
        s.cover(cuboid([70, 20, -120], [72, 21, -118]), light(DAY));
        let l = Lists::new(&s);
        let i = (8 * SIDE + 6) as usize;
        assert_eq!(l.columns[i], words(!(stack(1, 20) | stack(25, 40))));
        assert_eq!(l.extras[i][0], (u32::from(DAY) + 1) | (52 << 8) | (53 << 16) | (5 << 24));
        assert_eq!(l.extras[i][1], 9 << 24);
        assert_eq!(l.coarse[8 + 1], words(!(stack(1, 20) | stack(25, 40))));
        assert_eq!(l.coarse[0], words(u128::MAX));
        // a place in a wall, and one in the room
        let at = |x: usize, y: usize, z: usize| ((y / 4) << 8) | ((z / 4) << 4) | (x / 4);
        assert_eq!(l.dark[at(48, 40, 8)][0], NOTHING);
        assert_eq!(l.dark[at(8, 40, 8)][0], 0);
        assert_eq!(l.open.len(), l.dark.iter().filter(|d| d[0] == 0).count());
        assert_eq!(slot([-1, 9]), 15);
        let ends: Vec<_> = l.parts(63).iter().map(|(at, bytes)| at + bytes.len() as u64).collect();
        assert_eq!(ends, [COLUMNS * 16, COLUMNS * 24, BYTES]);
    }
}
