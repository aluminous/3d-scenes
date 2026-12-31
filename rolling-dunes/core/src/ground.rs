//! Which squares of ground to draw. All have the same number of cells and are larger the farther away they are, and larger
//! still where the land is even. They are chosen anew for every picture; the graphics card gets their corners and looks up the
//! heights itself (`ground.wgsl`).

use crate::land::{Land, Level, COVERED, N, SKIN};
use crate::work::{Work, STOP};
use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;

/// Cells along the side of a square.
pub const SIDE: usize = 16;
/// Cells no wider than this are not cut up any further, in meters.
const SMALLEST: f32 = 0.0019;
/// So many times larger a square may be where the land is even.
const LARGER: f32 = 4.;
/// All of the ground: a square with the place in its middle.
const ALL: f32 = 32768.;
/// Farther than this the haze hides the land, or the next dune does.
const REACH: f32 = 13000.;
/// Under more sand than this, in meters, nothing of the hard ground can be seen: `bare` in `ground.wgsl`.
const HIDDEN: f32 = 0.71;

type V3 = [f32; 3];

/// Its corner, against the middle of everything, and how long its sides are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Square {
    pub at: [f32; 2],
    pub size: f32,
}

impl Square {
    /// How far away it begins, seen from above.
    fn near(&self, eye: V3) -> f32 {
        let half = self.size / 2.;
        let away = |k: usize| ((self.at[k] + half - eye[k]).abs() - half).max(0.);
        away(0).hypot(away(1))
    }

    fn key(&self) -> [u32; 3] {
        [self.at[0], self.at[1], self.size].map(f32::to_bits)
    }

    /// Its quarters, the one farthest from the eye first.
    fn quarters(&self, eye: V3) -> [Square; 4] {
        let size = self.size / 2.;
        let near = [0, 1].map(|k| usize::from(eye[k] > self.at[k] + size));
        [3, 2, 1, 0].map(|k| {
            let side = [near[0] ^ (k & 1), near[1] ^ (k >> 1)];
            Square { at: [self.at[0] + side[0] as f32 * size, self.at[1] + side[1] as f32 * size], size }
        })
    }
}

/// What there is to work out in a square of ground: nothing but open sand, also what rocks near by do to it, or also hard ground
/// that looks out. Each has a program of its own (`scene.rs`), as code that is never needed takes time, too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Needs {
    Sand,
    Rock,
    Bare,
}

/// A square that is to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct Chosen {
    /// Its corner, the size of a cell, and how far away the square it is a quarter of takes over.
    pub square: [f32; 4],
    pub needs: Needs,
    /// Whether it reaches farther away than the nearest rock. The others are drawn before all rock, as they may hide some.
    pub behind: bool,
}

/// Those that come one after the other and are drawn alike.
pub fn runs(all: &[Chosen]) -> impl Iterator<Item = (&Chosen, Range<u32>)> {
    let mut to = 0;
    all.chunk_by(|a, b| (a.needs, a.behind) == (b.needs, b.behind)).map(move |some| {
        let from = to;
        to += some.len() as u32;
        (&some[0], from..to)
    })
}

/// What is known of the blocks of a level, without a look at each point.
pub struct Blocks {
    /// Lowest and highest points of ever larger blocks. The smallest are `BLOCK` cells wide.
    spans: Vec<Vec<[f32; 2]>>,
    /// Whether hard ground may look out of the sand in each of these. Nothing: nowhere.
    bare: Vec<Vec<bool>>,
    /// How far off the land lies from flat cells, at most, for cells as wide as those of the level, twice as wide, and so on.
    /// Each block has `BENT` of them along its side.
    bends: Vec<Vec<f32>>,
}

const BLOCK: usize = 4;
const BENT: usize = SIDE / 2;
/// For the widest cells there are only two blocks each way.
const WIDER: usize = (N / BENT).ilog2() as usize;

