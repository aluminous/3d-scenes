//! Finds the two places among the walls of a tableland (`walls.rs`): where one stands on a rock and looks out between others
//! over the dunes, and where fallen blocks lie before a wall that the low sun reaches. No two of them are alike, so nothing
//! is compared with the land of the scene (as `spots.rs` does): each spot is judged by what a picture from there would be made
//! of. First roughly for all of the land, and then exactly for the best few, whose walls are raised for that.

use crate::land::Land;
use crate::outcrops::finest;
use crate::places::{Place, Which, PLACES};
use crate::rocks::{body, Raster};
use crate::sky::lamps;
use crate::work::{now, Work};
use std::collections::hash_map::{Entry, HashMap};

/// The two places, as `PLACES` counts them.
pub const LOOKOUT: usize = 10;
pub const FALLEN: usize = 8;

/// All of the land in few points: how high the sand lies, how high the rock, and whether that ground is bare. It goes round.
struct Wide {
    n: usize,
    cell: f32,
    sand: Vec<f32>,
    floor: Vec<f32>,
    bare: Vec<bool>,
}

/// A part of it with the rock as it is drawn. `rubble`: square meters of stones and blocks in each square meter.
struct Near {
    sand: Raster,
    floor: Raster,
    rubble: Raster,
}

/// How high a wall reaches above the sand, and the stones before it.
type Known = HashMap<(usize, [i32; 2]), (Raster, Raster)>;

/// What is at a point.
#[derive(Clone, Copy)]
struct Spot {
    floor: f32,
    rock: bool,
    bare: bool,
}

/// Something rises above the sand by more than any stone.
const ROCK: f32 = 1.5;

impl Wide {
    async fn new(land: &Land, work: &mut Work) -> Self {
        let side = land.levels[0].side();
        let n = (side / 4.).round() as usize;
        let cell = side / n as f32;
        let mut sand = Vec::with_capacity(n * n);
        let mut bare = Vec::with_capacity(n * n);
        for i in 0..n * n {
            if i % 32 == 0 {
                work.step(4).await;
            }
            let p = [(i % n) as f32 * cell, (i / n) as f32 * cell];
            sand.push(land.height(p[0], p[1]));
            bare.push(land.levels[0].bare(p) > 0.3);
        }
        let mut floor = sand.clone();
        let mut layers = None;
        for o in land.outcrops.iter() {
            let Some(m) = &o.mesa else { continue };
            let layers = layers.get_or_insert_with(|| m.layers());
            let reach = m.reach();
            let [from, to] = [-1., 1.].map(|s| [0, 1].map(|k| ((o.at[k] + s * reach) / cell).floor() as i32));
            for y in from[1]..=to[1] {
                work.step(2 * (to[0] - from[0]) as u32).await;
                for x in from[0]..=to[0] {
                    let p = [x as f32 * cell - o.at[0], y as f32 * cell - o.at[1]];
                    let i = y.rem_euclid(n as i32) as usize * n + x.rem_euclid(n as i32) as usize;
                    floor[i] = floor[i].max(m.top(layers, o.at, p));
                }
            }
        }
        Self { n, cell, sand, floor, bare }
    }

    fn on(&self, p: [f32; 2]) -> usize {
        let [x, y] = p.map(|v| (v / self.cell).round().rem_euclid(self.n as f32) as usize % self.n);
        y * self.n + x
    }

    fn at(&self, p: [f32; 2]) -> Spot {
        let i = self.on(p);
        Spot { floor: self.floor[i], rock: self.floor[i] > self.sand[i] + ROCK, bare: self.bare[i] }
    }
}

