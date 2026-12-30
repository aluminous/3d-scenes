//! Where on a land a flight is worth it: at crests that stand free, so that the light reaches them from both sides, where many
//! rocks stand together, and along the edge of the tableland, where walls, sand and bare ground meet. The widest square of
//! the land is enough to find that out.

use crate::land::{Land, Level, N};
use crate::relief::rough;
use crate::rocks::{Outcrop, Raster};
use crate::work::Work;

/// What there is at a site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Crest,
    /// Many small rocks, or towers.
    Stones,
    /// Walls on one side, and open land on the other.
    Ridge,
}

/// A spot to fly round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub what: What,
    /// On the crest, or amid the rocks.
    pub at: [f32; 2],
    /// Which way the crest runs there, in degrees, with its steep side to the right. Or the ridge, with its walls to the left.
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

/// The best sites of this sort. The widest square of the land is enough.
pub async fn find(what: What, land: &Land, work: &mut Work) -> Vec<Site> {
    match what {
        What::Crest => crests(land, work).await,
        What::Stones => stones(land, work).await,
        What::Ridge => ridges(land, work).await,
    }
}

/// Crests that stand free, the best first, none close to another one.
async fn crests(land: &Land, work: &mut Work) -> Vec<Site> {
    let level = &*land.levels[0];
    let wind = land.wind[1].atan2(land.wind[0]).to_degrees();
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
                    found.push(Site { what: What::Crest, at: p, along: to + 90., flat: p, worth });
                }
            }
        }
        work.step(48).await;
    }
    apart(&mut found, 320., level.side());
    work.stop().await;
    for s in &mut found {
        let gap = land.outcrops.iter().map(|o| away(s.at, o.at, level.side()) - o.half[0]).fold(f32::MAX, f32::min);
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

/// Where many small rocks stand together, or towers that one can get round, the best first.
async fn stones(land: &Land, work: &mut Work) -> Vec<Site> {
    let level = &*land.levels[0];
    let high = High(level);
    // how much there is to see of each
    let shows = |o: &Outcrop| {
        let wide = o.mesa.map_or(o.half[0], |m| m.reach());
        let sand = (0..8).map(|k| high.at(ahead(o.at, k as f32 * 45., wide + 6.))).sum::<f32>() / 8.;
        let out = |less: f32, by: f32| ((o.top - sand - less) / by).clamp(0., 1.);
        match o.mesa {
            Some(_) if wide > 48. => 0.,
            Some(_) => 1.4 * out(9., 20.),
            None => ((o.half[0] * o.half[1]).sqrt() / 9.).min(1.6) * out(0.5, 4.),
        }
    };
    let mut rocks: Vec<(&Outcrop, f32)> = vec![];
    for o in land.outcrops.iter() {
        work.step(1).await;
        let much = shows(o);
        if much > 0.1 {
            rocks.push((o, much));
        }
    }
    let mut found = vec![];
    let inside = |v: f32| (0.15..0.85).contains(&(v / level.side()));
    for (o, _) in rocks.iter().filter(|o| o.1 > 0.5 && o.0.at.into_iter().all(inside)) {
        let (mut much, mut middle) = (0., [0.; 2]);
        for (r, large) in &rocks {
            let far = away(o.at, r.at, level.side());
            let counts = large * (1. - far / 130.).max(0.);
            much += counts;
            let by =
                [0, 1].map(|k| (r.at[k] - o.at[k] + level.side() * 1.5).rem_euclid(level.side()) - level.side() / 2.);
            middle = [0, 1].map(|k| middle[k] + by[k] * counts);
        }
        let at = [0, 1].map(|k| (o.at[k] + middle[k] / much).rem_euclid(level.side()));
        // more than so many are too many
        let worth = much.min(7.) - 6. * (high.slope(at, 30.) - 0.08).max(0.);
        found.push(Site { what: What::Stones, at, along: 0., flat: at, worth });
        work.step(2).await;
    }
    apart(&mut found, 170., level.side());
    found
}

/// The edge of the tableland, the best parts of it first.
async fn ridges(land: &Land, work: &mut Work) -> Vec<Site> {
    /// How large the squares are that are looked at one by one, in meters, and how many of them to each side of a site.
    const CELL: f32 = 24.;
    const MANY: i32 = 7;
    /// Lower rock is no wall.
    const WALL: f32 = 8.;
    let level = &*land.levels[0];
    let side = level.side();
    let n = (side / CELL).round();
    let mut rock = Raster::new([0.; 2], [side - 0.5 * CELL; 2], side / n, 0.);
    rough(land, &mut rock, work).await;
    let n = n as i32;
    let at = |i: i32, j: i32| (j.rem_euclid(n) * n + i.rem_euclid(n)) as usize;
    let mut sand = vec![0.; rock.v.len()];
    let mut bare = vec![0.; rock.v.len()];
    for i in 0..rock.v.len() {
        if i % 32 == 0 {
            work.step(2).await;
        }
        let p = rock.point(i);
        (sand[i], bare[i]) = (High(level).at(p), level.bare(p));
    }
    let mut found = vec![];
    for o in land.outcrops.iter().filter(|o| o.mesa.is_some()) {
        work.step(24).await;
        for k in 0..9 {
            // on it, and somewhat beside it to each side
            let by = [k % 3 - 1, k / 3 - 1].map(|v| v as f32 * 4.6);
            let [x, y] = [0, 1].map(|k| (o.at[k] / rock.cell + by[k]).floor() as i32);
            if [x, y].iter().any(|v| !(n / 16..n - n / 16).contains(v)) {
                continue;
            }
            let (mut walls, mut high, mut stony, mut middle) = (0., 0., 0., [0.; 2]);
            let (mut open, mut sum, mut squares) = (0., 0., 0.);
            for (i, j) in (-MANY..=MANY).flat_map(|j| (-MANY..=MANY).map(move |i| (i, j))) {
                let k = at(x + i, y + j);
                if rock.v[k] > WALL {
                    walls += 1.;
                    high += rock.v[k];
                    middle = [middle[0] + i as f32, middle[1] + j as f32];
                } else {
                    open += 1.;
                    stony += bare[k];
                    sum += sand[k];
                    squares += sand[k] * sand[k];
                }
            }
            if walls < 1. {
                continue;
            }
            let all = ((2 * MANY + 1) * (2 * MANY + 1)) as f32;
            let sat = |v: f32| v.clamp(0., 1.);
            let share: f32 = walls / all;
            let off = middle.map(|v| v / walls / MANY as f32);
            let dunes = (squares / open - (sum / open) * (sum / open)).max(0.).sqrt();
            let worth = 1.4 * sat((share - 0.04) / 0.14) * sat((0.62 - share) / 0.25)
                + 0.9 * sat((high / walls - WALL) / 26.)
                + 0.9 * sat(off[0].hypot(off[1]) / 0.42)
                + 0.6 * sat(stony / open / 0.10)
                + 0.5 * sat(dunes / 6.);
            let p = [x, y].map(|v| (v as f32 + 0.5) * rock.cell);
            // the walls lie to the left of the way it runs
            let along = off[1].atan2(off[0]).to_degrees() - 90.;
            found.push(Site { what: What::Ridge, at: p, along, flat: p, worth });
        }
    }
    apart(&mut found, 320., side);
    found
}

/// The same crest more exactly, as the finer squares of the land have it. Another site is where it is.
pub fn finer(site: Site, land: &Land) -> Site {
    if site.what != What::Crest {
        return site;
    }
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
