//! Finds the two places among the walls of a tableland (`walls.rs`): where one stands on a rock and looks out between others
//! over the dunes, and where fallen blocks lie before a wall that the low sun reaches. No two of them are alike, so nothing
//! is compared with the land of the scene (as `spots.rs` does): each spot is judged by what a picture from there would be made
//! of. First roughly for all of the land, then closely for the best few, and at last exactly for the best of these: only
//! there walls are raised as they will be drawn, as that takes by far the longest.

use crate::land::Land;
use crate::places::{Place, Which, PLACES};
use crate::rocks::{self, buried, shape, Raster};
use crate::sky::lamps;
use crate::walls;
use crate::work::{now, Work};
use std::collections::hash_map::{Entry, HashMap};

/// The two places, as `PLACES` counts them.
pub const LOOKOUT: usize = 10;
pub const FALLEN: usize = 8;

/// All of the land in few points: how high the sand lies, how high the rock, and whether that ground is bare. It goes round.
/// `rubble`: square meters of large stones in each square meter, as far as somebody has asked for them (`strew`).
struct Wide {
    n: usize,
    cell: f32,
    sand: Vec<f32>,
    floor: Vec<f32>,
    bare: Vec<bool>,
    rubble: Vec<f32>,
}

/// A part of it more finely. `stand`: where the feet are of somebody who stands there (`Land::floor`), who keeps a little off
/// the edges. `rubble`: square meters of stones and blocks in each square meter, as far as that is known.
struct Near {
    sand: Raster,
    floor: Raster,
    stand: Raster,
    rubble: Raster,
}

/// How high a wall reaches above the sand, the same for somebody who stands on it, and the stones before it: by number, by how
/// often the land has gone round there, and by which of its forms that is.
type Known = HashMap<(usize, [i32; 2], usize), [Raster; 3]>;

/// What is at a point.
#[derive(Clone, Copy)]
struct Spot {
    floor: f32,
    rock: bool,
    /// A block that is lower than that.
    block: bool,
    bare: bool,
}

/// Something rises above the sand by more than any stone.
const ROCK: f32 = 1.5;
/// The lowest block that one does not look over as if it were not there.
const BLOCK: f32 = 0.4;
/// How much work it is to look round from a spot (`around`).
const LOOK: u32 = 110;

impl Wide {
    async fn new(land: &Land, work: &mut Work) -> Self {
        let side = land.levels[0].side();
        let n = (side / 4.).round() as usize;
        let cell = side / n as f32;
        let mut sand = Vec::with_capacity(n * n);
        let mut bare = Vec::with_capacity(n * n);
        for i in 0..n * n {
            if i % 32 == 0 {
                work.step(2).await;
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
                work.step((to[0] - from[0]) as u32 / 2).await;
                for x in from[0]..=to[0] {
                    let p = [x as f32 * cell - o.at[0], y as f32 * cell - o.at[1]];
                    let i = y.rem_euclid(n as i32) as usize * n + x.rem_euclid(n as i32) as usize;
                    floor[i] = floor[i].max(m.top(layers, o.at, p));
                }
            }
        }
        Self { n, cell, sand, floor, bare, rubble: vec![0.; n * n] }
    }

    /// Finds out where large stones lie before the walls that stand no farther from a point than that.
    async fn strew(&mut self, land: &Land, about: [f32; 2], far: f32, work: &mut Work) {
        let side = land.levels[0].side();
        for (number, o) in land.outcrops.iter().enumerate() {
            let Some(m) = &o.mesa else { continue };
            let to = [0, 1].map(|k| about[k] - o.at[k]);
            if m.nearest(to.map(|v| v - (v / side).round() * side)) > far {
                continue;
            }
            let place = rocks::Place { o: *o, number, seed: 0, finest: 0., home: [0.; 2] };
            for stone in walls::scree(&place, m, &|x, y| land.height(x, y), &|size| size > 0.6, work).await {
                let i = self.on(stone.at);
                if self.floor[i] < self.sand[i] + ROCK {
                    self.rubble[i] += 0.7 * (stone.size / self.cell).powi(2);
                }
            }
        }
    }

    fn on(&self, p: [f32; 2]) -> usize {
        let [x, y] = p.map(|v| (v / self.cell).round().rem_euclid(self.n as f32) as usize % self.n);
        y * self.n + x
    }