impl Near {
    /// The square around a point. `known`: the walls that have been raised already.
    async fn new(land: &Land, wide: &Wide, at: [f32; 2], known: &mut Known, work: &mut Work) -> Self {
        /// So far around it all walls are raised, and so far the square reaches.
        const RAISED: f32 = 44.;
        const REACH: f32 = 110.;
        let side = land.levels[0].side();
        let empty = Raster::new(at.map(|v| v - REACH), at.map(|v| v + REACH), 1., 0.);
        let mut sand = empty.clone();
        for i in 0..sand.v.len() {
            if i % 32 == 0 {
                work.step(4).await;
            }
            let p = sand.point(i);
            sand.v[i] = land.height(p[0], p[1]);
        }
        let mut near = Self { floor: sand.clone(), sand, rubble: empty };
        let mut raised = vec![];
        for (number, o) in land.outcrops.iter().enumerate() {
            let Some(m) = &o.mesa else { continue };
            let turns = [0, 1].map(|k| ((at[k] - o.at[k]) / side).round() as i32);
            let there = [0, 1].map(|k| o.at[k] + turns[k] as f32 * side);
            if m.nearest([0, 1].map(|k| at[k] - there[k])) > RAISED {
                continue;
            }
            // where the land has gone round others may stand (`rocks::again`), but nobody looks from there
            if let Entry::Vacant(place) = known.entry((number, turns)) {
                let b = body(*o, number, 0, there, finest(o, 0), [0.; 2], land.bare()).await;
                let mut rubble = Raster { v: vec![0.; b.lift.v.len()], ..b.lift.clone() };
                for t in b.triangles.iter().filter(|t| t.own >> 30 == 0) {
                    let [p, q, r] = t.points.map(|p| p.at);
                    let (a, b) = ([q[0] - p[0], q[1] - p[1]], [r[0] - p[0], r[1] - p[1]]);
                    if let Some(i) = rubble.on([(p[0] + q[0] + r[0]) / 3., (p[1] + q[1] + r[1]) / 3.]) {
                        rubble.v[i] += 0.5 * (a[0] * b[1] - a[1] * b[0]).max(0.) / (rubble.cell * rubble.cell);
                    }
                }
                place.insert((b.lift, rubble));
            }
            raised.push((number, turns));
        }
        for i in 0..near.sand.v.len() {
            if i % 32 == 0 {
                work.step(4).await;
            }
            let p = near.sand.point(i);
            let mut up = 0f32;
            for (lift, rubble) in raised.iter().filter_map(|k| known.get(k)) {
                up = up.max(lift.smooth(p));
                near.rubble.v[i] = near.rubble.v[i].max(rubble.at(p));
            }
            // beyond them it is known roughly
            let far = (p[0] - at[0]).hypot(p[1] - at[1]) > RAISED + 12.;
            let rough = if far { wide.at(p).floor } else { f32::MIN };
            near.floor.v[i] = (near.sand.v[i] + up).max(rough);
        }
        near
    }

    fn at(&self, wide: &Wide, p: [f32; 2]) -> Spot {
        match self.sand.on(p) {
            Some(i) => {
                Spot { floor: self.floor.v[i], rock: self.floor.v[i] > self.sand.v[i] + ROCK, bare: wide.at(p).bare }
            }
            None => wide.at(p),
        }
    }
}

/// So many ways are looked, and at so many distances, in meters.
const WAYS: usize = 72;
const FAR: [f32; 34] = [
    1.5, 2.5, 3.5, 5., 6., 7., 8., 9., 10., 12., 14., 17., 20., 24., 28., 33., 39., 46., 54., 63., 74., 87., 102.,
    120., 140., 165., 195., 230., 270., 320., 380., 450., 650., 900.,
];

/// What one sees one way, in degrees from the lower edge of the picture up.
#[derive(Clone, Copy, Default)]
struct Sector {
    /// The rock that one stands on.
    slab: f32,
    /// Rock close by, above the horizon and below it, and how far away that is.
    above: f32,
    below: f32,
    close: f32,
    /// Sand close by and farther away, stony ground, and rock far away.
    sand: f32,
    dunes: f32,
    stony: f32,
    mesas: f32,
    /// How deep the ground lies below the eye some hundred meters away, in meters.
    deep: f32,
}

const DOWN: f32 = -31.;

