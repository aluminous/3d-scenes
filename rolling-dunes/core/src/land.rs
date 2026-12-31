//! The ground: up to four squares of heights, each finer and smaller, one inside the other. They were grown one from the
//! other (`grow`), so they agree along their edges. Meters everywhere; z is up.

use crate::drifts;
use crate::pack::unpacked;
use crate::rocks::{Outcrop, Raster};
use crate::work::{now, Work, STOP};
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
    pub skin: Skin,
}

/// Points along the side of what is known about the sand itself.
pub const SKIN: usize = N / 2;

/// What lies at the surface.
#[derive(Clone, Default)]
pub struct Skin {
    /// How red the sand is, from 0, what has been on its way for ages, to 255, what has lain still since long before
    /// (`make.rs`). Nothing: as the wider square tells.
    pub red: Vec<u8>,
    /// How thick the sand lies on the hard ground, 0 to 255 for `COVERED` meters and more. Nothing: so thick everywhere.
    pub cover: Vec<u8>,
    /// How much of that ground is clay, as damp hollows leave it, and not stone, as it is before the tableland (`bedrock.rs`).
    /// Nothing: none.
    pub clay: Vec<u8>,
}

/// Sand that lies so thick, in meters, shows nothing of what is below.
pub const COVERED: f32 = 1.275;

impl Skin {
    /// How red the sand is at every point of the land, 0 to 1 (`Ground::red`).
    pub(crate) async fn reds(&self, work: &mut Work) -> Vec<[f32; 2]> {
        let mut out = Vec::with_capacity(if self.red.is_empty() { 0 } else { N * N });
        for row in self.red.chunks_exact(SKIN) {
            // each stands for four points
            let of = |i: usize| (f32::from(row[i / 2]) / 255.).powi(2);
            for _ in 0..2 {
                out.extend((0..N).map(|i| [of(i); 2]));
            }
            work.step(8).await;
        }
        out
    }
}

/// How red the sand is, as `Skin` keeps it, of what the wind has made of a square. `own`: that, 0 to 1. A finer square was
/// blown over for a shorter time than what is around it, so on the whole it is as red as the wider one tells, and only adds
/// what is too small for that.
pub(crate) async fn redness(
    own: Vec<f32>,
    wider: Option<&Level>,
    cell: f32,
    corner: [f32; 2],
    work: &mut Work,
) -> Vec<u8> {
    let byte = |v: f32| (v * 255.).round().clamp(0., 255.) as u8;
    let Some(wide) = wider.filter(|w| !w.skin.red.is_empty()) else {
        return own.into_iter().map(byte).collect();
    };
    let wide = wide.red_in(cell, corner);
    // by how much both differ over wide squares
    const WIDE: usize = 32;
    const M: usize = SKIN / WIDE;
    let mut off = [0f32; M * M];
    for (i, (a, b)) in own.iter().zip(&wide).enumerate() {
        off[i / SKIN / WIDE * M + i % SKIN / WIDE] += (b - a) / (WIDE * WIDE) as f32;
    }
    work.step(14 * STOP).await;
    let line = |i: usize| {
        let at = ((i as f32 + 0.5) / WIDE as f32 - 0.5).clamp(0., (M - 1) as f32);
        let k = (at as usize).min(M - 2);
        (k, at - k as f32)
    };
    let mut out = Vec::with_capacity(SKIN * SKIN);
    for (y, row) in own.chunks_exact(SKIN).enumerate() {
        let (j, v) = line(y);
        out.extend(row.iter().enumerate().map(|(x, own)| {
            let (i, u) = line(x);
            let on = |j: usize| off[j * M + i] * (1. - u) + off[j * M + i + 1] * u;
            byte(own + on(j) * (1. - v) + on(j + 1) * v)
        }));
        work.step(8).await;
    }
    out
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
    /// How much redder all of its sand is than that of the first land, on the scale of `Skin::red` from 0 to 1.
    pub red: f32,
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
        let Level { cell, corner, heights, skin } = raw(bytes, work).await;
        leveled(cell, corner, heights, skin, work).await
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
    // then how red the sand is and how thick it lies, if that is known. No numbers: this is not, but what follows is
    let mut skin = Skin::default();
    for to in [&mut skin.red, &mut skin.cover] {
        if !bytes.is_empty() {
            let from = unpacked(&mut bytes, None, work).await;
            assert!([0, SKIN].contains(&from.n), "a skin of another size");
            *to = from.numbers().iter().map(|v| (v * 255.).round() as u8).collect();
        }
    }
    Level { cell, corner, heights: heights.numbers(), skin }
}

pub fn level(cell: f32, corner: [f32; 2], heights: Vec<f32>, skin: Skin) -> Level {
    now(leveled(cell, corner, heights, skin, &mut Work::default()))
}

pub(crate) async fn leveled(cell: f32, corner: [f32; 2], mut heights: Vec<f32>, skin: Skin, work: &mut Work) -> Level {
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
    Level { cell, corner, heights, skin }
}

