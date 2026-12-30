//! What lies under the sand, and where it looks out. Most of a sand sea fills a basin, and nobody ever sees its floor. But a
//! tableland of layered sandstone crosses each land, or what the ages have left of it. Two sets of joints cut it into pieces.
//! Water and wind have widened them into clefts and corridors, and the farther from its middle line, the longer the weather
//! has been at it: there is a wall of pieces close together, then mesas, then towers that stand alone, then nothing (Migoń
//! and Goudie 2014, on Wadi Rum). The ground on which it stands rises and falls along the way. So here a wall stands in the
//! open with bare ground at its foot, and there only its peaks look out of the sand.
//!
//! Small rocks lie where that ground is close to the surface, and where the sand is deep there are none.

use crate::rocks::Outcrop;
use crate::walls::Mesa;

/// The bedrock of a land that goes round after `side` meters.
#[derive(Clone, Debug)]
pub struct Bedrock {
    pub side: f32,
    /// How large everything but the tableland is here: 1 under the giants of a sand sea.
    pub size: f32,
    /// How often the tableland comes round to the east and north on its way across the land, and where it lies, 0 to 1.
    pub turns: [i32; 2],
    pub at: f32,
    /// How much of it looks out of the sand: 0 hardly any, 1 all of it.
    pub much: f32,
    pub seed: u32,
    /// From its foot to its top, in meters.
    pub tall: f32,
}

pub(crate) fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn hash(x: i32, y: i32, k: u32) -> f32 {
    crate::rocks::hash(x, y, k)
}

/// Smooth noise from -1 to 1 that begins anew after `round` numbers.
pub(crate) fn noise(x: f32, y: f32, round: i32, k: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (soft(0., 1., x - i), soft(0., 1., y - j));
    let at = |a: i32, b: i32| hash((i as i32 + a).rem_euclid(round), (j as i32 + b).rem_euclid(round), k);
    let row = |b: i32| at(0, b) * (1. - u) + at(1, b) * u;
    (row(0) * (1. - v) + row(1) * v) * 2. - 1.
}

/// The two sets of joints. Those of the first run along the tableland, from one end of the land to the other. Those of the
/// second go across, from one of the first to the next, and seldom go on beyond it.
struct Joints<'a> {
    bed: &'a Bedrock,
    /// How far it is from one joint to the next on the way across the tableland if the land has gone round once, in meters,
    /// and how many there are on that way; the same for those that go across.
    long: f32,
    many: [i32; 2],
}

impl Joints<'_> {
    /// A cross joint has the same number wherever the land has gone round.
    fn number(&self, i: i32, j: i32) -> [i32; 2] {
        let [a, b] = self.bed.turns;
        let [m, n] = self.many;
        let all = m * n * (a * a + b * b);
        [(a * i * n - b * j * m).rem_euclid(all), (b * i * n + a * j * m).rem_euclid(all)]
    }
    fn chance(&self, i: i32, j: i32, k: u32) -> f32 {
        let [x, y] = self.number(i, j);
        hash(x, y, self.bed.seed.wrapping_mul(89).wrapping_add(k))
    }
    /// Where joints lie, as shares of the way round the land.
    fn first(&self, i: i32) -> f32 {
        let own = hash(i.rem_euclid(self.many[0]), 3, self.bed.seed.wrapping_mul(89).wrapping_add(1));
        (i as f32 + 0.62 * (own - 0.5)) / self.many[0] as f32
    }
    /// Those that go across do so askew. `end`: 0 where one begins, 1 where it ends.
    fn second(&self, i: i32, j: i32, end: usize) -> f32 {
        let askew = 0.62 * (self.chance(i, j, 5) - 0.5) * (end as f32 - 0.5);
        (j as f32 + 0.62 * (self.chance(i, j, 2) - 0.5) + askew) / self.many[1] as f32
    }
    /// The point there, in meters from the corner of the land. Joints are not quite straight.
    fn point(&self, u: f32, v: f32) -> [f32; 2] {
        let [a, b] = self.bed.turns.map(|t| t as f32);
        let by = self.bed.side / (a * a + b * b);
        let p = [(a * u - b * v) * by, (b * u + a * v) * by];
        let bent = 0.10 * self.long / self.many[0] as f32;
        [0, 1].map(|k| p[k] - bent * self.bed.waves(p[0], p[1], 760., 20 + k as u32))
    }
    /// The four corners of a piece, round to the left.
    fn corners(&self, i: i32, j: i32) -> [[f32; 2]; 4] {
        let u = [self.first(i), self.first(i + 1)];
        [(0, 0), (1, 0), (1, 1), (0, 1)]
            .map(|(end, by)| self.point(u[end as usize], self.second(i, j + by, end as usize)))
    }
    /// How much of a piece still stands, against its full height: 0 if nothing does.
    fn stands(&self, i: i32, j: i32) -> f32 {
        let c = self.corners(i, j);
        let [x, y] = [0, 1].map(|k| (c[0][k] + c[1][k] + c[2][k] + c[3][k]) / 4.);
        let far = self.bed.outside(x, y) / self.bed.tall;
        let own = |k| self.chance(i, j, k);
        let units = self.bed.units();
        // here and there the wall has a gap, or a valley goes all the way through it. Outside of it the longer the weather has
        // been at it, the less is left, and what is left stands in groups
        let left = if far > 0. {
            0.9 * soft(-0.05, 0.5, self.bed.waves(x, y, 620., 9)) * (-far / 2.6).exp()
        } else {
            0.95 - 0.85 * soft(0.38, 0.50, self.bed.waves(x, y, 560., 8))
        };
        if own(3) > left {
            return 0.;
        }
        let lower = own(4) + 0.07 * far.min(4.);
        if lower < 0.68 {
            1.
        } else if lower < 0.86 {
            units[2]
        } else {
            units[0]
        }
    }
}