fn around(at: [f32; 2], foot: f32, eye: f32, spot: impl Fn([f32; 2]) -> Spot) -> [Sector; WAYS] {
    std::array::from_fn(|k| {
        let (s, c) = (k as f32 / WAYS as f32 * std::f32::consts::TAU).sin_cos();
        let mut out = Sector { close: 99., ..Sector::default() };
        let mut seen = DOWN;
        for far in FAR {
            let it = spot([at[0] + c * far, at[1] + s * far]);
            if (120. ..=380.).contains(&far) {
                out.deep += (eye - it.floor).clamp(-30., 90.) / 8.;
            }
            let up = ((it.floor - eye) / far).atan().to_degrees();
            if up <= seen {
                continue;
            }
            let own = it.rock && far <= 14. && (it.floor - foot).abs() < 2.5;
            let high = up.max(0.) - seen.max(0.);
            match (it.rock, it.bare) {
                _ if own => out.slab += up - seen,
                (true, _) if far <= 110. => {
                    out.above += high;
                    out.below += up - seen - high;
                    if out.close > 98. && up - seen > 1. {
                        out.close = far;
                    }
                }
                (true, _) => out.mesas += up - seen,
                (_, true) => out.stony += up - seen,
                _ if far < 50. => out.sand += up - seen,
                _ => out.dunes += up - seen,
            }
            seen = up;
        }
        out
    })
}

fn sat(v: f32) -> f32 {
    v.clamp(0., 1.)
}

/// How good a picture from a rock is that looks the way `to`, one of `WAYS`: a slab in front, a crag on either side, between
/// them the dunes far below, and other rocks on the horizon. `over`: how high above the sand one stands.
fn outlook(all: &[Sector; WAYS], to: usize, over: f32) -> f32 {
    let at = |k: i32| &all[(to as i32 + k).rem_euclid(WAYS as i32) as usize];
    let most = |ks: std::ops::RangeInclusive<i32>, side: i32, what: fn(&Sector) -> f32| {
        ks.map(|k| what(at(k * side))).fold(0., f32::max)
    };
    let mean =
        |wide: i32, what: fn(&Sector) -> f32| (-wide..=wide).map(|k| what(at(k))).sum::<f32>() / (2 * wide + 1) as f32;
    // toward the left the angle grows
    let crag = |side: i32| {
        let high = most(3..=7, side, |s| s.above);
        let all = most(2..=6, side, |s| s.above + s.below);
        // a tall picture shows only what is near the middle
        let tall = most(2..=3, side, |s| s.above);
        1.5 * sat(high / 11.) + 0.8 * sat(all / 20.) - 0.05 * (high - 28.).max(0.) + 0.7 * sat(tall / 8.)
    };
    let (front, middle) = (mean(6, |s| s.slab), mean(2, |s| s.slab));
    let close = (-6..=6).map(|k| at(k).close).fold(99., f32::min);
    // the sun comes from the right
    1.15 * crag(1) + crag(-1) + 1.6 * sat(front / 9.) - 0.10 * (front - 14.).max(0.) - 0.10 * (middle - 12.).max(0.)
        + 3.0 * sat(mean(4, |s| s.dunes) / 11.)
        + 0.6 * sat(mean(4, |s| s.stony) / 2.)
        + 2.0 * sat((mean(3, |s| s.deep) - 8.) / 32.)
        + 1.2 * sat(mean(5, |s| s.mesas) / 2.5)
        - 0.35 * mean(2, |s| s.above)
        - 0.8 * sat((9. - close) / 6.)
        + 0.6 * sat((over - 10.) / 20.)
}