impl Blocks {
    /// `round`: whether the level goes round. If not, what lies beside its edge is not known, and does not count.
    pub async fn new(level: &Level, round: bool, work: &mut Work) -> Self {
        let m = N / BLOCK;
        let on = |i: usize| if round { (i + N - 1) & (N - 1) } else { i.saturating_sub(1).min(N - 1) };
        let mut first = Vec::with_capacity(m * m);
        for i in 0..m * m {
            if i % 32 == 0 {
                work.step(2).await;
            }
            first.push({
                let mut r = [f32::MAX, f32::MIN];
                // the surface between the points follows its neighbors, too
                for y in 0..BLOCK + 3 {
                    for x in 0..BLOCK + 3 {
                        let h = level.heights[on(i / m * BLOCK + y) * N + on(i % m * BLOCK + x)];
                        r = [r[0].min(h), r[1].max(h)];
                    }
                }
                r
            });
        }
        work.stop().await;
        let mut all = vec![first];
        let mut m = m;
        while m > 1 {
            let from = &all[all.len() - 1];
            let half = m / 2;
            let to = (0..half * half)
                .map(|i| {
                    let (x, y) = (i % half * 2, i / half * 2);
                    [y * m + x, y * m + x + 1, (y + 1) * m + x, (y + 1) * m + x + 1]
                        .iter()
                        .fold([f32::MAX, f32::MIN], |r, k| [r[0].min(from[*k][0]), r[1].max(from[*k][1])])
                })
                .collect();
            all.push(to);
            m = half;
        }
        let mut bends = vec![];
        for k in 0..WIDER {
            bends.push(Self::bent(level, round, k, work).await);
        }
        Self { spans: all, bare: Self::thin(level, round, work).await, bends }
    }

    /// In which blocks so little sand lies that the ground below may be seen.
    async fn thin(level: &Level, round: bool, work: &mut Work) -> Vec<Vec<bool>> {
        let thin = |cover: &u8| f32::from(*cover) / 255. * COVERED < HIDDEN;
        if !level.skin.cover.iter().any(thin) {
            return vec![];
        }
        work.step(STOP).await;
        let (m, each) = (N / BLOCK, SKIN * BLOCK / N);
        let on = |i: usize| if round { (i + SKIN - 1) & (SKIN - 1) } else { i.saturating_sub(1).min(SKIN - 1) };
        let mut all = vec![Vec::with_capacity(m * m)];
        for y in 0..m {
            // what is seen between two points hangs on both
            all[0].extend((0..m).map(|x| {
                let row = |j: usize| &level.skin.cover[on(y * each + j) * SKIN..][..SKIN];
                (0..each + 2).any(|j| (0..each + 2).any(|i| thin(&row(j)[on(x * each + i)])))
            }));
            work.step(8).await;
        }
        let mut m = m;
        while m > 1 {
            let (from, half) = (&all[all.len() - 1], m / 2);
            let any = |i: usize| {
                let at = i / half * 2 * m + i % half * 2;
                from[at] || from[at + 1] || from[at + m] || from[at + m + 1]
            };
            let to = (0..half * half).map(any).collect();
            all.push(to);
            m = half;
        }
        work.stop().await;
        all
    }

    /// How far off the middle of a cell lies from its ends, at most in each block, for cells `1 << k` times as wide.
    async fn bent(level: &Level, round: bool, k: usize, work: &mut Work) -> Vec<f32> {
        let (block, m) = (BENT << k, (N / BENT) >> k);
        // points as far apart as a cell is from its middle. Between two of the level the land follows a curve: an eighth of what
        // the next points are off by
        let (step, by) = if k == 0 { (1, 0.125) } else { (1 << (k - 1), 0.5) };
        let mut out = vec![0f32; m * m];
        // no point is there twice, and the first row has none above it
        let inside = |i: usize| round || (i >= step && i + step < N);
        for y in (0..N).step_by(step).filter(|y| inside(*y)) {
            let row = |y: usize| &level.heights[(y & (N - 1)) * N..][..N];
            let [above, on, below] = [row(y + N - step), row(y), row(y + step)];
            for (i, to) in out[y / block * m..][..m].iter_mut().enumerate() {
                for x in (i * block..(i + 1) * block).step_by(step).filter(|x| inside(*x)) {
                    let (left, right) = ((x + N - step) & (N - 1), (x + step) & (N - 1));
                    let off = |a: f32, b: f32| (a + b - 2. * on[x]).abs();
                    let most =
                        off(on[left], on[right]).max(off(above[x], below[x])).max(off(above[right], below[left]));
                    *to = to.max(most * by);
                }
            }
            work.step((8 / step as u32).max(1)).await;
        }
        out
    }

