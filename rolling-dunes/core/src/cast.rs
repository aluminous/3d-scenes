//! What the lamp sees of the rocks: a few pictures of how far away from it they are, each of a wider part of the land than the
//! one before, and all of them round the eye. Whatever lies behind what such a picture shows is in the shade (`beside.wgsl`).
//! The fine ones tell of what is close to its shadow, and the wide ones of what is far away, whose shadow has soft edges.

use crate::gpu::half;
use crate::lens::{cross, dot, unit, V3};

pub const SHOTS: usize = 4;
/// Points along each side of a picture.
pub const POINTS: u32 = 2048;
/// How far the finest of them reaches at least, and how far the widest does, in meters.
const FINEST: f32 = 16.;
const WIDEST: f32 = 6000.;
/// A picture is taken again when the eye has gone over so much of its width.
const LEFT: f32 = 0.12;
/// So many times farther toward the lamp than round about: whoever looks that way sees the shadows themselves, and not only what
/// throws them.
const TOWARD: f32 = 2.5;
/// What is to be seen lies at most so many meters above or below the ground under the eye.
const TALL: f32 = 250.;
/// The farther away what hides the lamp, the softer the edge of its shadow: so many meters for each.
pub const SOFT: f32 = 0.0065;
/// A picture tells of what is so many of its points away from its shadow, or farther.
pub const SHARP: f32 = 0.45 / SOFT;

/// Which part of the land one of the pictures shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// The way of the light, and what is to the right and up for the lamp.
    pub to: V3,
    pub right: V3,
    pub up: V3,
    /// Its middle, and how far it reaches on the ground.
    pub middle: V3,
    pub wide: f32,
    /// How far from its middle it knows all shadows: to the right and up, away from the lamp, and toward it. And how far before its
    /// middle it begins, since what stands there may throw one of them.
    pub half: [f32; 2],
    pub behind: f32,
    pub toward: f32,
    pub before: f32,
    /// How far from the eye it should tell of them, before the next one does, in the same order.
    pub sure: [f32; 4],
}

impl Shot {
    /// Number `k`. `lamp`: which way it is; `foot`: what the eye stands on or flies over; `high`: how far above that it is.
    pub fn new(k: usize, lamp: V3, foot: V3, high: f32) -> Self {
        // in steps, or every move up or down would need new pictures
        let exact = (1.2 * high.min(400.)).max(FINEST);
        let first = FINEST * 1.5f32.powf((exact / FINEST).log(1.5).ceil());
        let by = (WIDEST / first).powf(1. / (SHOTS - 1) as f32);
        let wide = first * by.powi(k as i32);
        let to = unit(lamp.map(|v| -v));
        let right = unit(cross(to, [1e-4, 0., 1.]));
        let up = cross(right, to);
        let (sin, cos) = (-to[2], up[2]);
        let round = |wide: f32| {
            let tall = (0.8 * wide).min(TALL);
            // of what is so far toward the lamp the picture has all points anyway, up to where the ground leaves it
            let toward = TOWARD.min(1. + tall / wide * cos / sin.max(1e-3));
            [wide, wide * sin.abs() + tall * cos, wide * cos + tall * sin.abs(), toward * wide * cos + tall * sin.abs()]
        };
        let [a, b, behind, toward] = round(wide);
        let half = [a, b];
        // of what stands farther away the next one tells; and after the last it counts as if it stood at this distance
        let before = toward + if k + 1 < SHOTS { 1.45 * SHARP * by * 2. * wide / POINTS as f32 } else { wide };
        // the eye may go on for a while before it is taken again. After the last there is none that could tell instead
        let sure = if k + 1 < SHOTS {
            round(exact * (WIDEST / exact).powf(k as f32 / (SHOTS - 1) as f32)).map(|h| h * (1. - LEFT / 0.98))
        } else {
            [1e9; 4]
        };
        // it moves by whole points only: so the edges of shadows stay where they are
        let snap = |v: V3, half: f32| {
            let (at, point) = (dot(foot, v), 2. * half / POINTS as f32);
            (at / point).round() * point - at
        };
        let by = [snap(right, half[0]), snap(up, half[1])];
        let middle = [0, 1, 2].map(|i| foot[i] + right[i] * by[0] + up[i] * by[1]);
        Self { to, right, up, middle, wide, half, behind, toward, before, sure }
    }

    /// How wide one of its points is on the land.
    pub fn point(&self) -> f32 {
        2. * self.half[0] / POINTS as f32
    }