impl Bedrock {
    /// Some waves of about so many meters from one to the next, before they are made to fit the land.
    fn waves(&self, x: f32, y: f32, long: f32, k: u32) -> f32 {
        let round = (self.side / (long * self.size)).round().max(2.);
        noise(x / self.side * round, y / self.side * round, round as i32, self.seed.wrapping_mul(97).wrapping_add(k))
    }

    /// How far before the middle line of the tableland a point is, in meters; behind it less than 0.
    pub fn before(&self, x: f32, y: f32) -> f32 {
        let [a, b] = self.turns.map(|t| t as f32);
        let long = self.side / a.hypot(b);
        // it winds, and where it was weaker bays have been cut into it
        let bent = self.size
            * (520. * self.waves(x, y, 2100., 1) + 230. * self.waves(x, y, 800., 2) + 90. * self.waves(x, y, 300., 3));
        let u = (a * x + b * y) / self.side - self.at + bent / long;
        (u - u.round()) * long
    }

    /// Which way it runs, in degrees from x toward y.
    pub fn along(&self) -> f32 {
        let [a, b] = self.turns.map(|t| t as f32);
        a.atan2(-b).to_degrees()
    }

    /// Up to so far from its middle line most of it still stands, in meters: here it is a ridge of single pieces, and there
    /// some of them stand side by side.
    fn core(&self, x: f32, y: f32) -> f32 {
        self.tall * (0.75 + 1.45 * soft(-0.25, 0.65, self.waves(x, y, 1500., 10)))
    }

    /// How far outside of that a point is, in meters.
    fn outside(&self, x: f32, y: f32) -> f32 {
        (self.before(x, y).abs() - self.core(x, y)).max(0.)
    }

    /// How high the lowest layer lies, against the floor of the hollows between the dunes, in meters. All layers lie on it,
    /// and with it they sink and rise a little: by 5 degrees at most.
    fn foot(&self, x: f32, y: f32) -> f32 {
        let rise = 1.1 * (self.much - 0.5) - 0.24 + 0.40 * self.waves(x, y, 1900., 5);
        rise * self.tall + 9. * self.size * self.waves(x, y, 1500., 6)
    }

    /// How high the ground of hard rock lies, against the floor of the hollows, in meters. Here a plain of stone goes on for
    /// some way before the foot of the tableland, with a few dunes on it, and there it sinks under the sand at once.
    pub fn high(&self, x: f32, y: f32) -> f32 {
        let far = self.outside(x, y) / self.size;
        let plain = 700. * soft(-0.1, 0.6, self.waves(x, y, 1500., 11));
        let falls = 34. * soft(plain, plain + 620., far) + 0.012 * far.min(1200.);
        self.foot(x, y) - self.size * (falls - 5. * self.waves(x, y, 420., 7))
    }

