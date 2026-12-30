//! Draws the rocks (`rocks.rs`, `walls.rs`), and what they do to the light. From near by they are whole, and their triangles are
//! cut up finely enough that their edges can be ragged; the farther away, the fewer and larger these are. All triangles lie in
//! a few large buffers (`pool.rs`), so that a handful of steps draws a whole tableland.

use crate::cast::{self, Firsts, Shot, POINTS, SHOTS};
use crate::drifts::{self, Drifts};
use crate::gpu::*;
use crate::land::Land;
use crate::lens::{dot, V3};
use crate::pool::{Pool, Room};
use crate::rocks::{self, again, Ball, Body, Breaking, Outcrop, Part, Raster, NONE};
use crate::work::Work;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::*;

/// Farther away than this, in meters, nobody sees them for the haze, and nobody sees the tableland.
const REACH: f32 = 5000.;
const FAR: f32 = 9000.;
/// One is too small to be seen from so many times its height above the sand.
const SEEN: f32 = 350.;
/// How near a rock has to be for blocks no smaller than this, in meters.
const FORMS: [(f32, f32); 4] = [(300., 0.), (800., 1.7), (1700., 3.4), (REACH, 6.)];
/// The same for a piece of the tableland, and how large the squares are that its surface is made of, if it is 100 m high. Both
/// are smaller for a lower one.
const WALLS: [(f32, f32); 6] = [(160., 1.6), (375., 2.6), (870., 4.6), (1900., 8.), (4300., 14.4), (FAR, 29.)];
/// From this kind on the same body stands wherever the land has gone round (`again`).
const SHARED: usize = 3;
/// Sand has piled up beside those of these kinds, and the camera keeps off them.
const NEAR: usize = 2;

/// So many of them have a picture of the sand beside them.
const PILES: usize = 3;
/// Triangles can be cut into so many along each side, at most 16.
const CUTS: [usize; 7] = [1, 2, 3, 4, 6, 8, 12];
/// Then a side takes about so many pixels.
const PIXELS: f32 = 18.;
/// What is in the picture is found out anew when the eye has moved by such a share of the way to the nearest rock, or turned by
/// such an angle.
const MOVED: f32 = 0.02;
const TURNED: f32 = 0.025;
/// How much of a rock is broken in one frame, in pieces of about 0.2 ms, and how much if it is also found out anew what is in the
/// picture; and how many triangles go to the graphics card.
const PIECES: [usize; 2] = [10, 4];
const TRIANGLES: usize = 1 << 13;
/// How many triangles are looked at in one frame for a picture that the lamp will take, if there is no hurry.
const CAUGHT: usize = 1 << 15;

fn kinds(o: &Outcrop) -> &'static [(f32, f32)] {
    if o.mesa.is_some() {
        &WALLS
    } else {
        &FORMS
    }
}
fn against(o: &Outcrop) -> f32 {
    o.mesa.map_or(1., |m| (m.tall / 100.).sqrt())
}
/// No block, or no square of a surface, is smaller than this in a rock of this kind.
pub(crate) fn finest(o: &Outcrop, kind: usize) -> f32 {
    kinds(o)[kind].1 * against(o)
}
/// Up to which distance a kind is right, in meters.
pub(crate) fn until(o: &Outcrop, kind: usize) -> f32 {
    kinds(o)[kind].0 * against(o)
}
/// Up to which distance a stone of this size is there: the kinds that follow do without it, as from there it is hardly more
/// than a dot.
pub(crate) fn lasts(o: &Outcrop, size: f32) -> f32 {
    let least = |kind: usize| if o.mesa.is_some() { until(o, kind - 1) / 300. } else { 0.8 * finest(o, kind) };
    until(o, (1..kinds(o).len()).take_while(|k| size > least(*k)).last().unwrap_or(0))
}

/// A rock as it can be drawn. For each triangle there are its corners and a ball round it.
struct Form {
    room: Room,
    /// Those of a rock that is far away are never cut, and nobody has to know these.
    points: Vec<[V3; 3]>,
    balls: Vec<Ball>,
    parts: Vec<Part>,
    middle: V3,
    half: V3,
    /// Only of a rock that is near: for the camera (`Body::lift`), and the sand beside it.
    beside: Option<(Raster, Drifts)>,
}

/// Where a land begins anew the same rock again would be noticed, and so would another one on every such spot: some are not
/// there. `by`: how often it has gone round. The tableland goes on instead, more or less worn (`Mesa::again`).
fn gone(by: [i32; 2]) -> bool {
    let chance = (by[0] * 31 + by[1] * 17).rem_euclid(997) as u32;
    by != [0, 0] && (chance.wrapping_mul(2_654_435_761) >> 16) % 100 < 35
}

/// One of the rocks of a land. As that goes round, it may stand there more than once.
struct Rock {
    number: usize,
    /// How often the land has gone round there. That makes another rock of it, with another `seed`.
    by: [i32; 2],
    seed: u32,
    /// As the land has it.
    outcrop: Outcrop,
    /// Against the middle of everything.
    here: [f32; 2],
    /// All kinds of it that there are, the finest first; which one would be right from where the eye is; and which one shows.
    forms: Vec<(usize, Rc<Form>)>,
    right: usize,
    shows: Option<usize>,
}

/// Some triangles from one buffer that are cut up in the same way. `list`: which of those in the picture, or in the shadow.
struct Draw {
    page: usize,
    cuts: usize,
    list: Range<u32>,
}

/// Which triangles are to be drawn, and how each of their sides is cut (`cut`): for each buffer, and for each way to cut.
#[derive(Default)]
struct Lists(Vec<[Vec<u32>; CUTS.len()]>);

/// One of the pictures that the lamp takes.
struct Taken {
    /// As it is, as it should be next, and whether any rock has changed since. And where the eye was.
    shot: Option<Shot>,
    next: Option<Shot>,
    changed: bool,
    eye: V3,
    list: Buffer,
    draws: Vec<Draw>,
    /// How the card sees through it.
    buffer: Buffer,
    group: BindGroup,
    view: TextureView,
}

