//! Pictures that help each other. Fewer pixels are drawn than are shown, in every picture at other spots, and Qualcomm's GSR 2
//! fills in the rest from the pictures before: see `shaders/lens/gsr2.wgsl`.

use crate::camera::Shot;
use crate::math::*;

/// What the next picture has to know of those before it.
#[derive(Default)]
pub struct Series {
    /// how many there have been
    count: u64,
    /// the camera of the last one
    last: Option<Shot>,
    /// for how many pictures it has stood still
    calm: u32,
}

/// One picture of them.
pub struct Turn {
    /// for `Mat::beside`
    pub shift: [f64; 2],
    /// from the space of its camera into the picture before
    pub before: Mat,
    /// for how many pictures the camera has stood still
    pub calm: u32,
    /// nothing is known from before
    pub fresh: bool,
    /// every other one is
    pub odd: bool,
}

impl Series {
    /// What was there before tells nothing about what comes.
    pub fn forget(&mut self) {
        self.last = None;
    }
    /// The next one, `drawn` in so many pixels and `shown` in so many.
    pub fn next(&mut self, shot: &Shot, drawn: [u32; 2], shown: [u32; 2]) -> Turn {
        self.count += 1;
        // the fewer pixels there are, the more spots have to be gone through
        let share = f64::from(drawn[1]) / f64::from(shown[1]);
        let spot = self.count % (16.0 / (share * share)).round().max(1.0) as u64 + 1;
        let shift = [(2, drawn[0]), (3, drawn[1])].map(|(base, n)| (halton(spot, base) * 2.0 - 1.0) / f64::from(n));

        let last = self.last.replace(*shot).filter(|l| goes_on(&l.stand, &shot.stand, shot.focus));
        let still = last.is_some_and(|l| l.clip == shot.clip);
        self.calm = if still { self.calm.saturating_add(1) } else { 0 };
        let before = last.map_or(shot.clip, |l| l.clip).mul(&shot.stand.outward());
        Turn { shift, before, calm: self.calm, fresh: last.is_none(), odd: self.count % 2 == 1 }
    }
}
/// Whether a camera has moved on from one place to another, or is suddenly somewhere else. What it looks at is `d` away.
fn goes_on(from: &Stand, to: &Stand, d: f64) -> bool {
    length(sub(from.p, to.p)) < d * 0.3 && dot(from.z, to.z) > 0.9
}
/// Numbers from 0 to 1 that fill the space between evenly.
fn halton(mut i: u64, base: u64) -> f64 {
    let (mut part, mut sum) = (1.0, 0.0);
    while i > 0 {
        part /= base as f64;
        sum += part * (i % base) as f64;
        i /= base;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::FAR;

    fn shot(p: P3) -> Shot {
        let (stand, spread) = (Stand::looking(p, [0.0; 3]), [0.2, 0.4]);
        let clip = perspective(spread, 3.0, FAR).mul(&stand.inward());
        Shot { stand, clip, spread, near: 3.0, focus: 700.0, ..Shot::default() }
    }

    #[test]
    fn a_pixel_shows_what_lies_beside_it() {
        // half a pixel to the right and a quarter up, of 100 x 200
        let (straight, beside) = (shot([300.0, 400.0, 500.0]), [0.5 * 2.0 / 100.0, 0.25 * 2.0 / 200.0]);
        let pixel = |clip: &Mat| {
            let [x, y, _, w] = clip.point([20.0, 30.0, 10.0]);
            // rows are counted from the bottom, and the lowest comes first
            [(x / w * 0.5 + 0.5) * 100.0, (0.5 - y / w * 0.5) * 200.0]
        };
        let [a, b] = [pixel(&straight.clip), pixel(&straight.beside(beside).clip)];
        assert!((a[0] - b[0] - 0.5).abs() < 1e-9 && (a[1] - b[1] - 0.25).abs() < 1e-9, "{a:?} {b:?}");
    }
    #[test]
    fn notices_when_the_camera_moves_stands_or_jumps() {
        let mut series = Series::default();
        let mut next = |p| series.next(&shot(p), [100, 200], [200, 400]);
        assert!(next([300.0, 400.0, 500.0]).fresh);
        let moved = next([301.0, 400.0, 500.0]);
        assert!(!moved.fresh && moved.calm == 0);
        assert!(next([301.0, 400.0, 500.0]).calm == 1);
        assert!(next([301.0, 400.0, 500.0]).calm == 2);
        assert!(next([-300.0, 400.0, 500.0]).fresh);
        // from the space of the camera into the same picture
        let there = next([-300.0, 400.0, 500.0]).before.point([0.0, 0.0, -700.0]);
        assert!(there[0].abs() < 1e-9 && there[1].abs() < 1e-9 && (there[3] - 700.0).abs() < 1e-9, "{there:?}");
    }
    #[test]
    fn spots_are_spread_evenly() {
        let mut series = Series::default();
        let spots: Vec<_> =
            (0..64).map(|_| series.next(&shot([300.0, 400.0, 500.0]), [100, 200], [200, 400]).shift).collect();
        let mean = |i: usize| spots.iter().map(|s| s[i]).sum::<f64>() / 64.0;
        assert!(mean(0).abs() < 1e-3 && mean(1).abs() < 1e-3, "{} {}", mean(0), mean(1));
        assert!(spots.iter().all(|s| s[0].abs() <= 1.0 / 100.0 && s[1].abs() <= 1.0 / 200.0));
    }
}