    /// How rocky a place is: 0 where the sand is deep, 1 where stone lies everywhere under a thin cover.
    pub fn rocky(&self, x: f32, y: f32) -> f32 {
        soft(-13., 5., self.high(x, y) / self.size)
    }

    /// Where one kind of layers goes over into the next, as shares of the full height: thick ones that make a wall, thin ones
    /// that crumble into a slope, thick ones again, and the pale ones at the top, which weather into domes.
    pub fn units(&self) -> [f32; 3] {
        let own = |k| hash(self.seed as i32, k, 611);
        let first = 0.42 + 0.16 * own(1);
        let second = first + 0.07 + 0.08 * own(2);
        [first, second, second + (1. - second) * (0.45 + 0.35 * own(3))]
    }

    /// What is left of the tableland.
    pub fn mesas(&self) -> Vec<Outcrop> {
        let [a, b] = self.turns;
        let long = self.side / (a as f32).hypot(b as f32);
        // a piece is about as wide as it is high
        let many = [1.12, 1.45].map(|v| (long / (v * self.tall)).round() as i32);
        let joints = Joints { bed: self, long, many };
        let mut all = vec![];
        for n in 0..many[0] * (a * a + b * b) * many[1] {
            let (i, j) = (n / many[1], n % many[1]);
            let kept = joints.stands(i, j);
            if kept == 0. {
                continue;
            }
            let c = joints.corners(i, j);
            let at = [0, 1].map(|k| (c[0][k] + c[1][k] + c[2][k] + c[3][k]) / 4.);
            let corners = c.map(|c| [c[0] - at[0], c[1] - at[1]]);
            let dice = |k| joints.chance(i, j, k);
            // Does something stand beyond a side? First and third: the next piece between the same two joints
            let beside = |by: i32| {
                let (own, its) = if by > 0 { (1, 0) } else { (0, 1) };
                let (from, to) = (joints.second(i, j, own), joints.second(i, j + 1, own));
                let on = |k: i32| joints.second(i + by, k, its);
                let shared: f32 = (j - 2..=j + 2)
                    .filter(|k| joints.stands(i + by, *k) > 0.)
                    .map(|k| (on(k + 1).min(to) - on(k).max(from)).max(0.))
                    .sum();
                shared > 0.5 * (to - from)
            };
            let shut = [joints.stands(i, j - 1) > 0., beside(1), joints.stands(i, j + 1) > 0., beside(-1)];
            let far = self.outside(at[0], at[1]) / self.tall;
            let size = self.tall / 100.;
            let back: [f32; 4] = std::array::from_fn(|k| {
                // a joint between two pieces has the same width for both
                let own = match k {
                    0 => joints.chance(i, j, 10),
                    2 => joints.chance(i, j + 1, 10),
                    _ => dice(11 + k as u32),
                };
                if !shut[k] {
                    // what stands alone has worn back from all sides
                    size * (5. + 24. * own * own + 9. * far.min(1.5))
                } else if own < 0.52 {
                    // a little into the next one, or there would be a slit
                    -0.12
                } else if own < 0.84 {
                    size * (1.5 + 9. * (own - 0.52))
                } else {
                    // a pass
                    size * (9. + 80. * (own - 0.84))
                }
            });
            // it lies as the layers do right there
            let by = 0.3 * self.tall;
            let lies = |x: f32, y: f32| self.foot(at[0] + x, at[1] + y);
            let dip = [(lies(by, 0.) - lies(-by, 0.)) / (2. * by), (lies(0., by) - lies(0., -by)) / (2. * by)];
            let foot = self.foot(at[0], at[1]);
            let reach = |p: usize, q: usize| {
                let way = [0, 1].map(|k| (corners[p][k] + corners[q][k]) / 2.);
                way[0].hypot(way[1])
            };
            let half = [reach(2, 3).max(reach(0, 1)), reach(1, 2).max(reach(0, 3))];
            let ahead = [0, 1].map(|k| (corners[2][k] + corners[3][k]) / 2.);
            let along = ahead[1].atan2(ahead[0]).to_degrees();
            let mesa = Mesa {
                corners,
                back,
                free: std::array::from_fn(|k| !shut[k] || back[k] > 6. * size),
                foot,
                dip,
                kept: kept * self.tall,
                tall: self.tall,
                units: self.units(),
                old: (far / 1.5).min(1.),
                strata: self.seed,
                side: self.side,
            };
            all.push(Outcrop { at, along, half, top: foot + kept * self.tall, mesa: Some(mesa) });
        }
        all
    }