    /// How far off the land lies from cells of this width, at most, in a square with `SIDE` of them each way.
    fn bend(&self, at: [f32; 2], wide: f32, cell: f32) -> f32 {
        let much = wide / cell;
        let k = (much.max(1.).log2().round() as usize).min(WIDER - 1);
        let m = (N / BENT) >> k;
        let block = cell * (BENT << k) as f32;
        let [x, y] = at.map(|v| (v / block).floor() as isize);
        let [x1, y1] = at.map(|v| ((v + wide * SIDE as f32) / block).floor() as isize);
        let mut most = 0f32;
        for j in y..=y1.min(y + m as isize - 1) {
            for i in x..=x1.min(x + m as isize - 1) {
                most = most.max(self.bends[k][(j & (m as isize - 1)) as usize * m + (i & (m as isize - 1)) as usize]);
            }
        }
        // a curve is off by four times less from cells half as wide
        most * much.min(1.).powi(2)
    }

    /// The blocks that hold a square, or a little more: how much larger than the smallest they are, and their numbers. `at`:
    /// from the corner of the level.
    fn round(at: [f32; 2], size: f32, cell: f32) -> (usize, impl Iterator<Item = usize>) {
        let wanted = size / 2. / (cell * BLOCK as f32);
        let k = (wanted.max(1.).log2().ceil() as usize).min((N / BLOCK).ilog2() as usize);
        let m = ((N / BLOCK) >> k) as isize;
        let wide = cell * (BLOCK << k) as f32;
        let [x, y] = at.map(|v| (v / wide).floor() as isize);
        let [x1, y1] = at.map(|v| ((v + size) / wide).floor() as isize);
        let on = move |i: isize| (i & (m - 1)) as usize;
        (k, (y..=y1.min(y + m - 1)).flat_map(move |j| (x..=x1.min(x + m - 1)).map(move |i| on(j) * m as usize + on(i))))
    }

    /// Between which heights the ground lies in a square.
    fn span(&self, at: [f32; 2], size: f32, cell: f32) -> [f32; 2] {
        let (k, all) = Self::round(at, size, cell);
        all.map(|i| self.spans[k][i]).fold([f32::MAX, f32::MIN], |r, b| [r[0].min(b[0]), r[1].max(b[1])])
    }

    /// Whether hard ground may look out of the sand in it.
    fn bare(&self, at: [f32; 2], size: f32, cell: f32) -> bool {
        let (k, mut all) = Self::round(at, size, cell);
        self.bare.get(k).is_some_and(|bare| all.any(|i| bare[i]))
    }
}

pub struct Ground {
    /// Where the middle of everything lies on the land.
    middle: [f32; 2],
    blocks: Vec<Arc<Blocks>>,
    veil: Veil,
}

/// Where somebody looks from, and what may be in the picture.
pub struct View {
    /// Against the middle.
    pub eye: V3,
    /// How high that is above the ground.
    pub up: f32,
    /// The sides of the picture, as planes through the eye that have what is seen before them.
    pub planes: [V3; 4],
    /// How large a square may be, against how far away it is.
    pub fine: f32,
    /// They may be `LARGER` where the land is off from their cells by less than this, against how far away it is.
    pub even: f32,
    /// So near ripples have a shape of their own.
    pub ripples: f32,
}

