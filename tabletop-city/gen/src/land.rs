//! The ground as a mesh: smooth for the realistic look, layers of card for the paper look.
//!
//! Three square sheets lie inside each other, each with points four times as far apart as the one within. The fine one
//! in the middle has the points of the ground raster.

use crate::lay::TOWN;
use crate::prelude::*;
use crate::roads::RoadNet;
use crate::walks::Ways;

/// Points on each side of the fine sheet.
const N: usize = TOWN.nx;

/// The layer of card that is on top where the relief has height h: it begins 0.4 of its thickness below its own height.
fn layer_at(h: f64, step: f64) -> f64 {
    ((h + 0.4 * step) / step).floor()
}

/// What a square between four points of a sheet shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Square {
    /// nothing, for something else covers it
    Covered,
    Open,
    /// bare ground between streets, which stays smooth in the paper look as well
    Patch,
}

/// The fine sheet before roads are pressed into it: it lies deeper below streets, and squares that are all street are
/// left out.
struct Fine<'a> {
    land: &'a Land,
    /// how far the ground is lowered below streets
    sink: f64,
}
impl Fine<'_> {
    fn patch(&self, i: i32, j: i32) -> bool {
        const M: i32 = N as i32 - 1;
        (0..M).contains(&i) && (0..M).contains(&j) && self.land.mend.get((j * M + i) as usize).is_some_and(|v| *v > 0)
    }
    fn square(&self, i: i32, j: i32) -> Square {
        let k = j as usize * N + i as usize;
        if self.patch(i, j) {
            Square::Patch
        } else if [k, k + 1, k + N, k + N + 1].iter().all(|&k| self.land.drop[k] > 0) {
            Square::Covered
        } else {
            Square::Open
        }
    }
    /// How far point k, which lies below a street, is lowered: beside bare ground only as much as the slope of the
    /// street asks for.
    fn depth(&self, i: usize, j: usize) -> f64 {
        let (k, col, row) = (j * N + i, i as i32, j as i32);
        let bare = [(0, 0), (-1, 0), (0, -1), (-1, -1)].iter().any(|(a, b)| self.patch(col + a, row + b));
        if !bare {
            return self.sink;
        }
        let h = &self.land.ground.a;
        let slope = [k + 1, k.wrapping_sub(1), k + N, k.wrapping_sub(N)]
            .into_iter()
            .filter(|&o| self.land.drop.get(o) == Some(&1))
            .fold(0.0, |s: f64, o| s.max((h[o] as f64 - h[k] as f64).abs() / 16.0));
        self.sink.min(0.35 + 5.0 * slope)
    }
    fn heights(&self) -> Vec<f32> {
        let mut h = self.land.ground.a.clone();
        for j in 0..N {
            for i in 0..N {
                let k = j * N + i;
                if self.land.drop[k] == 1 {
                    h[k] = (h[k] as f64 - self.depth(i, j)) as f32;
                }
            }
        }
        h
    }
    /// The triangle in which a spot of the plan lies, if there is ground.
    fn spot(&self, x: f64, z: f64) -> Option<Spot> {
        let (a, b) = ((x - self.land.ground.x0) / 16.0, (z - self.land.ground.z0) / 16.0);
        let (i, j) = (a.floor(), b.floor());
        let inner = |v: f64| v > 0.0 && v < N as f64 - 2.0;
        if !inner(i) || !inner(j) {
            return None;
        }
        let (p, q, col, row) = (a - i, b - j, i as usize, j as usize);
        let square = self.square(col as i32, row as i32);
        if square == Square::Covered {
            return None;
        }
        let k = row * N + col;
        let (right, below, across) = (k + 1, k + N, k + N + 1);
        let (k, w) = if (col + row) % 2 == 1 {
            if p >= q {
                ([k, right, across], [1.0 - p, p - q, q])
            } else {
                ([k, below, across], [1.0 - q, q - p, p])
            }
        } else if p + q <= 1.0 {
            ([k, right, below], [1.0 - p - q, p, q])
        } else {
            ([right, below, across], [1.0 - q, 1.0 - p, p + q - 1.0])
        };
        Some(Spot { k, w, patch: square == Square::Patch })
    }
}