    fn at(&self, p: [f32; 2]) -> Spot {
        let i = self.on(p);
        Spot { floor: self.floor[i], rock: self.floor[i] > self.sand[i] + ROCK, block: false, bare: self.bare[i] }
    }
}

impl Near {
    /// The square around a point. `exact`: walls up to so far away stand there as they will be drawn, and the others as they
    /// look from afar, which takes a tenth of the time. `known`: those that have been raised already.
    async fn new(land: &Land, wide: &Wide, at: [f32; 2], exact: f32, known: &mut Known, work: &mut Work) -> Self {
        /// So far around it is known better than `wide` tells, and so far the square reaches.
        const CLOSE: f32 = 56.;
        const REACH: f32 = 110.;
        let side = land.levels[0].side();
        let empty = Raster::new(at.map(|v| v - REACH), at.map(|v| v + REACH), 1., 0.);
        let mut sand = empty.clone();
        for i in 0..sand.v.len() {
            if i % 32 == 0 {
                work.step(2).await;
            }
            let p = sand.point(i);
            sand.v[i] = land.height(p[0], p[1]);
        }
        let mut near = Self { floor: sand.clone(), stand: sand.clone(), sand, rubble: empty.clone() };
        let close = |p: [f32; 2]| (p[0] - at[0]).hypot(p[1] - at[1]) < CLOSE;
        for (number, o) in land.outcrops.iter().enumerate() {
            let Some(m) = &o.mesa else { continue };
            let turns = [0, 1].map(|k| ((at[k] - o.at[k]) / side).round() as i32);
            let there = [0, 1].map(|k| o.at[k] + turns[k] as f32 * side);
            let far = m.nearest([0, 1].map(|k| at[k] - there[k]));
            if far > CLOSE {
                continue;
            }
            let kind = if far > exact { 2 } else { 0 };
            // the land goes round, and beyond its edge the same walls have another look, as in the picture (`rocks::again`)
            if let Entry::Vacant(place) = known.entry((number, turns, kind)) {
                let wall = shape(*o, number, rocks::again(turns), there, kind, [0.; 2], land, work).await;
                let tops = &wall.heap.tops;
                let mut up = wall.heap.over(BLOCK, &wall.sand, work).await;
                for i in 0..up.v.len() {
                    up.v[i] = (up.v[i] - wall.sand.at(tops.point(i))).max(0.);
                }
                let mut rubble = Raster { v: vec![0.; tops.v.len()], ..tops.clone() };
                for t in wall.heap.corners.chunks(3).filter(|t| t[0].own >> 28 == 1 && !buried(t, &wall.sand)) {
                    let [p, q, r] = [0, 1, 2].map(|k| t[k].at);
                    let (a, b) = ([q[0] - p[0], q[1] - p[1]], [r[0] - p[0], r[1] - p[1]]);
                    if let Some(i) = rubble.on([(p[0] + q[0] + r[0]) / 3., (p[1] + q[1] + r[1]) / 3.]) {
                        rubble.v[i] += 0.5 * (a[0] * b[1] - a[1] * b[0]).max(0.) / (rubble.cell * rubble.cell);
                    }
                }
                place.insert([up, wall.lift(work).await, rubble]);
                work.stop().await;
            }
            let Some([up, lift, rubble]) = known.get(&(number, turns, kind)) else { continue };
            // close by, and where it is
            let from = [0, 1].map(|k| up.from[k].clamp(at[k] - CLOSE, at[k] + CLOSE));
            let to = [0, 1].map(|k| (up.from[k] + up.n[k] as f32 * up.cell).clamp(at[k] - CLOSE, at[k] + CLOSE));
            let [left, right, top, bottom] = empty.cells(from, to);
            for y in top..=bottom {
                work.step((right - left) as u32 / 8).await;
                for i in y * empty.n[0] + left..=y * empty.n[0] + right {
                    let p = empty.point(i);
                    near.floor.v[i] = near.floor.v[i].max(near.sand.v[i] + up.smooth(p));
                    near.stand.v[i] = near.stand.v[i].max(near.sand.v[i] + lift.smooth(p));
                    near.rubble.v[i] = near.rubble.v[i].max(rubble.at(p));
                }
            }
        }
        for i in 0..near.sand.v.len() {
            if i % 32 == 0 {
                work.step(1).await;
            }
            let p = empty.point(i);
            if !close(p) {
                near.floor.v[i] = near.floor.v[i].max(wide.at(p).floor);
            }
        }
        near
    }