    /// What of it stands above the sand, the largest first.
    pub fn outcrops(&self) -> Vec<Outcrop> {
        let mut all = self.mesas();
        let l = self.size;
        // How far apart the points are where one may stand, and what stands there, if anything: half of its length and width and
        // its height
        type Kind = (f32, fn(&Bedrock, [f32; 2], f32, &mut dyn FnMut() -> f32) -> Option<([f32; 2], f32)>);
        let kinds: [Kind; 2] = [
            // what is left of a layer, more of it close to the tableland
            (170., |b, p, far, dice| {
                let near = (-far / 2.2).exp();
                let there = dice() < 0.62 * near * soft(-9., 6., b.high(p[0], p[1]) / b.size);
                let wide = 9. + 22. * dice() * dice();
                there.then(|| ([wide * (1.2 + 1.1 * dice()), wide], wide * (0.45 + 0.45 * dice()) + 4.))
            }),
            // slabs that just look out
            (62., |b, p, _, dice| {
                let there = dice() < 0.30 * b.rocky(p[0], p[1]);
                let wide = 4. + 6. * dice();
                there.then(|| ([wide * (1.1 + dice()), wide], 1.5 + wide * (0.35 + 0.4 * dice())))
            }),
        ];
        for (kind, (apart, what)) in (1..).zip(kinds) {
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
                let far = self.outside(at[0], at[1]) / self.tall;
                let Some((half, high)) = what(self, at, far, &mut dice) else { continue };
                // along the tableland, or along the joints that cross it
                let turned = if dice() < 0.35 { 78. } else { 0. };
                let along = self.along() + turned + 26. * (dice() - 0.5);
                // it stands on the hard ground
                let top = l * high + 0.4 * self.high(at[0], at[1]).clamp(-8. * l, 20. * l);
                found.push(Outcrop { at, along, half: half.map(|v| v * l), top, mesa: None });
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
        Bedrock { side: 8192., size: 1., turns: [1, 1], at: 0.4, much: 0.5, seed, tall: 105. }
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

    /// Every land has its tableland. Rocks stand close to that, and most of the land has none.
    #[test]
    fn deep_sand_has_no_rocks() {
        for seed in 0..12 {
            let b = some(seed);
            let all = b.outcrops();
            let rocky = (0..10000).filter(|i| b.rocky(hash(*i, 5, 1) * b.side, hash(*i, 6, 1) * b.side) > 0.1).count();
            let small = || all.iter().filter(|o| o.mesa.is_none());
            let deep = small().filter(|o| b.high(o.at[0], o.at[1]) < -40.).count();
            println!(
                "{seed}: {} rocks, {} mesas, {} % of the land rocky",
                small().count(),
                b.mesas().len(),
                rocky / 100
            );
            assert!((150..900).contains(&all.len()), "{} rocks", all.len());
            assert!(rocky < 2000 && deep == 0, "{rocky} points of 10000 are rocky, {deep} rocks stand in deep sand");
        }
    }

    /// Whichever way the tableland runs, a piece of it that leaves the land on one side comes in on the other, and none is
    /// there twice.
    #[test]
    fn no_piece_is_missing_or_there_twice() {
        for turns in [[1, 1], [1, 0], [0, 1], [1, -1], [1, 2], [2, 1]] {
            let b = Bedrock { turns, ..some(5) };
            let all = b.mesas();
            assert!((20..400).contains(&all.len()), "{turns:?}: {} pieces", all.len());
            let apart = |a: &Outcrop, o: &Outcrop| {
                let d = [0, 1].map(|k| a.at[k] - o.at[k]);
                let d = d.map(|d| d - (d / b.side).round() * b.side);
                d[0].hypot(d[1])
            };
            for (i, o) in all.iter().enumerate() {
                let near = all[..i].iter().map(|a| apart(a, o)).fold(f32::MAX, f32::min);
                assert!(near > 0.3 * b.tall, "{turns:?}: two pieces {near} m apart");
            }
        }
    }
}