/// How good a picture from the sand is: a wall on one side, stones at its foot, and the open land on the other side. `stones`:
/// how much rubble there is that way.
fn before(all: &[Sector; WAYS], to: usize, stones: &[f32; WAYS]) -> f32 {
    let k = |k: i32| (to as i32 + k).rem_euclid(WAYS as i32) as usize;
    let mean = |ks: std::ops::RangeInclusive<i32>, what: &dyn Fn(usize) -> f32| {
        let many = ks.clone().count() as f32;
        ks.map(|i| what(k(i))).sum::<f32>() / many
    };
    let above = |i: usize| all[i].above;
    // a tall picture shows no more than the first 14 degrees
    let (left, right) = (mean(1..=4, &above), mean(-4..=-1, &above));
    let (more, less) = (left.max(right), left.min(right));
    let tall = mean(1..=2, &above).max(mean(-2..=-1, &above));
    let close = (-6..=6).map(|i| all[k(i)].close).fold(99., f32::min);
    1.6 * sat(more / 17.) + 0.8 * sat(tall / 14.) - 0.05 * (more - 30.).max(0.) + 1.2 * sat((more - less) / 10.)
        - 0.6 * sat((less - 9.) / 9.)
        + 2.2 * sat(mean(-4..=4, &|i| stones[i]) / 5.)
        + 0.8 * sat(mean(-6..=6, &|i| all[i].sand + all[i].dunes) / 14.)
        + 0.5 * sat(mean(-6..=6, &|i| all[i].mesas + all[i].stony) / 2.)
        - 1.2 * sat((10. - close) / 6.)
}

/// Whether the sun reaches a point.
fn lit(p: [f32; 3], sun: [f32; 3], spot: &impl Fn([f32; 2]) -> Spot) -> bool {
    const STEPS: [f32; 16] = [2., 3.5, 5., 7., 9.5, 13., 17., 22., 28., 35., 45., 57., 72., 90., 115., 150.];
    let flat = sun[0].hypot(sun[1]);
    STEPS.iter().all(|far| {
        let [x, y, up] = sun.map(|v| v / flat * far);
        spot([p[0] + x, p[1] + y]).floor < p[2] + 0.3 + up
    })
}

/// Which way the sun should stand at noon, against the way `to` that one looks, and how much light that brings to what is seen
/// at the hour that suits the place. `points`: what should be in the light.
fn noon(place: usize, to: f32, points: &[[f32; 3]], spot: &impl Fn([f32; 2]) -> Spot) -> (f32, f32) {
    let Place { noon, to: there, hour, .. } = PLACES[place];
    // on the land of the scene it was chosen by eye
    let first = noon - there;
    let light = |by: f32| {
        let sun = lamps(hour, (to + first + by).to_radians()).sun;
        let many = points.iter().filter(|p| lit(**p, sun, spot)).count();
        many as f32 / points.len().max(1) as f32 - 0.004 * by.abs()
    };
    [0., -6., 6., -12., 12., -20., 20., -30.].map(|by| (first + by, light(by))).into_iter().fold((0., -1.), |a, b| {
        if b.1 > a.1 {
            b
        } else {
            a
        }
    })
}

fn angle(k: usize) -> f32 {
    k as f32 * 360. / WAYS as f32
}

/// One of the places on this land.
fn there(number: usize, at: [f32; 2], k: usize, noon: f32) -> Place {
    Place { at, to: angle(k), noon: angle(k) + noon, ..PLACES[number] }
}

/// The best of all, no two of them from the same spot. `apart`: so many meters lie between them.
fn best(mut all: Vec<(f32, Place)>, many: usize, apart: f32) -> Vec<(f32, Place)> {
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<(f32, Place)> = vec![];
    for one in all {
        let far = |p: &Place| (p.at[0] - one.1.at[0]).hypot(p.at[1] - one.1.at[1]);
        if out.len() < many && out.iter().all(|o| far(&o.1) > apart) {
            out.push(one);
        }
    }
    out
}

/// The way that is worth most.
fn way(worth: impl Fn(usize) -> f32) -> (f32, usize) {
    (0..WAYS).map(|k| (worth(k), k)).fold((f32::MIN, 0), |a, b| if b.0 > a.0 { b } else { a })
}

/// What is known of the land while they are looked for.
struct Finder<'a> {
    land: &'a Land,
    wide: Wide,
    /// The walls that have been raised already, by number and how often the land has gone round there.
    known: Known,
}

