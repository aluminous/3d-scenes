//! Who is about: how the twelve figures of body.rs dress for the weather, how they walk, what they carry.

use crate::builder::Builder;
use crate::clips::Clip::{self, *};
use crate::math::Rng;

/// How many figures there are.
pub const FIGURES: usize = 12;

/// What people have with them. Somebody's things are a set of these bits.
pub mod item {
    pub const BRIEFCASE: u8 = 1;
    pub const SHOPPER: u8 = 2;
    pub const TOTE: u8 = 4;
    pub const PACK: u8 = 8;
    pub const BROLLY: u8 = 16;
    pub const PHONE: u8 = 32;
    pub const CUP: u8 = 64;
    pub const COUNT: usize = 7;
}
use item::*;

/// How far away each level of detail lasts, in meters, for a figure and for each thing they carry.
pub const REACH: [f64; 4] = [9.5, 31., 62., 190.];
pub const ITEM_REACH: [[f64; 3]; item::COUNT] = {
    let (bag, brolly, small) = ([9., 34., 120.], [9., 34., 190.], [8., 20., 40.]);
    [bag, bag, bag, bag, brolly, small, small]
};

/// For each figure, ways to go about: how likely, which walk, which things.
const WAYS: [&[(f64, Clip, u8)]; FIGURES] = [
    // suit
    &[(4., Carry, BRIEFCASE), (3., Walk, 0), (1., Phone, PHONE), (2., Brisk, 0), (1., Pockets, 0)],
    // coat and scarf
    &[(5., Strap, TOTE), (3., Walk, 0), (2., Pockets, 0)],
    // hooded top
    &[(3., Pockets, PACK), (3., Phone, PHONE), (3., Walk, PACK), (1., Pockets, 0)],
    // dress
    &[(4., Easy, 0), (4., Strap, TOTE), (1., Phone, PHONE)],
    // T-shirt
    &[(4., Walk, 0), (3., Easy, PACK), (2., Phone, PHONE)],
    // knitted jumper
    &[(4., Easy, 0), (3., Strap, TOTE), (2., Carry, SHOPPER)],
    // elderly, in a cap
    &[(1., Old, 0)],
    // quilted jacket
    &[(3., Walk, 0), (3., Pockets, 0), (3., Carry, SHOPPER), (2., Walk, PACK)],
    // rolled sleeves
    &[(4., Walk, 0), (3., Carry, BRIEFCASE), (2., Pockets, 0), (1., Phone, PHONE)],
    // skirt and jacket
    &[(3., Easy, 0), (4., Strap, TOTE), (2., Carry, BRIEFCASE), (1., Brisk, 0)],
    // trench coat
    &[(4., Walk, 0), (3., Pockets, 0), (3., Carry, BRIEFCASE)],
    // loose trousers
    &[(4., Easy, 0), (3., Strap, TOTE), (3., Carry, SHOPPER)],
];

/// Who comes out in fair weather, and when it is cold or wet.
const FAIR: [usize; 20] = [0, 0, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 8, 8, 9, 9, 10, 11, 11, 7];
const COLD: [usize; 15] = [0, 1, 1, 1, 2, 2, 5, 6, 7, 7, 7, 10, 10, 10, 9];

fn pick<T: Copy>(list: &[T], r: f64) -> T {
    list[((r * list.len() as f64) as usize).min(list.len() - 1)]
}

/// How somebody of that figure goes about in the dry, and with which things. `q` is a random number.
pub fn ways(who: usize, q: f64) -> (Clip, u8) {
    let all = WAYS[who];
    let mut k = (q * 7.31).fract() * all.iter().map(|w| w.0).sum::<f64>();
    for &(share, clip, items) in all {
        k -= share;
        if k <= 0. {
            return (clip, items);
        }
    }
    (Walk, 0)
}

/// Somebody new: which figure, how they walk and what they have with them. `r` and `q` are random numbers.
pub fn dress(r: f64, q: f64, wet: bool, cold: bool) -> (usize, Clip, u8) {
    let who = if cold || wet { pick(&COLD, r) } else { pick(&FAIR, r) };
    let (clip, items) = if wet && q < 0.82 { (Brolly, BROLLY) } else { ways(who, q) };
    (who, clip, items)
}

/// Ways to stand about, for [`stander`].
pub const STAND: [(Clip, u8); 6] = [(Stand, 0), (Wait, 0), (Talk, 0), (Listen, 0), (Sip, CUP), (Read, PHONE)];

/// Sits somebody down here, at a table or not.
pub fn sitter(b: &mut Builder, rng: &mut Rng, at: [f64; 3], yaw: f64, table: bool) {
    let (r, s) = (rng.unit(), rng.unit());
    let who = pick(&FAIR, r);
    let long = matches!(who, 1 | 3 | 9 | 10);
    let clip = if table {
        if s < 0.6 || long { Table } else { Cross }
    } else if s < 0.42 || (s < 0.74 && long) {
        Sit
    } else if s < 0.74 {
        Cross
    } else {
        Lean
    };
    b.person(who, clip, 0, at, yaw, 0.96 + 0.07 * (r * 97.).fract(), s);
}

/// Somebody who leans on a railing.
pub fn leaner(b: &mut Builder, rng: &mut Rng, at: [f64; 3], yaw: f64) {
    let (r, s) = (rng.unit(), rng.unit());
    b.person(pick(&FAIR, r), Rest, 0, at, yaw, 0.97 + 0.06 * (r * 97.).fract(), s);
}

/// Somebody who stands about, in one of the ways of [`STAND`] or in any of them.
pub fn stander(b: &mut Builder, rng: &mut Rng, at: [f64; 3], yaw: f64, how: Option<usize>) {
    let (r, s) = (rng.unit(), rng.unit());
    let (clip, items) = how.map_or_else(|| pick(&STAND, rng.unit()), |how| STAND[how]);
    b.person(pick(&FAIR, r), clip, items, at, yaw, 0.95 + 0.09 * (r * 97.).fract(), s);
}
