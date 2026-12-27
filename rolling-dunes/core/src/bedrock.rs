//! What lies under the sand, and where it looks out. Most of a sand sea fills a basin, and nobody ever sees its floor. But here
//! and there a plate of layered sandstone rises to the surface. It lies a little tilted: on one side it dips under the sand
//! bit by bit, on the other it ends at a scarp, which wears back over the ages. It breaks along its joints and leaves stumps
//! standing in front of it: the farther out, the longer the weather has been at them, so the smaller and rarer they are.
//!
//! So rocks come in company, along a line that crosses the land, and where the sand is deep there are none.

use crate::rocks::Outcrop;

/// The bedrock of a land that goes round after `side` meters.
#[derive(Clone, Debug)]
pub struct Bedrock {
    pub side: f32,
    /// How large everything is here: 1 under the giants of a sand sea.
    pub size: f32,
    /// How often the scarp comes round to the east and north on its way across the land, and where it lies, 0 to 1.
    pub turns: [i32; 2],
    pub at: f32,
    /// How much of the scarp looks out of the sand: 0 none, 1 all of it.
    pub much: f32,
    pub seed: u32,
}

fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn hash(x: i32, y: i32, k: u32) -> f32 {
    crate::rocks::hash(x, y, k)
}

/// Smooth noise from -1 to 1 that begins anew after `round` numbers.
fn noise(x: f32, y: f32, round: i32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (soft(0., 1., x - i), soft(0., 1., y - j));
    let at = |a: i32, b: i32| hash((i as i32 + a).rem_euclid(round), (j as i32 + b).rem_euclid(round), k);
    let row = |b: i32| at(0, b) * (1. - u) + at(1, b) * u;
    (row(0) * (1. - v) + row(1) * v) * 2. - 1.
}

impl Bedrock {
    /// Some waves of about so many meters from one to the next, before they are made to fit the land.
    fn waves(&self, x: f32, y: f32, long: f32, k: u32) -> f32 {
        let round = (self.side / (long * self.size)).round().max(2.);
        noise(x / self.side * round, y / self.side * round, round as i32, self.seed.wrapping_mul(97).wrapping_add(k))
    }

    /// How far before the scarp a point is, in meters; behind it less than 0.
    pub fn before(&self, x: f32, y: f32) -> f32 {
        let [a, b] = self.turns.map(|t| t as f32);
        let long = self.side / a.hypot(b);
        // it winds, and where it was weaker bays have been cut into it
        let bent = self.size
            * (520. * self.waves(x, y, 2100., 1) + 230. * self.waves(x, y, 800., 2) + 90. * self.waves(x, y, 300., 3));
        let u = (a * x + b * y) / self.side - self.at + bent / long;
        (u - u.round()) * long
    }

    /// Which way the scarp runs, in degrees from x toward y.
    pub fn along(&self) -> f32 {
        let [a, b] = self.turns.map(|t| t as f32);
        a.atan2(-b).to_degrees()
    }

    /// How high the plate lies, against the floor of the hollows between the dunes, in meters.
    pub fn high(&self, x: f32, y: f32) -> f32 {
        let far = self.before(x, y) / self.size;
        let rises = 17. * self.waves(x, y, 1500., 5) + 8. * self.waves(x, y, 420., 6) + 34. * (self.much - 0.5);
        let plate = if far < 0. { 12. + far * 0.045 } else { 12. - 30. * soft(0., 90., far) - far * 0.012 };
        (plate + rises) * self.size
    }

    /// How rocky a place is: 0 where the sand is deep, 1 where stone lies everywhere under a thin cover.
    pub fn rocky(&self, x: f32, y: f32) -> f32 {
        soft(-13., 5., self.high(x, y) / self.size)
    }