impl Finder<'_> {
    /// Where one could stand on a rock and look out, judged roughly.
    async fn rough(&self, work: &mut Work) -> Vec<(f32, Place)> {
        let wide = &self.wide;
        let mut out = vec![];
        for i in 0..wide.n * wide.n {
            let (here, over) = (wide.floor[i], wide.floor[i] - wide.sand[i]);
            if over < LEAST {
                continue;
            }
            let p = [(i % wide.n) as f32 * wide.cell, (i / wide.n) as f32 * wide.cell];
            let flat = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]]
                .iter()
                .filter(|w| (wide.at([0, 1].map(|k| p[k] + w[k] * wide.cell)).floor - here).abs() < 1.2);
            if flat.count() < 3 {
                continue;
            }
            work.step(48).await;
            let all = around(p, here, here + PLACES[LOOKOUT].up, |p| wide.at(p));
            let (good, k) = way(|k| outlook(&all, k, over));
            out.push((good, there(LOOKOUT, p, k, 0.)));
        }
        out
    }

    /// The same exactly, for all points around one of them.
    async fn lookouts(&mut self, about: [f32; 2], work: &mut Work) -> Vec<(f32, Place)> {
        let near = Near::new(self.land, &self.wide, about, &mut self.known, work).await;
        let spot = |p: [f32; 2]| near.at(&self.wide, p);
        let mut out: Vec<(f32, Place)> = vec![];
        let mut most = f32::MIN;
        for i in 0..(2 * REACH + 1).pow(2) {
            let p = [i % (2 * REACH + 1), i / (2 * REACH + 1)].map(|v| v as f32 - REACH as f32);
            let p = [about[0] + p[0], about[1] + p[1]];
            let Some(on) = near.floor.on(p) else { continue };
            let (here, over) = (near.floor.v[on], near.floor.v[on] - near.sand.v[on]);
            if over < LEAST || !level(p, 1., here, 0.42, &spot) {
                continue;
            }
            work.step(48).await;
            let all = around(p, here, here + PLACES[LOOKOUT].up, spot);
            let (good, k) = way(|k| outlook(&all, k, over));
            if good + 1.5 < most {
                continue;
            }
            most = most.max(good);
            // the slab before us should lie in the sun, or most of it
            let slab: Vec<[f32; 3]> =
                [[2.5, -0.35], [2.5, 0.35], [4.5, -0.4], [4.5, 0.], [4.5, 0.4], [7., -0.3], [7., 0.2]]
                    .iter()
                    .filter_map(|[far, by]| {
                        let (s, c) = (angle(k).to_radians() + by).sin_cos();
                        let q = [p[0] + c * far, p[1] + s * far];
                        let it = spot(q);
                        (it.floor > here - 2.5).then_some([q[0], q[1], it.floor])
                    })
                    .collect();
            let (noon, light) = noon(LOOKOUT, angle(k), &slab, &spot);
            out.push((good + 1.2 * light, there(LOOKOUT, p, k, noon)));
        }
        out
    }

    /// Where one could stand on the sand before a wall, judged roughly: so far from a point at most, to each side.
    async fn walls(&self, about: [f32; 2], far: f32, work: &mut Work) -> Vec<(f32, Place)> {
        /// How far one sees nothing but sand at least.
        const FREE: f32 = 6.;
        let wide = &self.wide;
        let mut out = vec![];
        let many = (far / wide.cell) as i32;
        for i in 0..(2 * many + 1).pow(2) {
            let by = [i % (2 * many + 1), i / (2 * many + 1)].map(|v| (v - many) as f32 * wide.cell);
            let p = [about[0] + by[0], about[1] + by[1]];
            let here = wide.at(p).floor;
            let rock = |k: usize| {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                wide.at([p[0] + c * FREE, p[1] + s * FREE]).rock
            };
            work.step(8).await;
            if wide.at(p).rock || (0..8).any(rock) {
                continue;
            }
            work.step(48).await;
            let all = around(p, here, here + PLACES[FALLEN].up, |p| wide.at(p));
            let (good, k) = way(|k| before(&all, k, &[0.; WAYS]));
            out.push((good, there(FALLEN, p, k, 0.)));
        }
        out
    }

    /// Where one could stand on the sand before a wall, not far from a point.
    async fn fallen(&mut self, about: [f32; 2], work: &mut Work) -> Vec<(f32, Place)> {
        let near = Near::new(self.land, &self.wide, about, &mut self.known, work).await;
        let spot = |p: [f32; 2]| near.at(&self.wide, p);
        let mut spots: Vec<(f32, Place)> = vec![];
        for i in 0..60 * 60 {
            let p = [i % 60, i / 60].map(|v| (v as f32 - 30.) * 2.);
            let p = [about[0] + p[0], about[1] + p[1]];
            let Some(on) = near.floor.on(p) else { continue };
            let here = near.floor.v[on];
            if here > near.sand.v[on] + 0.3 || !level(p, 2., here, 0.30, &spot) {
                continue;
            }
            work.step(64).await;
            let all = around(p, here, here + PLACES[FALLEN].up, spot);
            let stones: [f32; WAYS] = std::array::from_fn(|k| {
                let (s, c) = angle(k).to_radians().sin_cos();
                let on = |far: f32| near.rubble.at([p[0] + c * far, p[1] + s * far]).max(0.);
                // as much of the picture as they take
                let ways = [6., 7., 8., 9., 10., 12., 14., 16., 18., 21., 24., 28.];
                ways.iter().map(|far| on(*far).min(1.) * 9. / far).sum()
            });
            let (good, k) = way(|k| before(&all, k, &stones));
            spots.push((good, there(FALLEN, p, k, 0.)));
        }
        spots.sort_by(|a, b| b.0.total_cmp(&a.0));
        spots.truncate(160);
        for (good, place) in &mut spots {
            work.step(64).await;
            let p = place.at;
            let eye = spot(p).floor + PLACES[FALLEN].up;
            // where the wall is that we see
            let mut points: Vec<[f32; 3]> = (0..27)
                .filter_map(|i| {
                    let (s, c) = (place.to + (i % 9) as f32 * 5. - 20.).to_radians().sin_cos();
                    let steep = [0.05, 0.16, 0.30][i / 9];
                    let up = |far: f32| spot([p[0] + c * far, p[1] + s * far]).floor > eye + steep * far;
                    let far = FAR.iter().find(|far| up(**far))? - 1.5;
                    Some([p[0] + c * far, p[1] + s * far, eye + steep * far])
                })
                .collect();
            // and the sand before it
            points.extend((0..12).map(|i| {
                let (s, c) = (place.to + (i % 4) as f32 * 11. - 16.5).to_radians().sin_cos();
                let far = [5., 10., 18.][i / 4];
                let q = [p[0] + c * far, p[1] + s * far];
                [q[0], q[1], spot(q).floor]
            }));
            let (noon, light) = noon(FALLEN, place.to, &points, &spot);
            *good += 6. * light;
            place.noon = place.to + noon;
        }
        spots
    }
}

