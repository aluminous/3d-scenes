//! What stands in the way of somebody who flies over a land: how high its rocks reach, and how far it is to the next one. Near
//! a site that is known from the rocks as they are drawn, and all around only roughly.

use crate::land::Land;
use crate::rocks::{again, Outcrop, Raster, NONE};
use crate::walls::{Layers, Mesa};
use crate::work::Work;

/// How far it reaches from the middle, and how large its cells are, in meters.
const NEAR: [f32; 2] = [300., 2.];
const WIDE: [f32; 2] = [1800., 10.];
/// What is lower than this is in nobody's way.
const LOW: f32 = 1.5;

/// How high rock stands above the sand round a point of a land.
#[derive(Clone)]
pub struct Relief {
    near: Raster,
    wide: Raster,
    /// How far it is to the next rock, from each cell of `near`.
    gap: Raster,
}

impl Relief {
    /// `land.rocks`: those that are known exactly.
    pub async fn new(land: &Land, middle: [f32; 2], work: &mut Work) -> Self {
        let empty = |[far, cell]: [f32; 2]| Raster::new(middle.map(|v| v - far), middle.map(|v| v + far), cell, 0.);
        let (mut near, mut wide) = (empty(NEAR), empty(WIDE));
        for to in [&mut near, &mut wide] {
            rough(land, to, work).await;
            for lift in &land.rocks {
                exact(lift, to, work).await;
            }
        }
        let gap = gap(&near, work).await;
        Self { near, wide, gap }
    }

    /// How high rock, or sand on its foot, stands above the land at a point. 0: there is none.
    pub fn rock(&self, p: [f32; 2]) -> f32 {
        match self.near.on(p) {
            Some(_) => self.near.smooth(p),
            None => self.wide.smooth(p),
        }
    }

    /// How far it is to the next rock that is in the way of somebody who passes low. Farther out than `reach` nobody knows, and
    /// it is 0.
    pub fn gap(&self, p: [f32; 2]) -> f32 {
        self.gap.smooth(p)
    }

    /// Which way leads away from the next rock, and how fast. The longer it is, the clearer that is: up to 1.
    pub fn away(&self, p: [f32; 2]) -> [f32; 2] {
        let d = 1.5 * self.gap.cell;
        let gap = |x: f32, y: f32| self.gap([p[0] + x, p[1] + y]);
        [(gap(d, 0.) - gap(-d, 0.)) / (2. * d), (gap(0., d) - gap(0., -d)) / (2. * d)]
    }

    /// The square in which `gap` is known: its corner, how many points there are to each side, and how far apart.
    pub fn square(&self) -> ([f32; 2], usize, f32) {
        (self.gap.from, self.gap.n[0], self.gap.cell)
    }
}

/// How high all rocks of a land reach, as far as that is known without breaking them. For a few points: each time all rocks
/// are asked.
pub struct Tops<'a> {
    land: &'a Land,
    layers: Option<Layers>,
}

impl<'a> Tops<'a> {
    pub fn new(land: &'a Land) -> Self {
        // all pieces of a tableland have the same
        Self { land, layers: land.outcrops.iter().find_map(|o| o.mesa).map(|m| m.layers()) }
    }

    /// How high rock stands above the sand at a point. 0: there is none.
    pub fn at(&self, p: [f32; 2]) -> f32 {
        let side = self.land.levels[0].side();
        let one = |(number, o): (usize, &Outcrop)| {
            let by = [0, 1].map(|k| ((p[k] - o.at[k]) / side).round());
            let q = [0, 1].map(|k| p[k] - o.at[k] - by[k] * side);
            if q[0].hypot(q[1]) > reach(o) {
                return NONE;
            }
            let mesa = o.mesa.map(|m| m.again(number, again(by.map(|v| v as i32))));
            top(o, mesa.as_ref().zip(self.layers.as_ref()), q)
        };
        let high = self.land.outcrops.iter().enumerate().map(one).fold(NONE, f32::max);
        if high > NONE {
            (high - self.land.height(p[0], p[1])).max(0.)
        } else {
            0.
        }
    }
}

/// How far from its middle a rock reaches.
fn reach(o: &Outcrop) -> f32 {
    o.mesa.as_ref().map_or(o.half[0].hypot(o.half[1]), |m| m.reach())
}

/// How high its top lies at a point, against its middle. `NONE`: it does not reach there. `mesa`: if it is one.
fn top(o: &Outcrop, mesa: Option<(&Mesa, &Layers)>, p: [f32; 2]) -> f32 {
    if let Some((m, layers)) = mesa {
        return m.top(layers, o.at, p);
    }
    let (s, c) = o.along.to_radians().sin_cos();
    let out = ((p[0] * c + p[1] * s) / o.half[0]).hypot((p[1] * c - p[0] * s) / o.half[1]);
    if out < 1. {
        o.top
    } else {
        NONE
    }
}