/// A spot on the fine sheet: the three points round it and their weights.
#[derive(Clone, Copy)]
struct Spot {
    k: [usize; 3],
    w: [f64; 3],
    patch: bool,
}
impl Spot {
    fn height(&self, h: &[f32]) -> f64 {
        let [a, b, c] = std::array::from_fn(|i| self.w[i] * h[self.k[i]] as f64);
        a + b + c
    }
}

/// The spots at which the ground would cover a road or a path.
struct Beds<'a> {
    fine: &'a Fine<'a>,
    /// heights before anything is lowered
    was: &'a [f32],
    /// thickness of a layer of card
    step: f64,
    /// each with the greatest height that it may have in the realistic and in the paper look
    spots: Vec<(Spot, P2)>,
}
impl Beds<'_> {
    /// Keeps the ground below a spot of a road at height y, and the card at the layer that fits below height `low`.
    fn free(&mut self, x: f64, y: f64, z: f64, low: f64) {
        let Some(s) = self.fine.spot(x, z) else { return };
        let layer = (((low - 0.03) / self.step).floor() + 0.6) * self.step - 0.02;
        let (h, max) = (s.height(self.was), [y - 0.05, if s.patch { 1e9 } else { layer }]);
        if h > max[0] || h > max[1] {
            self.spots.push((s, max));
        }
    }
    /// The same along a straight piece of road, `dy` above it: at some distances beside its centre line, the greatest one
    /// last, at least every `gap` metres, and where the sheet has a point below it.
    fn along(&mut self, p: P3, q: P3, side: &[f64], dy: f64, gap: f64) {
        let l = or1(hypot(q[0] - p[0], q[2] - p[2]));
        let (n, ux, uz) = ((l / gap).ceil().max(1.0), (q[0] - p[0]) / l, (q[2] - p[2]) / l);
        // up to the next spot the road may be this much lower: a layer that only fits here would show above it there
        let down = (q[1] - p[1]).abs() / n;
        for k in 0..=n as usize {
            let t = k as f64 / n;
            let (x, y, z) = (lerp(p[0], q[0], t), lerp(p[1], q[1], t) + dy, lerp(p[2], q[2], t));
            for o in side {
                self.free(x - uz * o, y, z + ux * o, y - down);
            }
        }
        let (r, g) = (side[side.len() - 1], &self.fine.land.ground);
        let span = |a: f64, b: f64, o: f64| {
            ((a.min(b) - r - o) / 16.0).ceil() as i32..=((a.max(b) + r - o) / 16.0).floor() as i32
        };
        for j in span(p[2], q[2], g.z0) {
            for i in span(p[0], q[0], g.x0) {
                let (x, z) = (g.x0 + i as f64 * 16.0, g.z0 + j as f64 * 16.0);
                let (t, off) = closest([p[0], p[2]], [q[0], q[2]], [x, z]);
                if hypot(off[0], off[1]) <= r {
                    let y = lerp(p[1], q[1], t) + dy;
                    self.free(x, y, z, y - down);
                }
            }
        }
    }
    fn along_all(&mut self, p: &[P3], side: &[f64], dy: f64, gap: f64) {
        for w in p.windows(2) {
            self.along(w[0], w[1], side, dy, gap);
        }
    }
    /// Lowers points until the ground of one look, 0 or 1, lies deep enough everywhere.
    fn press(&self, h: &mut [f32], look: usize) {
        for pass in 0..14 {
            let mut done = true;
            for (s, max) in &self.spots {
                let d = s.height(h) - max[look];
                if d <= 0.004 {
                    continue;
                }
                done = false;
                let share = d / (s.w[0] * s.w[0] + s.w[1] * s.w[1] + s.w[2] * s.w[2]);
                for (k, w) in s.k.into_iter().zip(s.w) {
                    // spots that share a point may disturb each other: in the end all three points go down
                    let by = if pass > 11 { d } else { share * w };
                    h[k] = (h[k] as f64 - by) as f32;
                }
            }
            if done {
                break;
            }
        }
    }
}

