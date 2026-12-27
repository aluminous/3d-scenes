//! The ground: up to four squares of heights, each finer and smaller, one inside the other. They were grown one from the
//! other (`grow`), so they agree along their edges. Meters everywhere; z is up.

use crate::drifts;
use crate::pack::unpacked;
use crate::rocks::{Outcrop, Raster};
use crate::work::{now, Work};
use std::sync::Arc;

/// At most so many squares.
pub const LEVELS: usize = 4;
/// Points along the side of every square.
pub const N: usize = 1024;

pub struct Level {
    pub cell: f32,
    /// Where its first point lies.
    pub corner: [f32; 2],
    pub heights: Vec<f32>,
}

/// Which part of a level is shown. Toward its edges the wider one takes over bit by bit. In meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub from: [f32; 2],
    pub to: [f32; 2],
    /// How wide those edges are.
    pub soft: f32,
}

impl Window {
    /// 1 inside, 0 along the edge and beyond.
    pub fn weight(&self, x: f32, y: f32) -> f32 {
        let edge = (x - self.from[0]).min(y - self.from[1]).min(self.to[0] - x).min(self.to[1] - y);
        let t = (edge / self.soft).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

/// One landscape, or that part of it which one place sees.
pub struct Land {
    /// The widest first. It goes round: what leaves it on one side comes in on the other.
    pub levels: Vec<Arc<Level>>,
    /// What is shown of each. All of the first one is, wherever the others leave it open.
    pub windows: Vec<Window>,
    /// Where rock looks out of it (`bedrock.rs`).
    pub outcrops: Arc<[Outcrop]>,
    /// How high rocks that are near stand above it.
    pub rocks: Vec<Raster>,
    /// The way the wind blows.
    pub wind: [f32; 2],
}

/// What a sweep over the land finds for every point, row by row as the line goes over them.
pub struct Sweep {
    /// How far above the ground the line from what stands in the way passes, or below it if it does no harm there.
    pub over: Vec<f32>,
    /// How far away that is.
    pub far: Vec<f32>,
    /// Whether the rows are the columns of the land.
    pub turned: bool,
}

impl Sweep {
    /// In rows as those of the land.
    pub fn straight(self) -> Self {
        now(self.straightened(&mut Work::default()))
    }

    pub(crate) async fn straightened(self, work: &mut Work) -> Self {
        /// Turned in small squares, or the memory would be read crosswise.
        const SOME: usize = 16;
        if !self.turned {
            return self;
        }
        let mut turned = [vec![0.; N * N], vec![0.; N * N]];
        for (to, from) in turned.iter_mut().zip([&self.over, &self.far]) {
            for i in 0..(N / SOME) * (N / SOME) {
                let (x, y) = (i % (N / SOME) * SOME, i / (N / SOME) * SOME);
                for j in y..y + SOME {
                    for i in x..x + SOME {
                        to[j * N + i] = from[i * N + j];
                    }
                }
                work.step(1).await;
            }
        }
        let [over, far] = turned;
        Self { over, far, turned: false }
    }
}

/// Reads one level as `grow` wrote it: its cell and corner, and the heights. All of it is sand; rock stands by itself
/// (`rocks.rs`).
pub fn read(bytes: &[u8]) -> Level {
    let work = &mut Work::default();
    now(async {
        let Level { cell, corner, heights } = raw(bytes, work).await;
        leveled(cell, corner, heights, work).await
    })
}

/// The same just as it is written there.
pub(crate) async fn raw(mut bytes: &[u8], work: &mut Work) -> Level {
    let mut word = || {
        let (a, rest) = bytes.split_at(4);
        bytes = rest;
        f32::from_le_bytes([a[0], a[1], a[2], a[3]])
    };
    let (cell, corner) = (word(), [word(), word()]);
    let heights = unpacked(&mut bytes, None, work).await;
    assert_eq!(heights.n, N, "land of another size");
    Level { cell, corner, heights: heights.numbers() }
}

pub fn level(cell: f32, corner: [f32; 2], heights: Vec<f32>) -> Level {
    now(leveled(cell, corner, heights, &mut Work::default()))
}

pub(crate) async fn leveled(cell: f32, corner: [f32; 2], mut heights: Vec<f32>, work: &mut Work) -> Level {
    // A sharp crest that runs askew over a wide grid becomes a row of steps, which show against the sky.
    // It has to be a little wider than the grid.
    if cell >= 2. {
        for step in [1, N, 1, N] {
            let next = |i: usize, by: usize| {
                if step == 1 {
                    i & !(N - 1) | (i + by) & (N - 1)
                } else {
                    (i + by * N) % (N * N)
                }
            };
            let mut soft = Vec::with_capacity(N * N);
            for row in 0..N {
                let row = row * N..row * N + N;
                soft.extend(row.map(|i| 0.25 * (heights[next(i, 1)] + heights[next(i, N - 1)]) + 0.5 * heights[i]));
                work.step(4).await;
            }
            heights = soft;
        }
    }
    Level { cell, corner, heights }
}

impl Level {
    pub fn side(&self) -> f32 {
        self.cell * N as f32
    }

    /// All of it but its outermost edge.
    pub fn window(&self) -> Window {
        let edge = 0.01 * self.side();
        let from = self.corner.map(|v| v + edge);
        Window { from, to: from.map(|v| v + self.side() - 2. * edge), soft: 0.05 * self.side() }
    }

    /// The height at a point, on a smooth surface with smooth slopes that passes near all points of the grid.
    pub fn smooth(&self, x: f32, y: f32) -> f32 {
        self.exact([x, y].map(f64::from)) as f32
    }

    /// The same for somebody who lies on the sand: some kilometers from the corner of the land an `f32` only knows half
    /// millimeters.
    fn exact(&self, p: [f64; 2]) -> f64 {
        let [u, v] = [0, 1].map(|k| (p[k] - f64::from(self.corner[k])) / f64::from(self.cell));
        let (i, j) = ((u + 0.5).floor(), (v + 0.5).floor());
        let w = |t: f64| [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
        let (wx, wy) = (w(u - i), w(v - j));
        let (i, j) = (i as i32 - 1, j as i32 - 1);
        let mut sum = 0.;
        for (b, wy) in (0..).zip(wy) {
            let row = ((j + b) as usize & (N - 1)) * N;
            for (a, wx) in (0..).zip(wx) {
                sum += wx * wy * f64::from(self.heights[row + ((i + a) as usize & (N - 1))]);
            }
        }
        sum
    }

    /// The slopes toward x and y at every point. `round`: whether it goes round, so that a point on one edge lies beside one
    /// on the other.
    pub(crate) async fn slopes(&self, round: bool, work: &mut Work) -> Vec<f32> {
        let h = &self.heights;
        let by = 1. / self.cell;
        // the points before and after this one, and 1 / how many cells they are apart
        let sides = |i: usize| match i {
            0 if !round => (0, 1, by),
            _ if i == N - 1 && !round => (i - 1, i, by),
            _ => ((i + N - 1) & (N - 1), (i + 1) & (N - 1), 0.5 * by),
        };
        let mut out = Vec::with_capacity(2 * N * N);
        for y in 0..N {
            let (above, below, down) = sides(y);
            out.extend((0..N).flat_map(|x| {
                let (left, right, across) = sides(x);
                [(h[y * N + right] - h[y * N + left]) * across, (h[below * N + x] - h[above * N + x]) * down]
            }));
            work.step(4).await;
        }
        out
    }

    /// Which share of the sky each point sees, on a grid of a quarter of the size. `wider`: the square around this one, which
    /// knows what stands beyond its edge. Without one it goes round.
    pub(crate) async fn open(&self, wider: Option<&Self>, work: &mut Work) -> Vec<f32> {
        const M: usize = N / 4;
        let h = |x: isize, y: isize| {
            let m = N as isize;
            match wider {
                Some(wider) if x < 0 || y < 0 || x >= m || y >= m => {
                    wider.smooth(self.corner[0] + x as f32 * self.cell, self.corner[1] + y as f32 * self.cell)
                }
                _ => self.heights[(y.rem_euclid(m) * m + x.rem_euclid(m)) as usize],
            }
        };
        let mut out = Vec::with_capacity(M * M);
        for i in 0..M * M {
            if i % 16 == 0 {
                work.step(2).await;
            }
            out.push({
                let (x, y) = ((i % M * 4) as isize, (i / M * 4) as isize);
                let here = h(x, y);
                let mut shut = 0.;
                for (dx, dy) in [(1, 0), (2, 1), (1, 1), (1, 2), (0, 1), (-1, 2), (-1, 1), (-2, 1)] {
                    let long = ((dx * dx + dy * dy) as f32).sqrt() * self.cell;
                    for side in [1, -1] {
                        let mut steep = 0.0f32;
                        for k in [2, 5, 12, 28, 60] {
                            let far = long * k as f32;
                            steep = steep.max((h(x + side * dx * k, y + side * dy * k) - here) / far);
                        }
                        shut += steep * steep / (1. + steep * steep);
                    }
                }
                1. - shut / 16.
            });
        }
        out
    }
}

impl Land {
    /// The same without its rocks. Costs nothing.
    pub fn bare(&self) -> Self {
        Self {
            levels: self.levels.clone(),
            windows: self.windows.clone(),
            outcrops: self.outcrops.clone(),
            rocks: vec![],
            wind: self.wind,
        }
    }

    pub fn new(levels: Vec<Arc<Level>>, outcrops: Arc<[Outcrop]>, wind: [f32; 2]) -> Self {
        let windows = levels.iter().map(|l| l.window()).collect();
        Self { levels, windows, outcrops, rocks: vec![], wind }
    }

    /// How much of a level is shown at a point, if no finer one is: 1 all, 0 nothing.
    pub fn weight(&self, level: usize, x: f32, y: f32) -> f32 {
        if level == 0 {
            1.
        } else {
            self.windows[level].weight(x, y)
        }
    }

    pub fn height(&self, x: f32, y: f32) -> f32 {
        self.exact([x, y].map(f64::from)) as f32
    }

    /// The height for an eye that lies on the sand, where a hundredth of a millimeter is a lot.
    pub fn exact(&self, p: [f64; 2]) -> f64 {
        let [x, y] = p.map(|v| v as f32);
        // from the finest: what it leaves open the next one fills
        let (mut left, mut sum) = (1., 0.);
        for (level, window) in self.levels.iter().zip(&self.windows).skip(1).rev() {
            let w = window.weight(x, y) * left;
            if w > 0. {
                sum += f64::from(w) * level.exact(p);
                left -= w;
            }
        }
        if left > 0. {
            sum += f64::from(left) * self.levels[0].exact(p);
        }
        sum
    }

    /// The height of what one stands on: rock, too.
    pub fn floor(&self, x: f32, y: f32) -> f32 {
        self.exact_floor([x, y].map(f64::from)) as f32
    }

    /// The same as `exact` is to `height`.
    pub fn exact_floor(&self, p: [f64; 2]) -> f64 {
        let on = p.map(|v| v as f32);
        self.exact(p) + f64::from(self.rocks.iter().map(|r| r.smooth(on)).fold(0., f32::max))
    }

    /// Between which heights sand that has piled up beside rock may lie, against that without it, in a square and a little round
    /// it. `at`: its corner.
    pub fn piled(&self, at: [f32; 2], size: f32) -> [f32; 2] {
        let mut most = 0f32;
        for r in &self.rocks {
            let to = [0, 1].map(|k| r.from[k] + r.n[k] as f32 * r.cell);
            if (0..2).any(|k| at[k] > to[k] || at[k] + size < r.from[k]) {
                continue;
            }
            if size > 8. {
                return [-drifts::DUG, drifts::MOST];
            }
            for k in 0..9 {
                most = most.max(r.smooth([at[0] + (k % 3) as f32 * size / 2., at[1] + (k / 3) as f32 * size / 2.]));
            }
        }
        // it is no steeper than sand can lie
        if most > 0. {
            [-drifts::DUG, (most + size * 0.3).min(drifts::MOST)]
        } else {
            [0.; 2]
        }
    }

    /// Goes over the land away from the sun, or with the wind, and finds what stands in the way of a line that sinks by
    /// `drop` for each meter. `to`: the way it goes. The first squares must have been swept before the ones inside them.
    pub fn sweep(&self, level: usize, to: [f32; 2], drop: f32, wider: Option<&Sweep>) -> Sweep {
        now(self.swept(level, to, drop, wider, &mut Work::default()))
    }

    pub(crate) async fn swept(
        &self,
        level: usize,
        to: [f32; 2],
        drop: f32,
        wider: Option<&Sweep>,
        work: &mut Work,
    ) -> Sweep {
        let mut all = Sweeping::new(self, level, to, drop);
        while !all.go_on(self, wider, 64) {
            work.stop().await;
        }
        all.found
    }
}

/// A sweep (`Land::sweep`) that is done bit by bit.
struct Sweeping {
    found: Sweep,
    level: usize,
    /// The way it goes: along the rows that it crosses and to the side.
    main: f32,
    /// How far it comes from one row to the next, and how far it sinks on that.
    way: f32,
    sink: f32,
    /// From the row before it comes from this far to the side, at most one cell.
    shift: f32,
    /// How many rows are done.
    done: usize,
    /// The line in the last row: its height, and how far it has come.
    high: Vec<f32>,
    far: Vec<f32>,
}

impl Sweeping {
    fn new(land: &Land, level: usize, to: [f32; 2], drop: f32) -> Self {
        let long = to[0].hypot(to[1]).max(1e-6);
        let to = [to[0] / long, to[1] / long];
        // rows that the line crosses one after the other: those of the land, or its columns
        let turned = to[0].abs() > to[1].abs();
        let (main, side) = if turned { (to[0], to[1]) } else { (to[1], to[0]) };
        let way = land.levels[level].cell / main.abs();
        Self {
            found: Sweep { over: vec![0.; N * N], far: vec![0.; N * N], turned },
            level,
            main,
            way,
            sink: way * drop,
            shift: -side / main.abs(),
            done: 0,
            high: vec![-1e9; N],
            far: vec![0.; N],
        }
    }

    /// Goes over so many more rows. Returns whether that was all.
    fn go_on(&mut self, land: &Land, wider: Option<&Sweep>, rows: usize) -> bool {
        /// So many columns are read at a time, or the memory would be read crosswise.
        const SOME: usize = 16;
        let l = &land.levels[self.level];
        let (turned, main, way, sink) = (self.found.turned, self.main, self.way, self.sink);
        let (whole, part) = (self.shift.floor() as isize, self.shift - self.shift.floor());
        let rowed = "a row";
        let high: &mut [f32; N] = self.high.first_chunk_mut().expect(rowed);
        let far: &mut [f32; N] = self.far.first_chunk_mut().expect(rowed);
        // the same moved to where it goes
        let (mut high_, mut far_) = ([0f32; N + 1], [0f32; N + 1]);
        let from_wider = |s: &Sweep, row: usize, k: usize| {
            let w = &land.levels[self.level - 1];
            let (x, y) = if turned { (row, k) } else { (k, row) };
            let on = |a: usize, k: usize| (l.corner[k] + a as f32 * l.cell - w.corner[k]) / w.cell;
            let (u, v) = (on(x, 0), on(y, 1));
            let mut sum = (0., 0.);
            for (dx, dy) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.)] {
                let (x, y) = (u.floor() + dx, v.floor() + dy);
                let much = (1. - (u - x).abs()) * (1. - (v - y).abs());
                let (x, y) = (x as isize as usize & (N - 1), y as isize as usize & (N - 1));
                let i = if s.turned { x * N + y } else { y * N + x };
                sum = (sum.0 + much * (w.heights[y * N + x] + s.over[i]), sum.1 + much * s.far[i]);
            }
            sum
        };
        let mut columns = (usize::MAX, vec![0f32; if turned { SOME * N } else { 0 }]);
        // a land that goes round is gone over again, until that changes nothing any more
        let all = if wider.is_none() { 2 * N } else { N };
        let until = (self.done + rows).min(all);
        for r in self.done..until {
            let row = if main > 0. { r % N } else { N - 1 - r % N };
            // rows of a known length: then the processor can do several points at once
            let ground: &[f32; N] = if turned {
                if columns.0 != row / SOME {
                    columns.0 = row / SOME;
                    for (y, from) in l.heights.chunks_exact(N).enumerate() {
                        for (k, h) in from[columns.0 * SOME..][..SOME].iter().enumerate() {
                            columns.1[k * N + y] = *h;
                        }
                    }
                }
                columns.1[row % SOME * N..].first_chunk()
            } else {
                l.heights[row * N..].first_chunk()
            }
            .expect("a level is not whole");
            let from = whole.rem_euclid(N as isize) as usize;
            for (line, moved) in [(&*high, &mut high_), (&*far, &mut far_)] {
                moved[..N - from].copy_from_slice(&line[from..]);
                moved[N - from..N].copy_from_slice(&line[..from]);
                moved[N] = line[from];
            }
            for k in 0..N {
                high[k] = high_[k] * (1. - part) + high_[k + 1] * part - sink;
                far[k] = far_[k] * (1. - part) + far_[k + 1] * part + way;
            }
            if let Some(s) = wider {
                // what comes from outside
                let inside = -whole..N as isize - 1 - whole;
                for k in (0..N).filter(|k| r == 0 || !inside.contains(&(*k as isize))) {
                    (high[k], far[k]) = from_wider(s, row, k);
                }
            }
            let whole = "all rows are there";
            let over: &mut [f32; N] = self.found.over[row * N..].first_chunk_mut().expect(whole);
            let away: &mut [f32; N] = self.found.far[row * N..].first_chunk_mut().expect(whole);
            let mut news = 0;
            for k in 0..N {
                let above = high[k] - ground[k];
                let hidden = above > 0.;
                // how far the line passes below the ground: soft edges need it
                let o = if above > -40. { above } else { -40. };
                let a = if hidden | (far[k] < 4000.) { far[k] } else { 4000. };
                news |= u32::from(over[k] != o) | u32::from(away[k] != a);
                over[k] = o;
                away[k] = a;
                high[k] = if hidden { high[k] } else { ground[k] };
                far[k] = if hidden { far[k] } else { 0. };
            }
            if r >= N && news == 0 {
                self.done = all;
                return true;
            }
        }
        self.done = until;
        until == all
    }
}

/// From so far on an edge makes no difference to the sand before it, in meters.
const BEFORE: f32 = 60.;

impl Land {
    /// How near the next edge is down the wind: 1 right before it, 0 from `BEFORE` on. For every second point of a level.
    /// `still`: how far the still air reaches above those; `wider`: the same as this for the level around.
    pub(crate) async fn before(&self, level: usize, still: &[f32], wider: Option<&[f32]>, work: &mut Work) -> Vec<f32> {
        const M: usize = N / 2;
        let l = &self.levels[level];
        let turned = self.wind[0].abs() > self.wind[1].abs();
        let (main, side) = if turned { (self.wind[0], self.wind[1]) } else { (self.wind[1], self.wind[0]) };
        let way = 2. * l.cell / main.abs() / BEFORE;
        let shift = side / main.abs();
        let (whole, part) = (shift.floor() as isize, shift - shift.floor());
        let at = |row: usize, k: usize| if turned { k * M + row } else { row * M + k };
        // what lies outside this level
        let around = |row: isize, k: isize| {
            let Some(w) = wider else { return 0. };
            let o = &self.levels[level - 1];
            let (x, y) = if turned { (row, k) } else { (k, row) };
            let i = |v: isize, c: usize| {
                let there = (l.corner[c] + v as f32 * 2. * l.cell - o.corner[c]) / (2. * o.cell);
                there.round() as isize as usize & (M - 1)
            };
            w[i(y, 1) * M + i(x, 0)]
        };
        let mut found = vec![0.; M * M];
        let mut last = vec![0.; M];
        for r in 0..if level == 0 { 2 * M } else { M } {
            // against the wind
            let row = if main > 0. { M - 1 - r % M } else { r % M };
            let from = row as isize + main.signum() as isize;
            let near = |k: isize| {
                let inside = (0..M as isize).contains(&k);
                if level == 0 || (r > 0 && inside) {
                    last[k.rem_euclid(M as isize) as usize]
                } else {
                    around(from, k)
                }
            };
            let new: Vec<f32> = (0..M)
                .map(|k| {
                    let to = k as isize + whole;
                    let there = near(to) * (1. - part) + near(to + 1) * part;
                    if still[at(row, k)] > 0. {
                        1.
                    } else {
                        (there - way).max(0.)
                    }
                })
                .collect();
            for (k, v) in new.iter().enumerate() {
                found[at(row, k)] = *v;
            }
            last = new;
            work.step(8).await;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edge_is_felt_before_it() {
        let land = wall();
        let still: Vec<f32> =
            (0..N * N / 4).map(|i| f32::from(u8::from((105..115).contains(&(i % (N / 2)))))).collect();
        let near = now(land.before(0, &still, None, &mut Work::default()));
        let on = |x: usize| near[100 * N / 2 + x];
        assert!(on(104) > 0.95 && on(107) == 1. && on(20) == 0.);
        // half of the way before it
        assert!((on(105 - 15) - 0.5).abs() < 0.01, "{}", on(90));
    }

    fn wall() -> Land {
        // a wall 10 m high across x = 200, 10 m thick
        let heights = (0..N * N).map(|i| if (200..210).contains(&(i % N)) { 10. } else { 0. }).collect();
        Land::new(vec![Level { cell: 1., corner: [0.; 2], heights }.into()], [].into(), [1., 0.])
    }

    #[test]
    fn shade_is_as_long_as_it_should_be() {
        let land = wall();
        for to in [[1., 0.], [1., 0.6], [1., -0.9]] {
            let long = f32::hypot(to[0], to[1]);
            let s = land.sweep(0, to, 0.2, None).straight();
            // the line has sunk to the ground after 50 m along its way
            let row = 500 * N;
            let end = (210..N).find(|x| s.over[row + x] <= 0.).unwrap();
            let expected = 209. + 50. * to[0] / long;
            assert!((end as f32 - expected).abs() < 3., "{to:?}: {end}, not {expected}");
        }
        let s = land.sweep(0, [-1., 0.], 0.2, None).straight();
        assert!(s.over[180] > 0. && s.over[230] <= 0.);
    }

    #[test]
    fn heights_are_smooth() {
        let land = wall();
        assert_eq!(land.height(100.3, 20.7), 0.);
        assert!((land.height(204.5, 20.7) - 10.).abs() < 1e-4);
        assert!((land.height(204.5 + 1024., 20.7 - 2048.) - 10.).abs() < 1e-4);
    }
}

#[cfg(test)]
mod grown {
    use super::N;
    use crate::places::{Place, PLACES};
    use crate::scene::load;
    use crate::work::{now, Work};

    /// Dry sand holds up to 34 degrees or so, and the wind does not make it steeper.
    #[test]
    fn sand_is_never_too_steep() {
        for (i, Place { name, land, .. }) in PLACES.iter().enumerate() {
            if PLACES[..i].iter().any(|p| p.land == *land) {
                continue;
            }
            for level in load(*land).levels.iter() {
                let slopes = now(level.slopes(true, &mut Work::default()));
                let slopes: Vec<[f32; 2]> = slopes.chunks_exact(2).map(|s| [s[0], s[1]]).collect();
                let mut steep: Vec<f32> = (0..N * N)
                    .filter(|i| [i % N, i / N].iter().all(|k| (3..N - 3).contains(k)))
                    .map(|i| slopes[i][0].hypot(slopes[i][1]).atan().to_degrees())
                    .collect();
                let over = steep.iter().filter(|s| **s > 35.5).count() as f32 / steep.len() as f32;
                let k = steep.len() / 1000;
                let most = *steep.select_nth_unstable_by(k, |a, b| b.total_cmp(a)).1;
                println!(
                    "{name}, {} m: 1 in 1000 is steeper than {most:.1} degrees, {:.3} % than 35.5",
                    level.cell,
                    over * 100.
                );
                assert!(over < 0.01, "{name}: too steep");
            }
        }
    }
}
