//! The ground of a place: where its blocks and quays lie, and the heights of streets and open country.

use crate::lay::{TOWN, WIDE};
use crate::prelude::*;

/// Points along a side of the raster of the town.
const N: usize = TOWN.nx;

/// Marks where blocks lie, see `Ctx::built`, and gives the heights of the streets there.
pub fn mark_blocks(cx: &mut Ctx) -> Field {
    let (mut built, mut heights) = (Field::new(TOWN, 0.0), Field::new(TOWN, 0.0));
    let blocks = || cx.grids.iter().flat_map(|g| g.cells().map(move |c| (g, c))).filter(|(g, (i, j))| g.built(*i, *j));
    for (g, (i, j)) in blocks() {
        let q = g.cell(i, j);
        let h = slope_in(q, g.heights(i, j));
        for (k, [x, z]) in points_in(&built, &q) {
            built.a[k] = 1.0;
            heights.a[k] = h(x, z) as f32;
        }
    }
    for (g, (i, j)) in blocks() {
        if (-1..=1).all(|a| (-1..=1).all(|b| g.built(i + a, j + b))) {
            continue;
        }
        let q = g.cell(i, j);
        let h = slope_in(q, g.heights(i, j));
        for (k, [x, z]) in points_in(&built, &grow(&q, 12.0)) {
            if built.a[k] == 0.0 && cx.d.at(x, z) > 4.0 {
                built.a[k] = 2.0;
                heights.a[k] = (h(x, z) - 0.3) as f32;
            }
        }
    }
    cx.built = built;
    heights
}
/// The points of a raster that lie in a convex polygon: their numbers and where they are.
fn points_in(f: &Field, p: &[P2]) -> Vec<(usize, P2)> {
    let range = |axis: usize, o: f64, n: usize| {
        let (lo, hi) =
            p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| (lo.min(q[axis]), hi.max(q[axis])));
        ((lo - o) / f.cell).ceil().max(0.0) as i32..=((hi - o) / f.cell).floor().min(n as f64 - 1.0) as i32
    };
    let (across, along) = (range(0, f.x0, f.nx), range(1, f.z0, f.nz));
    along
        .flat_map(|j| across.clone().map(move |i| (i, j)))
        .map(|(i, j)| j as usize * f.nx + i as usize)
        .map(|k| (k, f.spot(k)))
        .filter(|(_, [x, z])| inside_poly(p, *x, *z))
        .collect()
}
/// Decides which stretches of shore are quays: those with blocks behind them, without short gaps or short pieces.
pub fn mark_quays(cx: &mut Ctx) {
    let mut shores = std::mem::take(&mut cx.shores);
    cx.quay = Field::new(WIDE, 90.0);
    for s in &mut shores {
        let s = Rc::make_mut(s);
        s.quay = vec![0; s.n];
        if s.own {
            continue;
        }
        let town = |i: i32, d: f64| {
            let p = s.at(i, d);
            cx.in_built(p[0], p[1])
        };
        let asked = |i: i32| {
            let p = s.at(i, 0.0);
            cx.place.quay(p[0], p[1])
        };
        let quay =
            |i: usize| s.kind[i] == Coast::Low && (town(i as i32, 48.0) || town(i as i32, 64.0) || asked(i as i32));
        s.quay = (0..s.n).map(|i| u8::from(quay(i))).collect();
        flip_short(&mut s.quay, 0, 7);
        flip_short(&mut s.quay, 1, 6);
        for i in 0..s.n {
            let next = (i + 1) % s.n;
            if s.quay[i] > 0 && s.quay[next] > 0 {
                cx.quay.stamp(s.p[i], s.p[next], 90.0, |_| {});
            }
        }
    }
    cx.shores = shores;
}
/// Turns every run of `v` that is shorter than `len` into the opposite. The list goes round.
fn flip_short(u: &mut [u8], v: u8, len: usize) {
    let n = u.len();
    for i in 0..n {
        if u[i] != v || u[(i + n - 1) % n] == v {
            continue;
        }
        let run = (0..len).take_while(|l| u[(i + l) % n] == v).count();
        if run < len {
            for q in 0..run {
                u[(i + q) % n] = 1 - v;
            }
        }
    }
}
/// Heights of the ground: those of the streets where there are streets, the relief elsewhere, and a soft join.
pub fn raster_ground(cx: &Ctx, streets: Field) -> Land {
    let mut ground = streets;
    // whether streets and quays decide how high the ground is
    let town = |k: usize| {
        let [x, z] = ground.spot(k);
        cx.built.a[k] != 0.0 || cx.paved(x, z) || cx.on_quay(x, z, 46.0)
    };
    let town: Vec<bool> = (0..N * N).map(town).collect();
    // how much higher than the relief it is there
    let mut off = vec![None; N * N];
    let mut drop = vec![0; N * N];
    for k in 0..N * N {
        let [x, z] = ground.spot(k);
        if !town[k] {
            ground.a[k] = cx.relief(x, z) as f32;
        } else if cx.d.at(x, z) > 0.0 {
            // the difference only matters beside open country
            let inside = is_inner(k) && around(k).iter().all(|&q| town[q]);
            off[k] = Some(if inside { 0.0 } else { (ground.a[k] as f64 - cx.relief(x, z)) as f32 });
            drop[k] = u8::from(cx.built.a[k] != 2.0 || cx.paved(x, z));
        } else {
            off[k] = Some(0.0);
            ground.a[k] = (cx.facts.sea - 9.0) as f32;
            drop[k] = 2;
        }
    }
    fade_out(cx, &mut ground, off);
    Land { ground, drop, mend: vec![0; (N - 1) * (N - 1)], bed: None }
}
/// Whether a point has neighbours on all sides.
fn is_inner(k: usize) -> bool {
    [k % N, k / N].iter().all(|i| (1..N - 1).contains(i))
}
/// The eight neighbours of a point.
fn around(k: usize) -> [usize; 8] {
    [k + 1, k - 1, k + N, k - N, k + N + 1, k + N - 1, k + 1 - N, k - 1 - N]
}
/// Lets the difference to the relief fade out over the eight squares around streets and quays.
fn fade_out(cx: &Ctx, ground: &mut Field, mut off: Vec<Option<f32>>) {
    let mut asked: Vec<usize> = (0..N * N).collect();
    for s in 1..=8 {
        let mut next = Vec::new();
        for &k in asked.iter().filter(|k| is_inner(**k) && off[**k].is_none()) {
            let known = around(k).into_iter().filter_map(|q| off[q]);
            let (n, sum) = known.fold((0.0, 0.0), |(n, sum), v| (n + 1.0, sum + v as f64));
            if n > 0.0 {
                next.push((k, sum / n));
            }
        }
        // the neighbours of these points come next
        asked = next.iter().flat_map(|(k, _)| around(*k)).collect();
        asked.sort_unstable();
        asked.dedup();
        let share = 1.0 - smooth(0.0, 8.5, s as f64);
        for (k, v) in next {
            off[k] = Some(v as f32);
            let [x, z] = ground.spot(k);
            let d = cx.d.at(x, z);
            if d > 0.0 {
                let v = v * share * smooth(0.0, 40.0, d) * cx.place.firm(x, z);
                ground.a[k] = (ground.a[k] as f64 + v) as f32;
            }
        }
    }
}
/// Where the level ground of a block blends into the slopes, the shelf of a mountain road stays as it is, except beside
/// houses. The woods stand there already; they rise and sink with the ground.
pub fn keep_shelves(city: &mut City, cx: &mut Ctx) {
    step!("keepShelves");
    let Some(land) = &cx.land else { return };
    // the squares of the raster under a house reach this far out
    const AROUND: f64 = 23.0;
    let taken = |x: f64, z: f64| cx.keep.borrow().iter().any(|c| hypot(x - c.x, z - c.z) < c.r + AROUND);
    let shelf = |k: usize| {
        let [x, z] = land.ground.spot(k);
        let firm = cx.place.firm(x, z);
        if firm == 1.0 || cx.built.a[k] != 0.0 || land.drop[k] > 0 {
            return None;
        }
        let d = cx.d.at(x, z);
        let cut = d >= 90.0 && cx.blends(x, z) && !taken(x, z);
        cut.then(|| (k, lerp(cx.place.hill(x, z, d), land.ground.a[k] as f64, firm) as f32))
    };
    let shelves: Vec<(usize, f32)> = (0..N * N).filter_map(shelf).collect();
    if shelves.is_empty() {
        return;
    }
    let before: Vec<f64> = city.trees.iter().map(|t| cx.ground(t.x, t.z)).collect();
    if let Some(land) = &mut cx.land {
        shelves.into_iter().for_each(|(k, h)| land.ground.a[k] = h);
    }
    for (t, before) in city.trees.iter_mut().zip(before) {
        if let Some(y) = &mut t.y {
            *y += cx.ground(t.x, t.z) - before;
        }
    }
}