    /// For `within_dark`, if `due` is what one would take by now. To the right, up, and along the light from where it begins: the
    /// middle of what it should tell of round the eye, then 1 / how far that goes from there. The last two of both along the light
    /// again, for all that it knows.
    pub fn from(&self, due: &Self) -> [[f32; 4]; 2] {
        let to = [0, 1, 2].map(|i| due.middle[i] - self.middle[i]);
        let [right, up, behind, toward] = due.sure;
        let deep = self.before + dot(to, self.to) + (behind - toward) / 2.;
        let own = self.before + (self.behind - self.toward) / 2.;
        [
            [dot(to, self.right), dot(to, self.up), deep, own],
            [1. / right, 1. / up, 2. / (behind + toward), 2. / (self.behind + self.toward)],
        ]
    }

    /// How urgently it has to be taken again if `new` is what there should be: not at all, some time soon, or at once, from 1 on.
    pub fn stale(&self, new: &Self) -> f32 {
        let apart = |a: V3, b: V3| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
        let turned = apart(self.to, new.to);
        let moved = apart(self.middle, new.middle) / new.wide.min(self.wide);
        let sized = (self.wide / new.wide).ln().abs();
        let over = |v: f32, soon: f32, now: f32| if v > soon { v / now } else { 0. };
        over(turned, 6e-4, 0.02).max(over(moved, LEFT, 0.45)).max(over(sized, 0.05, 1.4))
    }

    /// Whether a box has a part in it, or may throw its shadow there.
    pub fn catches(&self, middle: V3, half: V3) -> bool {
        let to = [0, 1, 2].map(|k| middle[k] - self.middle[k]);
        let reach = |w: V3| (0..3).map(|k| w[k].abs() * half[k]).sum::<f32>();
        dot(to, self.right).abs() < self.half[0] + reach(self.right)
            && dot(to, self.up).abs() < self.half[1] + reach(self.up)
            && dot(to, self.to) < self.behind + reach(self.to)
            && dot(to, self.to) > -self.before - reach(self.to)
    }

    /// As the shaders read it: where it begins and how wide a point is; then for each of the three ways 1 / how far it goes.
    pub fn rows(&self) -> [[f32; 4]; 4] {
        let four = |v: V3, w: f32| [v[0], v[1], v[2], w];
        let from = [0, 1, 2].map(|k| self.middle[k] - self.to[k] * self.before);
        [
            four(from, self.point()),
            four(self.right, 1. / self.half[0]),
            four(self.up, 1. / self.half[1]),
            four(self.to, 1. / (self.before + self.behind)),
        ]
    }
}

/// So many tiles lie along each side of a picture.
pub const TILES: usize = 128;

/// For every tile of a picture how far from the lamp the first thing is that may put something into the shade there, as a share
/// of the way from where the picture begins to where it ends. Most of the land has no rock between itself and the lamp, and
/// finds that out with one look at this (`beside.wgsl`). The numbers have 16 bits (`half`), and are never more than what is true.
pub struct Firsts {
    all: Vec<u16>,
    /// Between which rows and columns something has been added.
    touched: [[usize; 2]; 2],
}

/// What one rock has added: from which row and column on, how many columns, and one after the other.
#[derive(Default)]
pub struct Added {
    from: [usize; 2],
    wide: usize,
    all: Vec<u16>,
}

const NONE: [[usize; 2]; 2] = [[TILES, 0]; 2];

impl Firsts {
    pub fn new() -> Self {
        Self { all: vec![0; TILES * TILES], touched: NONE }
    }

    /// There is nothing, not even at the far end.
    pub fn clear(&mut self) {
        self.all.fill(half(2.) as u16);
        self.touched = NONE;
    }

    /// In which rows and columns a box lies, or whatever is so many meters beside it along the picture, and how far away its
    /// nearest and farthest points are. Nothing: the picture does not show it.
    fn tiles(shot: &Shot, middle: V3, half: V3, more: [f32; 2]) -> Option<([[usize; 2]; 2], [f32; 2])> {
        let to = [0, 1, 2].map(|k| middle[k] - shot.middle[k]);
        let reach = |w: V3| (0..3).map(|k| w[k].abs() * half[k]).sum::<f32>();
        let mut tiles = [[0; 2]; 2];
        // the rows of a picture begin at the top
        for (k, way) in [shot.up.map(|v| -v), shot.right].into_iter().enumerate() {
            let (at, far) = (dot(to, way), reach(way) + more[k]);
            let tile = |v: f32| (0.5 + 0.5 * v / shot.half[1 - k]) * TILES as f32;
            let [from, to] = [tile(at - far), tile(at + far)];
            if to < 0. || from >= TILES as f32 {
                return None;
            }
            tiles[k] = [from.max(0.) as usize, (to as usize).min(TILES - 1)];
        }
        let deep = |far: f32| (dot(to, shot.to) + far + shot.before) / (shot.before + shot.behind);
        Some((tiles, [deep(-reach(shot.to)), deep(reach(shot.to))]))
    }