/// Lowers the ground below roads and paths, and the trees on it; trees left above a lowered step are marked as `gone`.
/// `coarse` is how much thicker the card is than usual.
///
/// The sheet has a point every 16 m, and the paper one goes up in steps, so on a slope either can rise over a road.
/// There its points are lowered until roads, turning places and paths lie free; each look gets its own heights.
pub fn bed_roads(city: &mut City, cx: &mut Ctx, net: &RoadNet, ways: &Ways, coarse: f64) {
    step!("bedRoads");
    let Some(land) = &cx.land else { return };
    let (fine, step) = (Fine { land, sink: cx.facts.sink }, cx.facts.card * coarse);
    let was = fine.heights();
    let mut beds = Beds { fine: &fine, was: &was, step, spots: Vec::new() };
    for s in &city.streets {
        beds.along_all(&s.p, &[-s.w - 0.8, -s.w / 2.0, 0.0, s.w / 2.0, s.w + 0.8], 0.0, 4.0);
    }
    for t in net.tracks.iter().filter(|t| !t.expressway) {
        for w in net.line(t).windows(2) {
            let [a, b] = [w[0], w[1]].map(|q| q.p.map(f64::from));
            beds.along(a, b, &[-1.0, 1.0], 0.0, 3.0);
        }
    }
    for [x, y, z, r] in &city.circles {
        for i in 0..16 {
            let a = i as f64 / 16.0 * TAU;
            for k in [0.4, 0.8, 1.08] {
                beds.free(x + cos(a) * r * k, *y, z + sin(a) * r * k, *y);
            }
        }
    }
    let road = (Way::Road, &cx.road, &[-13.4, -9.0, -4.5, 0.0, 4.5, 9.0, 13.4][..]);
    let track = (Way::Track, &cx.track, &[-5.9, -3.0, 0.0, 3.0, 5.9][..]);
    for (way, path, side) in [road, track] {
        let Some(path) = path else { continue };
        for (i, w) in path.p.windows(2).enumerate() {
            if !city.bores.iter().any(|b| b.way == way && i >= b.i0 && i < b.i1) {
                beds.along(w[0], w[1], side, 0.0, 4.0);
            }
        }
    }
    for s in &ways.w {
        beds.along_all(&s.p, &[-s.w - 0.2, 0.0, s.w + 0.2], 0.02, 3.0);
    }
    if beds.spots.is_empty() {
        return;
    }
    let (mut soft, mut card) = (was.clone(), was.clone());
    beds.press(&mut soft, 0);
    beds.press(&mut card, 1);
    for t in city.trees.iter_mut().filter(|t| !t.gone) {
        let Some(y) = &mut t.y else { continue };
        let Some(s) = fine.spot(t.x, t.z) else { continue };
        let h = s.height(&was);
        if (*y - h).abs() > 1.6 {
            continue; // it does not stand on this ground
        }
        if !s.patch && layer_at(s.height(&card), step) != layer_at(h, step) {
            t.gone = true;
        } else {
            *y -= h - s.height(&soft);
        }
    }
    if let Some(land) = &mut cx.land {
        land.bed = Some([soft, card]);
    }
}

/// The relief in both looks. Its colours are no colours: they tell the share of woods, of fields and of natural shore.
pub struct LandMeshes {
    pub soft: Buf,
    pub cards: Builder,
}
impl Default for LandMeshes {
    fn default() -> Self {
        Self { soft: Buf::default(), cards: Builder::new(1344.0) }
    }
}

/// A square sheet of ground.
struct Sheet<'a> {
    /// heights of its points in the realistic look
    soft: Field,
    /// and in the paper look
    card: Vec<f32>,
    /// thickness of a layer of card
    step: f64,
    square: &'a dyn Fn(i32, i32) -> Square,
    /// walls hang down round the hole in its middle, for the layers of the sheet that lies there are thinner
    skirt: bool,
}
/// A square of a sheet that is drawn.
struct Tile {
    i: i32,
    j: i32,
    patch: bool,
    /// numbers of its four corners
    k: [usize; 4],
    /// the two triangles that it is cut into, by corners
    halves: [[usize; 3]; 2],
}