/// Where they are, on a land of which only the widest square is known. A land without a tableland has no such places, but there
/// is none.
pub async fn find(land: &Land, work: &mut Work) -> Vec<(usize, Place)> {
    let mut finder = Finder { land, wide: Wide::new(land, work).await, known: Known::new() };
    let mut all = vec![];
    for (_, p) in best(finder.rough(work).await, MANY, 45.) {
        all.extend(finder.lookouts(p.at, work).await);
    }
    let Some((_, lookout)) = best(all, 1, 0.).pop() else { return vec![] };
    // the other lies in the same finer square, and well inside it
    let (s, c) = (lookout.to - PLACES[LOOKOUT].to).to_radians().sin_cos();
    let middle = [lookout.at[0] + AHEAD[0] * c - AHEAD[1] * s, lookout.at[1] + AHEAD[0] * s + AHEAD[1] * c];
    let mut all = vec![];
    for (_, p) in best(finder.walls(middle, 160., work).await, 3, 50.) {
        all.extend(finder.fallen(p.at, work).await);
    }
    let fallen = best(all, 1, 0.).pop().map_or(there(FALLEN, lookout.at, 0, 0.), |f| f.1);
    vec![(LOOKOUT, lookout), (FALLEN, fallen)]
}

/// Where the middle of the finer square lies that holds both of them, from the first on the land of the scene.
pub const AHEAD: [f32; 2] = [-35., -20.];
/// The lowest rock that one stands on.
const LEAST: f32 = 7.;
/// So many spots are looked at exactly, and so many meters to each side of them.
const MANY: usize = 5;
const REACH: usize = 13;