    /// What of it stands above the sand, the largest first.
    pub fn outcrops(&self) -> Vec<Outcrop> {
        let mut all: Vec<Outcrop> = vec![];
        let l = self.size;
        // How far apart the points are where one may stand, and what stands there, if anything: half of its length and width and
        // its height
        type Kind = (f32, fn(&Bedrock, [f32; 2], f32, &mut dyn FnMut() -> f32) -> Option<([f32; 2], f32)>);
        let kinds: [Kind; 4] = [
            // the scarp itself, in pieces
            (230., |b, p, far, dice| {
                let crest = b.high(p[0], p[1]) / b.size + 30. * soft(0., 90., far);
                let there = far.abs() < 75. && crest > 2. + 12. * dice();
                there.then(|| {
                    ([70. + 95. * dice(), 24. + 22. * dice()], 24. + 0.75 * crest.min(36.) * (0.6 + 0.6 * dice()))
                })
            }),
            // stumps before it
            (210., |b, p, far, dice| {
                let near = (-(far - 80.) / 520.).exp();
                let there = far > 75. && dice() < near * soft(-34., -8., b.high(p[0], p[1]) / b.size);
                let wide = (18. + 34. * dice()) * (0.35 + 0.65 * near);
                there.then(|| ([wide * (1.1 + 0.9 * dice()), wide], wide * (0.55 + 0.55 * dice()) + 5.))
            }),
            // what is left of a higher layer behind it
            (150., |b, p, far, dice| {
                let there = far < -60. && dice() < 0.55 * soft(-3., 14., b.high(p[0], p[1]) / b.size);
                let wide = 9. + 17. * dice() * dice();
                there.then(|| ([wide * (1.2 + 1.3 * dice()), wide], wide * (0.5 + 0.4 * dice()) + 4.))
            }),
            // slabs that just look out
            (62., |b, p, _, dice| {
                let there = dice() < 0.36 * b.rocky(p[0], p[1]);
                let wide = 4. + 6. * dice();
                there.then(|| ([wide * (1.1 + dice()), wide], 1.5 + wide * (0.35 + 0.4 * dice())))
            }),
        ];
        for (kind, (apart, what)) in (0..).zip(kinds) {
            let n = (self.side / (apart * l)).round() as i32;
            let mut found = vec![];
            for i in 0..n * n {
                let (x, y) = (i % n, i / n);
                let mut k = self.seed.wrapping_mul(131).wrapping_add(1000 * (kind + 1));
                let mut dice = || {
                    k += 1;
                    hash(x, y, k)
                };
                let at = [x, y].map(|v| (v as f32 + 0.1 + 0.8 * dice()) * self.side / n as f32);
                let far = self.before(at[0], at[1]) / l;
                let Some((half, high)) = what(self, at, far, &mut dice) else { continue };
                // along the scarp, or along the joints that cross it
                let turned = if kind > 0 && dice() < 0.35 { 78. } else { 0. };
                let along = self.along() + turned + 26. * (dice() - 0.5);
                // it stands on the plate
                let top = l * high + 0.4 * self.high(at[0], at[1]).clamp(-8. * l, 20. * l);
                found.push(Outcrop { at, along, half: half.map(|v| v * l), top });
            }
            found.sort_by(|a, b| b.half[0].total_cmp(&a.half[0]));
            for o in found {
                let free = |b: &Outcrop| {
                    let d = [0, 1].map(|i| {
                        let d = o.at[i] - b.at[i];
                        d - (d / self.side).round() * self.side
                    });
                    let (s, c) = b.along.to_radians().sin_cos();
                    let own = 0.8 * (o.half[0] * o.half[1]).sqrt();
                    let [u, v] = [(d[0] * c + d[1] * s) / (b.half[0] + own), (d[1] * c - d[0] * s) / (b.half[1] + own)];
                    u * u + v * v > 1.
                };
                if all.iter().all(free) {
                    all.push(o);
                }
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(seed: u32) -> Bedrock {
        Bedrock { side: 8192., size: 1., turns: [1, 1], at: 0.4, much: 0.5, seed }
    }

    /// The land goes round, and so does what lies under it.
    #[test]
    fn it_goes_round() {
        let b = some(3);
        for i in 0..500 {
            let (x, y) = (hash(i, 0, 1) * b.side, hash(i, 1, 1) * b.side);
            let (one, two) = (b.high(x, y), b.high(x + b.side, y - b.side));
            assert!((one - two).abs() < 0.2, "{one} and {two} at {x}, {y}");
        }
    }

    /// Rocks stand together, and most of the land has none.
    #[test]
    fn deep_sand_has_no_rocks() {
        for seed in 0..12 {
            let b = some(seed);
            let all = b.outcrops();
            let rocky = (0..10000).filter(|i| b.rocky(hash(*i, 5, 1) * b.side, hash(*i, 6, 1) * b.side) > 0.1).count();
            let deep = all.iter().filter(|o| b.high(o.at[0], o.at[1]) < -40.).count();
            println!("{seed}: {} rocks, {} % of the land rocky", all.len(), rocky / 100);
            assert!((40..900).contains(&all.len()) && (200..3000).contains(&rocky) && deep == 0, "{} rocks", all.len());
        }
    }
}