/// Heights of all points of a sheet: `known`, or taken from the relief. Its rim follows the straight edges of the
/// sheet round it, whose points are `gap` times as far apart.
fn raster(f: Frame, gap: usize, cx: &Ctx, known: &dyn Fn(usize, usize) -> Option<f32>) -> Field {
    let mut sheet = Field::new(f, 0.0);
    let (n, last) = (sheet.nx, sheet.nx - 1);
    let at = |i: usize, j: usize| cx.relief(f.x0 + i as f64 * f.cell, f.z0 + j as f64 * f.cell);
    for (k, h) in sheet.a.iter_mut().enumerate() {
        let (i, j) = (k % n, k / n);
        let (u, v) = (i % gap, j % gap);
        let rim = i == 0 || j == 0 || i == last || j == last;
        *h = match known(i, j) {
            Some(h) if !rim => h,
            _ if rim && u > 0 => lerp(at(i - u, j), at(i - u + gap, j), u as f64 / gap as f64) as f32,
            _ if rim && v > 0 => lerp(at(i, j - v), at(i, j - v + gap), v as f64 / gap as f64) as f32,
            _ => at(i, j) as f32,
        };
    }
    sheet
}

/// Builds the relief from the ground raster, and from the open country beyond.
pub fn land_meshes(city: &City, cx: &Ctx, coarse: f64) -> LandMeshes {
    step!("landMeshes", LandMeshes::default());
    let mut out = LandMeshes::default();
    let Some(land) = &cx.land else { return out };
    let step = cx.facts.card * coarse;

    let fine = Fine { land, sink: cx.facts.sink };
    let bed = land.bed.clone().unwrap_or_else(|| [fine.heights(), fine.heights()]);
    let frame = Frame { x0: land.ground.x0, z0: land.ground.z0, cell: 16.0, nx: N, nz: N };
    let [soft, card] = bed.map(|h| raster(frame, 4, cx, &|i, j| Some(h[j * N + i])));
    out.add(cx, city.sea, &Sheet { soft, card: card.a, step, square: &|i, j| fine.square(i, j), skirt: false });

    for (cell, n, gap, thicker) in [(64.0, 168, 4, 1.0), (256.0, 84, 1, 2.0)] {
        let (half, hole) = (cell * n as f64 / 2.0, n / 4..n / 4 * 3);
        let square = |i: i32, j: i32| {
            if hole.contains(&i) && hole.contains(&j) {
                Square::Covered
            } else {
                Square::Open
            }
        };
        // nobody asks how high the ground is there, not even for the slopes at the edge of the hole
        let within = |i: usize| (hole.start + 2..hole.end - 1).contains(&(i as i32));
        let points = n as usize + 1;
        let frame = Frame { x0: -half, z0: -400.0 - half, cell, nx: points, nz: points };
        let soft = raster(frame, gap, cx, &|i, j| (within(i) && within(j)).then_some(0.0));
        let (card, step) = (soft.a.clone(), step * cx.facts.card_far * thicker);
        out.add(cx, city.sea, &Sheet { soft, card, step, square: &square, skirt: gap > 1 });
    }
    out
}

impl Sheet<'_> {
    /// All squares that are not covered and rise above the sea.
    fn tiles(&self, sea: f64) -> impl Iterator<Item = Tile> + '_ {
        let n = self.soft.nx;
        (0..n * (n - 1)).filter(move |k| k % n < n - 1).filter_map(move |k0| {
            let (i, j) = ((k0 % n) as i32, (k0 / n) as i32);
            let (square, k) = ((self.square)(i, j), [k0, k0 + 1, k0 + n + 1, k0 + n]);
            if square == Square::Covered || k.iter().all(|&k| (self.soft.a[k] as f64) < sea - 0.8) {
                return None;
            }
            let halves = if (i + j) % 2 == 1 { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] };
            Some(Tile { i, j, patch: square == Square::Patch, k, halves })
        })
    }
    fn place(&self, k: usize) -> P2 {
        let f = &self.soft;
        [f.x0 + (k % f.nx) as f64 * f.cell, f.z0 + (k / f.nx) as f64 * f.cell]
    }
    /// How steeply the ground rises along x and z at a point.
    fn slope(&self, k: usize) -> P2 {
        let (f, n, i, j) = (&self.soft, self.soft.nx, k % self.soft.nx, k / self.soft.nx);
        let h = |i: usize, j: usize| f.a[j * n + i] as f64;
        let (i0, i1) = (i.saturating_sub(1), (i + 1).min(n - 1));
        let (j0, j1) = (j.saturating_sub(1), (j + 1).min(n - 1));
        [(h(i1, j) - h(i0, j)) / (f.cell * (i1 - i0) as f64), (h(i, j1) - h(i, j0)) / (f.cell * (j1 - j0) as f64)]
    }
}