    fn at(&self, wide: &Wide, p: [f32; 2]) -> Spot {
        match self.sand.on(p) {
            Some(i) => {
                let over = self.floor.v[i] - self.sand.v[i];
                Spot {
                    floor: self.floor.v[i],
                    rock: over > ROCK,
                    block: over > BLOCK && over <= ROCK,
                    bare: wide.at(p).bare,
                }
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
    /// The rock that one stands on, and how much of that is steep, as the face of a step is.
    slab: f32,
    face: f32,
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
    /// All but sand within a few steps, no more than a tall picture shows of it.
    near: f32,
}

const DOWN: f32 = -31.;

fn around(at: [f32; 2], foot: f32, eye: f32, spot: impl Fn([f32; 2]) -> Spot) -> [Sector; WAYS] {
    std::array::from_fn(|k| {
        let (s, c) = (k as f32 / WAYS as f32 * std::f32::consts::TAU).sin_cos();
        let mut out = Sector { close: 99., ..Sector::default() };
        let mut seen = DOWN;
        let mut last = [0., foot];
        for far in FAR {
            let it = spot([at[0] + c * far, at[1] + s * far]);
            let steep = it.floor - last[1] > 0.6 * (far - last[0]);
            last = [far, it.floor];
            if (120. ..=380.).contains(&far) {
                out.deep += (eye - it.floor).clamp(-30., 90.) / 8.;
            }
            let up = ((it.floor - eye) / far).atan().to_degrees();
            if up <= seen {
                continue;
            }
            if far < 8. && (it.rock || it.block) {
                out.near += up.min(20.) - seen.min(20.);
            }
            let own = it.rock && far <= 14. && (it.floor - foot).abs() < 2.5;
            let high = up.max(0.) - seen.max(0.);
            match (it.rock, it.bare) {
                _ if own => {
                    out.slab += up - seen;
                    out.face += if steep { up - seen } else { 0. };
                }
                (true, _) if far <= 110. => {
                    out.above += high;
                    out.below += up - seen - high;
                    if out.close > 98. && up - seen > 1. {
                        out.close = far;
                    }
                }
                (true, _) => out.mesas += up - seen,
                _ if it.block => {}
                (_, true) => out.stony += up - seen,
                _ if far < 50. => out.sand += up - seen,
                _ => out.dunes += up - seen,
            }
            seen = up;
        }
        out
    })
}

/// How much of the picture stones on the ground take, for each of the `WAYS`. `on`: how much of the ground they cover.
fn strewn(at: [f32; 2], on: impl Fn([f32; 2]) -> f32) -> [f32; WAYS] {
    std::array::from_fn(|k| {
        let (s, c) = angle(k).to_radians().sin_cos();
        let ways = [6., 7., 8., 9., 10., 12., 14., 16., 18., 21., 24., 28.];
        ways.iter().map(|far| on([at[0] + c * far, at[1] + s * far]).min(1.) * 9. / far).sum()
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
    // a tower in the middle is good to have, but not a wall that hides the land beyond it
    let hidden = mean(1, |s| s.above + s.below + s.mesas);
    // the sun comes from the right
    1.15 * crag(1) + crag(-1) + 1.6 * sat(front / 9.) - 0.10 * (front - 14.).max(0.) - 0.10 * (middle - 12.).max(0.)
        + 3.0 * sat(mean(4, |s| s.dunes) / 11.)
        + 0.6 * sat(mean(4, |s| s.stony) / 2.)
        + 2.0 * sat((mean(3, |s| s.deep) - 8.) / 32.)
        + 1.2 * sat(mean(5, |s| s.mesas) / 2.5)
        - 0.35 * mean(2, |s| s.above)
        - 0.15 * (hidden - 4.).max(0.)
        // nor a step up, whose face lies in the shade
        - 0.20 * (mean(2, |s| s.face) - 4.).max(0.)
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
        // no block may fill the middle of the picture
        - 0.12 * (mean(-3..=3, &|i| all[i].near) - 3.).max(0.)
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

/// The points of a square round another one, `apart` meters from each other, so many to each side.
fn square(about: [f32; 2], apart: f32, many: i32) -> impl Iterator<Item = [f32; 2]> {
    let all = 2 * many + 1;
    (0..all * all)
        .map(move |i| [about[0] + (i % all - many) as f32 * apart, about[1] + (i / all - many) as f32 * apart])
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
    /// The walls that have been raised already.
    known: Known,
}

impl Finder<'_> {
    /// Where one could stand on a rock and look out, judged roughly.
    async fn rough(&self, work: &mut Work) -> Vec<(f32, Place)> {
        let wide = &self.wide;
        let mut out = vec![];
        // every second one each way is enough
        for i in (0..wide.n * wide.n).filter(|i| i % wide.n % 2 + i / wide.n % 2 == 0) {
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
            work.step(LOOK).await;
            let all = around(p, here, here + PLACES[LOOKOUT].up, |p| wide.at(p));
            let (good, k) = way(|k| outlook(&all, k, over));
            out.push((good, there(LOOKOUT, p, k, 0.)));
        }
        out
    }

    /// The same closely, for points around one of them: all of them, with the walls as they will be drawn, or only some.
    async fn lookouts(&mut self, about: [f32; 2], exactly: bool, work: &mut Work) -> Vec<(f32, Place)> {
        let (exact, apart, many) = if exactly { (18., 1., 8) } else { (-1., 2., 7) };
        let near = Near::new(self.land, &self.wide, about, exact, &mut self.known, work).await;
        let spot = |p: [f32; 2]| near.at(&self.wide, p);
        let mut out: Vec<(f32, Place)> = vec![];
        let mut most = f32::MIN;
        for p in square(about, apart, many) {
            work.step(1).await;
            let Some(on) = near.floor.on(p) else { continue };
            let (here, over) = (near.floor.v[on], near.floor.v[on] - near.sand.v[on]);
            if over < LEAST || !level(p, 1., here, 0.42, &spot) {
                continue;
            }
            work.step(LOOK).await;
            let all = around(p, here, near.stand.v[on] + PLACES[LOOKOUT].up, spot);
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
        let apart = 2. * wide.cell;
        for p in square(about, apart, (far / apart) as i32) {
            let here = wide.at(p).floor;
            let rock = |k: usize| {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                wide.at([p[0] + c * FREE, p[1] + s * FREE]).rock
            };
            work.step(1).await;
            if wide.at(p).rock || (0..8).any(rock) {
                continue;
            }
            work.step(LOOK + 20).await;
            let all = around(p, here, here + PLACES[FALLEN].up, |p| wide.at(p));
            let stones = strewn(p, |p| wide.rubble[wide.on(p)]);
            let (good, k) = way(|k| before(&all, k, &stones));
            out.push((good, there(FALLEN, p, k, 0.)));
        }
        out
    }

    /// The same closely, for points around one of them. What lies before a wall is known only if that is raised.
    async fn fallen(&mut self, about: [f32; 2], exactly: bool, work: &mut Work) -> Vec<(f32, Place)> {
        let (exact, apart, many, best) = if exactly { (36., 2., 12, 160) } else { (-1., 4., 8, 40) };
        let near = Near::new(self.land, &self.wide, about, exact, &mut self.known, work).await;
        let spot = |p: [f32; 2]| near.at(&self.wide, p);
        let mut spots: Vec<(f32, Place)> = vec![];
        for p in square(about, apart, many) {
            work.step(1).await;
            let Some(on) = near.floor.on(p) else { continue };
            let here = near.stand.v[on];
            if here > near.sand.v[on] + 0.3 || !level(p, 1., here, 0.30, &spot) {
                continue;
            }
            work.step(LOOK + 20).await;
            let all = around(p, here, here + PLACES[FALLEN].up, spot);
            let stones = strewn(p, |p| near.rubble.at(p).max(0.));
            let (good, k) = way(|k| before(&all, k, &stones));
            spots.push((good, there(FALLEN, p, k, 0.)));
        }
        spots.sort_by(|a, b| b.0.total_cmp(&a.0));
        spots.truncate(best);
        for (good, place) in &mut spots {
            work.step(LOOK).await;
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
            // and the sand before it, from where the picture begins
            points.extend((0..12).map(|i| {
                let (s, c) = (place.to + (i % 4) as f32 * 11. - 16.5).to_radians().sin_cos();
                let far = [2.5, 5., 12.][i / 4];
                let q = [p[0] + c * far, p[1] + s * far];
                [q[0], q[1], spot(q).floor]
            }));
            let (noon, light) = noon(FALLEN, place.to, &points, &spot);
            *good += 6. * light;
            place.noon = place.to + noon;
        }
        spots
    }

    async fn close(&mut self, number: usize, about: [f32; 2], exactly: bool, work: &mut Work) -> Vec<(f32, Place)> {
        if number == LOOKOUT {
            self.lookouts(about, exactly, work).await
        } else {
            self.fallen(about, exactly, work).await
        }
    }

    /// The best that there is near some spots, which were judged roughly.
    async fn choose(&mut self, number: usize, spots: Vec<(f32, Place)>, work: &mut Work) -> Option<Place> {
        let mut all = vec![];
        for (_, p) in spots {
            all.extend(best(self.close(number, p.at, false, work).await, 1, 0.));
        }
        let mut found: Option<(f32, Place)> = None;
        for (good, p) in best(all, MANY, 0.) {
            // those that are left will hardly turn out better than that: on 16 lands it was up to 2.3 off, mostly less than 1
            if found.as_ref().is_some_and(|f| f.0 > good + 2.) {
                break;
            }
            let own = self.close(number, p.at, true, work).await;
            found = best(own.into_iter().chain(found).collect(), 1, 0.).pop();
        }
        found.map(|f| f.1)
    }
}

/// Where they are, on a land of which only the widest square is known. A land without a tableland has no such places, but there
/// is none.
pub async fn find(land: &Land, work: &mut Work) -> Vec<(usize, Place)> {
    let mut finder = Finder { land, wide: Wide::new(land, work).await, known: Known::new() };
    let spots = best(finder.rough(work).await, MANY, 45.);
    let Some(lookout) = finder.choose(LOOKOUT, spots, work).await else { return vec![] };
    // the other lies in the same finer square, and well inside it
    let (s, c) = (lookout.to - PLACES[LOOKOUT].to).to_radians().sin_cos();
    let middle = [lookout.at[0] + AHEAD[0] * c - AHEAD[1] * s, lookout.at[1] + AHEAD[0] * s + AHEAD[1] * c];
    finder.wide.strew(land, middle, 200., work).await;
    let spots = best(finder.walls(middle, 160., work).await, 3, 50.);
    let fallen = finder.choose(FALLEN, spots, work).await.unwrap_or(there(FALLEN, lookout.at, 0, 0.));
    vec![(LOOKOUT, lookout), (FALLEN, fallen)]
}

/// Where the middle of the finer square lies that holds both of them, from the first on the land of the scene.
pub const AHEAD: [f32; 2] = [-35., -20.];
/// The lowest rock that one stands on.
const LEAST: f32 = 7.;
/// So many spots are looked at closely.
const MANY: usize = 5;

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
            a.extend(finder.lookouts(p, true, work).await);
            b.extend(finder.fallen(p, true, work).await);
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
        now(Near::new(&land, &wide, at, 44., &mut Known::new(), &mut Work::default()))
    }

    /// Where a land goes round its walls have another look. Whoever looks for a place there has to know them as they are drawn,
    /// or what looks like a slab with a wide view is the inside of a tower.
    #[test]
    fn walls_are_known_as_they_are_drawn() {
        let mut land = load(Which::Rocks);
        land.levels.truncate(1);
        let side = land.levels[0].side();
        let above = |p: [f32; 2], o: &rocks::Outcrop| o.mesa.unwrap().highest([0.; 2]) - land.height(p[0], p[1]);
        let mut walls: Vec<_> = land.outcrops.iter().filter(|o| o.mesa.is_some()).copied().collect();
        walls.sort_by(|a, b| above(b.at, b).total_cmp(&above(a.at, a)));
        for (o, turn) in walls.iter().zip([[0., 0.], [1., 0.], [0., -1.]]) {
            let at = [o.at[0] + turn[0] * side, o.at[1] + turn[1] * side];
            let near = raised(land.bare(), at);
            let mut there = land.bare();
            there.rocks = crate::crowd::tops(&land, at);
            let off = |i: &usize| {
                let p = near.stand.point(*i);
                (f64::from(near.stand.v[*i]) - there.exact_floor(p.map(f64::from))).abs() as f32
            };
            let on = (0..near.stand.v.len()).filter(|i| near.stand.v[*i] > near.sand.v[*i] + 3.);
            let mut off: Vec<f32> =
                on.filter(|i| (0..2).all(|k| (near.stand.point(*i)[k] - at[k]).abs() < 30.)).map(|i| off(&i)).collect();
            off.sort_by(f32::total_cmp);
            println!("{turn:?}: {} points, {:.2} m off for 19 of 20", off.len(), off[off.len() * 19 / 20]);
            assert!(off.len() > 500 && off[off.len() * 19 / 20] < 0.5);
        }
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