    /// Something in this box throws a shadow. It counts for all from where `hidden` would ask for it: that looks up to 4.4 points
    /// to each side, and for soft edges as far as 5 points along the ground and one more.
    pub fn add(&mut self, shot: &Shot, middle: V3, half: V3) {
        let points = [1, 0].map(|k| 5. * shot.point() + 10. * shot.half[k] / POINTS as f32);
        let Some(([rows, [a, b]], [near, _])) = Self::tiles(shot, middle, half, points) else { return };
        let near = self::half((near - 3e-4).max(0.)) as u16;
        for row in rows[0]..=rows[1] {
            self.all[row * TILES + a..=row * TILES + b].iter_mut().for_each(|v| *v = near.min(*v));
        }
        for ([from, to], [first, last]) in self.touched.iter_mut().zip([rows, [a, b]]) {
            (*from, *to) = ((*from).min(first), (*to).max(last));
        }
    }

    /// Takes out what has been added since the last time.
    pub fn take(&mut self) -> Added {
        let [[top, bottom], [left, right]] = std::mem::replace(&mut self.touched, NONE);
        if top > bottom {
            return Added::default();
        }
        let mut all = Vec::with_capacity((bottom + 1 - top) * (right + 1 - left));
        for row in top..=bottom {
            let some = &mut self.all[row * TILES + left..=row * TILES + right];
            all.extend_from_slice(some);
            some.fill(half(2.) as u16);
        }
        Added { from: [top, left], wide: right + 1 - left, all }
    }

    /// Adds that of one rock again.
    pub fn put(&mut self, some: &Added) {
        for (row, from) in (some.from[0]..).zip(some.all.chunks(some.wide.max(1))) {
            let to = &mut self.all[row * TILES + some.from[1]..][..some.wide];
            to.iter_mut().zip(from).for_each(|(v, w)| *v = (*v).min(*w));
        }
    }

    /// Whether anything in this box may lie in the shade of what the picture shows.
    pub fn shade(&self, shot: &Shot, middle: V3, half: V3) -> bool {
        let Some(([rows, [a, b]], [near, far])) = Self::tiles(shot, middle, half, [0.; 2]) else { return false };
        let far = self::half(far.max(0.)) as u16;
        let first = |row: usize| self.all[row * TILES + a..=row * TILES + b].iter().fold(u16::MAX, |v, w| v.min(*w));
        near < 1. && (rows[0]..=rows[1]).any(|row| first(row) <= far)
    }