/// Shares of woods, fields and natural shore, each from 0 to 255.
fn cover(cx: &Ctx, [x, z]: P2, h: f64, slope: f64) -> Rgb {
    let d = cx.d.at(x, z);
    let shore = if cx.coast(x, z) == Coast::Low { 0.0 } else { 1.0 - smooth(60.0, 160.0, d) };
    let (wood, field) = (cx.place.wood(x, z, h, slope, d), cx.place.field(x, z, h, slope, d));
    [wood * cx.facts.wood_tone, field, shore].map(|v| round(clamp(v, 0.0, 1.0) * 255.0))
}

impl LandMeshes {
    fn add(&mut self, cx: &Ctx, sea: f64, s: &Sheet) {
        let covers = self.add_soft(cx, sea, s);
        self.add_card(sea, s, &covers);
    }
    /// Adds a sheet to the realistic look; returns the cover of all points in use.
    fn add_soft(&mut self, cx: &Ctx, sea: f64, s: &Sheet) -> Vec<Rgb> {
        let mut covers = vec![[0.0; 3]; s.soft.a.len()];
        let mut numbers = vec![None; s.soft.a.len()];
        for t in s.tiles(sea) {
            let corners = t.k.map(|k| {
                *numbers[k].get_or_insert_with(|| {
                    let ([x, z], h, [a, b]) = (s.place(k), s.soft.a[k] as f64, s.slope(k));
                    covers[k] = cover(cx, [x, z], h, hypot(a, b));
                    let l = hypot3(a, 1.0, b);
                    self.soft.v([x, h, z], [-a / l, 1.0 / l, -b / l], [0.0; 2], &plain(covers[k]).kind(kind::LAND))
                })
            });
            for [a, b, c] in t.halves {
                self.soft.t(corners[a], corners[c], corners[b]);
            }
        }
        covers
    }
    /// Adds it to the paper look. Each square has one colour, that of its first corner.
    fn add_card(&mut self, sea: f64, s: &Sheet, covers: &[Rgb]) {
        for t in s.tiles(sea) {
            let (tint, h) = (covers[t.k[0]], if t.patch { &s.soft.a } else { &s.card });
            let p = t.k.map(|k| up(s.place(k), h[k] as f64));
            let b = self.cards.at(p[0][0], p[0][2]);
            for half in t.halves {
                let half = half.map(|n| p[n]);
                if t.patch {
                    piece(b, half.into_iter(), tint);
                } else {
                    layers(b, half, s.step, tint);
                }
            }
            for (n, [di, dj]) in [[0, -1], [1, 0], [0, 1], [-1, 0]].into_iter().enumerate() {
                if s.skirt && (s.square)(t.i + di, t.j + dj) == Square::Covered {
                    let (a, c) = (p[n], p[(n + 1) % 4]);
                    let y = a[1].min(c[1]);
                    wall(b, a, c, [y - 30.0, y - s.step * 0.5], [di as f64, dj as f64], tint);
                }
            }
        }
    }
}