impl Level {
    /// How red the sand is within a finer square, as this one knows it, 0 to 1. Nothing if it does not.
    pub(crate) fn red_in(&self, cell: f32, corner: [f32; 2]) -> Vec<f32> {
        if self.skin.red.is_empty() {
            return vec![];
        }
        let line = |k: usize| -> Vec<(usize, f32)> {
            let at = |i: usize| (corner[k] - self.corner[k] + 2. * i as f32 * cell) / (2. * self.cell);
            (0..SKIN).map(|i| (at(i).floor() as i32 as usize, at(i) - at(i).floor())).collect()
        };
        let (columns, rows) = (line(0), line(1));
        let at = |x: usize, y: usize| f32::from(self.skin.red[y % SKIN * SKIN + x % SKIN]) / 255.;
        let row = |x: usize, u: f32, y: usize| at(x, y) * (1. - u) + at(x.wrapping_add(1), y) * u;
        let on = |y: usize, v: f32, x: usize, u: f32| row(x, u, y) * (1. - v) + row(x, u, y.wrapping_add(1)) * v;
        rows.iter().flat_map(|(y, v)| columns.iter().map(move |(x, u)| on(*y, *v, *x, *u))).collect()
    }

    pub fn side(&self) -> f32 {
        self.cell * N as f32
    }

