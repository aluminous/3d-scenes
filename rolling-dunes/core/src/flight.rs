//! Land without an end: while somebody flies over it, more is made ahead of them, and what lies behind is forgotten.
//!
//! The way always goes to where x becomes less. The great dunes come from whole lands (`make.rs`), one after the other: as the
//! widest square of a land goes round, columns far behind the viewer are far ahead of them as well, and there they are
//! exchanged, behind the haze. Around the viewer the wind goes over the dunes more finely, tile by tile. Each tile begins from
//! numbers that hang on its place alone, and is grown with a margin all round, so tiles that lie side by side have the same
//! dunes where they meet.
//!
//! All of that is cut into small pieces, so no picture has to wait for it. If the land comes too late, only less of it is
//! fine for a while.

use crate::charts::{Atlas, Chart, Filling, Pictures};
use crate::gpu::Gpu;
use crate::land::{self, Land, Level, Window, N};
use crate::lens::{Stand, V3};
use crate::make::{numbers, stand, stir, Ground, Job, Kind, Making, Recipe, COVER, EDGES, WAVES};
use crate::outcrops::{gone, Stone, SEEN};
use crate::rocks::Outcrop;
use crate::terrain::Pace;
use crate::wind::Works;
use crate::work::{Bits, Work};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

/// A land goes round after so many meters.
const ROUND: f32 = 8192.;
/// Cells of the widest square.
const WIDE: f32 = ROUND / N as f32;
/// A tile brings so many new columns, and has a margin of so many more on both sides.
const NEW: usize = 256;
const MARGIN: usize = 128;
/// Over so many columns one tile goes over into the next.
const JOIN: usize = 32;
/// So often the wind goes over a tile.
const STEPS: usize = 140;
/// So many columns of the widest square are exchanged at once. Toward the old ones behind them they go over bit by bit.
const SOME: i32 = 64;
const SEAM: i32 = 48;
/// And so many it takes until one land has become the next.
const CHANGE: i32 = 96;
/// Farther than this nothing is to be seen (`far_off` in `common.wgsl`), behind the viewer even less. In meters.
pub const HAZE: f32 = 5400.;
const BEHIND: f32 = ROUND - HAZE - (SOME + SEAM) as f32 * WIDE;
/// How far the finer squares are shown behind the viewer, and how far ahead at most: not so far that one could see how a tile
/// is added. Then how wide their soft edges are, as part of their sides.
const SHOWN: [[f32; 2]; 2] = [[300., 1190.], [105., 262.]];
const SOFT: f32 = 0.11;
/// How fast it goes, in meters a second, and how high over the dunes round about.
const FAST: f32 = 13.;
const HIGH: f32 = 26.;
/// After so many meters numbers get too coarse: then all begins anew.
const END: f32 = 30_000.;
/// How much of the work of the processor is done with each picture, in pieces of about 0.2 ms, and how long the graphics
/// card may take at once, in seconds.
const PIECES: usize = 8;
const MOST: f32 = 0.005;
/// So many bytes go to the graphics card with each picture.
const BYTES: usize = 1 << 19;

/// A square of land of `N` points each way, as it is now.
#[derive(Clone)]
pub struct Square {
    pub cell: f32,
    pub corner: [f32; 2],
    /// It goes round.
    pub round: bool,
    /// The surface with the rocks that stand out of it, as the wind meets it, and as if there were only sand.
    pub heights: Vec<f32>,
    pub sands: Vec<f32>,
}

/// Which three points of a row or column of a square lie around a place, and how much each of them counts.
fn around(s: &Square, k: usize, at: f32) -> ([usize; 3], [f32; 3]) {
    let u = (at - s.corner[k]) / s.cell;
    let near = (u + 0.5).floor();
    let t = u - near;
    let i = |by: i32| {
        let i = near as i32 + by;
        (if s.round { i & (N as i32 - 1) } else { i.clamp(0, N as i32 - 1) }) as usize
    };
    let w = [0.5 * (0.5 - t) * (0.5 - t), 0.75 - t * t, 0.5 * (0.5 + t) * (0.5 + t)];
    ([i(-1), i(0), i(1)], w)
}

