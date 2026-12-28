//! Where on a land a flight is worth it: at crests that stand free, so that the light reaches them from both sides, and where
//! many rocks stand together. The widest square of the land is enough to find that out.

use crate::land::{Land, Level, N};
use crate::make::Kind;
use crate::rocks::Outcrop;
use crate::work::Work;

/// A spot to fly round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// On the crest, or amid the rocks.
    pub at: [f32; 2],
    /// Which way the crest runs there, in degrees, with its steep side to the right.
    pub along: f32,
    /// Where the sand lies almost flat, not far off: somebody can go down to single grains there.
    pub flat: [f32; 2],
    /// How good it is, against others of its kind.
    pub worth: f32,
}

fn ahead(p: [f32; 2], to: f32, far: f32) -> [f32; 2] {
    let (s, c) = to.to_radians().sin_cos();
    [p[0] + c * far, p[1] + s * far]
}

/// How high the land is somewhere, at the nearest of its points.
struct High<'a>(&'a Level);

impl High<'_> {
    fn at(&self, p: [f32; 2]) -> f32 {
        let on = |k: usize| ((p[k] - self.0.corner[k]) / self.0.cell).round() as i32 as usize & (N - 1);
        self.0.heights[on(1) * N + on(0)]
    }

    /// How far it falls in this direction, and over so many meters.
    fn falls(&self, p: [f32; 2], to: f32, far: f32) -> f32 {
        self.at(p) - self.at(ahead(p, to, far))
    }

    /// How far the land reaches above the eye of somebody who stands there and looks about in this direction, as a slope.
    fn hides(&self, p: [f32; 2], to: f32) -> f32 {
        let here = self.at(p);
        let rises = |turn: f32, far: f32| (self.at(ahead(p, to + turn, far)) - here) / far;
        let far = [40f32, 80., 140., 230., 360.];
        far.iter().flat_map(|far| [-30f32, 0., 30.].map(|turn| rises(turn, *far))).fold(0., f32::max)
    }

    /// How steep it is, over some meters.
    fn slope(&self, p: [f32; 2], d: f32) -> f32 {
        let h = |x: f32, y: f32| self.at([p[0] + x, p[1] + y]);
        ((h(d, 0.) - h(-d, 0.)) / (2. * d)).hypot((h(0., d) - h(0., -d)) / (2. * d))
    }
}

/// How far a crest is looked at to both sides, and how far off from there the slopes are measured, in meters.
const RUN: [f32; 3] = [30., 60., 90.];
const OFF: f32 = 13.;

/// The best sites of a land, of which this is the widest square.
pub async fn find(kind: Kind, level: &Level, wind: f32, stones: &[Outcrop], work: &mut Work) -> Vec<Site> {
    match kind {
        Kind::Erg => crests(level, wind, stones, work).await,
        Kind::Pan => rocks(level, stones, work).await,
    }
}

/// Crests that stand free, the best first, none close to another one. `wind`: which way it blows, in degrees.
async fn crests(level: &Level, wind: f32, rocks: &[Outcrop], work: &mut Work) -> Vec<Site> {
    let high = High(level);
    let step = (3. / level.cell).ceil() as usize;
    // where the land begins anew it has other rocks
    let edge = (0.05 * level.side() / level.cell) as usize;
    let off = OFF.max(2. * level.cell);
    let mut found = vec![];
    for y in (edge..N - edge).step_by(step) {
        for x in (edge..N - edge).step_by(step) {
            let p = [x, y].map(|v| v as f32 * level.cell);
            let p = [0, 1].map(|k| p[k] + level.corner[k]);
            // most are not on a crest at all
            let quick = high.falls(p, wind, off);
            if quick < 0.2 * off || high.falls(p, wind + 180., off) < -0.05 * off {
                continue;
            }
            for turn in [-45f32, -30., -15., 0., 15., 30., 45.] {
                let to = wind + turn;
                let lee = high.falls(p, to, off) / off;
                let back = high.falls(p, to + 180., off) / off;
                if lee < 0.25 || back < -0.02 {
                    continue;
                }
                // it has to go on like this to both sides
                let run = |far: f32| {
                    let p = ahead(p, to + 90., far);
                    let aside = (-3..=3).map(|k| ahead(p, to, k as f32 * (5. + 0.05 * far.abs())));
                    let good = |p| (high.falls(p, to, off) / off).min(0.4 + high.falls(p, to + 180., off) / off);
                    aside.map(good).fold(0f32, f32::max)
                };
                let goes = RUN.map(|far| run(far).min(run(-far)));
                let goes = 0.5 * goes[0] + 0.3 * goes[1] + 0.2 * goes[2];
                let worth = lee.min(0.6) + 1.2 * goes.min(0.6) + 0.4 * back.min(0.25)
                    - 2.5 * high.hides(p, to + 180.)
                    - 1.2 * high.hides(p, to);
                if worth > 0.4 {
                    found.push(Site { at: p, along: to + 90., flat: p, worth });
                }
            }
        }
        work.step(48).await;
    }
    apart(&mut found, 320., level.side());
    work.stop().await;
    for s in &mut found {
        let gap = rocks.iter().map(|o| away(s.at, o.at, level.side()) - o.half[0]).fold(f32::MAX, f32::min);
        s.worth -= (60. - gap).clamp(0., 60.) * 0.02;
        // before the crest, as the wind comes, where it is least steep
        let some = (0..40).map(|k| {
            let p = ahead(s.at, s.along + 90., 12. + 5. * (k / 5) as f32);
            ahead(p, s.along, 12. * (k % 5) as f32 - 24.)
        });
        let some = some.map(|p| (high.slope(p, 4f32.max(level.cell)) + level.bare(p), p));
        s.flat = some.min_by(|a, b| a.0.total_cmp(&b.0)).expect("some").1;
    }
    found.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    found
}