impl Ground {
    /// `blocks`: of each square of the land.
    pub fn new(blocks: Vec<Arc<Blocks>>, middle: [f32; 2]) -> Self {
        Self { middle, blocks, veil: Veil::default() }
    }

    /// How far away, seen from above, a square is too large to be drawn as one. `span`: between which heights it lies.
    fn cut_until(&self, land: &Land, view: &View, s: &Square, [lo, hi]: [f32; 2]) -> f32 {
        if s.size <= SMALLEST * SIDE as f32 {
            return 0.;
        }
        let most = s.size / view.fine;
        let far = (self.bend(land, s) / view.even).clamp(most / LARGER, most).max(view.ripples.min(most));
        // on a slope we stand closer to the ground beside us than to that below
        let above = (view.eye[2] - hi).max(lo - view.eye[2]).max(view.up * 0.5);
        (far * far - above * above).max(0.).sqrt()
    }

    /// The levels of the land that show in a square, the finest first: what is known of each, where the corner of the square
    /// lies in it, and how wide its cells are.
    fn there<'a>(&'a self, land: &'a Land, s: &Square) -> impl Iterator<Item = (&'a Blocks, [f32; 2], f32)> {
        let (at, size) = ([self.middle[0] + s.at[0], self.middle[1] + s.at[1]], s.size);
        let mut whole = false;
        let all = land.levels.iter().zip(&self.blocks).enumerate().rev();
        all.filter_map(move |(k, (level, blocks))| {
            let lo = [at[0] - level.corner[0], at[1] - level.corner[1]];
            // nothing of a wider level is left to be seen where a finer one is whole
            if whole || k > 0 && lo.iter().any(|v| v + size < 0. || *v > level.side()) {
                return None;
            }
            let end = |i: usize| [at[0] + size * (i % 2) as f32, at[1] + size * (i / 2) as f32];
            whole = (0..4).map(end).all(|[x, y]| land.weight(k, x, y) >= 1.);
            Some((&**blocks, lo, level.cell))
        })
    }

    /// How far off the land lies from the cells of a square, at most.
    fn bend(&self, land: &Land, s: &Square) -> f32 {
        let [_, more] = land.piled([self.middle[0] + s.at[0], self.middle[1] + s.at[1]], s.size);
        if more > 0. {
            return f32::MAX;
        }
        self.there(land, s).map(|(blocks, at, cell)| blocks.bend(at, s.size / SIDE as f32, cell)).fold(0., f32::max)
    }

    /// Whether hard ground may look out of the sand in a square.
    fn bare(&self, land: &Land, s: &Square) -> bool {
        self.there(land, s).any(|(blocks, at, cell)| blocks.bare(at, s.size, cell))
    }

    /// Between which heights the ground lies in a square, at the widest.
    fn span(&self, land: &Land, s: &Square) -> [f32; 2] {
        let at = [self.middle[0] + s.at[0], self.middle[1] + s.at[1]];
        let mut r = [f32::MAX, f32::MIN];
        for (blocks, lo, cell) in self.there(land, s) {
            if s.size < cell * 2. {
                // so small that blocks say little about it
                for [x, y] in [[0., 0.], [1., 0.], [0., 1.], [1., 1.], [0.5, 0.5]] {
                    let h = land.height(at[0] + x * s.size, at[1] + y * s.size);
                    r = [r[0].min(h - s.size * 0.2), r[1].max(h + s.size * 0.2)];
                }
                break;
            }
            let b = blocks.span(lo, s.size, cell);
            r = [r[0].min(b[0]), r[1].max(b[1])];
        }
        let more = land.piled(at, s.size);
        // ripples stand out a little
        [r[0] + more[0] - 0.02, r[1] + more[1] + 0.02]
    }

    fn all() -> Square {
        Square { at: [-ALL / 2.; 2], size: ALL }
    }

    /// Puts what is to be drawn into `out`, more or less from near to far. `clear`: up to where no rock is in the picture;
    /// `rocky`: whether rocks may do anything to the sand in a box, given by its middle and how far it goes from there.
    pub fn choose(&self, land: &Land, view: &View, clear: f32, rocky: impl Fn(V3, V3) -> bool, out: &mut Vec<Chosen>) {
        out.clear();
        let mut open = vec![(Self::all(), 1e9)];
        while let Some((s, until)) = open.pop() {
            if s.near(view.eye) > REACH || self.veil.hidden.contains(&s.key()) {
                continue;
            }
            let [lo, hi] = self.span(land, &s);
            let half = [s.size / 2., s.size / 2., (hi - lo) / 2.];
            let to = [s.at[0] + half[0] - view.eye[0], s.at[1] + half[1] - view.eye[1], (lo + hi) / 2. - view.eye[2]];
            let seen = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * half[k]).sum::<f32>() > 0.;
            if !view.planes.iter().all(seen) {
                continue;
            }
            let cut = self.cut_until(land, view, &s, [lo, hi]);
            if s.near(view.eye) < cut {
                open.extend(s.quarters(view.eye).map(|q| (q, cut)));
            } else {
                let cell = s.size / SIDE as f32;
                // the apron that hides the seams hangs down a little (`ground.wgsl`)
                let (middle, high) = ([0, 1].map(|k| s.at[k] + half[k]), half[2] + 0.7 * cell + 0.02);
                let needs = if self.bare(land, &s) {
                    Needs::Bare
                } else if rocky([middle[0], middle[1], (lo + hi) / 2.], [half[0], half[1], high]) {
                    Needs::Rock
                } else {
                    Needs::Sand
                };
                let behind = (0..3).map(|k| (to[k].abs() + half[k]).powi(2)).sum::<f32>() > clear * clear;
                out.push(Chosen { square: [s.at[0], s.at[1], cell, until], needs, behind });
            }
        }
        out.sort_by_key(|c| c.behind);
    }

    /// To be called while the viewer stays, or can only be at one of `eyes`: finds out, a few squares at a time, which ones the
    /// land before them hides. `seen`: whether something in this direction, as wide as this, may ever be looked at.
    pub fn look_behind(
        &mut self,
        land: &Land,
        view: &View,
        eyes: &[V3],
        seen: impl Fn(f32, f32) -> bool,
        count: usize,
    ) {
        if self.veil.eyes != eyes {
            let mut left = vec![];
            let mut open = vec![Self::all()];
            while let Some(s) = open.pop() {
                let half = s.size / 2.;
                let (x, y) = (s.at[0] + half - view.eye[0], s.at[1] + half - view.eye[1]);
                let (far, wide) = (x.hypot(y), s.size * 0.71);
                if s.near(view.eye) > REACH || far > wide * 1.2 && !seen(y.atan2(x), (wide / far).asin()) {
                    continue;
                }
                if s.near(view.eye) < self.cut_until(land, view, &s, self.span(land, &s)) {
                    open.extend(s.quarters(view.eye));
                } else {
                    left.push((far, s));
                }
            }
            // near ones hide the others: they come last, to be taken first
            left.sort_by(|a, b| b.0.total_cmp(&a.0));
            self.veil = Veil {
                eyes: eyes.to_vec(),
                lines: vec![Skyline::new(); eyes.len()],
                left: left.into_iter().map(|s| s.1).collect(),
                hidden: HashSet::new(),
            };
        }
        for _ in 0..count {
            let Some(s) = self.veil.left.pop() else { return };
            self.veil.check(land, self.middle, s);
        }
    }

    /// The viewer moves: what was hidden may not be so any more.
    pub fn move_on(&mut self) {
        if !self.veil.eyes.is_empty() {
            self.veil = Veil::default();
        }
    }
}