/// A picture that the lamp will take as soon as it is known what is in it.
struct Catching {
    k: usize,
    shot: Shot,
    eye: V3,
    /// Whether the last one is out of date because a rock has changed.
    changed: bool,
    /// What may throw a shadow there: the kind, the rock, and where that stands (`Rock::moved`). And how many parts of the last
    /// of them have been looked at.
    left: Vec<(usize, Rc<Form>, (V3, u32))>,
    done: usize,
    lists: Lists,
    firsts: Firsts,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Beside {
    /// See `Shot::rows`.
    boxes: [[[f32; 4]; 4]; SHOTS],
    /// For each picture of sand its corner, 1 / its side, and which part of it is in use.
    wide: [[f32; 4]; PILES],
    /// How many there are of sand, and of the lamp, and how long the longest shadow is, in meters.
    many: [f32; 4],
    /// For each picture of the lamp 1 if there is anything in it.
    full: [f32; SHOTS],
}

/// For each point of a cut triangle: which part of the way it is to the second and to the third corner, and 1 if the triangle is
/// whole. Then for each triangle one number (`cut`).
pub const LAYOUT: [VertexBufferLayout; 2] = [
    VertexBufferLayout {
        array_stride: 12,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0 => Float32x3],
    },
    VertexBufferLayout {
        array_stride: 4,
        step_mode: VertexStepMode::Instance,
        attributes: &vertex_attr_array![1 => Uint32],
    },
];

fn less(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|k| a[k] - b[k])
}

/// Into how many pieces each side of a triangle goes: `wants` tells for the way from one corner to another. All that hangs on
/// that side alone, so its neighbor cuts it at the same points, and no gap opens. Returns what `CUTS` the triangle needs, and
/// what the graphics card has to know: its number, and the three sides.
///
/// Between two corners that are `hidden` (one bit for each) nobody sees anything.
fn cut(number: u32, corners: &[V3; 3], hidden: u8, wants: impl Fn(V3, V3) -> f32) -> (usize, u32) {
    let sides = [(0, 1), (1, 2), (2, 0)].map(|(p, q)| {
        if hidden >> p & hidden >> q & 1 == 1 {
            return 0;
        }
        let wants = wants(corners[p], corners[q]);
        CUTS.iter().position(|n| *n as f32 >= wants).unwrap_or(CUTS.len() - 1)
    });
    let most = sides[0].max(sides[1]).max(sides[2]);
    if most == 0 {
        return (0, number << 12);
    }
    (most, number << 12 | (0..).zip(sides).map(|(k, s)| (CUTS[s] as u32 - 1) << (4 * k)).sum::<u32>())
}

impl Lists {
    fn clear(&mut self, pages: usize) {
        self.0.resize_with(pages, Default::default);
        self.0.iter_mut().flatten().for_each(Vec::clear);
    }

    /// Puts all of them one after the other. What is cut into the most pieces is nearest, and hides others.
    fn join(&self, all: &mut Vec<u32>, draws: &mut Vec<Draw>) {
        all.clear();
        draws.clear();
        for cuts in (0..CUTS.len()).rev() {
            for (page, lists) in self.0.iter().enumerate().filter(|(_, l)| !l[cuts].is_empty()) {
                let first = all.len() as u32;
                all.extend_from_slice(&lists[cuts]);
                draws.push(Draw { page, cuts, list: first..all.len() as u32 });
            }
        }
    }
}

/// Writes a list into a buffer, or into a new one if that is too small.
fn write(gpu: &Gpu, to: &mut Buffer, list: &[u32]) {
    let size = std::mem::size_of_val(list);
    if size as u64 > to.size() {
        *to = gpu.buffer("rocks to draw", BufferUsages::VERTEX, size.next_power_of_two());
    }
    if size > 0 {
        gpu.queue.write_buffer(to, 0, bytemuck::cast_slice(list));
    }
}

/// Breaks them all, on as many processors as there are.
#[cfg(not(target_arch = "wasm32"))]
fn finish(jobs: Vec<Breaking>) -> Vec<Body> {
    use std::sync::Mutex;
    let many = std::thread::available_parallelism().map_or(1, |n| n.get()).min(jobs.len());
    let mut made: Vec<Option<Body>> = jobs.iter().map(|_| None).collect();
    let open = Mutex::new(jobs.into_iter().zip(&mut made));
    let next = || open.lock().ok()?.next();
    std::thread::scope(|s| {
        for _ in 0..many {
            s.spawn(|| {
                while let Some((job, to)) = next() {
                    *to = Some(job.finish());
                }
            });
        }
    });
    made.into_iter().flatten().collect()
}

/// A page has only one.
#[cfg(target_arch = "wasm32")]
fn finish(jobs: Vec<Breaking>) -> Vec<Body> {
    jobs.into_iter().map(Breaking::finish).collect()
}

impl Rock {
    fn far(&self, eye: V3) -> f32 {
        let (o, d) = (&self.outcrop, [0, 1].map(|k| eye[k] - self.here[k]));
        if o.mesa.is_none() {
            return (d[0].hypot(d[1]) - o.half[0].hypot(o.half[1])).max(0.);
        }
        let (s, c) = o.along.to_radians().sin_cos();
        let beyond = |d: f32, half: f32| (d.abs() - half).max(0.);
        beyond(d[0] * c + d[1] * s, o.half[0]).hypot(beyond(d[1] * c - d[0] * s, o.half[1]))
    }

    fn until(&self, kind: usize) -> f32 {
        until(&self.outcrop, kind)
    }

    /// Finds out which kind would be right for an eye so far away. That does not go back and forth with every step.
    fn judge(&mut self, far: f32) {
        while self.right > 0 && far < self.until(self.right - 1) {
            self.right -= 1;
        }
        while self.right + 1 < kinds(&self.outcrop).len() && far > 1.15 * self.until(self.right) {
            self.right += 1;
        }
    }

