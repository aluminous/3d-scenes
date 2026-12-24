//! Every tree, hedge and copse out to four kilometres. Each is a picture of one of the twelve far models (`geometry.rs`).

use crate::fields::*;
use crate::isles;
use crate::land::*;
use crate::math::*;

/// The plants of one sector, so that whole groves can be skipped.
pub struct Grove {
    /// Eight numbers to a plant: x, height of its foot, z, its own height, which picture (16 more: turned round),
    /// chance, and how the ground falls to the east and to the south.
    pub plants: Vec<f32>,
    /// Near enough to throw a shadow on the ground.
    pub near: bool,
}

pub const PLANT: usize = 8;
const SECTORS: usize = 20;

struct Sower {
    rng: Rng,
    /// Near ones, then far ones, by bearing.
    groves: Vec<Vec<f32>>,
}

/// Rows of the pictures: single trees, shrubs, runs of hedge, copses.
const TREE: f64 = 0.;
const SHRUB: f64 = 4.;
pub const HEDGE: f64 = 6.;
pub const COPSE: f64 = 8.;

impl Sower {
    /// A picture out of `n` that begin with `first`.
    fn one_of(&mut self, first: f64, n: u32) -> f64 {
        first + f64::from(self.rng.below(n))
    }

    fn put(&mut self, at: V3, height: f64, picture: f64, near: bool, slope: [f64; 2]) {
        let sector = ((at[2].atan2(at[0]) / TAU + 0.5) * SECTORS as f64).floor() as usize % SECTORS;
        let turned = if self.rng.next() < 0.5 { 16. } else { 0. };
        let chance = f64::from(self.rng.below(8)) + self.rng.next() * 0.98;
        if isles::there(at[0], at[2]) {
            return;
        }
        let grove = &mut self.groves[if near { sector } else { SECTORS + sector }];
        grove.extend([at[0], at[1], at[2], height, picture + turned, chance, slope[0], slope[1]].map(|v| v as f32));
    }

    /// Visits a grid of places between two distances, each moved a little by chance.
    fn scan(&mut self, from: f64, to: f64, step: f64, visit: impl Fn(&mut Self, f64, f64, f64)) {
        let n = (to / step).ceil() as i32;
        for j in -n..=n {
            for i in -n..=n {
                let x = (f64::from(i) + self.rng.next() - 0.5) * step;
                let z = (f64::from(j) + self.rng.next() - 0.5) * step;
                let r = hypot(x, z);
                if r >= from && r <= to {
                    visit(self, x, z, r);
                }
            }
        }
    }
}

/// Where something can grow. The crest beyond Sea slope stays bare, and the islands have plants of their own.
fn ground(x: f64, z: f64) -> Option<f64> {
    let y = raw(x, z);
    let bare = y < SEA + 3.5
        || past_cliff(x, z) > -11.
        || x > 520. && z < -1700.
        || x > 300. && z < -190. && z > -560. && x < 680.;
    (!bare).then_some(y)
}

/// Every hedge has a bank with something on it, or none.
fn banked(f: &Field) -> bool {
    h3(f.id[0].min(f.across[0]), f.id[1].min(f.across[1]), 3, 9)[0] >= 0.12
}

pub fn country() -> Vec<Grove> {
    let mut s = Sower { rng: Rng::new(31), groves: vec![Vec::new(); 2 * SECTORS] };
    // near: single trees in the woods, hedges along the fields, thorn on the open slopes
    s.scan(428., 1650., 14., |s, x, z, r| {
        if river(x, z) < 15. {
            return;
        }
        let f = field(x, z);
        let row = noise(x / 95., z / 95., 65, 0);
        let tree = wood(x, z, &f) > 0.5 && s.rng.next() < 0.90;
        let hedge = !tree && banked(&f) && f.edge < 7. && r > 520. && row > 0.34;
        if !tree && !hedge {
            let share = if r < 760. { 0.034 * sstep(0.50, 0.66, noise(x / 130., z / 130., 64, 0)) } else { 0.0040 };
            if s.rng.next() >= share {
                return;
            }
        }
        let Some(y) = ground(x, z) else { return };
        let slope = [raw(x + 5., z) - y, raw(x, z + 5.) - y].map(|v| clamp(v / 5., -0.6, 0.6));
        let big = mix(1., 1.45, noise(x / 210., z / 210., 66, 0));
        // how far its foot is sunk, its height, its picture
        let (sunk, height, picture) = if tree {
            (0.3, (10. + s.rng.next() * 7.) * big, s.one_of(TREE, 4))
        } else if hedge {
            if row > 0.60 && s.rng.next() < 0.8 {
                (0.2, (8. + s.rng.next() * 6.) * big, s.one_of(TREE, 4))
            } else {
                let height = 2.4 + s.rng.next() * 2.2;
                let first = if s.rng.next() < 0.55 { HEDGE } else { SHRUB };
                (0.3, height, s.one_of(first, 2))
            }
        } else if s.rng.next() < 0.5 {
            (0.2, 2. + s.rng.next() * 2.4, s.one_of(SHRUB, 2))
        } else {
            (0.2, (6. + s.rng.next() * 7.) * big, s.one_of(TREE, 4))
        };
        s.put([x, y - sunk, z], height, picture, true, slope);
    });
    // middle distance: copses
    s.scan(1650., 3600., 31., |s, x, z, r| {
        if s.rng.next() < sstep(2300., 3600., r) * 0.85 {
            return;
        }
        let f = field(x, z);
        let tree = wood(x, z, &f) > 0.5;
        let hedge = !tree && banked(&f) && f.edge < 14. && noise(x / 160., z / 160., 65, 0) > 0.50;
        if !tree && !hedge || river(x, z) < 20. {
            return;
        }
        let Some(y) = ground(x, z) else { return };
        if tree {
            let height = 13. + s.rng.next() * 7.;
            let picture = s.one_of(COPSE, 4);
            s.put([x, y - 0.5, z], height, picture, false, [0.; 2]);
        } else {
            let height = if s.rng.next() < 0.3 { 11. + s.rng.next() * 4. } else { 4. + s.rng.next() * 3. };
            let picture = if s.rng.next() < 0.3 { s.one_of(COPSE, 4) } else { s.one_of(HEDGE, 2) };
            s.put([x, y - 0.4, z], height, picture, false, [0.; 2]);
        }
    });
    s.groves
        .into_iter()
        .enumerate()
        .filter(|(_, plants)| !plants.is_empty())
        .map(|(k, plants)| Grove { plants, near: k < SECTORS })
        .chain([Grove { plants: isles::plants(), near: false }])
        .collect()
}
