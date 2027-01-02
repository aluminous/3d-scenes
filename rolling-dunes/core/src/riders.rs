//! Small dunes that ride on the large ones. The wind over a great dune makes its back uneven at once: waves some 20 m long, which
//! run up the slope, catch up with each other and grow on the way (Elbelrhiti, Claudin and Andreotti 2005). The squares of
//! `make.rs` are too coarse for how these begin. So they are laid over the sand, as large and as far apart as laser scans of two
//! dune fields show them (`study/heights.md`), and the wind then goes over them.

use crate::make::Ground;
use crate::rocks::{hash, noise};
use crate::work::Work;

/// One size of them.
#[derive(Clone, Copy, Debug)]
pub struct Riders {
    /// Meters from one to the next, on average.
    pub apart: f32,
    /// How high they are, against that.
    high: f32,
}

/// The larger ones, which all of a land has, and the smaller ones of the finer squares.
pub const LARGE: Riders = Riders { apart: 100., high: 0.115 };
pub const SMALL: Riders = Riders { apart: 42., high: 0.125 };

/// So many times more of them are laid than find room beside each other: most run into the next one.
const MANY: f32 = 1.35;
/// None is larger than so many times the usual.
const MOST: f32 = 2.2;
/// How long the back of one is and how far it reaches to either side, against how far they are apart.
const LONG: f32 = 1.5;
const BROAD: f32 = 1.3;
/// How high they stand on average, against `Riders::high`: so much of the sand between them goes into them.
const MEAN: f32 = 1.51;
/// How steeply sand falls off before one, a little less than it can lie.
const FRONT: f32 = 0.6;

/// A heap of sand with a long back, a steep front and horns that run ahead of it.
struct Rider {
    at: [f32; 2],
    /// The way it goes.
    to: [f32; 2],
    size: f32,
    high: f32,
    /// How its crest winds: how far, and where that begins.
    bends: [f32; 4],
}

impl Rider {
    /// How high it is so far ahead of its middle and to the side.
    fn over(&self, ahead: f32, aside: f32) -> f32 {
        let v = aside / (BROAD * self.size);
        if v.abs() >= 1. {
            return 0.;
        }
        let [a, b, from, other] = self.bends;
        let crest = self.size * (0.36 * v * v + a * (4.3 * v + from).sin() + b * (9.7 * v + other).sin());
        let u = ahead - crest;
        let top = self.high * (1. - v * v * v.abs().sqrt());
        if u > 0. {
            (top - u * FRONT).max(0.)
        } else {
            let t = (u / (LONG * self.size)).max(-1.);
            top * (1. - t * t)
        }
    }

    fn reach(&self) -> f32 {
        1.15 * LONG.max(BROAD) * self.size
    }
}

impl Riders {
    /// The one of a field of a grid over all of the land, which goes round after `n` of them. `step`: how wide a field is;
    /// `to`: where the wind blows to, in degrees.
    fn rider(&self, [i, j]: [i32; 2], n: i32, step: f32, to: f32, seed: u32) -> Rider {
        let dice = |k: u32| {
            hash(i.rem_euclid(n), j.rem_euclid(n), seed.wrapping_mul(64).wrapping_add(k + self.apart as u32 * 97))
        };
        // a normal spread, more or less, whose logarithm has a standard deviation of 0.42
        let size = self.apart * (0.42 * 2. * (dice(0) + dice(1) + dice(2) - 1.5)).exp().min(MOST);
        let (s, c) = (to + 40. * (dice(3) + dice(4) - 1.)).to_radians().sin_cos();
        let at = [(i as f32 + dice(5)) * step, (j as f32 + dice(6)) * step];
        // there are more of them in some places than in others
        let here = at.map(|v| v.rem_euclid(n as f32 * step) / 500.);
        let much = 0.55 + 0.9 * noise(here[0], here[1], seed + 91);
        let turn = std::f32::consts::TAU;
        let bends = [0.16 * dice(7), 0.07 * dice(8), turn * dice(9), turn * dice(10)];
        Rider { at, to: [c, s], size, high: self.high * size * much, bends }
    }