    /// Which kind it needs and does not have. Who has been closer sees no harm in having it finer, unless that is long ago.
    fn needs(&self, far: f32) -> Option<usize> {
        let finer = self.forms.iter().rev().find(|f| f.0 <= self.right);
        let enough = finer.is_some_and(|f| f.0 == self.right || far < 1.5 * self.until(self.right - 1));
        (!enough).then_some(self.right)
    }

    /// The one to be seen: just as fine as it should be, or finer, or else the best there is. `right`: which one should be.
    fn form(&self, right: usize) -> Option<&(usize, Rc<Form>)> {
        self.forms.iter().rev().find(|f| f.0 <= right).or(self.forms.first())
    }

    /// Where a body stands that was made for the first of all those that are the same: how far away from that, and the same as
    /// the shader wants to know it, in lands.
    fn moved(&self, kind: usize, side: f32) -> (V3, u32) {
        if kind < SHARED {
            return ([0.; 3], 0);
        }
        let by = [self.by[0] - self.seed as i32, self.by[1]];
        debug_assert!(by.iter().all(|b| (-8..8).contains(b)));
        ([by[0] as f32 * side, by[1] as f32 * side, 0.], by[0] as u32 & 15 | (by[1] as u32 & 15) << 4)
    }
}

/// All rocks round a place, and room for their triangles.
#[derive(Default)]
struct Crowd {
    list: Arc<[Outcrop]>,
    middle: [f32; 2],
    side: f32,
    /// How high the highest stands above the sand.
    high: f32,
    rocks: Vec<Rock>,
    /// Far away the same ones come again and again, for each number and seed.
    shared: HashMap<(usize, u32, usize), Rc<Form>>,
    pool: Pool,
}

/// How high the highest point of a rock stands above the sand round about. `NONE`, or less than 0: nobody sees it.
fn rises(o: &Outcrop, land: &Land) -> f32 {
    let Some(m) = &o.mesa else { return o.top };
    let reach = m.reach();
    let points = (0..81).map(|i| [i % 9 - 4, i / 9 - 4].map(|k| k as f32 * 0.25 * reach));
    let inside = points.filter(|p| m.bulk(o.at, *p, 4.) > NONE);
    let up = |p: [f32; 2]| m.highest(p) - land.height(o.at[0] + p[0], o.at[1] + p[1]);
    inside.map(up).fold(NONE, f32::max)
}

impl Crowd {
    /// Finds out which there are.
    fn new(land: &Land, middle: [f32; 2]) -> Self {
        let list = land.outcrops.clone();
        let side = land.levels[0].side();
        let (mut rocks, mut high) = (vec![], 0f32);
        for (number, o) in list.iter().enumerate() {
            let up = rises(o, land);
            if up < 0.5 {
                continue;
            }
            high = high.max(up);
            let reach = (up * SEEN).min(if o.mesa.is_some() { FAR } else { REACH });
            let round = (reach / side).ceil() as i32;
            for k in 0..(2 * round + 1).pow(2) {
                let by = [k % (2 * round + 1) - round, k / (2 * round + 1) - round];
                let here = [0, 1].map(|i| o.at[i] + by[i] as f32 * side - middle[i]);
                if here[0].hypot(here[1]) < reach && (o.mesa.is_some() || !gone(by)) {
                    let right = kinds(o).len() - 1;
                    let (seed, outcrop, forms) = (again(by), *o, vec![]);
                    let mut rock = Rock { number, by, seed, outcrop, here, forms, right, shows: None };
                    rock.judge(rock.far([0.; 3]));
                    rocks.push(rock);
                }
            }
        }
        Self { list, middle, side, high, rocks, shared: HashMap::new(), pool: Pool::default() }
    }

    /// What it takes to see them from the middle: for which rock, and into which kind it has to be broken. The tableland is
    /// always there as if from far away, too, for its shadow (`Outcrops::catch`).
    fn jobs(&self) -> Vec<(usize, usize)> {
        let mut known = std::collections::HashSet::new();
        let mut jobs = vec![];
        for (i, r) in self.rocks.iter().enumerate() {
            let last = kinds(&r.outcrop).len() - 1;
            for kind in [Some(r.right), Some(last).filter(|k| r.outcrop.mesa.is_some() && *k != r.right)] {
                let Some(kind) = kind else { continue };
                if kind < SHARED || known.insert((r.number, r.seed, kind)) {
                    jobs.push((i, kind));
                }
            }
        }
        jobs
    }

    fn begin(&self, (rock, kind): (usize, usize), land: &Land) -> Breaking {
        let r = &self.rocks[rock];
        // see `Rock::moved`
        let by = if kind < SHARED { r.by } else { [r.seed as i32, 0] };
        let at = [0, 1].map(|k| r.outcrop.at[k] + by[k] as f32 * self.side);
        rocks::breaking(r.outcrop, r.number, r.seed, at, kind, self.middle, land)
    }

    /// From now on this rock, and all that are the same, have this kind of body.
    fn give(&mut self, (rock, kind): (usize, usize), body: Body, room: Room) {
        let half = [0, 1, 2].map(|k| ((body.to[k] - body.from[k]) / 2.).max(0.));
        let form = Rc::new(Form {
            room,
            points: body.triangles.iter().filter(|_| kind < NEAR).map(|t| t.points.map(|p| p.at)).collect(),
            balls: body.balls,
            parts: body.parts,
            middle: [0, 1, 2].map(|k| body.from[k] + half[k]),
            half,
            beside: (kind < NEAR).then_some((body.lift, body.drifts)),
        });
        let (number, seed) = (self.rocks[rock].number, self.rocks[rock].seed);
        let mut add = |r: &mut Rock| {
            let k = r.forms.partition_point(|f| f.0 < kind);
            r.forms.insert(k, (kind, form.clone()));
        };
        if kind < SHARED {
            add(&mut self.rocks[rock]);
        } else {
            self.rocks.iter_mut().filter(|r| (r.number, r.seed) == (number, seed)).for_each(&mut add);
            self.shared.insert((number, seed, kind), form);
        }
    }