/// Adds how high all rocks of a land reach, as far as that is known without breaking them.
pub(crate) async fn rough(land: &Land, to: &mut Raster, work: &mut Work) {
    let side = land.levels[0].side();
    let ends = [0, 1].map(|k| [to.from[k], to.from[k] + to.n[k] as f32 * to.cell]);
    let layers = Tops::new(land).layers;
    for (number, o) in land.outcrops.iter().enumerate() {
        let reach = reach(o);
        // the land goes round, and so it may be there more than once
        let some = [0, 1].map(|k| {
            let by = |v: f32| (v - o.at[k]) / side;
            by(ends[k][0] - reach).ceil() as i32..=by(ends[k][1] + reach).floor() as i32
        });
        for (x, y) in some[1].clone().flat_map(|y| some[0].clone().map(move |x| (x, y))) {
            let at = [o.at[0] + x as f32 * side, o.at[1] + y as f32 * side];
            let mesa = o.mesa.map(|m| m.again(number, again([x, y])));
            let mesa = mesa.as_ref().zip(layers.as_ref());
            let [a, b, i, j] = to.cells(at.map(|v| v - reach), at.map(|v| v + reach));
            for row in i..=j {
                for k in row * to.n[0] + a..=row * to.n[0] + b {
                    work.step(1).await;
                    let q = to.point(k);
                    let top = top(o, mesa, [q[0] - at[0], q[1] - at[1]]);
                    if top > NONE {
                        to.v[k] = to.v[k].max(top - land.height(q[0], q[1]));
                    }
                }
                work.step(1).await;
            }
        }
    }
}

/// Adds one that is known exactly.
async fn exact(lift: &Raster, to: &mut Raster, work: &mut Work) {
    let end = [0, 1].map(|k| lift.from[k] + lift.n[k] as f32 * lift.cell);
    let out = (0..2).any(|k| end[k] < to.from[k] || lift.from[k] > to.from[k] + to.n[k] as f32 * to.cell);
    if out {
        return;
    }
    let [a, b, i, j] = to.cells(lift.from, end);
    for row in i..=j {
        work.step((b - a) as u32 / 16 + 1).await;
        for k in row * to.n[0] + a..=row * to.n[0] + b {
            let p = to.point(k);
            // the highest of those that lie in this cell
            let [a, b, i, j] = lift.cells(p.map(|v| v - to.cell / 2.), p.map(|v| v + to.cell / 2.));
            let some = (i..=j).flat_map(|y| (a..=b).map(move |x| y * lift.n[0] + x));
            let most = some.map(|k| lift.v[k]).fold(0., f32::max);
            to.v[k] = to.v[k].max(most);
        }
    }
}

/// How far it is from each cell to the next one with rock (Felzenszwalb and Huttenlocher 2012): first along the rows, then along
/// the columns.
async fn gap(rock: &Raster, work: &mut Work) -> Raster {
    const FAR: f32 = 1e8;
    let [w, h] = rock.n;
    let mut all: Vec<f32> = rock.v.iter().map(|v| if *v > LOW { 0. } else { FAR }).collect();
    let mut line = vec![0.; w.max(h)];
    for (many, long, next, step) in [(h, w, w, 1), (w, h, 1, w)] {
        for k in 0..many {
            work.step(long as u32 / 24).await;
            for (i, v) in line[..long].iter_mut().enumerate() {
                *v = all[k * next + i * step];
            }
            // the lowest of all parabolas, one over each point, from left to right
            let mut low: Vec<(usize, f32)> = vec![(0, f32::MIN)];
            for q in 1..long {
                loop {
                    let (p, from) = low[low.len() - 1];
                    let (a, b) = (line[q] + (q * q) as f32, line[p] + (p * p) as f32);
                    let meet = (a - b) / (2 * (q - p)) as f32;
                    if meet > from || low.len() == 1 {
                        low.push((q, meet));
                        break;
                    }
                    low.pop();
                }
            }
            let mut on = 0;
            for i in 0..long {
                while on + 1 < low.len() && low[on + 1].1 < i as f32 {
                    on += 1;
                }
                let p = low[on].0;
                all[k * next + i * step] = line[p] + (i as f32 - p as f32).powi(2);
            }
        }
    }
    Raster { v: all.into_iter().map(|v| (v.sqrt() * rock.cell).min(500.)).collect(), ..rock.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Which;
    use crate::work::now;

    #[test]
    fn gaps_are_as_wide_as_they_are() {
        let mut r = Raster::new([10., 20.], [110., 90.], 2., 0.);
        let rocks = [[31., 41.], [33., 41.], [91., 25.], [55., 81.]];
        for p in rocks {
            let i = r.on(p).expect("inside");
            r.v[i] = 5.;
        }
        let gap = now(gap(&r, &mut Work::default()));
        for (i, far) in gap.v.iter().enumerate() {
            let p = r.point(i);
            let should = rocks.iter().map(|q| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f32::MAX, f32::min);
            assert!((far - should).abs() < 0.05, "{far} instead of {should} at {p:?}");
        }
    }

    /// Where a wall is drawn there is one in the relief as well, and beside it one can pass.
    #[test]
    fn it_knows_the_walls() {
        let land = crate::scene::load(Which::Rocks);
        let t = std::time::Instant::now();
        let r = now(Relief::new(&land, [1470., 740.], &mut Work::default()));
        println!("{:.0} ms", t.elapsed().as_secs_f32() * 1000.);
        let many = r.near.v.iter().filter(|v| **v > 10.).count() as f32 / r.near.v.len() as f32;
        let wide = r.wide.v.iter().filter(|v| **v > 10.).count() as f32 / r.wide.v.len() as f32;
        println!("{many} and {wide} of it is high rock");
        assert!((0.05..0.5).contains(&many) && (0.02..0.3).contains(&wide));
    }
}