/// What the land hides from somebody who stays.
#[derive(Default)]
struct Veil {
    eyes: Vec<V3>,
    lines: Vec<Skyline>,
    left: Vec<Square>,
    hidden: HashSet<[u32; 3]>,
}

const W: usize = SIDE + 1;

impl Veil {
    fn check(&mut self, land: &Land, middle: [f32; 2], s: Square) {
        let cell = s.size / SIDE as f32;
        let grid: Vec<V3> = (0..W * W)
            .map(|i| {
                let (x, y) = (s.at[0] + (i % W) as f32 * cell, s.at[1] + (i / W) as f32 * cell);
                [x, y, land.height(middle[0] + x, middle[1] + y)]
            })
            .collect();
        // beside rock sand may lie higher, or a little deeper
        let [dug, more] = land.piled([middle[0] + s.at[0], middle[1] + s.at[1]], s.size);
        if self.lines.iter().zip(&self.eyes).all(|(line, eye)| line.hides(&grid, *eye, cell, more)) {
            self.hidden.insert(s.key());
        } else {
            let grid: Vec<V3> = grid.iter().map(|p| [p[0], p[1], p[2] + dug]).collect();
            self.lines.iter_mut().zip(&self.eyes).for_each(|(line, eye)| line.add(&grid, *eye));
        }
    }
}