    /// Which rock has to be broken next for an eye there, and into which kind.
    fn next(&mut self, eye: V3) -> Option<(usize, usize)> {
        let mut best: Option<(f32, usize, usize)> = None;
        for (i, r) in self.rocks.iter_mut().enumerate() {
            let far = r.far(eye);
            r.judge(far);
            if let Some(kind) = r.needs(far) {
                if best.is_none_or(|b| far < b.0) {
                    best = Some((far, i, kind));
                }
            }
        }
        best.map(|(_, i, kind)| (i, kind))
    }

    /// Forgets those that are far finer than anybody would see from here. Whether there were any.
    fn forget(&mut self, eye: V3) -> bool {
        let mut any = false;
        for r in &mut self.rocks {
            while r.forms.len() > 1 && r.forms[0].0 < SHARED {
                let (first, next) = (r.forms[0].0, r.forms[1].0);
                if next > r.right || r.far(eye) < 1.6 * r.until(first) {
                    break;
                }
                self.pool.leave(r.forms.remove(0).1.room);
                any = true;
            }
        }
        any
    }
}

/// The rocks round a place, broken as they are seen from its middle.
pub struct Broken {
    crowd: Crowd,
    /// Those that the graphics card does not have yet, and how many triangles they have.
    bodies: Vec<((usize, usize), Body)>,
    left: u32,
}

impl Broken {
    fn all(crowd: Crowd, bodies: Vec<((usize, usize), Body)>) -> Self {
        let left = bodies.iter().map(|b| b.1.triangles.len() as u32).sum();
        Self { crowd, bodies, left }
    }

    /// Breaks one after the other.
    pub async fn new(land: &Land, middle: [f32; 2], work: &mut Work) -> Self {
        let crowd = Crowd::new(land, middle);
        let mut bodies = vec![];
        for job in crowd.jobs() {
            let mut breaking = crowd.begin(job, land);
            let body = loop {
                if let Some(body) = breaking.go_on(1) {
                    break body;
                }
                work.stop().await;
            };
            bodies.push((job, body));
        }
        Self::all(crowd, bodies)
    }

    /// How high those near the middle reach, as `Land::rocks` will have them.
    pub fn tops(&self) -> Vec<Raster> {
        let near = self.bodies.iter().filter(|b| b.0 .1 < NEAR);
        near.map(|(_, body)| body.lift.moved(self.crowd.middle)).collect()
    }

    /// Hands some more of them to the graphics card. Returns whether all are there.
    pub fn go_on(&mut self, gpu: &Gpu, own: &BindGroupLayout) -> bool {
        let mut some = 0;
        while some < TRIANGLES {
            let Some((job, body)) = self.bodies.pop() else { return true };
            let count = body.triangles.len();
            self.left -= count as u32;
            let room = self.crowd.pool.room(gpu, own, count as u32, self.left);
            self.crowd.pool.write(gpu, room, 0, &body.triangles);
            self.crowd.give(job, body, room);
            some += count + 64;
        }
        false
    }
}

/// How high the rocks near a point of the land reach, as `Land::rocks` will have them once somebody is there. For tests.
pub fn tops(land: &Land, middle: [f32; 2]) -> Vec<Raster> {
    let crowd = Crowd::new(land, middle);
    let jobs = crowd.jobs().into_iter().filter(|j| j.1 < NEAR);
    finish(jobs.map(|j| crowd.begin(j, land)).collect()).iter().map(|b| b.lift.moved(middle)).collect()
}

/// A rock on its way: first it is broken, and then the graphics card gets it bit by bit.
enum Coming {
    Breaking(Breaking),
    Going(Box<Body>, Room, usize),
}

pub struct Outcrops {
    crowd: Crowd,
    coming: Option<((usize, usize), Coming)>,
    /// What is in the picture, and for which picture that is.
    picture: Buffer,
    draws: Vec<Draw>,
    seen: Option<(V3, f32, [V3; 4], f32)>,
    /// For work that is done again and again.
    near: Vec<(f32, usize)>,
    lists: Lists,
    all: Vec<u32>,
    /// All ways to cut a triangle: the points, their order, and which of both belong to each.
    points: Buffer,
    order: Buffer,
    cuts: Vec<(Range<u32>, i32)>,
    /// Of what all rocks do to the light, and of their triangles.
    pub layout: BindGroupLayout,
    pub own: BindGroupLayout,
    group: BindGroup,
    pipeline: RenderPipeline,
    taken: [Taken; SHOTS],
    firsts: [Firsts; SHOTS],
    catching: Option<Catching>,
    /// The rocks with a picture of the sand beside them, and which kind each was then.
    piles: Vec<(usize, usize)>,
    /// One layer for each of these pictures, and `firsts` in the last.
    sand: Texture,
    beside: Buffer,
    known: Beside,
}