    /// Lays them over the sand, wherever it lies deep and the wind gets to it. `side`: of all of the land, after which it comes
    /// again. They are the same at the same place, wherever the ground begins.
    pub(crate) async fn lay(&self, ground: &mut Ground, side: f32, to: f32, seed: u32, work: &mut Work) {
        let ([w, h], cell) = (ground.size, ground.cell);
        let n = (side / self.apart * MANY).round() as i32;
        let step = side / n as f32;
        let most = 1.15 * LONG.max(BROAD) * MOST * self.apart;
        let fields = |k: usize| {
            let from = ground.corner[k];
            let to = from + ground.size[k] as f32 * cell;
            // a land that goes round has each only once
            if ground.round {
                0..n
            } else {
                ((from - most) / step).floor() as i32..((to + most) / step).ceil() as i32
            }
        };
        let mut high = vec![0f32; w * h];
        for j in fields(1) {
            for i in fields(0) {
                let r = self.rider([i, j], n, step, to, seed);
                let [x, y] = [0, 1].map(|k| (r.at[k] - ground.corner[k]) / cell);
                let far = r.reach() / cell;
                let (x0, x1) = ((x - far).ceil() as i32, (x + far).floor() as i32);
                let (y0, y1) = ((y - far).ceil() as i32, (y + far).floor() as i32);
                for b in y0..=y1 {
                    let row = if ground.round { b.rem_euclid(h as i32) } else { b };
                    if !(0..h as i32).contains(&row) {
                        continue;
                    }
                    for a in x0..=x1 {
                        let column = if ground.round { a.rem_euclid(w as i32) } else { a };
                        if !(0..w as i32).contains(&column) {
                            continue;
                        }
                        let (dx, dy) = ((a as f32 - x) * cell, (b as f32 - y) * cell);
                        let v = r.over(dx * r.to[0] + dy * r.to[1], dy * r.to[0] - dx * r.to[1]);
                        let to = &mut high[row as usize * w + column as usize];
                        *to = to.max(v);
                    }
                }
                work.step(1 + (far * far) as u32 / 20).await;
            }
        }
        // behind the edge of a large dune the air stands still, and on a slip face nothing stays
        let sands = ground.sands();
        let (s, c) = to.to_radians().sin_cos();
        let off = (0.15 * self.apart / cell).max(1.) as i32;
        let at = |a: i32, b: i32| {
            let on = |v: i32, n: usize| if ground.round { v.rem_euclid(n as i32) } else { v.clamp(0, n as i32 - 1) };
            sands[on(b, h) as usize * w + on(a, w) as usize]
        };
        let mean = MEAN * self.high * self.apart;
        for (b, row) in high.chunks_exact_mut(w).enumerate() {
            for (a, v) in row.iter_mut().enumerate() {
                let (a, b) = (a as i32, b as i32);
                let by = 1. / (2. * off as f32 * cell);
                let [x, y] = [at(a + off, b) - at(a - off, b), at(a, b + off) - at(a, b - off)].map(|d| d * by);
                let (down, steep) = (-(x * c + y * s), x.hypot(y));
                let much = (1. - (down - 0.12) / 0.2).clamp(0., 1.) * ((0.52 - steep) / 0.2).clamp(0., 1.);
                *v = (*v - mean) * much;
            }
            work.step(w as u32 / 32).await;
        }
        for (s, v) in ground.sand.iter_mut().zip(high) {
            *s = (*s + v * (*s / (2. * mean)).min(1.)).max(0.);
        }
        work.step(12 * crate::work::STOP).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::make::Floor;
    use crate::work::now;

    fn flat(n: usize, cell: f32, corner: [f32; 2], round: bool) -> Ground {
        let (sand, rock) = (vec![50.; n * n], vec![0.; n * n]);
        Ground {
            size: [n; 2],
            cell,
            corner,
            sand,
            rock,
            round,
            stone: vec![false; n * n],
            floor: Floor::DEEP,
            red: vec![],
        }
    }

    /// They take as much sand from between them as goes into them, and some are much higher than others.
    #[test]
    fn they_are_made_of_the_sand_they_lie_on() {
        for (riders, n, cell) in [(LARGE, 1024, 8.), (SMALL, 2048, 4.)] {
            let side = n as f32 * cell;
            let mut g = flat(n, cell, [0.; 2], true);
            now(riders.lay(&mut g, side, 35., 41, &mut Work::default()));
            let mean = g.sand.iter().map(|s| f64::from(*s)).sum::<f64>() / g.sand.len() as f64 - 50.;
            let mut all = g.sand.clone();
            all.sort_by(f32::total_cmp);
            let at = |share: f32| all[(share * (all.len() - 1) as f32) as usize] - all[0];
            println!("{riders:?}: {mean:.3} m more sand, {:.2}, {:.2}, {:.2} m high", at(0.5), at(0.9), at(1.));
            assert!(mean.abs() < 0.03 * f64::from(riders.high * riders.apart), "{mean} m more sand");
            assert!((1.3..1.8).contains(&(at(0.9) / at(0.5))), "{} and {} m", at(0.5), at(0.9));
        }
    }

    /// A finer square has the same ones as the land around it.
    #[test]
    fn they_are_the_same_wherever_one_begins() {
        let mut wide = flat(512, 2., [0.; 2], true);
        let mut near = flat(128, 2., [900., 640.], false);
        for g in [&mut wide, &mut near] {
            now(SMALL.lay(g, 1024., 35., 41, &mut Work::default()));
        }
        // along its edges it does not know the slope of what lies beyond them
        for (j, i) in (8..120).flat_map(|j| (8..120).map(move |i| (j, i))) {
            let [a, b] = [wide.sand[(j + 320) % 512 * 512 + (i + 450) % 512], near.sand[j * 128 + i]];
            assert!((a - b).abs() < 0.01, "{a} and {b} m at {i}/{j}");
        }
    }
}