    /// How much the ground below the sand shows at the nearest point of the grid, 0 to 1.
    pub fn bare(&self, p: [f32; 2]) -> f32 {
        let on = |k: usize| ((p[k] - self.corner[k]) / (2. * self.cell)).floor() as i32 as usize & (SKIN - 1);
        let cover = self.skin.cover.get(on(1) * SKIN + on(0)).copied().unwrap_or(255);
        (1. - f32::from(cover) / 255. * COVERED / 0.5).max(0.)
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
                work.step(4).await;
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
            ..*self
        }
    }

    pub fn new(levels: Vec<Arc<Level>>, outcrops: Arc<[Outcrop]>, wind: [f32; 2]) -> Self {
        let windows = levels.iter().map(|l| l.window()).collect();
        Self { levels, windows, outcrops, rocks: vec![], wind, red: 0. }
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

    /// How high the sand lies at a point, and how high rock stands above that, for whoever asks for many points. Rocks that are
    /// nowhere as high as `low` are left out: from high above they hardly show.
    pub fn relief(&self, low: f32) -> impl Fn([f32; 2]) -> [f32; 2] + '_ {
        let rocks: Vec<_> = self.rocks.iter().filter(|r| r.v.iter().any(|v| *v > low)).collect();
        move |p| [self.height(p[0], p[1]), rocks.iter().map(|r| r.smooth(p)).fold(0., f32::max)]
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
        while !all.go_on(self, wider, 32) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Land {
        // a wall 10 m high across x = 200, 10 m thick
        let heights = (0..N * N).map(|i| if (200..210).contains(&(i % N)) { 10. } else { 0. }).collect();
        Land::new(vec![Level { cell: 1., corner: [0.; 2], heights, skin: Skin::default() }.into()], [].into(), [1., 0.])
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
    use super::{N, SKIN};
    use crate::places::{Place, Which, PLACES};
    use crate::scene::load;
    use crate::work::{now, Work};

    /// Dry sand holds up to 34 degrees or so, and the wind does not make it steeper.
    #[test]
    fn sand_is_never_too_steep() {
        for (i, Place { name, land, .. }) in PLACES.iter().enumerate() {
            if PLACES[..i].iter().any(|p| p.land == *land) {
                continue;
            }
            let land = load(*land);
            for level in land.levels.iter() {
                let slopes = now(level.slopes(true, &mut Work::default()));
                let slopes: Vec<[f32; 2]> = slopes.chunks_exact(2).map(|s| [s[0], s[1]]).collect();
                // below a wall and at its foot nobody sees it
                let mut seen = vec![true; N * N];
                for o in land.outcrops.iter().filter(|_| level.cell < 2.) {
                    let Some(m) = &o.mesa else { continue };
                    let far = m.reach() + 4.;
                    // against the corner of the square. The land goes round
                    let (side, middle) = (land.levels[0].side(), 0.5 * level.side());
                    let at = [0, 1].map(|k| (o.at[k] - level.corner[k] - middle + 0.5 * side).rem_euclid(side));
                    let at = at.map(|v| v - 0.5 * side + middle);
                    let ends = [0, 1].map(|k| {
                        let on = |v: f32| (v / level.cell).clamp(0., N as f32) as usize;
                        on(at[k] - far)..on(at[k] + far)
                    });
                    for y in ends[1].clone() {
                        for x in ends[0].clone() {
                            let near = m.nearest([x as f32 * level.cell - at[0], y as f32 * level.cell - at[1]]);
                            seen[y * N + x] &= near > 3.;
                        }
                    }
                }
                let mut steep: Vec<f32> = (0..N * N)
                    .filter(|i| seen[*i] && [i % N, i / N].iter().all(|k| (3..N - 3).contains(k)))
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

    /// Points that are high and low by turns throw rows of small shadows when the sun is low. Sand that slides between walls once
    /// left such, 30 cm high (`wind.wgsl`).
    #[test]
    fn sand_has_no_rows_of_single_points() {
        for land in [Which::Crest, Which::Star, Which::Pan, Which::Rocks] {
            for level in load(land).levels.iter() {
                let high = |x: usize, y: usize| level.heights[y * N + x];
                // how far it stands above the four beside it, for every second point the other way round
                let one = |x: usize, y: usize| {
                    let beside = high(x + 1, y) + high(x - 1, y) + high(x, y + 1) + high(x, y - 1);
                    (high(x, y) - 0.25 * beside) * if (x + y).is_multiple_of(2) { 0.5 } else { -0.5 }
                };
                let row = |x: usize, y: usize| (0..16).map(|k| one(x + k % 4, y + k / 4)).sum::<f32>().abs() / 16.;
                let some = || (4..N - 8).step_by(2);
                let most = some().flat_map(|y| some().map(move |x| row(x, y))).fold(0f32, f32::max);
                println!("{land:?}, {} m: rows up to {most:.3} m high", level.cell);
                assert!(most < 0.05, "{land:?}, {} m: rows of single points, {most} m high", level.cell);
            }
        }
    }

    /// Where the hard ground shows in the wide land it does so in the finer squares, about as much of it.
    #[test]
    fn finer_squares_leave_the_same_ground_bare() {
        for land in [Which::Crest, Which::Star, Which::Pan, Which::Rocks] {
            let levels = load(land).levels;
            for fine in levels[1..].iter() {
                let points = (0..SKIN * SKIN).step_by(7);
                let all = points.clone().count() as f32;
                let at = |i: usize| [(i % SKIN) as f32, (i / SKIN) as f32].map(|k| (2. * k + 1.) * fine.cell);
                let share = |l: &super::Level| {
                    points.clone().map(|i| l.bare([0, 1].map(|k| fine.corner[k] + at(i)[k]))).sum::<f32>() / all
                };
                let (wide, own) = (share(&levels[0]), share(fine));
                println!("{land:?}, {} m: {own:.3} of it bare, {wide:.3} as the wide land has it", fine.cell);
                assert!((wide - own).abs() < 0.08, "{land:?}, {} m: {own} and {wide}", fine.cell);
            }
        }
    }

    /// The wind keeps the sand of crests going, so that is pale, and what lies still in hollows is red. Finer squares have the
    /// same color as the wide ones they lie in.
    #[test]
    fn hollows_are_red_and_crests_pale() {
        for land in [Which::Crest, Which::Star, Which::Pan, Which::Rocks] {
            let levels = load(land).levels;
            let wide = &levels[0];
            // against how high it is within 200 m or so
            let reach = (100. / wide.cell) as usize;
            let around = |i: usize| {
                let next = |by: usize, step: usize| match step {
                    1 => i & !(N - 1) | (i + by) & (N - 1),
                    _ => (i + by * N) % (N * N),
                };
                [next(reach, 1), next(N - reach, 1), next(reach, N), next(N - reach, N)]
            };
            let all: Vec<[f32; 2]> = (0..SKIN * SKIN)
                .map(|k| {
                    let i = k / SKIN * 2 * N + k % SKIN * 2;
                    let mean = around(i).iter().map(|j| wide.heights[*j]).sum::<f32>() / 4.;
                    [wide.heights[i] - mean, f32::from(wide.skin.red[k]) / 255.]
                })
                .collect();
            let red_of = |which: &dyn Fn(f32) -> bool| {
                let some: Vec<f32> = all.iter().filter(|v| which(v[0])).map(|v| v[1]).collect();
                some.iter().sum::<f32>() / some.len() as f32
            };
            let deep = all.iter().map(|v| v[0].abs()).sum::<f32>() / all.len() as f32;
            let (crests, hollows) = (red_of(&|h| h > deep), red_of(&|h| h < -deep));
            println!("{land:?}: crests {crests:.2}, hollows {hollows:.2}, all {:.2}", red_of(&|_| true));
            assert!(hollows > crests + 0.15, "{land:?}: crests {crests}, hollows {hollows}");
            for fine in levels[1..].iter().filter(|l| !l.skin.red.is_empty()) {
                let own = fine.skin.red.iter().map(|v| f32::from(*v) / 255.).sum::<f32>();
                let there = wide.red_in(fine.cell, fine.corner).iter().sum::<f32>();
                let off = (own - there) / (SKIN * SKIN) as f32;
                assert!(off.abs() < 0.02, "{land:?}, {} m: off by {off}", fine.cell);
            }
        }
    }
}