/// Numbers of a square on a finer grid.
async fn finely(s: &Square, of: &[f32], size: [usize; 2], cell: f32, corner: [f32; 2], work: &mut Work) -> Vec<f32> {
    let columns: Vec<_> = (0..size[0]).map(|i| around(s, 0, corner[0] + i as f32 * cell)).collect();
    let mut out = Vec::with_capacity(size[0] * size[1]);
    for j in 0..size[1] {
        work.step(2 + size[0] as u32 / 64).await;
        let (rows, v) = around(s, 1, corner[1] + j as f32 * cell);
        let [a, b, c] = rows.map(|j| &of[j * N..][..N]);
        let on = |i: usize| a[i] * v[0] + b[i] * v[1] + c[i] * v[2];
        out.extend(columns.iter().map(|(i, w)| on(i[0]) * w[0] + on(i[1]) * w[1] + on(i[2]) * w[2]));
    }
    out
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// One land, before it is laid behind the others.
struct Base {
    recipe: Rc<Recipe>,
    all: Square,
    /// The plate of rock below the sand.
    plate: Vec<f32>,
    /// Low waves for the finer tiles, or the wind has nothing to begin with.
    waves: Arc<Vec<f32>>,
}

impl Base {
    /// `sands`: the surface if that is all that is known.
    async fn new(recipe: Rc<Recipe>, ground: Option<Ground>, sands: Vec<f32>) -> Self {
        let work = &mut Work::default();
        let plate = recipe.plate([N; 2], WIDE, [0.; 2], work).await;
        let (heights, sands) = match ground {
            Some(ground) => (ground.heights(), ground.all_sands(work).await),
            None => {
                let ground = tile([N; 2], WIDE, [0.; 2], sands.clone(), plate.clone(), rocks(&recipe, 0.), work).await;
                (ground.heights(), sands)
            }
        };
        let waves = numbers(WAVES, 2., 1., 18., 0.10, recipe.seed + 33, work).await;
        let all = Square { cell: WIDE, corner: [0.; 2], round: true, heights, sands };
        Self { recipe, all, plate, waves: waves.into() }
    }
}

/// The rocks of a land that lies so many meters along.
fn rocks(recipe: &Recipe, along: f32) -> Vec<(usize, Outcrop)> {
    let moved = |o: &Outcrop| Outcrop { at: [o.at[0] + along, o.at[1]], ..*o };
    recipe.rocks.iter().map(moved).enumerate().collect()
}

/// A ground from its surface, the plate below it, and the rocks that stand on that.
async fn tile(
    size: [usize; 2],
    cell: f32,
    corner: [f32; 2],
    heights: Vec<f32>,
    rock: Vec<f32>,
    rocks: Vec<(usize, Outcrop)>,
    work: &mut Work,
) -> Ground {
    let mut ground = Ground { size, cell, corner, sand: vec![], rock, round: false, stone: vec![] };
    ground.sand = heights.iter().zip(&ground.rock).map(|(h, r)| (h - r).max(COVER)).collect();
    work.stop().await;
    ground.stone = stand(rocks.into_iter(), None, &mut ground, work).await;
    for i in (0..heights.len()).filter(|i| ground.stone[*i]) {
        ground.sand[i] = (heights[i] - ground.rock[i]).max(0.);
    }
    work.stop().await;
    ground
}

/// What a tile is made from.
struct From {
    /// The land around it, and the plate of rock below all of that, on the widest grid.
    wider: Arc<Square>,
    plate: Arc<Vec<f32>>,
    rocks: Vec<(usize, Outcrop)>,
    waves: Option<Arc<Vec<f32>>>,
}

/// A tile before the wind goes over it.
async fn begin(from: From, cell: f32, corner: [f32; 2]) -> Ground {
    let work = &mut Work::default();
    let size = [NEW + 2 * MARGIN, N];
    let heights = finely(&from.wider, &from.wider.heights, size, cell, corner, work).await;
    let below = Square { cell: WIDE, corner: [0.; 2], round: true, heights: vec![], sands: vec![] };
    let rock = finely(&below, &from.plate, size, cell, corner, work).await;
    let mut ground = tile(size, cell, corner, heights, rock, from.rocks, work).await;
    if let Some(waves) = from.waves {
        stir(&mut ground, &waves, 0.9, work).await;
    }
    ground
}

/// A square moved on by a tile that lies ahead of it, and the same as it is drawn. Where the new columns of the tile end, one
/// goes over into the other, half before that and half behind: so the square always needs a little of the margin, too. What
/// of a square lies before that is not used any more.
async fn join(from: Arc<Square>, tile: Ground) -> (Square, Level) {
    let work = &mut Work::default();
    let sands = tile.all_sands(work).await;
    work.stop().await;
    let heights = tile.heights();
    work.stop().await;
    let cell = from.cell;
    // where the first of its new columns goes
    let lead = MARGIN - JOIN / 2;
    let corner = [tile.corner[0] + lead as f32 * cell, from.corner[1]];
    let past = ((corner[0] - from.corner[0]) / cell).round() as i32;
    let mut both = vec![];
    for (new, old) in [(&heights, &from.heights), (&sands, &from.sands)] {
        let mut out = Vec::with_capacity(N * N);
        for (new, old) in new.chunks_exact(tile.size[0]).zip(old.chunks_exact(N)) {
            let new = &new[lead..];
            out.extend_from_slice(&new[..NEW]);
            for k in NEW..N {
                let t = soft(((k - NEW) as f32 + 0.5) / JOIN as f32);
                let old = old[(k as i32 + past).min(N as i32 - 1) as usize];
                out.push(if t < 1. { new[k] * (1. - t) + old * t } else { old });
            }
            work.step(4).await;
        }
        both.push(out);
        work.stop().await;
    }
    let sands = both.pop().expect("two");
    let heights = both.pop().expect("two");
    let level = land::leveled(cell, corner, sands.clone(), work).await;
    (Square { cell, corner, round: false, heights, sands }, level)
}

/// A land and where it lies: it begins at the column `from` and ends before `to`, which is less.
#[derive(Clone)]
struct Stretch {
    base: Rc<Base>,
    /// The how-manieth it is.
    number: i32,
    from: i32,
    to: i32,
}

impl Stretch {
    /// Whether rocks of this land stand so far along: not where it becomes another one.
    fn holds(&self, x: f32) -> bool {
        let (column, half) = ((x / WIDE).floor() as i32, CHANGE / 2);
        column >= self.to.saturating_add(half) && column < self.from.saturating_sub(half)
    }
}

/// Which land lies at a column, and how much of the next or the last one is mixed in, which is in the list too.
fn lies(all: &[Stretch], column: i32) -> (usize, Option<(usize, f32)>) {
    let k = all.iter().position(|s| column >= s.to).unwrap_or(all.len() - 1);
    let half = CHANGE / 2;
    let much = |far: i32| 0.5 - 0.5 * soft((far as f32 + 0.5) / half as f32);
    let next = (column - all[k].to < half && k + 1 < all.len()).then(|| (k + 1, much(column - all[k].to)));
    let last = (all[k].from - 1 - column < half && k > 0).then(|| (k - 1, much(all[k].from - 1 - column)));
    (k, next.or(last))
}

/// The widest square with new columns from `front` on, where it had them from `old` on. Nothing if they are the same.
async fn extend(
    lands: Vec<Stretch>,
    ring: Arc<Square>,
    plate: Arc<Vec<f32>>,
    front: i32,
    old: i32,
) -> Option<(Square, Vec<f32>, Level)> {
    let work = &mut Work::default();
    let n = N as i32;
    let columns: Vec<_> = (front..old + SEAM)
        .map(|c| {
            let behind = 0.5 - 0.5 * ((c - front) as f32 / SEAM as f32).min(1.);
            (c, lies(&lands, c), lies(&lands, c + n), if c < front + SEAM { 2. * behind } else { 0. })
        })
        .collect();
    if columns.iter().all(|(_, a, b, _)| a.1.is_none() && b.1.is_none() && a.0 == b.0) {
        return None;
    }
    let mut of = async |now: &[f32], what: fn(&Base) -> &[f32]| {
        let mut out = now.to_vec();
        for (j, row) in out.chunks_exact_mut(N).enumerate() {
            for (c, here, behind, much) in &columns {
                let i = (c & (n - 1)) as usize;
                let on = |(k, other): (usize, Option<(usize, f32)>)| {
                    let at = |k: usize| what(&lands[k].base)[j * N + i];
                    other.map_or(at(k), |(o, much)| at(k) * (1. - much) + at(o) * much)
                };
                row[i] =
                    if *much > 0. { on(*here) * (1. - soft(*much)) + on(*behind) * soft(*much) } else { on(*here) };
            }
            work.step(4).await;
        }
        out
    };
    let heights = of(&ring.heights, |b| &b.all.heights).await;
    let sands = of(&ring.sands, |b| &b.all.sands).await;
    let plate = of(&plate, |b| &b.plate).await;
    let level = land::leveled(WIDE, [0.; 2], sands.clone(), work).await;
    Some((Square { heights, sands, ..*ring }, plate, level))
}

/// What is to be done next, one after the other.
#[derive(Clone, Copy, Debug)]
enum Todo {
    /// The widest square gets new columns, if it can.
    Extend,
    /// One of the finer squares gets a new tile.
    Tile(usize),
    /// All that is worked out for the land.
    Atlas,
}

enum Stage {
    /// More has to be known about the first land and the squares in it than one sees of them.
    Prepare(Bits<(Base, [Square; 2])>),
    Next,
    Extend(i32, Bits<Option<(Square, Vec<f32>, Level)>>),
    /// The wider squares are shown to the wind: how many rows of them are there, and how often still air was looked for.
    Load(usize, usize),
    Calm(usize, usize),
    Begin(usize, Bits<Ground>),
    Wind(usize),
    Join(usize, Bits<(Square, Level)>),
    Atlas(Bits<Atlas>),
    Fill(Box<Atlas>, Filling),
}

/// The next land around the viewer, ready to be shown.
pub struct Next {
    pub land: Land,
    pub atlas: Atlas,
    pub pictures: Pictures,
    /// As soon as the viewer is here.
    from: f32,
}

/// What a flight begins with: a land as it was written down or made.
pub struct Start {
    pub recipe: Rc<Recipe>,
    /// All of it, if it was made just now.
    pub ground: Option<Ground>,
    /// The surface of its squares, as if there were only sand.
    pub levels: Vec<Level>,
}

pub struct Flight {
    /// Where it began.
    first: [f32; 2],
    /// How far it has come, in meters, and how fast it goes.
    gone: f32,
    fast: f32,
    /// How high it is.
    height: Option<f32>,
    lands: Vec<Stretch>,
    /// The next one, while it is made and once it is. Its number hangs on this: how often a flight has begun here.
    round: u32,
    making: Option<Making>,
    basing: Option<Bits<Base>>,
    based: Option<Rc<Base>>,
    waves: Option<Arc<Vec<f32>>>,
    works: Rc<Works>,
    recipe: Rc<Recipe>,
    /// The squares, and as they are drawn.
    squares: Vec<Arc<Square>>,
    levels: Vec<Arc<Level>>,
    plate: Arc<Vec<f32>>,
    /// Where the tiles of the finer ones end: the next one ends where the last one begins.
    ends: [f32; 2],
    /// The first column of the widest square, counted from where the land begins.
    front: i32,
    /// What is known about those that have not changed.
    charts: Vec<Arc<Chart>>,
    /// The two wider squares as the wind knows them, and which they were; then the tile.
    wide: Vec<Job>,
    seen: [Option<Arc<Square>>; 2],
    job: Option<Job>,
    todo: VecDeque<Todo>,
    stage: Stage,
    pace: Pace,
    next: Option<Next>,
    spare: Option<Pictures>,
    /// Which rocks have been asked for last: from where on.
    asked: f32,
}

/// How far the way lies to the side after so many meters.
fn aside(gone: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    40. * (gone * turn / 2700.).sin() + 14. * ((gone * turn / 1130.).sin())
}

impl Flight {
    /// `round`: how often one has begun here before.
    pub fn new(
        gpu: &Gpu,
        first: [f32; 2],
        start: Start,
        levels: Vec<Arc<Level>>,
        charts: Vec<Arc<Chart>>,
        round: u32,
    ) -> Self {
        let Start { recipe, ground, levels: raw } = start;
        let works = Rc::new(Works::new(gpu));
        let prepare = {
            let recipe = recipe.clone();
            async move {
                let mut raw = raw.into_iter();
                let mut next = || raw.next().expect("three squares");
                let base = Base::new(recipe.clone(), ground, next().heights).await;
                let (a, b) = (next(), next());
                let whole = async |l: Level| {
                    let work = &mut Work::default();
                    let below = Square { cell: WIDE, corner: [0.; 2], round: true, heights: vec![], sands: vec![] };
                    let plate = finely(&below, &base.plate, [N; 2], l.cell, l.corner, work).await;
                    let ground =
                        tile([N; 2], l.cell, l.corner, l.heights.clone(), plate, rocks(&recipe, 0.), work).await;
                    let heights = ground.heights();
                    Square { cell: l.cell, corner: l.corner, round: false, heights, sands: l.heights }
                };
                let squares = [whole(a).await, whole(b).await];
                (base, squares)
            }
        };
        // what the wind works on: that takes a while, and nobody sees anything yet
        let job = |size: [usize; 2], k: usize, round: bool, steps: usize, edges: [f32; 2]| {
            let Level { cell, corner, .. } = *levels[k];
            let some = || vec![0.; size[0] * size[1]];
            let ground = Ground { size, cell, corner, sand: some(), rock: some(), round, stone: vec![] };
            let mut job = Job::new(gpu, &works, (ground, steps), edges);
            (job.ground.sand, job.ground.rock) = (vec![], vec![]);
            job
        };
        let wide = vec![job([N; 2], 0, true, 0, EDGES), job([N; 2], 1, false, 0, EDGES)];
        let job = job([NEW + 2 * MARGIN, N], 1, false, STEPS, [(MARGIN / 2) as f32, MARGIN as f32]);
        // the outermost points of a square that was not made of tiles are not as they would be in one
        let ends = [1, 2].map(|k: usize| levels[k].corner[0] + MARGIN as f32 * levels[k].cell);
        Self {
            ends,
            height: None,
            first,
            gone: 0.,
            fast: FAST,
            lands: vec![],
            round,
            making: None,
            basing: None,
            based: None,
            waves: None,
            works,
            recipe,
            squares: vec![],
            levels,
            plate: Arc::new(vec![]),
            front: ((first[0] - HAZE) / WIDE).floor() as i32 - SOME,
            charts,
            wide,
            seen: [None, None],
            job: Some(job),
            todo: VecDeque::new(),
            stage: Stage::Prepare(Bits::new(prepare)),
            pace: Pace::default(),
            next: None,
            spare: None,
            asked: f32::MAX,
        }
    }

    /// Where the viewer is.
    pub fn at(&self) -> [f32; 2] {
        [self.first[0] - self.gone, self.first[1] + aside(self.gone)]
    }

    /// How far it has come, in meters.
    pub fn gone(&self) -> f32 {
        self.gone
    }

    /// Whether the next land is ready.
    pub fn ready(&self) -> bool {
        self.next.is_some()
    }

    /// Whether it has come so far that it should begin anew.
    pub fn over(&self) -> bool {
        self.gone > END
    }

    /// How high the ground is somewhere, with its rocks, on the widest square, which stays the same as long as somebody
    /// can be there.
    fn high(&self, land: &Land, at: [f32; 2]) -> f32 {
        let Some(s) = self.squares.first() else { return land.levels[0].smooth(at[0], at[1]) };
        let ((columns, u), (rows, v)) = (around(s, 0, at[0]), around(s, 1, at[1]));
        (0..9).map(|k| u[k % 3] * v[k / 3] * s.heights[rows[k / 3] * N + columns[k % 3]]).sum()
    }

    /// Lets time pass. Where the viewer is then, seen from where the flight began, and how high.
    pub fn step(&mut self, land: &Land, dt: f32) -> (Stand, f32) {
        // where the fine land ends it waits for more: a slow device flies slowly
        let left = |k: usize, much: f32| (self.at()[0] - land.levels[k].corner[0]) / much;
        let fast = FAST * (left(1, 500.).min(left(2, 150.)) - 0.4).clamp(0., 1.);
        self.fast += (fast - self.fast) * (1. - (-dt * 0.8).exp());
        self.gone += self.fast * dt;
        let at = self.at();
        // over the higher ones of the dunes round about, those ahead most of all
        let (mut sum, mut all, mut most) = (0., 0., f32::MIN);
        for k in -9..=14 {
            let by = k as f32 * 18.;
            let much = (1. - ((by - 45.) / 220.).powi(2)).max(0.).powi(2);
            let h = self.high(land, [at[0] - by, self.first[1] + aside(self.gone + by)]);
            let w = much * (h / 7.).exp();
            sum += w * h;
            all += w;
            most = most.max(h - (by.abs() - 30.).max(0.) * 0.5);
        }
        let wanted = (sum / all + HIGH).max(most + 9.);
        let height = self.height.map_or(wanted, |h| h + (wanted - h) * (1. - (-dt * 0.9).exp()));
        self.height = Some(height);
        let ground = land.height(at[0], at[1]);
        let way = (aside(self.gone + 5.) - aside(self.gone - 5.)) / 10.;
        // it leans its head a little, as somebody who looks about
        let look = 7. * (self.gone / 310.).sin() + 4. * (self.gone / 137.).sin();
        let stand = Stand {
            at: [at[0] - self.first[0], at[1] - self.first[1]],
            up: (height - ground).max(2.),
            to: 180. - way.atan().to_degrees() + look,
            pitch: 0.,
        };
        (stand, height)
    }

    /// Which part of each square to show from here.
    pub fn windows(&self, levels: &[Arc<Level>], at: f32) -> Vec<Window> {
        (levels.iter().enumerate())
            .map(|(k, l)| {
                let whole = l.window();
                let Some([behind, ahead]) = k.checked_sub(1).and_then(|k| SHOWN.get(k)) else { return whole };
                let soft = SOFT * l.side();
                let side = l.corner[0] + l.side();
                Window {
                    from: [(at - ahead).max(l.corner[0] + 2. * l.cell), whole.from[1]],
                    to: [(at + behind).min(side - 2. * l.cell), whole.to[1]],
                    soft,
                }
            })
            .collect()
    }

    /// Whether the next land should be shown now.
    pub fn comes(&self) -> bool {
        self.next.as_ref().is_some_and(|n| self.at()[0] <= n.from)
    }

    /// The next land around the viewer, once they are where it should be shown.
    pub fn take(&mut self) -> Option<Next> {
        let here = self.at()[0];
        self.next.take_if(|n| here <= n.from)
    }

    /// The pictures of the last one are not needed any more.
    pub fn give_back(&mut self, pictures: Pictures) {
        self.spare = Some(pictures);
    }

    /// The rocks round about, if others than before should be there.
    pub fn stones(&mut self) -> Option<Vec<Stone>> {
        let here = self.at()[0];
        if self.lands.is_empty() || (self.asked - here).abs() < 400. {
            return None;
        }
        self.asked = here;
        let mut all = vec![];
        for s in &self.lands {
            let [from, to] = [s.from, s.to].map(|c| (c as f32 * WIDE).clamp(here - HAZE - 500., here + BEHIND));
            let first = (s.from.min(N as i32) as f32 / N as f32).ceil() as i32 - 1;
            for (number, o) in s.base.recipe.rocks.iter().enumerate() {
                for round in (to / ROUND).floor() as i32..=(from / ROUND).floor() as i32 {
                    let x = o.at[0] + round as f32 * ROUND;
                    let reach = HAZE.min(o.top * SEEN) + 500.;
                    for aside in -1..=1 {
                        let at = [x, o.at[1] + aside as f32 * ROUND];
                        let near = (x - here).hypot(at[1] - self.first[1]) < reach;
                        let id = [s.number, number as i32, round, aside];
                        if near && s.holds(x) && !gone([round - first, aside]) {
                            let seed = (round - first + aside * 2).rem_euclid(4) as u32;
                            all.push(Stone { id, number, seed, outcrop: *o, at });
                        }
                    }
                }
            }
        }
        Some(all)
    }

    /// Those near a tile.
    fn rocks_near(&self, corner: [f32; 2], size: [f32; 2]) -> Vec<(usize, Outcrop)> {
        let mut all = vec![];
        for s in &self.lands {
            let first = (s.from.min(N as i32) as f32 / N as f32).ceil() as i32 - 1;
            for round in (corner[0] / ROUND).floor() as i32 - 1..=(corner[0] / ROUND).floor() as i32 + 1 {
                if gone([round - first, 0]) {
                    continue;
                }
                for (number, o) in rocks(&s.base.recipe, round as f32 * ROUND) {
                    let far = o.half[0].max(o.half[1]) * 2.2;
                    let near = |k: usize| o.at[k] > corner[k] - far && o.at[k] < corner[k] + size[k] + far;
                    if s.holds(o.at[0]) && near(0) && near(1) {
                        all.push((number, o));
                    }
                }
            }
        }
        all
    }

    /// Goes on with what lies ahead. `lamp`: which casts the shadows now.
    pub fn go_on(&mut self, gpu: &Gpu, dt: f32, lamp: V3) {
        let steps = self.pace.next(gpu, dt, MOST);
        let mut idle = false;
        let stage = std::mem::replace(&mut self.stage, Stage::Next);
        self.stage = match stage {
            Stage::Prepare(mut bits) => match bits.go_on(PIECES) {
                Some((base, squares)) => {
                    let base = Rc::new(base);
                    self.plate = Arc::new(base.plate.clone());
                    self.waves = Some(base.waves.clone());
                    self.squares = [base.all.clone()].into_iter().chain(squares).map(Arc::new).collect();
                    self.lands = vec![Stretch { base, number: 0, from: i32::MAX, to: i32::MIN }];
                    Stage::Next
                }
                None => Stage::Prepare(bits),
            },
            Stage::Next => self.begin_next(lamp),
            Stage::Extend(front, mut bits) => match bits.go_on(PIECES) {
                Some(new) => {
                    self.front = front;
                    if let Some((square, plate, level)) = new {
                        (self.squares[0], self.levels[0]) = (square.into(), level.into());
                        self.plate = plate.into();
                        self.charts.clear();
                    }
                    Stage::Next
                }
                None => Stage::Extend(front, bits),
            },
            Stage::Load(k, rows) => self.load(gpu, k, rows),
            Stage::Calm(k, done) => match steps {
                // it is found from the wider to the finer
                Some(_) if done < 2 * 40 => {
                    let wind = self.recipe.window_winds(0, 1.);
                    let which = done / 40;
                    if which < self.wide.len() && which <= k {
                        let (before, here) = self.wide.split_at_mut(which);
                        if let (Some(b), true) = (before.last(), done % 40 == 0) {
                            here[0].bench.listen(
                                gpu,
                                &self.works,
                                &b.bench,
                                b.ground.from_corner(here[0].ground.corner),
                            );
                        }
                        here[0].bench.calm(gpu, &self.works, &wind, 5);
                        self.pace.begun(gpu);
                    }
                    Stage::Calm(k, done + 5)
                }
                Some(_) => self.begin_tile(k),
                None => Stage::Calm(k, done),
            },
            Stage::Begin(k, mut bits) => match bits.go_on(PIECES) {
                Some(ground) => {
                    self.job = self.job.take().map(|job| job.again(gpu, ground));
                    Stage::Wind(k)
                }
                None => Stage::Begin(k, bits),
            },
            Stage::Wind(k) => match (steps, &mut self.job) {
                (Some(steps), Some(job)) => {
                    let done = job.go_on_within(gpu, &self.works, &self.recipe, &mut self.wide[..k + 1], steps, 0);
                    self.pace.begun(gpu);
                    if done {
                        // the next tile brings its own
                        let nothing = Ground { sand: vec![], rock: vec![], stone: vec![], ..job.ground };
                        let ground = std::mem::replace(&mut job.ground, nothing);
                        Stage::Join(k, Bits::new(join(self.squares[k + 1].clone(), ground)))
                    } else {
                        Stage::Wind(k)
                    }
                }
                _ => Stage::Wind(k),
            },
            Stage::Join(k, mut bits) => match bits.go_on(PIECES) {
                Some((square, level)) => {
                    (self.squares[k + 1], self.levels[k + 1]) = (square.into(), level.into());
                    self.ends[k] -= NEW as f32 * self.levels[k + 1].cell;
                    self.charts.truncate(k + 1);
                    Stage::Next
                }
                None => Stage::Join(k, bits),
            },
            Stage::Atlas(mut bits) => match bits.go_on(PIECES) {
                Some(atlas) => {
                    self.charts = atlas.charts.clone();
                    Stage::Fill(atlas.into(), Filling::default())
                }
                None => Stage::Atlas(bits),
            },
            Stage::Fill(atlas, filling) if self.next.is_some() => {
                idle = true;
                Stage::Fill(atlas, filling)
            }
            Stage::Fill(atlas, mut filling) => {
                let pictures = self.spare.take().unwrap_or_else(|| Pictures::new(gpu));
                let land = self.land();
                if filling.go_on(gpu, &pictures, &land, &atlas, BYTES) {
                    self.next = Some(Next { land, atlas: *atlas, pictures, from: self.shown_from() });
                    Stage::Next
                } else {
                    self.spare = Some(pictures);
                    Stage::Fill(atlas, filling)
                }
            }
        };
        if idle || matches!(self.stage, Stage::Next | Stage::Extend(..) | Stage::Atlas(..) | Stage::Join(..)) {
            // the graphics card has time for the land after this one
            self.make_more(gpu, steps);
        }
    }

    /// From where on the squares as they are now can be shown.
    fn shown_from(&self) -> f32 {
        let end = |k: usize| self.levels[k + 1].corner[0] + self.levels[k + 1].side() - 2. * self.levels[k + 1].cell;
        (0..2).map(|k| end(k) - SHOWN[k][0]).fold((self.front + N as i32) as f32 * WIDE - BEHIND, f32::min)
    }

    /// The land around the viewer as it will be.
    fn land(&self) -> Land {
        let to = self.recipe.today().to_radians();
        let mut land = Land::new(self.levels.clone(), [].into(), [to.cos(), to.sin()]);
        land.windows = self.windows(&self.levels, self.shown_from());
        land
    }

    /// What to do now.
    fn begin_next(&mut self, lamp: V3) -> Stage {
        if self.squares.is_empty() {
            return Stage::Next;
        }
        if self.todo.is_empty() {
            // The finest square goes on by one tile. By the time it is shown the others may have to go on, too
            let shown = |k: usize| {
                let l = &self.levels[k + 1];
                self.ends[k] - (NEW + JOIN / 2 + 2) as f32 * l.cell + l.side() - SHOWN[k][0]
            };
            let then = shown(1);
            if (self.front - SOME + N as i32) as f32 * WIDE - BEHIND >= then {
                self.todo.push_back(Todo::Extend);
            }
            if shown(0) >= then {
                self.todo.push_back(Todo::Tile(0));
            }
            self.todo.extend([Todo::Tile(1), Todo::Atlas]);
        }
        match self.todo.pop_front() {
            Some(Todo::Extend) => {
                let front = self.front - SOME;
                let work = extend(self.lands.clone(), self.squares[0].clone(), self.plate.clone(), front, self.front);
                Stage::Extend(front, Bits::new(work))
            }
            Some(Todo::Tile(k)) => Stage::Load(k, 0),
            _ => {
                // all of the finer squares: by and by the viewer gets there
                let atlas = Atlas::new(self.land().whole(), self.charts.clone(), self.first, Some(lamp));
                Stage::Atlas(Bits::new(atlas))
            }
        }
    }

    /// Shows the wider squares to the wind, some rows of them at a time.
    fn load(&mut self, gpu: &Gpu, k: usize, rows: usize) -> Stage {
        const ROWS: usize = 128;
        let Some(which) = (0..=k).find(|w| !self.seen[*w].as_ref().is_some_and(|s| Arc::ptr_eq(s, &self.squares[*w])))
        else {
            // nothing has changed, and it knows about the still air as well
            return if rows == 0 { self.begin_tile(k) } else { Stage::Calm(k, 0) };
        };
        let s = self.squares[which].clone();
        let to = &mut self.wide[which];
        to.ground.corner = s.corner;
        let first = rows % N;
        to.bench.set_rows(gpu, first as u32, &s.heights[first * N..(first + ROWS) * N]);
        if first + ROWS == N {
            self.seen[which] = Some(s);
        }
        Stage::Load(k, rows + ROWS)
    }

    fn begin_tile(&self, k: usize) -> Stage {
        let level = &self.levels[k + 1];
        let cell = level.cell;
        let corner = [self.ends[k] - (NEW + MARGIN) as f32 * cell, level.corner[1]];
        let size = [(NEW + 2 * MARGIN) as f32 * cell, N as f32 * cell];
        let from = From {
            wider: self.squares[k].clone(),
            plate: self.plate.clone(),
            rocks: self.rocks_near(corner, size),
            // always the same ones, or two tiles would not fit where one land ends and the next begins
            waves: self.waves.clone().filter(|_| cell > 1.),
        };
        Stage::Begin(k, Bits::new(begin(from, cell, corner)))
    }

    /// Goes on with the land that comes after those that are there.
    fn make_more(&mut self, gpu: &Gpu, steps: Option<usize>) {
        let Some(last) = self.lands.last_mut() else { return };
        if let Some(base) = self.based.take() {
            // where nobody has seen anything yet, and what is worked out now does not reach
            let to = self.front - SOME - CHANGE;
            if last.from.saturating_sub(to) < N as i32 {
                self.based = Some(base);
                return;
            }
            last.to = to;
            let number = last.number + 1;
            self.lands.push(Stretch { base, number, from: to, to: i32::MIN });
            let behind = self.front + (N as i32) + SEAM + CHANGE;
            self.lands.retain(|s| s.to < behind);
        } else if let Some(bits) = &mut self.basing {
            if let Some(base) = bits.go_on(PIECES) {
                (self.based, self.basing) = (Some(base.into()), None);
            }
        } else if let Some(making) = &mut self.making {
            let Some(steps) = steps else { return };
            let ground = making.go_on(gpu, steps, PIECES);
            self.pace.begun(gpu);
            if let Some(ground) = ground {
                self.basing = Some(Bits::new(Base::new(making.recipe.clone(), Some(ground), vec![])));
                self.making = None;
            }
        } else {
            let seed =
                last.base.recipe.seed.wrapping_mul(7919).wrapping_add(104_729 + self.round) % 1_000_003 + 3_000_000;
            self.making = Some(Making::new(self.works.clone(), Rc::new(Recipe::new(Kind::Erg, seed))));
        }
    }
}