/// How steeply one has to look up to see over the land so far, for every direction.
#[derive(Clone)]
struct Skyline(Vec<f32>);

const TURNS: usize = 2048;

impl Skyline {
    fn new() -> Self {
        Self(vec![-99.; TURNS])
    }

    /// The direction in parts of `TURNS`, how far away it is, and how steep the way there is.
    fn to(p: &V3, eye: V3, up: f32) -> (f32, f32, f32) {
        let (x, y) = (p[0] - eye[0], p[1] - eye[1]);
        let far = x.hypot(y).max(1e-3);
        let turn = y.atan2(x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        (turn * TURNS as f32, far, (p[2] + up - eye[2]) / far)
    }

    /// Whether all of a square lies below the line, even if there were `more` on it.
    fn hides(&self, grid: &[V3], eye: V3, cell: f32, more: f32) -> bool {
        // ripples, and what lies between two points, may stand out
        let up = 0.05 + cell * 0.15 + more;
        grid.iter().all(|p| {
            let (turn, far, steep) = Self::to(p, eye, up);
            let wide = (cell / far * TURNS as f32 / 6.).min(TURNS as f32 / 2.) as isize + 1;
            (-wide..=wide).all(|k| self.0[(turn as isize + k).rem_euclid(TURNS as isize) as usize] > steep)
        })
    }

    fn add(&mut self, grid: &[V3], eye: V3) {
        let all: Vec<_> = grid.iter().map(|p| Self::to(p, eye, -0.05)).collect();
        for i in 0..W * W {
            for next in [(i % W < SIDE).then_some(i + 1), (i / W < SIDE).then_some(i + W)].into_iter().flatten() {
                let (a, b) = if all[i].0 < all[next].0 { (all[i], all[next]) } else { (all[next], all[i]) };
                // not what is right at our feet, or lies across the seam of the circle
                if a.1.min(b.1) < 0.5 || b.0 - a.0 > TURNS as f32 / 4. {
                    continue;
                }
                let steep = a.2.min(b.2);
                for k in a.0.ceil() as usize..b.0.floor() as usize {
                    self.0[k] = self.0[k].max(steep);
                }
            }
        }
    }
}

/// The corners of the triangles of a square, as numbers of its points: first the grid, row by row, then an apron along its
/// sides that hides the seams (`ground.wgsl` knows this order). In narrow stripes, so that the graphics card still knows the
/// points of the row before.
pub fn corners() -> Vec<u16> {
    let mut corners = vec![];
    let grid = |i: usize, j: usize| (j * W + i) as u16;
    let mut quad = |a, b, c, d| corners.extend([a, b, c, c, b, d]);
    for stripe in (0..SIDE).step_by(8) {
        for j in 0..SIDE {
            for i in stripe..stripe + 8 {
                quad(grid(i, j), grid(i + 1, j), grid(i, j + 1), grid(i + 1, j + 1));
            }
        }
    }
    let apron = |side: usize, i: usize| (W * W + side * W + i) as u16;
    for i in 0..SIDE {
        quad(grid(i, 0), grid(i + 1, 0), apron(0, i), apron(0, i + 1));
        quad(grid(i, SIDE), grid(i + 1, SIDE), apron(1, i), apron(1, i + 1));
        quad(grid(0, i), grid(0, i + 1), apron(2, i), apron(2, i + 1));
        quad(grid(SIDE, i), grid(SIDE, i + 1), apron(3, i), apron(3, i + 1));
    }
    corners
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::Which;
    use crate::scene::load;
    use crate::work::now;

    /// Everything is before these planes.
    const ALL_ROUND: [V3; 4] = [[0.; 3]; 4];

    fn view(land: &Land, middle: [f32; 2], x: f32, y: f32, up: f32) -> View {
        let eye = [x, y, land.height(middle[0] + x, middle[1] + y) + up];
        View { eye, up, planes: ALL_ROUND, fine: 0.5, even: 1e-3, ripples: 1.5 }
    }

    /// With planes that let everything through, `n . to + |n| . half` is 0, which is not more than 0.
    fn all_squares(g: &Ground, land: &Land, v: &View) -> Vec<Square> {
        let mut out = vec![];
        for turn in 0..4 {
            // a quarter of the circle each
            let a = turn as f32 * std::f32::consts::FRAC_PI_2;
            let (s, c) = a.sin_cos();
            let v = View { planes: [[c, s, 0.], [-s, c, 0.], [c, s, 0.], [-s, c, 0.]], ..*v };
            let mut part = vec![];
            g.choose(land, &v, 30., |middle, _| middle[0] > 0., &mut part);
            assert_eq!(
                part.len() as u32,
                runs(&part).fold(0, |to, (_, r)| if r.start == to { r.end } else { u32::MAX })
            );
            assert!(part.is_sorted_by_key(|c| c.behind));
            out.extend(part.iter().map(|c| Square { at: [c.square[0], c.square[1]], size: c.square[2] * SIDE as f32 }));
        }
        out
    }

    fn blocks(land: &Land) -> Vec<Arc<Blocks>> {
        (land.levels.iter().enumerate())
            .map(|(k, l)| Arc::new(now(Blocks::new(l, k == 0, &mut Work::default()))))
            .collect()
    }

    #[test]
    fn squares_leave_no_gaps() {
        let land = load(Which::Crest);
        let middle = [2200., 1250.];
        let g = Ground::new(blocks(&land), middle);
        for (x, y, up) in [(0., 0., 1.7), (13.3, -40.2, 0.05), (-300., 220., 90.)] {
            let v = view(&land, middle, x, y, up);
            let all = all_squares(&g, &land, &v);
            println!("{} squares from {up} m up", all.len());
            assert!(all.len() < 1500);
            for i in 0..4000 {
                // points at all distances
                let (turn, far) = (i as f32 * 2.39996, 0.03 * 1.0032f32.powi(i));
                let p = [v.eye[0] + turn.cos() * far, v.eye[1] + turn.sin() * far];
                let mut on: Vec<_> = all
                    .iter()
                    .filter(|s| (0..2).all(|k| p[k] >= s.at[k] && p[k] < s.at[k] + s.size))
                    .map(|s| s.key())
                    .collect();
                on.sort();
                on.dedup();
                // squares that begin before the end reach a little farther
                assert!(on.len() == 1 || on.is_empty() && far > REACH, "{} squares {far} m away", on.len());
            }
        }
    }

    #[test]
    fn heights_lie_within_their_span() {
        let land = load(Which::Crest);
        let middle = [2200., 1250.];
        let g = Ground::new(blocks(&land), middle);
        for i in 0..3000 {
            let r = |k: u32| ((i as u32).wrapping_mul(0x9e37_79b9).rotate_left(k * 7) % 10007) as f32 / 10007.;
            let size = ALL / 2f32.powi((i % 18) as i32 + 2);
            let s = Square { at: [(r(1) - 0.5) * 3000., (r(2) - 0.5) * 3000.], size };
            let [lo, hi] = g.span(&land, &s);
            for k in 0..60 {
                let (u, v) = (s.at[0] + size * (k as f32 * 0.618).fract(), s.at[1] + size * (k as f32 * 0.755).fract());
                let h = land.height(middle[0] + u, middle[1] + v);
                assert!(h >= lo && h <= hi, "{size} m: {h} is not in {lo}..{hi}");
            }
        }
    }

    /// Nowhere in a square that says so may the ground below look out, and most of them say so.
    #[test]
    fn sand_hides_the_ground() {
        for (which, middle) in [(Which::Rocks, [360., 1870.]), (Which::Crest, [2200., 1250.])] {
            let land = load(which);
            let g = Ground::new(blocks(&land), middle);
            let (mut bare, mut all) = (0, 0);
            for i in 0..20_000u32 {
                let r = |k: u32| (i.wrapping_mul(0x9e37_79b9).rotate_left(k * 7) % 10007) as f32 / 10007.;
                let size = 1000. / 2f32.powi((i % 14) as i32);
                let s = Square { at: [(r(1) - 0.5) * 1800., (r(2) - 0.5) * 1800.], size };
                all += 1;
                if g.bare(&land, &s) {
                    bare += 1;
                    continue;
                }
                for k in 0..40 {
                    let p = [0.618, 0.755].map(|by| (k as f32 * by).fract() * size);
                    let p = [0, 1].map(|i| middle[i] + s.at[i] + p[i]);
                    let shows = |k: usize| land.weight(k, p[0], p[1]) > 0. && land.levels[k].bare(p) > 0.;
                    let finest = (0..land.levels.len()).rev().find(|k| land.weight(*k, p[0], p[1]) >= 1.).unwrap();
                    assert!((finest..land.levels.len()).all(|k| !shows(k)), "{size} m: {p:?} lies bare");
                }
            }
            println!("{bare} of {all} squares may show hard ground");
            assert!(bare < all / 2 && (bare > 0 || which == Which::Crest), "{bare} of {all}");
        }
    }

    /// Rays from the eye to points of hidden squares have to go through the ground.
    #[test]
    fn hidden_is_hidden() {
        let land = load(Which::Crest);
        let middle = [2200., 1250.];
        let mut g = Ground::new(blocks(&land), middle);
        let v = view(&land, middle, 0., 0., 1.7);
        g.look_behind(&land, &v, &[v.eye], |_, _| true, 10_000);
        let hidden: Vec<Square> = g
            .veil
            .hidden
            .iter()
            .map(|k| Square { at: [f32::from_bits(k[0]), f32::from_bits(k[1])], size: f32::from_bits(k[2]) })
            .collect();
        println!("{} squares are hidden", hidden.len());
        assert!(hidden.len() > 100);
        for (n, s) in hidden.iter().enumerate() {
            let p = [s.at[0] + s.size * (n as f32 * 0.618).fract(), s.at[1] + s.size * (n as f32 * 0.755).fract()];
            let h = land.height(middle[0] + p[0], middle[1] + p[1]);
            let behind = (1..4000).any(|k| {
                let t = k as f32 / 4000.;
                let q: V3 = [0, 1, 2].map(|i| v.eye[i] + ([p[0], p[1], h][i] - v.eye[i]) * t);
                land.height(middle[0] + q[0], middle[1] + q[1]) > q[2]
            });
            assert!(behind, "{s:?} can be seen");
        }
    }
}