impl Outcrops {
    /// `module`: of `rock.wgsl`. `noise`: the picture of it, and how that is read.
    pub fn new(gpu: &Gpu, module: &ShaderModule, noise: (&TextureView, &Sampler)) -> Self {
        let layout = gpu.layout(
            "beside rocks",
            ShaderStages::VERTEX_FRAGMENT,
            &[Kind::Uniform, Kind::Depths, Kind::Nearest, Kind::Layers],
        );
        // with the numbers that `common.wgsl` gives them
        let lamp = [(0, Kind::Uniform), (11, Kind::Texture), (16, Kind::Sampler)];
        let lamp = gpu.layout_of("lamp", ShaderStages::VERTEX, lamp.into_iter());
        let own = gpu.layout("rock", ShaderStages::VERTEX, &[Kind::Input]);
        let (mut points, mut order, mut cuts) = (vec![], vec![], vec![]);
        for n in CUTS {
            let (base, first) = (points.len() as i32, order.len() as u32);
            let row = |j: usize| (j * (n + 1) - j * j.saturating_sub(1) / 2) as u16;
            for j in 0..=n {
                for i in 0..=n - j {
                    points.push([i as f32 / n as f32, j as f32 / n as f32, if n == 1 { 1. } else { 0. }]);
                }
            }
            for j in 0..n {
                for i in 0..n - j {
                    let (a, b) = (row(j) + i as u16, row(j + 1) + i as u16);
                    order.extend([a, a + 1, b]);
                    if i + 1 < n - j {
                        order.extend([a + 1, b + 1, b]);
                    }
                }
            }
            cuts.push((first..order.len() as u32, base));
        }
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let size = [POINTS, POINTS, SHOTS as u32];
        let dark = gpu.texture("shade of rocks", size, TextureFormat::Depth16Unorm, usage, 1, 1);
        let usage = TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING;
        let n = drifts::SIDE as u32;
        let sand = gpu.texture("sand beside rocks", [n, n, PILES as u32 + 1], TextureFormat::Rgba16Float, usage, 1, 1);
        let beside = gpu.buffer("beside rocks", BufferUsages::UNIFORM, std::mem::size_of::<Beside>());
        let nearest = gpu.device.create_sampler(&SamplerDescriptor::default());
        let group = gpu.bind(
            "beside rocks",
            &layout,
            &[
                beside.as_entire_binding(),
                seen(&layers(&dark)),
                BindingResource::Sampler(&nearest),
                seen(&layers(&sand)),
            ],
        );
        let taken = std::array::from_fn(|k| {
            let buffer = gpu.buffer("lamp", BufferUsages::UNIFORM, 96);
            let bound = [
                (0, buffer.as_entire_binding()),
                (11, BindingResource::TextureView(noise.0)),
                (16, BindingResource::Sampler(noise.1)),
            ];
            let group = gpu.bind_of("lamp", &lamp, bound.into_iter());
            Taken {
                shot: None,
                next: None,
                changed: false,
                eye: [0.; 3],
                list: gpu.buffer("rocks to draw", BufferUsages::VERTEX, 1 << 14),
                draws: vec![],
                group,
                buffer,
                view: dark.create_view(&TextureViewDescriptor {
                    dimension: Some(TextureViewDimension::D2),
                    base_array_layer: k as u32,
                    array_layer_count: Some(1),
                    ..Default::default()
                }),
            }
        });
        let pipeline = gpu.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("shade of rocks"),
            layout: Some(&gpu.pipeline_layout("shade of rocks", &[&lamp, &own])),
            vertex: VertexState {
                module,
                entry_point: Some("vs_dark"),
                compilation_options: Default::default(),
                buffers: &LAYOUT.map(Some),
            },
            primitive: Default::default(),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth16Unorm,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: Default::default(),
                bias: DepthBiasState { constant: 2, slope_scale: 1.5, clamp: 0. },
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });
        Self {
            crowd: Crowd::default(),
            coming: None,
            picture: gpu.buffer("rocks to draw", BufferUsages::VERTEX, 1 << 16),
            draws: vec![],
            seen: None,
            near: vec![],
            lists: Lists::default(),
            all: vec![],
            points: gpu.filled("cuts", BufferUsages::VERTEX, &points),
            order: gpu.filled("cuts", BufferUsages::INDEX, &order),
            cuts,
            layout,
            own,
            group,
            pipeline,
            taken,
            firsts: std::array::from_fn(|_| Firsts::new()),
            catching: None,
            piles: vec![],
            sand,
            beside,
            known: Beside::default(),
        }
    }

    pub fn group(&self) -> &BindGroup {
        &self.group
    }

    /// Goes to a place with its middle there. Gives the land its rocks.
    pub fn enter(&mut self, gpu: &Gpu, middle: [f32; 2], land: &mut Land) {
        if Arc::ptr_eq(&land.outcrops, &self.crowd.list) && middle == self.crowd.middle {
            land.rocks = self.tops();
            return;
        }
        let crowd = Crowd::new(land, middle);
        let jobs = crowd.jobs();
        let bodies = finish(jobs.iter().map(|j| crowd.begin(*j, land)).collect());
        self.take(gpu, Broken::all(crowd, jobs.into_iter().zip(bodies).collect()), land);
    }

    /// The same with rocks that are broken already.
    pub fn take(&mut self, gpu: &Gpu, mut broken: Broken, land: &mut Land) {
        while !broken.go_on(gpu, &self.own) {}
        self.crowd = broken.crowd;
        self.piles.clear();
        self.coming = None;
        self.catching = None;
        self.seen = None;
        self.taken.iter_mut().for_each(|t| t.shot = None);
        land.rocks = self.tops();
    }

    /// Goes on with one that has come near, by so many pieces. Whether it is done.
    fn go_on(&mut self, gpu: &Gpu, land: &Land, eye: V3, pieces: usize) -> bool {
        let (job, coming) = match self.coming.take() {
            Some(b) => b,
            None => {
                let Some(job) = self.crowd.next(eye) else { return false };
                (job, Coming::Breaking(self.crowd.begin(job, land)))
            }
        };
        let coming = match coming {
            Coming::Breaking(mut breaking) => match breaking.go_on(pieces) {
                None => Coming::Breaking(breaking),
                Some(body) => {
                    let room = self.crowd.pool.room(gpu, &self.own, body.triangles.len() as u32, 0);
                    Coming::Going(body.into(), room, 0)
                }
            },
            Coming::Going(body, room, from) => {
                let to = (from + TRIANGLES).min(body.triangles.len());
                self.crowd.pool.write(gpu, room, from, &body.triangles[from..to]);
                if to == body.triangles.len() {
                    self.crowd.give(job, *body, room);
                    if self.crowd.forget(eye) {
                        // others will have their room
                        self.stop();
                    }
                    return true;
                }
                Coming::Going(body, room, to)
            }
        };
        self.coming = Some((job, coming));
        false
    }

    /// Finds out which triangles are in the picture, and how finely each has to be cut there. That is done here one by one,
    /// as it spares the graphics card seven of eight: those that look away, those beside the picture, and all the cuts that
    /// a triangle far away got because of a near one. Returns how far away the nearest is.
    fn look(&mut self, gpu: &Gpu, eye: V3, planes: &[V3; 4], pixel: f32) -> f32 {
        let mut nearest = FAR;
        let Self { crowd, near, lists, .. } = self;
        lists.clear(crowd.pool.pages());
        let mut parts: Vec<(f32, &Part)> = vec![];
        for (_, i) in near.iter() {
            let r = &crowd.rocks[*i];
            let Some((kind, form)) = r.form(r.right) else { continue };
            let (moved, bits) = r.moved(*kind, crowd.side);
            // it stays where it was made, and the eye goes there
            let eye = less(eye, moved);
            // whether a box, or more than that, reaches into the picture, or will as soon as the eye has moved a little
            let seen = |middle: V3, half: V3, more: f32| {
                let to = less(middle, eye);
                let more = more + (MOVED + TURNED) * dot(to, to).sqrt();
                planes.iter().all(|n| (0..3).map(|k| n[k] * to[k] + n[k].abs() * half[k]).sum::<f32>() > -more)
            };
            if form.parts.is_empty() || !seen(form.middle, form.half, 1.) {
                continue;
            }
            parts.clear();
            for p in &form.parts {
                let out = [0, 1, 2].map(|k| ((p.middle[k] - eye[k]).abs() - p.half[k]).max(0.));
                let far = dot(out, out).sqrt().max(0.3);
                if far > p.gone + MOVED * nearest.max(10.) {
                    continue;
                }
                // stones smaller than two pixels only flicker
                if p.largest * 1.1 > 1.2 * far * pixel && seen(p.middle, p.half, 0.1 * p.largest) {
                    parts.push((far, p));
                }
            }
            // what stands in front hides the rest, if it comes first
            parts.sort_by(|a, b| a.0.total_cmp(&b.0));
            nearest = parts.first().map_or(nearest, |p| p.0.min(nearest));
            let lists = &mut lists.0[form.room.page];
            for (_, p) in &parts {
                for number in p.first..p.first + p.count {
                    let ball = &form.balls[number as usize];
                    let to = less(ball.middle, eye);
                    let far = dot(to, to).sqrt();
                    // those that look away, said with some room to spare, as chips turn a face a little
                    if dot(to, ball.face) > 0.35 * far + ball.radius * 0.65 {
                        continue;
                    }
                    if planes.iter().any(|n| dot(to, *n) < -ball.radius - ball.chips - (MOVED + TURNED) * far) {
                        continue;
                    }
                    let own = form.room.first + number;
                    if *kind >= NEAR || 2. * ball.radius <= (far - ball.radius) * pixel * PIXELS {
                        lists[0].push(own << 12 | bits);
                        continue;
                    }
                    let (cuts, what) = cut(own, &form.points[number as usize], ball.hidden, |p, q| {
                        // the point of that side which is nearest
                        let (p, way) = (less(p, eye), less(q, p));
                        let long = dot(way, way);
                        let k = (-dot(p, way) / long.max(1e-9)).clamp(0., 1.);
                        let at = [0, 1, 2].map(|i| p[i] + way[i] * k);
                        (long / dot(at, at).max(0.09)).sqrt() / (pixel * PIXELS)
                    });
                    lists[cuts].push(what);
                }
            }
        }
        self.lists.join(&mut self.all, &mut self.draws);
        write(gpu, &mut self.picture, &self.all);
        nearest
    }

    /// Begins to find out what the lamp sees in picture number `k`, instead of in another one.
    fn begin(&mut self, k: usize, shot: Shot, eye: V3) {
        self.stop();
        let Self { crowd, near, .. } = self;
        let point = shot.point();
        let form = |(_, i): &(f32, usize)| {
            let r = &crowd.rocks[*i];
            // no finer than this picture can show, but there is no use in having others than those that are seen
            let mut right = r.right;
            while right + 1 < kinds(&r.outcrop).len() && finest(&r.outcrop, right + 1) < 3. * point {
                right += 1;
            }
            let (kind, form) = r.form(right)?;
            let moved = r.moved(*kind, crowd.side);
            let shot = Shot { middle: less(shot.middle, moved.0), ..shot };
            (!form.parts.is_empty() && shot.catches(form.middle, form.half)).then(|| (*kind, form.clone(), moved))
        };
        let (mut lists, mut firsts) = (Lists::default(), Firsts::new());
        lists.clear(crowd.pool.pages());
        firsts.clear();
        let changed = std::mem::take(&mut self.taken[k].changed);
        let left = near.iter().filter_map(form).collect();
        self.catching = Some(Catching { k, shot, eye, changed, left, done: 0, lists, firsts });
    }

    /// Forgets about that picture for now.
    fn stop(&mut self) {
        if let Some(c) = self.catching.take() {
            self.taken[c.k].changed |= c.changed;
        }
    }

    /// Goes on to find out what is in that picture, for so many triangles. After the last of them the lamp can take it.
    fn catch(&mut self, gpu: &Gpu, mut triangles: usize) {
        let Some(c) = &mut self.catching else { return };
        let point = c.shot.point();
        while let Some((kind, form, (moved, bits))) = c.left.last() {
            let shot = Shot { middle: less(c.shot.middle, *moved), ..c.shot };
            let lists = &mut c.lists.0[form.room.page];
            while let Some(p) = form.parts.get(c.done) {
                if triangles == 0 {
                    return;
                }
                c.done += 1;
                let far = (0..3).map(|k| (p.middle[k] - c.eye[k]).abs() - p.half[k]).fold(0., f32::max);
                if p.largest <= 0.8 * point || !shot.catches(p.middle, p.half) || far > p.gone {
                    triangles -= 1;
                    continue;
                }
                triangles = triangles.saturating_sub(p.count as usize);
                c.firsts.add(&shot, p.middle, p.half.map(|h| h + 0.1 * p.largest));
                for number in p.first..p.first + p.count {
                    // what looks away from the lamp has something before it that does not
                    let ball = &form.balls[number as usize];
                    if dot(ball.face, shot.to) > 0.12 {
                        continue;
                    }
                    let own = form.room.first + number;
                    if *kind > 0 || point > 0.3 {
                        lists[0].push(own << 12 | bits);
                        continue;
                    }
                    // chips have to be where the eye sees them, or some would lie in the shade of what is not there
                    let (cuts, what) = cut(own, &form.points[number as usize], ball.hidden, |p, q| {
                        let way = less(p, q);
                        (dot(way, way).sqrt() / (15. * point).max(0.3)).min(4.)
                    });
                    lists[cuts].push(what);
                }
            }
            c.left.pop();
            c.done = 0;
        }
        let Some(c) = self.catching.take() else { return };
        let taken = &mut self.taken[c.k];
        (taken.next, taken.eye) = (Some(c.shot), c.eye);
        c.lists.join(&mut self.all, &mut taken.draws);
        write(gpu, &mut taken.list, &self.all);
        self.firsts[c.k] = c.firsts;
    }

    /// Finds out which triangles to draw, and breaks the rocks that come near. No frame does much of all that at once. `high`: how
    /// high the eye is above what lies below it; `pixel`: how much of the view one takes, in radians.
    #[allow(clippy::too_many_arguments)]
    pub fn choose(&mut self, gpu: &Gpu, land: &mut Land, eye: V3, high: f32, planes: &[V3; 4], pixel: f32, lamp: V3) {
        // as long as the eye hardly moves or turns all stays the same
        let still = self.seen.is_some_and(|(from, by, before, size)| {
            let off = |a: V3, b: V3| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
            off(from, eye) < MOVED * by
                && planes.iter().zip(before).all(|(a, b)| off(*a, b) < TURNED)
                && (pixel / size - 1.).abs() < 0.02
        });
        if !still {
            self.near.clear();
            for (i, r) in self.crowd.rocks.iter_mut().enumerate() {
                let far = r.far(eye);
                r.judge(far);
                self.near.push((far, i));
                let shows = r.form(r.right).map(|f| f.0);
                if shows != std::mem::replace(&mut r.shows, shows) {
                    // its shadow is another one now
                    let on = |t: &&mut Taken| {
                        t.shot.is_some_and(|s| far < 1.5 * s.wide && finest(&r.outcrop, 1) > s.point())
                    };
                    self.taken.iter_mut().filter(on).for_each(|t| t.changed = true);
                }
            }
            self.near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let by = self.look(gpu, eye, planes, pixel);
            self.seen = Some((eye, by, *planes, pixel));
        }
        self.pile(gpu);
        self.aim(gpu, lamp, eye, high);
        if self.go_on(gpu, land, eye, PIECES[usize::from(!still)]) {
            land.rocks = self.tops();
            self.seen = None;
        }
    }

    /// The nearest rocks get a picture of the sand beside them.
    fn pile(&mut self, gpu: &Gpu) {
        let Self { crowd, near, piles, sand, known, .. } = self;
        let some = near.iter().filter_map(|(_, i)| {
            let (kind, form) = crowd.rocks[*i].form(0)?;
            Some((*i, *kind, &form.beside.as_ref()?.1))
        });
        let mut many = 0;
        for (k, (rock, kind, d)) in some.take(PILES).enumerate() {
            many = k + 1;
            if piles.get(k) == Some(&(rock, kind)) {
                continue;
            }
            piles.truncate(k);
            piles.push((rock, kind));
            gpu.patch(sand, k as u32, d.n as u32, bytemuck::cast_slice(&d.map));
            let side = drifts::SIDE as f32;
            known.wide[k] = [d.more.from[0], d.more.from[1], 1. / (d.cell * side), (d.n as f32 - 0.5) / side];
            known.many[0] = -1.;
        }
        piles.truncate(many);
    }

    /// Finds out which pictures the lamp has to take: now those where a shadow would be missing or clearly wrong, and else one of
    /// them after the other, as long as the lamp or the eye moves.
    fn aim(&mut self, gpu: &Gpu, lamp: V3, eye: V3, high: f32) {
        let foot = [eye[0], eye[1], eye[2] - high];
        let mut soon: Option<(f32, usize, Shot)> = None;
        let mut now = vec![];
        for (k, t) in self.taken.iter().enumerate() {
            let new = Shot::new(k, lamp, foot, high);
            let stale = t.shot.map_or(9., |s| s.stale(&new).max(if t.changed { 0.5 } else { 0. }));
            if stale >= 1. {
                now.push((k, new));
            } else if stale > 0. && soon.is_none_or(|s| stale > s.0) {
                soon = Some((stale, k, new));
            }
        }
        if now.is_empty() {
            if let (None, Some((_, k, shot))) = (&self.catching, soon) {
                self.begin(k, shot, eye);
            }
            self.catch(gpu, CAUGHT);
        }
        for (k, shot) in now {
            self.begin(k, shot, eye);
            self.catch(gpu, usize::MAX);
        }
    }

    /// For the camera: how high above the sand the rocks close by reach.
    fn tops(&self) -> Vec<Raster> {
        let near = self.crowd.rocks.iter().filter_map(|r| r.forms.first()?.1.beside.as_ref());
        near.map(|(lift, _)| lift.moved(self.crowd.middle)).collect()
    }

    /// How many triangles are in the picture, in how many steps they are drawn, how many the lamp sees in each of its pictures,
    /// and how many there are.
    pub fn count(&self) -> ([usize; 2], [usize; SHOTS], [usize; 2]) {
        let sum = |all: &[Draw]| all.iter().map(|d| d.list.len() * CUTS[d.cuts].pow(2)).sum();
        (
            [sum(&self.draws), self.draws.len()],
            std::array::from_fn(|k| sum(&self.taken[k].draws)),
            self.crowd.pool.size(),
        )
    }

    /// Closer to the eye than this none of them is in the picture.
    pub fn clear(&self) -> f32 {
        self.seen.map_or(0., |(_, nearest, ..)| (1. - MOVED) * nearest)
    }

    /// Whether rocks may do anything to the sand in this box: throw a shadow there, or have some piled up beside them.
    pub fn reach(&self, middle: V3, half: V3) -> bool {
        let beside =
            |w: &[f32; 4]| (0..2).all(|k| middle[k] + half[k] > w[k] && middle[k] - half[k] < w[k] + w[3] / w[2]);
        let shade = |(t, firsts): (&Taken, &Firsts)| t.next.or(t.shot).is_some_and(|s| firsts.shade(&s, middle, half));
        self.known.wide[..self.piles.len()].iter().any(beside) || self.taken.iter().zip(&self.firsts).any(shade)
    }

    /// The lamp takes its pictures (`aim`).
    pub fn shade(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        let mut new = self.known.many[0] != self.piles.len() as f32;
        if self.taken.iter().any(|t| t.next.is_some()) {
            let firsts = Firsts::pack(&self.firsts);
            gpu.patch(&self.sand, PILES as u32, cast::TILES as u32, bytemuck::cast_slice(&firsts));
        }
        for k in 0..SHOTS {
            let Some(shot) = self.taken[k].next.take() else { continue };
            new = true;
            let rows = shot.rows();
            self.known.boxes[k] = rows;
            self.known.full[k] = if self.taken[k].draws.is_empty() { 0. } else { 1. };
            self.known.many[1..3].copy_from_slice(&[SHOTS as f32, self.crowd.high / (-shot.to[2]).max(0.01)]);
            let t = &self.taken[k];
            // nobody sees chips there that are smaller than a point
            let more = [self.crowd.side, shot.point().max(0.05), 0., 0.];
            let [a, b, c, d] = rows;
            let eye = [t.eye[0], t.eye[1], t.eye[2], 0.];
            gpu.queue.write_buffer(&t.buffer, 0, bytemuck::cast_slice(&[a, b, c, d, more, eye]));
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("shade of rocks"),
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &t.view,
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &t.group, &[]);
            self.run(&mut pass, &t.draws, &t.list);
            drop(pass);
            let t = &mut self.taken[k];
            t.shot = Some(shot);
        }
        if new {
            self.known.many[0] = self.piles.len() as f32;
            gpu.queue.write_buffer(&self.beside, 0, bytemuck::bytes_of(&self.known));
        }
    }

    fn run(&self, pass: &mut RenderPass, draws: &[Draw], list: &Buffer) {
        pass.set_vertex_buffer(0, self.points.slice(..));
        pass.set_vertex_buffer(1, list.slice(..));
        pass.set_index_buffer(self.order.slice(..), IndexFormat::Uint16);
        for d in draws {
            pass.set_bind_group(1, self.crowd.pool.group(d.page), &[]);
            let (order, base) = &self.cuts[d.cuts];
            pass.draw_indexed(order.clone(), *base, d.list.clone());
        }
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        self.run(pass, &self.draws, &self.picture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::places::{Which, PLACES};
    use crate::scene::load;

    /// How long it takes to break all that is seen from a place, one after the other, and what takes how much of that.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_long() {
        for p in &PLACES {
            let land = load(p.land);
            let crowd = Crowd::new(&land, p.at);
            let mut sums = std::collections::BTreeMap::<(bool, usize), (usize, f32, usize)>::new();
            for job in crowd.jobs() {
                let t = std::time::Instant::now();
                let body = crowd.begin(job, &land).finish();
                let sum = sums.entry((crowd.rocks[job.0].outcrop.mesa.is_some(), job.1)).or_default();
                sum.0 += 1;
                sum.1 += t.elapsed().as_secs_f32();
                sum.2 += body.triangles.len();
            }
            println!("{}: {:.2} s", p.name, sums.values().map(|s| s.1).sum::<f32>());
            for ((wall, kind), (n, took, all)) in sums {
                let what = if wall { "walls" } else { "rocks" };
                println!("  {what} {kind}: {n:4} in {took:.2} s, {all:7} triangles");
            }
        }
    }

    /// How much there is of it, and how long it takes to break it.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_much() {
        for which in [Which::Pan, Which::Star] {
            let land = load(which);
            let list = land.outcrops.clone();
            for (what, mesa, all) in [("rocks", false, &FORMS[..]), ("walls", true, &WALLS[..])] {
                for kind in (0..all.len()).rev() {
                    let t = std::time::Instant::now();
                    let (mut most, mut all, mut parts, mut longest, mut n) = (0, 0, 0, 0f32, 0);
                    for (i, o) in list.iter().enumerate().filter(|(_, o)| o.mesa.is_some() == mesa).step_by(4) {
                        let mut breaking = rocks::breaking(*o, i, 0, o.at, kind, o.at, &land);
                        let b = loop {
                            let t = std::time::Instant::now();
                            let b = breaking.go_on(PIECES[0]);
                            longest = longest.max(t.elapsed().as_secs_f32() * 1000.);
                            if let Some(b) = b {
                                break b;
                            }
                        };
                        n += 1;
                        most = most.max(b.triangles.len());
                        all += b.triangles.len();
                        parts += b.parts.len();
                    }
                    let each = t.elapsed().as_secs_f32() * 1000. / n as f32;
                    println!(
                        "{which:?} {n} {what}, {kind}: {:6} triangles, at most {most:6}; {:5} blocks; {each:.0} ms, {longest:.1} at once",
                        all / n,
                        parts / n
                    );
                }
            }
        }
    }
}