/// A convex piece of card.
fn piece(b: &mut Builder, p: impl Iterator<Item = P3>, tint: Rgb) {
    let (m, b) = (plain(tint).kind(kind::CARD).tone(244.0), b.buf());
    let i0 = b.flat(p.map(|q| (q, [0.0; 2])), [0.0, 1.0, 0.0], &m);
    b.fan(i0, (b.n() - i0) as usize);
}
/// The upright edge of a layer of card along the line from a to c, between two heights; it faces n.
fn wall(b: &mut Builder, a: P3, c: P3, y: P2, n: P2, tint: Rgb) {
    let (a, c) = if (c[2] - a[2]) * n[0] - (c[0] - a[0]) * n[1] > 0.0 { (c, a) } else { (a, c) };
    let at = |p: P3, y: f64| [p[0], y, p[2]];
    let m = plain(tint).kind(kind::CARD).tone(250.0);
    b.quad_n([at(a, y[0]), at(c, y[0]), at(c, y[1]), at(a, y[1])], &m, UNIT_UV, [n[0], 0.0, n[1]]);
}
/// Slices a triangle of the relief along its contour lines into layers of card.
fn layers(b: &mut Builder, p: [P3; 3], step: f64, tint: Rgb) {
    let h = p.map(|q| q[1]);
    let first = layer_at(h[0].min(h[1]).min(h[2]), step);
    let last = layer_at(h[0].max(h[1]).max(h[2]), step);
    if last - first > 60.0 {
        return;
    }
    let flat = |b: &mut Builder, p: &[P3], k: f64| piece(b, p.iter().map(|q| [q[0], k * step, q[2]]), tint);
    if first == last {
        return flat(b, &p, first);
    }
    // the way down
    let (s, t): (P3, P3) = (std::array::from_fn(|i| p[1][i] - p[0][i]), std::array::from_fn(|i| p[2][i] - p[0][i]));
    let det = or1(s[0] * t[2] - s[2] * t[0]);
    let (gx, gz) = ((s[1] * t[2] - s[2] * t[1]) / det, (s[0] * t[1] - s[1] * t[0]) / det);
    let l = or1(hypot(gx, gz));
    let down = [-(gx / l), -(gz / l)];
    let whole = Part::of(p);
    for i in 0..=(last - first) as i32 {
        let k = first + i as f64;
        let edge = |k: f64| k * step - 0.4 * step;
        let mut part = whole;
        if k > first {
            part = part.cut(edge(k), 1.0);
        }
        if k < last {
            part = part.cut(edge(k + 1.0), -1.0);
        }
        let q = part.corners();
        if q.len() > 2 {
            flat(b, q, k);
        }
        if k > first {
            let mut rim = q.iter().filter(|q| (q[1] - edge(k)).abs() < 1e-4);
            if let (Some(a), Some(c)) = (rim.next(), rim.next()) {
                wall(b, *a, *c, [(k - 1.0) * step, k * step], down, tint);
            }
        }
    }
}
/// A convex part of a triangle. Two cuts leave it no more than six corners.
#[derive(Clone, Copy)]
struct Part {
    p: [P3; 6],
    n: usize,
}
impl Part {
    fn of([a, b, c]: [P3; 3]) -> Self {
        Self { p: [a, b, c, a, a, a], n: 3 }
    }
    fn corners(&self) -> &[P3] {
        &self.p[..self.n]
    }
    /// What lies above a height (side 1) or below it (side -1).
    fn cut(&self, h: f64, side: f64) -> Self {
        let (p, mut out) = (self.corners(), Self { n: 0, ..*self });
        let mut add = |q: P3| {
            out.p[out.n] = q;
            out.n += 1;
        };
        for (i, &a) in p.iter().enumerate() {
            let b = p[(i + 1) % p.len()];
            let (da, db) = ((a[1] - h) * side, (b[1] - h) * side);
            if da >= 0.0 {
                add(a);
            }
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let t = da / (da - db);
                add([lerp(a[0], b[0], t), h, lerp(a[2], b[2], t)]);
            }
        }
        out
    }
}

/// Distance to the shore and share of natural shore, for the shader of the water: two half floats to the point.
#[derive(Clone, Debug, Default)]
pub struct ShoreMap {
    pub nx: usize,
    pub nz: usize,
    pub data: Vec<u16>,
}
pub fn shore_map(cx: &Ctx) -> ShoreMap {
    step!("shoreTexture", ShoreMap::default());
    let (nx, nz) = (cx.d.nx, cx.d.nz);
    let mut wild: Vec<f32> = cx.t.a.iter().map(|&t| if t == 0.0 { 0.0 } else { 1.0 }).collect();
    // soften the change from one kind of shore to the other
    for _ in 0..4 {
        let at = |i: usize, j: usize| wild[j * nx + i] as f64;
        let mut next = Vec::with_capacity(wild.len());
        for j in 0..nz {
            let (above, below) = (j.saturating_sub(1), (j + 1).min(nz - 1));
            for i in 0..nx {
                let (left, right) = (i.saturating_sub(1), (i + 1).min(nx - 1));
                let sum = at(i, j) * 2.0 + at(left, j) + at(right, j) + at(i, above) + at(i, below);
                next.push((sum / 6.0) as f32);
            }
        }
        wild = next;
    }
    let data = cx.d.a.iter().zip(&wild).flat_map(|(&d, &w)| [to_half(d as f64 / 330.0), to_half(w as f64)]).collect();
    ShoreMap { nx, nz, data }
}