/// Where many rocks stand together, the best first.
async fn rocks(level: &Level, rocks: &[Outcrop], work: &mut Work) -> Vec<Site> {
    let high = High(level);
    let large = |o: &Outcrop| (o.half[0] * o.half[1]).sqrt();
    let mut found = vec![];
    let inside = |v: f32| (0.15..0.85).contains(&(v / level.side()));
    for o in rocks.iter().filter(|o| large(o) > 5. && o.at.into_iter().all(inside)) {
        let (mut much, mut middle) = (0., [0.; 2]);
        for r in rocks {
            let far = away(o.at, r.at, level.side());
            let counts = (large(r) / 9.).min(1.6) * (1. - far / 130.).max(0.);
            much += counts;
            let by =
                [0, 1].map(|k| (r.at[k] - o.at[k] + level.side() * 1.5).rem_euclid(level.side()) - level.side() / 2.);
            middle = [0, 1].map(|k| middle[k] + by[k] * counts);
        }
        let at = [0, 1].map(|k| (o.at[k] + middle[k] / much).rem_euclid(level.side()));
        // more than so many are too many
        found.push(Site { at, along: 0., flat: at, worth: much.min(7.) - 6. * (high.slope(at, 30.) - 0.08).max(0.) });
        work.step(2).await;
    }
    apart(&mut found, 170., level.side());
    found
}

/// The same crest more exactly, as the finer squares of the land have it.
pub fn finer(site: Site, land: &Land) -> Site {
    let high = |p: [f32; 2]| land.height(p[0], p[1]);
    let sharp = |p: [f32; 2]| {
        let near = |far: f32| 0.5 * (high(ahead(p, site.along + 90., far)) + high(ahead(p, site.along - 90., far)));
        2. * high(p) - near(3.) - near(8.)
    };
    let some = (-80..=80).map(|k| ahead(site.at, site.along + 90., k as f32 * 0.5));
    let at = some.map(|p| (sharp(p), p)).max_by(|a, b| a.0.total_cmp(&b.0)).expect("some").1;
    let by = [0, 1].map(|k| at[k] - site.at[k]);
    let steep = |p: [f32; 2]| {
        let h = |x: f32, y: f32| high([p[0] + x, p[1] + y]);
        (h(2., 0.) - h(-2., 0.)).hypot(h(0., 2.) - h(0., -2.))
    };
    let some = (0..81).map(|k| [0, 1].map(|i| site.flat[i] + by[i] + ([k % 9, k / 9][i] as f32 - 4.) * 2.5));
    let flat = some.map(|p| (steep(p), p)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("some").1;
    Site { at, flat, ..site }
}

fn away(a: [f32; 2], b: [f32; 2], side: f32) -> f32 {
    let d = [0, 1].map(|k| {
        let d = a[k] - b[k];
        d - (d / side).round() * side
    });
    d[0].hypot(d[1])
}

/// Leaves only the best ones of those that are close to each other.
fn apart(all: &mut Vec<Site>, far: f32, side: f32) {
    all.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    let mut kept: Vec<Site> = vec![];
    for s in all.iter() {
        if kept.len() < 60 && kept.iter().all(|k| away(k.at, s.at, side) > far) {
            kept.push(*s);
        }
    }
    *all = kept;
}