/// Whether one can stand there, and take a few steps: no point of the ground close by is much higher or lower. `step`: that
/// goes twice as far to each side.
fn level(p: [f32; 2], step: f32, here: f32, most: f32, spot: &impl Fn([f32; 2]) -> Spot) -> bool {
    (0..25).all(|i| {
        let by = [i % 5, i / 5].map(|v| (v as f32 - 2.) * step);
        let far = by[0].hypot(by[1]).max(1.);
        (spot([p[0] + by[0], p[1] + by[1]]).floor - here).abs() < most * far
    })
}

/// The best of both on a land of the scene, and how good they are: all over it, or only near a point.
pub fn first(which: Which, near: Option<[f32; 2]>) -> [Vec<(f32, Place)>; 2] {
    let work = &mut Work::default();
    let land = &crate::scene::load(which);
    now(async {
        let mut finder = Finder { land, wide: Wide::new(land, work).await, known: Known::new() };
        let spots = match near {
            Some(p) => vec![p],
            None => best(finder.rough(work).await, MANY, 45.).iter().map(|b| b.1.at).collect(),
        };
        let (mut a, mut b) = (vec![], vec![]);
        for p in spots {
            a.extend(finder.lookouts(p, work).await);
            b.extend(finder.fallen(p, work).await);
        }
        [best(a, 12, 6.), best(b, 12, 10.)]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::Land;
    use crate::scene::load;

    /// A land with the walls that stand near a point.
    fn raised(land: Land, at: [f32; 2]) -> Near {
        let wide = now(Wide::new(&land, &mut Work::default()));
        now(Near::new(&land, &wide, at, &mut Known::new(), &mut Work::default()))
    }

    /// Both places lie in one finer square: one high on a rock with nothing in front of it, one on the sand. That is so for
    /// those of the scene, which were chosen by eye, and for those that are found there.
    #[test]
    fn both_lie_where_they_should() {
        let mut land = load(Which::Rocks);
        // as a new land has it when they are looked for
        let fine = land.levels[1].window();
        land.levels.truncate(1);
        let found = now(find(&land, &mut Work::default()));
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), [LOOKOUT, FALLEN]);
        for [lookout, fallen] in [[found[0].1, found[1].1], [LOOKOUT, FALLEN].map(|n| PLACES[n])] {
            for p in [&lookout, &fallen] {
                println!("{}: at={:.0}/{:.0},to={:.0},noon={:.0}", p.name, p.at[0], p.at[1], p.to, p.noon);
            }
            let (s, c) = (lookout.to - PLACES[LOOKOUT].to).to_radians().sin_cos();
            let ahead = [AHEAD[0] * c - AHEAD[1] * s, AHEAD[0] * s + AHEAD[1] * c];
            let half = 0.5 * (fine.to[0] - fine.from[0]) - fine.soft;
            for k in 0..2 {
                let off = fallen.at[k] - lookout.at[k] - ahead[k];
                assert!(off.abs() < half, "{off} m from the middle of the finer square");
            }
            let near = raised(load(Which::Rocks), lookout.at);
            let i = near.floor.on(lookout.at).unwrap();
            assert!(near.floor.v[i] - near.sand.v[i] > LEAST, "too low");
            let eye = near.floor.v[i] + lookout.up;
            let (s, c) = lookout.to.to_radians().sin_cos();
            for far in 1..40 {
                let up = near.floor.smooth([lookout.at[0] + c * far as f32, lookout.at[1] + s * far as f32]) - eye;
                assert!(up < 0.1 * far as f32, "{up} m of rock at {far} m");
            }
            let near = raised(load(Which::Rocks), fallen.at);
            let free = |x: i32, y: i32| {
                let i = near.floor.on([fallen.at[0] + x as f32, fallen.at[1] + y as f32]).unwrap();
                near.floor.v[i] - near.sand.v[i] < fallen.up - 0.5
            };
            assert!((-2..3).all(|x| (-2..3).all(|y| free(x, y))), "rock where one stands");
        }
    }
}