    /// Those of all pictures, tile by tile.
    pub fn pack(all: &[Self; SHOTS]) -> Vec<[u16; SHOTS]> {
        (0..TILES * TILES).map(|i| std::array::from_fn(|k| all[k].all[i])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rocks::Dice;

    fn lamp(high: f32, to: f32) -> V3 {
        let ((s, c), (t, u)) = (high.to_radians().sin_cos(), to.to_radians().sin_cos());
        [c * u, c * t, s]
    }

    /// Where all that can be seen near by is, and as deep as it says.
    fn on(s: &Shot, p: V3) -> V3 {
        let [from, right, up, to] = s.rows();
        let q = [0, 1, 2].map(|k| p[k] - from[k]);
        [right, up, to].map(|w| dot(q, [w[0], w[1], w[2]]) * w[3])
    }

    /// Each picture shows all the ground round the eye, up to where it says it does.
    #[test]
    fn they_show_the_ground() {
        let mut dice = Dice::new(3);
        for i in 0..4000 {
            let high = dice.between(1., 89.);
            let foot = [dice.between(-900., 900.), dice.between(-900., 900.), dice.between(-20., 120.)];
            let s = Shot::new(i % SHOTS, lamp(high, dice.between(0., 360.)), foot, dice.between(0., 90.));
            let (far, way) = (s.wide * 0.97 * dice.roll(), dice.between(0., std::f32::consts::TAU));
            let up = (0.7 * s.wide).min(240.) * dice.between(-1., 1.);
            let p = [foot[0] + far * way.cos(), foot[1] + far * way.sin(), foot[2] + up];
            let q = on(&s, p);
            assert!(q[0].abs() <= 1. && q[1].abs() <= 1., "{high}: {q:?}");
            assert!((0. ..=1.).contains(&q[2]), "{high}: {q:?}");
            assert!(s.catches(p, [0.; 3]));
        }
    }

    /// How much a picture tells of the light at a spot, as `within_dark` in `beside.wgsl` has it.
    fn within(s: &Shot, due: &Shot, p: V3) -> f32 {
        let [from, right, up, to] = s.rows();
        let q = [0, 1, 2].map(|k| p[k] - from[k]);
        let at = [right, up, to].map(|w| dot(q, [w[0], w[1], w[2]]));
        let [eye, sure] = s.from(due);
        let own = [at[0] * right[3], at[1] * up[3], (at[2] - eye[3]) * sure[3]];
        let soon = [0, 1, 2].map(|k| (at[k] - eye[k]) * sure[k]);
        let most = own.iter().chain(&soon).fold(0f32, |m, v| m.max(v.abs()));
        ((0.98 - most) / 0.08).clamp(0., 1.)
    }

    /// Wherever a picture counts it shows all that throws a shadow there, but for what is so far away that the next one tells.
    #[test]
    fn they_know_what_they_tell_of() {
        let mut dice = Dice::new(4);
        let mut tried = 0;
        for i in 0..40_000 {
            let foot = [dice.between(-900., 900.), dice.between(-900., 900.), dice.between(-20., 120.)];
            let (l, high) = (lamp(dice.between(1., 89.), dice.between(0., 360.)), dice.between(0., 90.));
            let [s, next] = [0, 1].map(|k| Shot::new(i % (SHOTS - 1) + k, l, foot, high));
            let far = s.wide * [1., 10.][i / 7 % 2];
            let p = [far, far, s.wide.min(200.)].map(|w| w * dice.between(-1., 1.));
            let p = [0, 1, 2].map(|k| foot[k] + p[k]);
            if within(&s, &s, p) == 0. {
                continue;
            }
            tried += 1;
            // `told` in `beside.wgsl`: whatever is farther away than that is left to the next one
            let away = 1.4 * SHARP * next.point();
            for t in [0., 0.3, 1.] {
                let q = on(&s, [0, 1, 2].map(|k| p[k] - s.to[k] * away * t));
                assert!(q.iter().all(|v| v.abs() <= 1.) && q[2] >= 0., "{t}: {q:?}");
            }
        }
        assert!(tried > 5000, "{tried}");
    }

    /// The eye goes on, and a picture is taken again. Nobody sees that: before and after, the same one tells of the same spot.
    #[test]
    fn nobody_sees_a_new_one_come() {
        let mut dice = Dice::new(6);
        let (mut between, mut worst) = (0, 0f32);
        for i in 0..40_000 {
            let k = i % (SHOTS - 1);
            let l = lamp(dice.between(1., 89.), dice.between(0., 360.));
            let foot = [dice.between(-900., 900.), dice.between(-900., 900.), dice.between(-20., 120.)];
            let high = dice.between(0., 90.);
            let old = Shot::new(k, l, foot, high);
            // as far as it goes until then, or a little up or down, which may ask for another one, too
            let (far, way) = (LEFT * old.wide * dice.roll(), dice.between(0., std::f32::consts::TAU));
            let foot = [foot[0] + far * way.cos(), foot[1] + far * way.sin(), foot[2]];
            let new = Shot::new(k, l, foot, high * dice.between(0.99, 1.01));
            let p = [1.1 * new.wide, 1.1 * new.wide, 0.5 * new.wide.min(200.)].map(|w| w * dice.between(-1., 1.));
            let p = [0, 1, 2].map(|k| foot[k] + p[k]);
            let (before, after) = (within(&old, &new, p), within(&new, &new, p));
            between += usize::from(after > 0. && after < 1.);
            worst = worst.max((before - after).abs());
        }
        println!("{between} spots of which two pictures tell, at most {worst} of one goes over to the other");
        assert!(between > 2000 && worst < 0.04);
    }

    /// Whatever `hidden` may find round a spot is known to the tile that the spot lies in, and to a box round the spot.
    #[test]
    fn tiles_know_all_that_is_first() {
        let mut dice = Dice::new(8);
        let (mut open, mut tried) = (0, 0);
        for i in 0..400 {
            let k = i % SHOTS;
            let foot = [dice.between(-900., 900.), dice.between(-900., 900.), dice.between(-20., 120.)];
            let s = Shot::new(k, lamp(dice.between(1., 89.), dice.between(0., 360.)), foot, dice.between(0., 90.));
            let mut all: [Firsts; SHOTS] = std::array::from_fn(|_| Firsts::new());
            all.iter_mut().for_each(Firsts::clear);
            let mut one = Firsts::new();
            one.clear();
            for _ in 0..5 {
                let wide = [s.wide, s.wide, s.wide.min(200.)];
                let middle = [0, 1, 2].map(|k| foot[k] + 1.2 * wide[k] * dice.between(-1., 1.));
                let half = [0; 3].map(|_| s.wide * 0.1 * dice.roll());
                // by itself, as that of one rock
                one.add(&s, middle, half);
                all[k].put(&one.take());
                assert!(one.all.iter().all(|v| *v == super::half(2.) as u16));
                let packed = Firsts::pack(&all);
                for _ in 0..200 {
                    let spot = [0, 1, 2].map(|k| middle[k] + half[k] * dice.between(-1., 1.));
                    // on the ground a soft edge is as wide both ways, and there are more points one way
                    let more = [5.9, 4.9 * s.half[0] / s.half[1] + 1.];
                    let more = [0, 1].map(|i| more[i] * 2. * s.half[i] / POINTS as f32 * dice.between(-1., 1.));
                    let beside = |far: f32| {
                        [0, 1, 2].map(|k| spot[k] + s.right[k] * more[0] + s.up[k] * more[1] + s.to[k] * far)
                    };
                    let q = on(&s, beside(0.));
                    if q[0].abs() < 0.999 && q[1].abs() < 0.999 && (0. ..1.).contains(&q[2]) {
                        let [x, y] = [0.5 + 0.5 * q[0], 0.5 - 0.5 * q[1]].map(|v| (v * TILES as f32) as usize);
                        assert!(packed[y * TILES + x][k] as u32 <= super::half(q[2]), "{q:?}");
                    }
                    // the ground lies somewhere behind
                    let p = beside(s.behind * dice.roll());
                    if on(&s, p).iter().all(|v| v.abs() < 0.98) {
                        let half = [0; 3].map(|_| s.wide * 0.05 * dice.roll());
                        let middle = [0, 1, 2].map(|k| p[k] + half[k] * dice.between(-0.999, 0.999));
                        assert!(all[k].shade(&s, middle, half), "{p:?}");
                    }
                }
            }
            for _ in 0..100 {
                let p = [0, 1, 2].map(|k| s.middle[k] + s.wide * [0.6, 0.6, 0.05][k] * dice.between(-1., 1.));
                tried += 1;
                open += usize::from(!all[k].shade(&s, p, [s.wide * 0.01; 3]));
            }
        }
        println!("{open} of {tried} boxes of ground lie open");
        assert!(open > tried / 2, "too much of the ground may be in the shade: only {open} of {tried} boxes are not");
    }

    /// The first is the finest, and a small step does not ask for new ones.
    #[test]
    fn small_steps_change_nothing() {
        let l = lamp(20., 40.);
        for high in [0.5, 2., 10., 60., 300.] {
            let all = [0, 1, 2, 3].map(|k| Shot::new(k, l, [3., 4., 5.], high));
            assert!(all.windows(2).all(|w| w[0].wide * 2. < w[1].wide), "{high}");
            assert!((all[3].wide - WIDEST).abs() < 1. && all[0].wide > high);
            for (k, s) in all.iter().enumerate() {
                let near = Shot::new(k, l, [3. + 0.05 * s.wide, 4., 5.], high);
                let far = Shot::new(k, l, [3. + 0.5 * s.wide, 4., 5.], high);
                assert!(s.stale(s) == 0. && s.stale(&near) == 0. && s.stale(&far) >= 1.);
                // and what stays where it is does so to the point
                let p = [7., 9., 6.];
                let by = [0, 1].map(|i| (on(s, p)[i] - on(&near, p)[i]) * POINTS as f32 / 2.);
                assert!(by.iter().all(|b| (b - b.round()).abs() < 0.05), "{by:?}");
            }
        }
    }
}
