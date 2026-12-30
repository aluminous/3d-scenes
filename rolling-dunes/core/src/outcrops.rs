//! Draws the rocks (`rocks.rs`, `walls.rs`), and what they do to the light. From near by they are whole, and their triangles are
//! cut up finely enough that their edges can be ragged; the farther away, the fewer and larger these are. All triangles lie in
//! a few large buffers (`pool.rs`), so that a handful of steps draws a whole tableland.

use crate::ahead::{Gaze, Wants, Way};
use crate::cast::{self, Firsts, Shot, POINTS, SHOTS};
use crate::drifts::{self, Drifts};
use crate::gpu::*;
use crate::land::Land;
use crate::lens::{dot, V3};
use crate::pool::{Pool, Room};
use crate::rocks::{self, again, Ball, Balls, Body, Breaking, Outcrop, Part, Raster, Triangle, NONE};
use crate::work::Work;
use std::collections::{HashMap, HashSet};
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
const MOVED: f32 = 0.04;
const TURNED: f32 = 0.025;
/// What is near is all that is no farther away than so many times the nearest, or at least so many meters.
const TIMES: f32 = 4.;
const AROUND: f32 = 40.;
/// How much of a rock is broken in one frame, in pieces of about 0.2 ms, and how much for each second if it is also found out
/// anew what is in the picture, but at least so much; and how many triangles go to the graphics card.
const PIECES: usize = 10;
const MOVING: (f32, usize) = (240., 4);
const TRIANGLES: usize = 1 << 13;
/// So many rocks go over from one kind into another at once, and so many seconds that takes. The next ones wait for them.
const CHANGES: usize = 4;
/// So many numbers `Draw::code` can be.
const CODES: usize = 1 + 2 * CHANGES;
const CHANGE: f32 = 0.8;
/// Nobody sees that of a rock that is no more than so many pixels high.
const SMALL: f32 = 12.;
/// How many triangles are looked at in one frame for a picture that the lamp will take, if there is no hurry.
const CAUGHT: usize = 1 << 15;

fn kinds(wall: bool) -> &'static [(f32, f32)] {
    if wall {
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
    kinds(o.mesa.is_some())[kind].1 * against(o)
}
/// Up to which distance a kind is right, in meters.
pub(crate) fn until(o: &Outcrop, kind: usize) -> f32 {
    kinds(o.mesa.is_some())[kind].0 * against(o)
}
/// Up to which distance a stone of this size is there: the kinds that follow do without it, as from there it is hardly more
/// than a dot.
pub(crate) fn lasts(o: &Outcrop, size: f32) -> f32 {
    let least = |kind: usize| if o.mesa.is_some() { until(o, kind - 1) / 300. } else { 0.8 * finest(o, kind) };
    until(o, (1..kinds(o.mesa.is_some()).len()).take_while(|k| size > least(*k)).last().unwrap_or(0))
}

/// Where the corners of triangles are, to a few millimeters: that is enough to know how finely to cut them, and takes half the
/// memory. Where two of them have a corner in common it is the same for both.
struct Corners {
    middle: V3,
    step: f32,
    all: Vec<[[i16; 3]; 3]>,
}

impl Corners {
    /// Of a body of this kind. One that is far away is never cut, and nobody has to know them.
    fn new(kind: usize, body: &Body) -> Self {
        let (middle, half) = middle(body.from, body.to);
        let step = half[0].max(half[1]).max(half[2]).max(1.) / 32000.;
        Self { middle, step, all: Vec::with_capacity(if kind < NEAR { body.triangles.len() } else { 0 }) }
    }

    fn add(&mut self, kind: usize, some: &[Triangle]) {
        let Self { middle, step, all } = self;
        let near = |p: V3| [0, 1, 2].map(|k| ((p[k] - middle[k]) / *step).round() as i16);
        all.extend(some.iter().filter(|_| kind < NEAR).map(|t| t.points.map(|p| near(p.at))));
    }

    fn of(&self, number: u32) -> [V3; 3] {
        self.all[number as usize].map(|p| [0, 1, 2].map(|k| self.middle[k] + f32::from(p[k]) * self.step))
    }
}

/// The middle of a box between two points, and half of its sides.
fn middle(from: V3, to: V3) -> (V3, V3) {
    ([0, 1, 2].map(|k| (from[k] + to[k]) / 2.), [0, 1, 2].map(|k| (to[k] - from[k]) / 2.))
}

/// A rock as it can be drawn. For each triangle there are its corners and a ball round it.
struct Form {
    room: Room,
    points: Corners,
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

/// One of the rocks of a land. As that goes round, it may stand there more than once. There are thousands of them, and each is
/// looked at for almost every picture: so what that takes stands here, and not only in `forms`.
struct Rock {
    number: usize,
    /// How often the land has gone round there. That makes another rock of it, with another `seed`.
    by: [i32; 2],
    seed: u32,
    /// Whether it is a piece of the tableland, and `against` of it.
    wall: bool,
    against: f32,
    /// Where it stands against the middle of everything, which way it runs (sine and cosine), and half its length and width.
    here: [f32; 2],
    along: [f32; 2],
    half: [f32; 2],
    /// Between which points all of its `forms` lie.
    from: V3,
    to: V3,
    /// How far away it was when somebody asked last (`judge`).
    away: f32,
    /// All kinds of it that there are, the finest first; which one would be right from where the eye is; which of those that
    /// there are should show (`form`); and which one does, or is about to (`Change`).
    forms: Vec<(usize, Rc<Form>)>,
    right: usize,
    best: Option<usize>,
    shows: Option<usize>,
}

/// A rock that goes over from one kind into another. How much of that is done: for so many pixels the new one shows already, and
/// for the others the old one.
#[derive(Clone, Copy)]
struct Change {
    rock: usize,
    from: usize,
    done: f32,
}

/// Some triangles from one buffer that are cut up in the same way. `list`: which of those in the picture, or in the shadow.
/// `code`: 0, or for a rock that changes 1 more than twice the number of its `Change` for the new kind, and 2 more for the old.
struct Draw {
    page: usize,
    cuts: usize,
    code: usize,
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
    /// Which share of the pixels shows the new kind of a rock that changes.
    come: [f32; CHANGES],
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

/// Into how many pieces each side of a triangle goes: `wants` tells the square of that for the way from one corner to another.
/// All that hangs on that side alone, so its neighbor cuts it at the same points, and no gap opens. Returns what `CUTS` the
/// triangle needs, and what the graphics card has to know: its number, and the three sides.
///
/// Between two corners that are `hidden` (one bit for each) nobody sees anything.
fn cut(number: u32, corners: &[V3; 3], hidden: u8, wants: impl Fn(V3, V3) -> f32) -> (usize, u32) {
    let sides = [(0, 1), (1, 2), (2, 0)].map(|(p, q)| {
        if hidden >> p & hidden >> q & 1 == 1 {
            return 0;
        }
        let wants = wants(corners[p], corners[q]);
        CUTS.iter().position(|n| (n * n) as f32 >= wants).unwrap_or(CUTS.len() - 1)
    });
    let most = sides[0].max(sides[1]).max(sides[2]);
    if most == 0 {
        return (0, number << 12);
    }
    (most, number << 12 | (0..).zip(sides).map(|(k, s)| (CUTS[s] as u32 - 1) << (4 * k)).sum::<u32>())
}

/// Which of these triangles do not look away from the eye, nor will before it has moved `more` meters. That is said with some
/// room to spare, as chips turn a face a little. It is asked for so many that nothing here may hang on the answer before the
/// last line.
fn facing(balls: &[Ball], all: &Balls, more: f32, some: &mut Vec<u32>) {
    some.clear();
    some.resize(balls.len(), 0);
    let mut n = 0;
    for (i, ball) in (0..).zip(balls) {
        let to = all.to(ball);
        // from here on it is more than 0.37 of the way there
        let away = dot(to, ball.face()) - 0.65 * all.radius(ball) - more;
        some[n] = i;
        n += usize::from((away <= 0.) | (away * away <= 0.137 * dot(to, to)));
    }
    some.truncate(n);
}

impl Lists {
    fn clear(&mut self) {
        self.0.iter_mut().flatten().for_each(Vec::clear);
    }

    /// Those of this buffer.
    fn page(&mut self, page: usize) -> &mut [Vec<u32>; CUTS.len()] {
        let many = self.0.len().max(page + 1);
        self.0.resize_with(many, Default::default);
        &mut self.0[page]
    }

    /// Puts all of them one after the other behind those that are there. What is cut into the most pieces is nearest, and hides
    /// others.
    fn join(&self, code: usize, all: &mut Vec<u32>, draws: &mut Vec<Draw>) {
        for cuts in (0..CUTS.len()).rev() {
            for (page, lists) in self.0.iter().enumerate().filter(|(_, l)| !l[cuts].is_empty()) {
                let first = all.len() as u32;
                all.extend_from_slice(&lists[cuts]);
                draws.push(Draw { page, cuts, code, list: first..all.len() as u32 });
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
        let (half, d) = (self.half, [0, 1].map(|k| eye[k] - self.here[k]));
        if !self.wall {
            return (d[0].hypot(d[1]) - half[0].hypot(half[1])).max(0.);
        }
        let [s, c] = self.along;
        let beyond = |d: f32, half: f32| (d.abs() - half).max(0.);
        beyond(d[0] * c + d[1] * s, half[0]).hypot(beyond(d[1] * c - d[0] * s, half[1]))
    }

    fn kinds(&self) -> &'static [(f32, f32)] {
        kinds(self.wall)
    }

    /// See `until`, and `finest`.
    fn until(&self, kind: usize) -> f32 {
        self.kinds()[kind].0 * self.against
    }
    fn finest(&self, kind: usize) -> f32 {
        self.kinds()[kind].1 * self.against
    }

    /// Which kind is right for an eye so far away, wherever that was before.
    fn due(&self, far: f32) -> usize {
        let last = self.kinds().len() - 1;
        (0..last).find(|k| far < self.until(*k)).unwrap_or(last)
    }

    /// The middle of a box that is large enough for it, and half of its sides. Nobody knows better before it is broken.
    fn boxed(&self) -> (V3, V3) {
        let far = self.half[0].hypot(self.half[1]) + 5.;
        ([self.here[0], self.here[1], 90.], [far, far, 140.])
    }

    /// Finds out which kind would be right for an eye there. That does not go back and forth with every step.
    fn judge(&mut self, eye: V3) {
        let (far, before) = (self.far(eye), self.right);
        while self.right > 0 && far < self.until(self.right - 1) {
            self.right -= 1;
        }
        while self.right + 1 < self.kinds().len() && far > 1.15 * self.until(self.right) {
            self.right += 1;
        }
        self.away = far;
        if self.right != before {
            self.best = self.form(self.right).map(|f| f.0);
        }
    }

    /// Which kind it needs and does not have. Who has been closer sees no harm in having it finer, unless that is long ago.
    fn needs(&self) -> Option<usize> {
        let finer = self.best.filter(|kind| *kind <= self.right);
        let enough = finer.is_some_and(|kind| kind == self.right || self.away < 1.5 * self.until(self.right - 1));
        (!enough).then_some(self.right)
    }

    /// Whether it is there in this kind, or only a little finer.
    fn there(&self, kind: usize) -> bool {
        self.forms.iter().any(|f| f.0 == kind || f.0 + 1 == kind)
    }

    /// Exactly this kind.
    fn of(&self, kind: usize) -> Option<&(usize, Rc<Form>)> {
        self.forms.iter().find(|f| f.0 == kind)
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
    /// Those of a kind up to `NEAR`.
    close: Vec<usize>,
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
                    let mut rock = Rock {
                        number,
                        by,
                        seed: again(by),
                        wall: o.mesa.is_some(),
                        against: against(o),
                        here,
                        along: o.along.to_radians().sin_cos().into(),
                        half: o.half,
                        from: [f32::MAX; 3],
                        to: [f32::MIN; 3],
                        away: 0.,
                        forms: vec![],
                        right: kinds(o.mesa.is_some()).len() - 1,
                        best: None,
                        shows: None,
                    };
                    rock.judge([0.; 3]);
                    rocks.push(rock);
                }
            }
        }
        Self { list, middle, side, high, rocks, ..Self::default() }
    }

    /// What it takes to see them from the middle: for which rock, and into which kind it has to be broken. The tableland is
    /// always there as if from far away, too, for its shadow (`Outcrops::catch`).
    fn jobs(&self) -> Vec<(usize, usize)> {
        let mut known = std::collections::HashSet::new();
        let mut jobs = vec![];
        for (i, r) in self.rocks.iter().enumerate() {
            let last = r.kinds().len() - 1;
            for kind in [Some(r.right), Some(last).filter(|k| r.wall && *k != r.right)] {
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
        let outcrop = self.list[r.number];
        // see `Rock::moved`
        let by = if kind < SHARED { r.by } else { [r.seed as i32, 0] };
        let at = [0, 1].map(|k| outcrop.at[k] + by[k] as f32 * self.side);
        rocks::breaking(outcrop, r.number, r.seed, at, kind, self.middle, land)
    }

    /// The same with a body that comes at once.
    fn give_all(&mut self, job: (usize, usize), body: Body, room: Room) {
        let mut points = Corners::new(job.1, &body);
        points.add(job.1, &body.triangles);
        self.give(job, body, room, points);
    }

    /// From now on this rock, and all that are the same, have this kind of body.
    fn give(&mut self, (rock, kind): (usize, usize), body: Body, room: Room, points: Corners) {
        // of a body without any triangles the box is less than empty, and is in no picture
        let (from, to) = (body.from, body.to);
        let (middle, half) = middle(from, to);
        let form = Rc::new(Form {
            room,
            points,
            balls: body.balls,
            parts: body.parts,
            middle,
            half,
            beside: (kind < NEAR).then_some((body.lift, body.drifts)),
        });
        let (number, seed, side) = (self.rocks[rock].number, self.rocks[rock].seed, self.side);
        let mut add = |r: &mut Rock| {
            let k = r.forms.partition_point(|f| f.0 < kind);
            r.forms.insert(k, (kind, form.clone()));
            r.best = r.form(r.right).map(|f| f.0);
            let (moved, _) = r.moved(kind, side);
            (0..3).for_each(|k| r.from[k] = r.from[k].min(from[k] + moved[k]));
            (0..3).for_each(|k| r.to[k] = r.to[k].max(to[k] + moved[k]));
        };
        if kind < SHARED {
            add(&mut self.rocks[rock]);
        } else {
            self.rocks.iter_mut().filter(|r| (r.number, r.seed) == (number, seed)).for_each(&mut add);
            self.shared.insert((number, seed, kind), form);
        }
        if kind < NEAR && !self.close.contains(&rock) {
            self.close.push(rock);
        }
    }

    /// Which rocks are in a picture, and which kind is right for each. Not those that are so far away that they are `SHARED`:
    /// they are broken in a moment, and nobody sees them change.
    fn seen(&self, gaze: Gaze) -> impl Iterator<Item = (usize, usize)> + '_ {
        let near = move |r: &Rock| (0..2).all(|k| (r.here[k] - gaze.eye[k]).abs() < 1200.);
        self.rocks.iter().enumerate().filter(move |(_, r)| near(r)).filter_map(move |(i, r)| {
            let kind = r.due(r.far(gaze.eye));
            let (middle, half) = r.boxed();
            (kind < SHARED && gaze.catches(middle, half, 0.)).then_some((i, kind))
        })
    }

    /// Finds out how far away each rock is, and which kind would be right for it. Returns those that should show another kind
    /// than they do, the nearest first.
    fn judge(&mut self, eye: V3) -> Vec<(f32, usize)> {
        let mut others = vec![];
        for (i, r) in self.rocks.iter_mut().enumerate() {
            r.judge(eye);
            if r.best != r.shows {
                others.push((r.away, i));
            }
        }
        others.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        others
    }

    /// Which rock has to be broken next, and into which kind. `way`: what somebody will need who goes a known way, and which
    /// second that is.
    fn next(&self, gaze: &Gaze, way: Option<(&Wants, f32)>) -> Option<(usize, usize)> {
        let first = way.and_then(|(wants, now)| wants.first(now, |i, kind| self.rocks[i].there(kind)));
        if let Some((rock, kind, true)) = first {
            return Some((rock, kind));
        }
        let mut best: Option<(f32, usize, usize)> = None;
        for (i, r) in self.rocks.iter().enumerate() {
            let Some(kind) = r.needs().filter(|_| best.is_none_or(|b| r.away < b.0)) else { continue };
            let (middle, half) = r.boxed();
            let late = if gaze.catches(middle, half, 0.) {
                r.away
            } else if way.is_none() {
                // somebody may turn round
                50. + 3. * r.away
            } else {
                continue;
            };
            if best.is_none_or(|b| late < b.0) {
                best = Some((late, i, kind));
            }
        }
        best.map(|b| (b.1, b.2)).or(first.map(|f| (f.0, f.1)))
    }

    /// Forgets those that are far finer than anybody would see from here, but none that anybody `keeps`. Whether there were any.
    fn forget(&mut self, keeps: impl Fn(usize, usize) -> bool) -> bool {
        let mut any = false;
        for (i, r) in self.rocks.iter_mut().enumerate() {
            while r.forms.len() > 1 && r.forms[0].0 < SHARED {
                let (first, next) = (r.forms[0].0, r.forms[1].0);
                if next > r.right || r.away < 1.6 * r.until(first) || r.shows == Some(first) || keeps(i, first) {
                    break;
                }
                self.pool.leave(r.forms.remove(0).1.room);
                r.best = r.form(r.right).map(|f| f.0);
                any = true;
            }
        }
        if any {
            self.close.retain(|i| self.rocks[*i].forms.first().is_some_and(|f| f.0 < NEAR));
        }
        any
    }
}

/// How far away the nearest point of a box is, but at least 0.3 m. `to`: the way to its middle.
fn nearest(to: V3, half: V3) -> f32 {
    let out = [0, 1, 2].map(|k| (to[k].abs() - half[k]).max(0.));
    dot(out, out).sqrt().max(0.3)
}

/// Which triangles are in the picture, and how finely each has to be cut there. That is found out one by one, as it spares the
/// graphics card seven of eight: those that look away, those beside the picture, and all the cuts that a triangle far away got
/// because of a near one. It holds until the eye has moved or turned a little. What is near has to be looked at far more often
/// than the rest, and is only a small part of all: so there are two halves.
struct Picture {
    /// Where the eye was when all was looked at. What is nearer to that point than `reach` belongs to the first half, and `near`
    /// are the rocks that have any of it.
    from: V3,
    reach: f32,
    near: Vec<usize>,
    halves: [Half; 2],
}

#[derive(Default)]
struct Half {
    /// For which picture it is, how much of the view a pixel takes there, and how many meters the eye may move from there.
    seen: Option<(Gaze, f32, f32)>,
    /// What is on its lists is at least so far away.
    nearest: f32,
    /// One for each `Draw::code`.
    lists: [Lists; CODES],
}

/// A part that is in the picture: how far away it is, what kind of rock it belongs to, where the eye is for that, and how the
/// shader finds that place (`Rock::moved`). And its `Draw::code`.
struct Seen<'a> {
    far: f32,
    kind: usize,
    eye: V3,
    bits: u32,
    code: usize,
    form: &'a Form,
    part: &'a Part,
}

impl Half {
    /// Whether it will still do for this picture.
    fn holds(&self, gaze: &Gaze, pixel: f32) -> bool {
        self.seen.is_some_and(|(before, size, most)| {
            let off = |a: V3, b: V3| dot(less(a, b), less(a, b)).sqrt();
            off(before.eye, gaze.eye) < most
                && gaze.planes.iter().zip(before.planes).all(|(a, b)| off(*a, b) < TURNED)
                && (pixel / size - 1.).abs() < 0.02
        })
    }

    /// Puts all triangles of these parts on its lists that may be seen before the eye has moved by `most` meters.
    fn fill(&mut self, parts: &[Seen], gaze: Gaze, pixel: f32, most: f32) {
        self.nearest = FAR;
        self.lists.iter_mut().for_each(Lists::clear);
        let mut some = vec![];
        for Seen { far: at_least, kind, eye, bits, code, form, part } in parts {
            let lists = self.lists[*code].page(form.room.page);
            let balls = part.balls(*eye);
            facing(&form.balls[part.first as usize..][..part.count as usize], &balls, most, &mut some);
            let first = form.room.first + part.first;
            let small = |ball: f32, far: f32| *kind >= NEAR || 2. * ball <= (far - ball) * pixel * PIXELS;
            // of most of them all is in the picture, and none has to be cut
            let to = less(part.middle, *eye);
            let inside = |n: &V3| (0..3).map(|k| n[k] * to[k] - n[k].abs() * part.half[k]).sum::<f32>() > 0.;
            let (inside, uncut) = (gaze.planes.iter().all(inside), small(part.ball, *at_least));
            if inside && uncut {
                self.nearest = self.nearest.min(*at_least);
                lists[0].extend(some.iter().map(|i| (first + i) << 12 | bits));
                continue;
            }
            for i in &some {
                let number = part.first + i;
                let ball = &form.balls[number as usize];
                let (to, radius) = (balls.to(ball), balls.radius(ball));
                let away = dot(to, to).sqrt();
                let more = radius + ball.chips() + TURNED * away + most.max(MOVED * away);
                if !inside && gaze.planes.iter().any(|n| dot(to, *n) < -more) {
                    continue;
                }
                self.nearest = self.nearest.min((away - radius).max(*at_least));
                if uncut || small(radius, away) {
                    lists[0].push((first + i) << 12 | bits);
                    continue;
                }
                let (cuts, what) = cut(first + i, &form.points.of(number), ball.hidden(), |p, q| {
                    // the point of that side which is nearest
                    let (p, way) = (less(p, *eye), less(q, p));
                    let long = dot(way, way);
                    let k = (-dot(p, way) / long.max(1e-9)).clamp(0., 1.);
                    let at = [0, 1, 2].map(|i| p[i] + way[i] * k);
                    long / dot(at, at).max(0.09) / (pixel * PIXELS).powi(2)
                });
                lists[cuts].push(what);
            }
        }
        self.seen = Some((gaze, pixel, most.min(MOVED * self.nearest)));
    }
}

impl Default for Picture {
    fn default() -> Self {
        Self { from: [0.; 3], reach: 0., near: vec![], halves: Default::default() }
    }
}

impl Picture {
    fn holds(&self, gaze: &Gaze, pixel: f32) -> bool {
        self.halves.iter().all(|h| h.holds(gaze, pixel))
    }

    /// All has to be looked at anew.
    fn forget(&mut self) {
        self.halves.iter_mut().for_each(|h| h.seen = None);
    }

    /// Closer to the eye than this nothing of it is in the picture.
    fn clear(&self) -> f32 {
        self.halves.iter().map(|h| h.nearest).fold(FAR, f32::min) * (1. - MOVED)
    }

    /// Looks at all, or if that will do only at what is near. Returns which halves are new.
    fn look(&mut self, crowd: &Crowd, changes: &[Option<Change>; CHANGES], gaze: Gaze, pixel: f32) -> [bool; 2] {
        let all = !self.halves[1].holds(&gaze, pixel);
        let off = |r: &Rock| {
            let (middle, half) = middle(r.from, r.to);
            r.shows.map_or(FAR, |_| nearest(less(middle, gaze.eye), half))
        };
        if all {
            let far: Vec<f32> = crowd.rocks.iter().map(off).collect();
            self.from = gaze.eye;
            self.reach = (TIMES * far.iter().copied().fold(FAR, f32::min)).max(AROUND);
            self.near.clear();
            self.near.extend((0..far.len()).filter(|i| far[*i] < self.reach));
        }
        let (from, reach) = (self.from, self.reach);
        // nothing is closer than this, whether it is in the picture or not
        let first = self.near.iter().map(|i| off(&crowd.rocks[*i])).fold((1. - MOVED) * reach, f32::min);
        let most = [first.max(AROUND), reach].map(|far| MOVED * far);

        // whether a box, or more than that, reaches into the picture, or will before the eye has moved as far as it may
        let seen = |to: V3, half: V3, more: f32| {
            let far = dot(to, to).sqrt();
            let more = more + TURNED * (far + dot(half, half).sqrt()) + MOVED * far.max(AROUND);
            let edge = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * half[k]).sum::<f32>();
            gaze.planes.iter().all(|n| edge(n) > -more)
        };
        let mut parts: [Vec<Seen>; 2] = Default::default();
        let mut find = |i: usize| {
            let r = &crowd.rocks[i];
            let (middle, half) = middle(r.from, r.to);
            let Some(kind) = r.shows.filter(|_| seen(less(middle, gaze.eye), half, 1.)) else { return };
            // what shows, and what goes
            let k = changes.iter().position(|c| c.is_some_and(|c| c.rock == i));
            let old = k.and_then(|k| Some((2 * k + 2, changes[k]?.from)));
            for (code, kind) in [Some((k.map_or(0, |k| 2 * k + 1), kind)), old].into_iter().flatten() {
                let Some((_, form)) = r.of(kind) else { continue };
                // it stays where it was made, and the eye goes there
                let (moved, bits) = r.moved(kind, crowd.side);
                let (eye, from) = (less(gaze.eye, moved), less(from, moved));
                for part in &form.parts {
                    let half = usize::from(nearest(less(part.middle, from), part.half) >= reach);
                    if half == 1 && !all {
                        continue;
                    }
                    let to = less(part.middle, eye);
                    let far = nearest(to, part.half);
                    // small stones are gone from some distance on, and those smaller than two pixels only flicker
                    let there = far <= part.gone + most[half] && part.largest * 1.1 > 1.2 * far * pixel;
                    if there && seen(to, part.half, 0.1 * part.largest) {
                        parts[half].push(Seen { far, kind, eye, bits, code, form, part });
                    }
                }
            }
        };
        if all {
            (0..crowd.rocks.len()).for_each(find);
        } else {
            self.near.iter().for_each(|i| find(*i));
        }
        let many = if all { 2 } else { 1 };
        for ((half, mut parts), most) in self.halves.iter_mut().zip(parts).zip(most).take(many) {
            // what stands in front hides the rest, if it comes first
            parts.sort_unstable_by(|a, b| a.far.total_cmp(&b.far));
            half.fill(&parts, gaze, pixel, most);
        }
        [true, all]
    }
}

/// Breaks one, bit by bit.
async fn broken(mut breaking: Breaking, work: &mut Work) -> Body {
    loop {
        if let Some(body) = breaking.go_on(1) {
            return body;
        }
        work.stop().await;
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
            bodies.push((job, broken(crowd.begin(job, land), work).await));
        }
        Self::all(crowd, bodies)
    }

    /// Breaks what somebody needs as well who goes a way: what they see from there, one second after the other.
    pub async fn ahead(&mut self, land: &Land, way: impl Iterator<Item = Gaze>, work: &mut Work) {
        let mut there: HashSet<(usize, usize)> = self.bodies.iter().map(|b| b.0).collect();
        for gaze in way {
            work.step(self.crowd.rocks.len() as u32 / 16).await;
            let seen: Vec<_> = self.crowd.seen(gaze).collect();
            for (rock, kind) in seen {
                if (kind.saturating_sub(1)..=kind).any(|k| there.contains(&(rock, k))) {
                    continue;
                }
                there.insert((rock, kind));
                let body = broken(self.crowd.begin((rock, kind), land), work).await;
                self.left += body.triangles.len() as u32;
                self.bodies.push(((rock, kind), body));
            }
        }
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
            self.crowd.give_all(job, body, room);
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

/// Who looks at them from where: the eye and its picture; how high it is above what lies below it; how much of the view a pixel
/// takes, in radians; where the lamp is; and how many seconds after the last picture this one comes.
pub struct Sight {
    pub gaze: Gaze,
    pub high: f32,
    pub pixel: f32,
    pub lamp: V3,
    pub dt: f32,
}

/// A rock on its way: first it is broken, and then the graphics card gets it bit by bit.
enum Coming {
    Breaking(Breaking),
    /// So many triangles are there, and their corners as `Form` has them.
    Going(Box<Body>, Room, usize, Corners),
}

/// A rock so far away has another shadow now. What shows that is out of date.
fn outdate(taken: &mut [Taken], r: &Rock) {
    let on = |t: &&mut Taken| t.shot.is_some_and(|s| r.away < 1.5 * s.wide && r.finest(1) > s.point());
    taken.iter_mut().filter(on).for_each(|t| t.changed = true);
}

pub struct Outcrops {
    crowd: Crowd,
    coming: Option<((usize, usize), Coming)>,
    /// What is in the picture, and for both halves of that what there is to draw.
    picture: Picture,
    drawn: [(Buffer, Vec<Draw>); 2],
    /// What will be needed by somebody who goes a known way. And whether all is there that anybody needs by now.
    wants: Wants,
    done: bool,
    /// Which rocks change now, and whether the next picture has nothing to do with the last one.
    changes: [Option<Change>; CHANGES],
    leaps: bool,
    /// For work that is done again and again.
    all: Vec<u32>,
    /// All ways to cut a triangle: the points, their order, and which of both belong to each. The points are there once for each
    /// `Draw::code`, so many each time.
    points: Buffer,
    order: Buffer,
    cuts: Vec<(Range<u32>, i32)>,
    each: i32,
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
        let (mut points, mut order, mut cuts) = (Vec::<V3>::new(), vec![], vec![]);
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
        let each = points.len();
        for code in 1..=2 * CHANGES {
            points.extend_from_within(..each);
            points[code * each..].iter_mut().for_each(|p| p[2] += 2. * code as f32);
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
            picture: Picture::default(),
            drawn: std::array::from_fn(|_| (gpu.buffer("rocks to draw", BufferUsages::VERTEX, 1 << 16), vec![])),
            wants: Wants::default(),
            done: false,
            changes: [None; CHANGES],
            leaps: true,
            all: vec![],
            points: gpu.filled("cuts", BufferUsages::VERTEX, &points),
            order: gpu.filled("cuts", BufferUsages::INDEX, &order),
            cuts,
            each: each as i32,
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
            self.wants = Wants::default();
            self.leaps = true;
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
        self.picture.forget();
        self.wants = Wants::default();
        self.changes = [None; CHANGES];
        self.leaps = true;
        self.taken.iter_mut().for_each(|t| t.shot = None);
        land.rocks = self.tops();
    }

    /// Breaks at once what somebody needs who goes a way: what they see from there, one second after the other.
    pub fn ahead(&mut self, gpu: &Gpu, land: &mut Land, way: impl Iterator<Item = Gaze>) {
        let mut jobs = vec![];
        for (rock, kind) in way.flat_map(|gaze| self.crowd.seen(gaze)) {
            let finer = (kind.saturating_sub(1)..=kind).any(|k| jobs.contains(&(rock, k)));
            if !finer && !self.crowd.rocks[rock].there(kind) {
                jobs.push((rock, kind));
            }
        }
        let bodies = finish(jobs.iter().map(|j| self.crowd.begin(*j, land)).collect());
        for (job, body) in jobs.into_iter().zip(bodies) {
            let room = self.crowd.pool.room(gpu, &self.own, body.triangles.len() as u32, 0);
            self.crowd.pool.write(gpu, room, 0, &body.triangles);
            self.crowd.give_all(job, body, room);
        }
        self.picture.forget();
        land.rocks = self.tops();
    }

    /// What comes next is seen from somewhere else.
    pub fn leap(&mut self) {
        self.leaps = true;
        self.picture.forget();
    }

    /// Goes on with one that has come near, or will, by so many pieces. `now`: which second of a known way it is. Whether it is
    /// done.
    fn go_on(&mut self, gpu: &Gpu, land: &Land, gaze: &Gaze, now: Option<f32>, pieces: usize) -> bool {
        let (job, coming) = match self.coming.take() {
            Some(b) => b,
            None => {
                let way = now.map(|now| (&self.wants, now));
                let job = self.crowd.next(gaze, way);
                self.done = job.is_none();
                let Some(job) = job else { return false };
                (job, Coming::Breaking(self.crowd.begin(job, land)))
            }
        };
        let coming = match coming {
            Coming::Breaking(mut breaking) => match breaking.go_on(pieces) {
                None => Coming::Breaking(breaking),
                Some(body) => {
                    let count = body.triangles.len();
                    let room = self.crowd.pool.room(gpu, &self.own, count as u32, 0);
                    let points = Corners::new(job.1, &body);
                    Coming::Going(body.into(), room, 0, points)
                }
            },
            Coming::Going(body, room, from, mut points) => {
                let to = (from + TRIANGLES).min(body.triangles.len());
                self.crowd.pool.write(gpu, room, from, &body.triangles[from..to]);
                points.add(job.1, &body.triangles[from..to]);
                if to == body.triangles.len() {
                    self.crowd.give(job, *body, room, points);
                    let Self { crowd, wants, changes, .. } = self;
                    let fades = |i, kind| changes.iter().flatten().any(|c| (c.rock, c.from) == (i, kind));
                    if crowd.forget(|i, kind| wants.keeps(i, kind) || fades(i, kind)) {
                        // others will have their room
                        self.stop();
                    }
                    return true;
                }
                Coming::Going(body, room, to, points)
            }
        };
        self.coming = Some((job, coming));
        false
    }

    /// Finds out what is in the picture, and tells the graphics card.
    fn look(&mut self, gpu: &Gpu, gaze: Gaze, pixel: f32) {
        let new = self.picture.look(&self.crowd, &self.changes, gaze, pixel);
        for (half, (list, draws)) in
            self.picture.halves.iter().zip(&mut self.drawn).zip(new).filter(|h| h.1).map(|h| h.0)
        {
            self.all.clear();
            draws.clear();
            for (code, lists) in half.lists.iter().enumerate() {
                lists.join(code, &mut self.all, draws);
            }
            write(gpu, list, &self.all);
        }
    }

    /// Begins to find out what the lamp sees in picture number `k`, instead of in another one.
    fn begin(&mut self, k: usize, shot: Shot, eye: V3) {
        self.stop();
        let crowd = &self.crowd;
        let point = shot.point();
        let form = |r: &Rock| {
            let (middle, half) = middle(r.from, r.to);
            r.best.filter(|_| shot.catches(middle, half))?;
            // no finer than this picture can show, but there is no use in having others than those that are seen
            let mut right = r.right;
            while right + 1 < r.kinds().len() && r.finest(right + 1) < 3. * point {
                right += 1;
            }
            let (kind, form) = r.form(right)?;
            Some((*kind, form.clone(), r.moved(*kind, crowd.side)))
        };
        let (lists, mut firsts) = (Lists::default(), Firsts::new());
        firsts.clear();
        let changed = std::mem::take(&mut self.taken[k].changed);
        let left = crowd.rocks.iter().filter_map(form).collect();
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
            let (shot, eye) = (Shot { middle: less(c.shot.middle, *moved), ..c.shot }, less(c.eye, *moved));
            let lists = c.lists.page(form.room.page);
            while let Some(p) = form.parts.get(c.done) {
                if triangles == 0 {
                    return;
                }
                c.done += 1;
                let far = (0..3).map(|k| (p.middle[k] - eye[k]).abs() - p.half[k]).fold(0., f32::max);
                if p.largest <= 0.8 * point || !shot.catches(p.middle, p.half) || far > p.gone {
                    triangles -= 1;
                    continue;
                }
                triangles = triangles.saturating_sub(p.count as usize);
                c.firsts.add(&shot, p.middle, p.half.map(|h| h + 0.1 * p.largest));
                for number in p.first..p.first + p.count {
                    // what looks away from the lamp has something before it that does not
                    let ball = &form.balls[number as usize];
                    if dot(ball.face(), shot.to) > 0.12 {
                        continue;
                    }
                    let own = form.room.first + number;
                    if *kind > 0 || point > 0.3 {
                        lists[0].push(own << 12 | bits);
                        continue;
                    }
                    // chips have to be where the eye sees them, or some would lie in the shade of what is not there
                    let (cuts, what) = cut(own, &form.points.of(number), ball.hidden(), |p, q| {
                        let way = less(p, q);
                        (dot(way, way) / (15. * point).max(0.3).powi(2)).min(16.)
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
        self.all.clear();
        taken.draws.clear();
        c.lists.join(0, &mut self.all, &mut taken.draws);
        write(gpu, &mut taken.list, &self.all);
        self.firsts[c.k] = c.firsts;
    }

    /// Finds out which triangles to draw, and breaks the rocks that come near. No frame does much of all that at once. `way`: how
    /// it goes on, if somebody knows that.
    pub fn choose(&mut self, gpu: &Gpu, land: &mut Land, sight: &Sight, way: Option<Way>) {
        let Sight { gaze, high, pixel, lamp, dt } = *sight;
        let eye = gaze.eye;
        self.change(dt);
        // as long as the eye hardly moves or turns all stays the same
        let still = self.picture.holds(&gaze, pixel);
        if !still {
            let others = self.crowd.judge(eye);
            self.show(&others, &gaze, pixel);
            self.look(gpu, gaze, pixel);
        }
        self.pile(gpu);
        self.aim(gpu, lamp, eye, high);
        let new = way.as_ref().is_some_and(|way| self.wants.look(way, |gaze| self.crowd.seen(gaze)));
        self.done &= still && !new;
        let pieces = if still { PIECES } else { ((dt * MOVING.0) as usize).clamp(MOVING.1, PIECES) };
        if !self.done && self.go_on(gpu, land, &gaze, way.map(|w| w.now), pieces) {
            land.rocks = self.tops();
            self.picture.forget();
        }
    }

    /// Lets these rocks show the kind that they should. If somebody would see that, they go over into that bit by bit.
    fn show(&mut self, others: &[(f32, usize)], gaze: &Gaze, pixel: f32) {
        let Self { crowd, picture, changes, taken, known, .. } = self;
        for (far, i) in others {
            let r = &crowd.rocks[*i];
            let Some((kind, form)) = r.form(r.right) else { continue };
            let middle = [0, 1, 2].map(|k| form.middle[k] + r.moved(*kind, crowd.side).0[k]);
            let sees = !self.leaps && 2. * form.half[2] > SMALL * pixel * far && gaze.catches(middle, form.half, 0.);
            if let Some(from) = r.shows.filter(|_| sees) {
                // it waits until its last change is over, or that of another one
                let changing = changes.iter().flatten().any(|c| c.rock == *i);
                let Some(free) = changes.iter().position(Option::is_none).filter(|_| !changing) else { continue };
                changes[free] = Some(Change { rock: *i, from, done: 0. });
                (known.come[free], known.many[0]) = (0., -1.);
            } else {
                changes.iter_mut().filter(|c| c.is_some_and(|c| c.rock == *i)).for_each(|c| *c = None);
                outdate(taken, r);
            }
            crowd.rocks[*i].shows = Some(*kind);
            picture.forget();
        }
        self.leaps = false;
    }

    /// Goes on with the rocks that change.
    fn change(&mut self, dt: f32) {
        for (c, come) in self.changes.iter_mut().zip(&mut self.known.come) {
            let Some(change) = c else { continue };
            let before = change.done;
            change.done += dt / CHANGE;
            let r = &self.crowd.rocks[change.rock];
            if before < 0.5 && change.done >= 0.5 {
                outdate(&mut self.taken, r);
            }
            let t = change.done.min(1.);
            *come = t * t * (3. - 2. * t);
            self.known.many[0] = -1.;
            if t >= 1. {
                // the old one is not drawn any more
                *c = None;
                self.picture.forget();
            }
        }
    }

    /// The nearest rocks get a picture of the sand beside them.
    fn pile(&mut self, gpu: &Gpu) {
        let Self { crowd, piles, sand, known, .. } = self;
        let mut near = crowd.close.clone();
        near.sort_unstable_by(|a, b| crowd.rocks[*a].away.total_cmp(&crowd.rocks[*b].away));
        let some = near.into_iter().filter_map(|i| {
            let (kind, form) = crowd.rocks[i].forms.first()?;
            Some((i, *kind, &form.beside.as_ref()?.1))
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
        let near = self.crowd.close.iter().filter_map(|i| self.crowd.rocks[*i].forms.first()?.1.beside.as_ref());
        near.map(|(lift, _)| lift.moved(self.crowd.middle)).collect()
    }

    /// How many triangles are in the picture, in how many steps they are drawn, how many the lamp sees in each of its pictures,
    /// and how many there are.
    pub fn count(&self) -> ([usize; 2], [usize; SHOTS], [usize; 2]) {
        let sum = |all: &[Draw]| all.iter().map(|d| d.list.len() * CUTS[d.cuts].pow(2)).sum::<usize>();
        let both = self.drawn.each_ref().map(|d| &d.1);
        (
            [both.iter().map(|d| sum(d)).sum(), both.iter().map(|d| d.len()).sum()],
            std::array::from_fn(|k| sum(&self.taken[k].draws)),
            self.crowd.pool.size(),
        )
    }

    /// Closer to the eye than this none of them is in the picture.
    pub fn clear(&self) -> f32 {
        self.picture.clear()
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
            pass.draw_indexed(order.clone(), base + d.code as i32 * self.each, d.list.clone());
        }
    }

    /// `change`: draws the rocks that change.
    pub fn draw(&self, pass: &mut RenderPass, change: &RenderPipeline) {
        let both = self.drawn.each_ref().map(|(list, d)| (list, d.split_at(d.partition_point(|d| d.code == 0))));
        both.iter().for_each(|(list, (all, _))| self.run(pass, all, list));
        if both.iter().any(|(_, (_, some))| !some.is_empty()) {
            pass.set_pipeline(change);
            both.iter().for_each(|(list, (_, some))| self.run(pass, some, list));
        }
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
                let sum = sums.entry((crowd.rocks[job.0].wall, job.1)).or_default();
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
                            let b = breaking.go_on(PIECES);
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

    /// How long it takes to find out what is in the picture, for somebody who flies between walls with a large phone.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_busy() {
        use crate::flights::Plan;
        use crate::relief::Relief;
        use crate::sites::{self, What};
        use crate::track::Kind as Sort;
        use crate::work::now;
        const SIZE: [f32; 2] = [1080., 2400.];
        for (which, what, sort) in [(Which::Rocks, What::Ridge, Sort::Pass), (Which::Star, What::Ridge, Sort::Wall)] {
            let mut land = load(which);
            let site = now(sites::find(what, &land, &mut Work::default()))[0];
            let mut broken = now(Broken::new(&land, site.flat, &mut Work::default()));
            land.rocks = broken.tops();
            let relief = Rc::new(now(Relief::new(&land, site.at, &mut Work::default())));
            let plan = Plan::new(land.bare(), relief, site, sort, 0, 15., 3, (30, f32::MAX));
            let plan = now(plan).expect("there is a way");
            let way = |t: f32| plan.gaze(t, site.flat, SIZE);
            now(broken.ahead(&land, (0..20).map(|t| way(t as f32)), &mut Work::default()));
            let Broken { mut crowd, bodies, .. } = broken;
            let mut first = 0;
            for (job, body) in bodies {
                let count = body.triangles.len() as u32;
                crowd.give_all(job, body, Room { page: 0, first, count });
                first += count;
            }
            let mut picture = Picture::default();
            let mut took: [Vec<f32>; 2] = Default::default();
            // between two pictures others need the memory that is close to the processor
            let mut others = vec![0u64; 1 << 23];
            let mut sums = [0; 2];
            for i in 0..600 {
                let gaze = way(i as f32 / 30.);
                others.iter_mut().for_each(|n| *n += i);
                let start = std::time::Instant::now();
                crowd.judge(gaze.eye);
                took[0].push(start.elapsed().as_secs_f32() * 1000.);
                for r in &mut crowd.rocks {
                    r.shows = r.best;
                }
                let start = std::time::Instant::now();
                picture.look(&crowd, &[None; CHANGES], gaze, plan.track.at(0.).view.to_radians() / SIZE[1]);
                took[1].push(start.elapsed().as_secs_f32() * 1000.);
                for (cuts, list) in picture.halves.iter().flat_map(|h| h.lists[0].0[0].iter().enumerate()) {
                    sums[0] += list.len();
                    sums[1] += list.len() * CUTS[cuts].pow(2);
                }
            }
            println!(
                "{which:?}: {} rocks, {first} triangles, in the picture {:?}",
                crowd.rocks.len(),
                sums.map(|s| s / 600)
            );
            for (what, mut t) in ["judge", "look"].into_iter().zip(took) {
                t.sort_by(f32::total_cmp);
                let mean = t.iter().sum::<f32>() / t.len() as f32;
                println!(
                    "  {what}: {mean:.2} ms, 99 of 100 {:.2}, at most {:.2}",
                    t[t.len() * 99 / 100],
                    t[t.len() - 1]
                );
            }
        }
    }

    /// Whoever walks among rocks sees all of them, also where the lists are still those of a few steps before.
    #[test]
    fn nothing_is_missed() {
        use crate::lens::Lens;
        let place = PLACES.iter().find(|p| p.land == Which::Rocks).expect("rocks");
        let land = load(place.land);
        let mut crowd = Crowd::new(&land, place.at);
        let jobs = crowd.jobs();
        let bodies = finish(jobs.iter().map(|j| crowd.begin(*j, &land)).collect());
        let (mut page, mut first) = (0, 0);
        for (job, body) in jobs.into_iter().zip(bodies) {
            let count = body.triangles.len() as u32;
            if first + count > 1 << 20 {
                (page, first) = (page + 1, 0);
            }
            crowd.give_all(job, body, Room { page, first, count });
            first += count;
        }
        for r in &mut crowd.rocks {
            r.shows = r.best;
        }
        let (size, view) = ([1080., 2400.], 60f32);
        let pixel = view.to_radians() / size[1];
        let ground = land.height(place.at[0], place.at[1]);
        let (mut picture, mut on) = (Picture::default(), HashSet::new());
        let (mut looked, mut checked) = ([0; 2], 0);
        for i in 0..200 {
            // round a circle, up and down, and looking around
            let t = i as f32 * 0.002;
            let (s, c) = (t * 1.3).sin_cos();
            let eye = [60. * s, 60. * c, ground + 16. + 8. * (9. * t).sin()].map(f64::from);
            let lens = Lens::new(eye, 90. * t, 20. * (9. * t).sin() - 10., view, size);
            let gaze = Gaze { eye: lens.eye, planes: lens.planes() };
            if !picture.holds(&gaze, pixel) {
                for (sum, new) in looked.iter_mut().zip(picture.look(&crowd, &[None; CHANGES], gaze, pixel)) {
                    *sum += usize::from(new);
                }
                on.clear();
                for (page, lists) in picture.halves.iter().flat_map(|h| h.lists[0].0.iter().enumerate()) {
                    for (cuts, list) in lists.iter().enumerate() {
                        let before = on.len();
                        let rest = |what: &u32| if cuts == 0 { what & 0xfff } else { 0 };
                        on.extend(list.iter().map(|what| (page, what >> 12, rest(what))));
                        assert_eq!(on.len(), before + list.len(), "some are there twice");
                    }
                }
            }
            for r in &crowd.rocks {
                let Some((kind, form)) = r.shows.and_then(|kind| r.of(kind)) else { continue };
                let (moved, bits) = r.moved(*kind, crowd.side);
                let eye = less(gaze.eye, moved);
                let inside = |p: V3| gaze.planes.iter().all(|n| dot(less(p, eye), *n) > 0.);
                for part in &form.parts {
                    let balls = part.balls(eye);
                    for number in part.first..part.first + part.count {
                        let ball = &form.balls[number as usize];
                        let to = balls.to(ball);
                        let far = dot(to, to).sqrt();
                        let small = part.largest < 1.3 * far * pixel || far > 0.95 * part.gone;
                        if small || dot(to, ball.face()) > 0. {
                            continue;
                        }
                        let corners = (*kind < NEAR).then(|| form.points.of(number));
                        if corners.is_some_and(|c| c.into_iter().any(inside))
                            || inside([0, 1, 2].map(|k| eye[k] + to[k]))
                        {
                            checked += 1;
                            let there = on.contains(&(form.room.page, form.room.first + number, bits));
                            assert!(there, "picture {i}: one of kind {kind}, {far} m away");
                        }
                    }
                }
            }
        }
        println!("{looked:?} looks at 200 pictures, {} triangles in each", checked / 200);
        assert!(looked[1] < looked[0] && looked[0] < 150, "{looked:?}");
    }

    /// Two flights past walls, one after the other. While a wall is in the picture it must not be far coarser than it should be,
    /// and none may change close before the eye.
    #[test]
    fn walls_are_ready_in_time() {
        use crate::flights::{Plan, READY};
        use crate::relief::Relief;
        use crate::sites::{self, What};
        use crate::track::Kind as Sort;
        use crate::work::now;
        const STEPS: f32 = 20.;
        let mut land = load(Which::Rocks);
        let site = now(sites::find(What::Ridge, &land, &mut Work::default()))[0];
        let mut broken = now(Broken::new(&land, site.flat, &mut Work::default()));
        land.rocks = broken.tops();
        let relief = Rc::new(now(Relief::new(&land, site.at, &mut Work::default())));
        let plan = |sort| {
            let plan = Plan::new(land.bare(), relief.clone(), site, sort, 0, 15., 3, (30, f32::MAX));
            now(plan).expect("there is a way")
        };
        let plans = [plan(Sort::Wall), plan(Sort::Pass)];
        let long = plans[0].track.long();
        let all = long + plans[1].track.long();
        let way = |t: f32| {
            let (k, t) = if t < long { (0, t) } else { (1, t - long) };
            (t < plans[k].track.long()).then(|| plans[k].gaze(t, site.flat, [1200., 900.]))
        };
        now(broken.ahead(&land, (0..READY).filter_map(|t| way(t as f32)), &mut Work::default()));
        let Broken { mut crowd, bodies, .. } = broken;
        for (job, body) in bodies {
            crowd.give_all(job, body, Room::default());
        }

        let (mut wants, mut coming) = (Wants::default(), None);
        let (mut late, mut close, mut changes) = (0., 0, 0);
        for i in 0.. {
            let time = i as f32 / STEPS;
            let Some(gaze) = way(time).filter(|_| time < all) else { break };
            crowd.judge(gaze.eye);
            let mut any = false;
            for r in crowd.rocks.iter_mut().filter(|r| r.away < 1200.) {
                let Some((kind, form)) = r.form(r.right) else { continue };
                let (kind, sees) = (*kind, gaze.catches(form.middle, form.half, 0.));
                any |= sees && kind > r.right && r.until(r.right) > 1.3 * r.away;
                // where one flight ends and the next begins all may change
                let new = r.shows.replace(kind).is_some_and(|was| was != kind);
                if new && sees && time > 0.5 && (time - long).abs() > 0.5 {
                    changes += 1;
                    close += usize::from(r.away < 60.);
                }
            }
            late += if any { 1. / STEPS } else { 0. };
            // as `Outcrops::go_on`, with the pieces of all pictures that belong to this step
            wants.look(&Way { now: time, at: &way }, |gaze| crowd.seen(gaze));
            for _ in 0..(MOVING.0 / STEPS) as usize {
                if coming.is_none() {
                    let job = crowd.next(&gaze, Some((&wants, time)));
                    coming = job.map(|job| (job, crowd.begin(job, &land)));
                }
                let Some((job, mut breaking)) = coming.take() else { break };
                match breaking.go_on(1) {
                    None => coming = Some((job, breaking)),
                    Some(body) => {
                        crowd.give_all(job, body, Room::default());
                        crowd.forget(|i, kind| wants.keeps(i, kind));
                    }
                }
            }
        }
        println!("{all:.0} s: walls too coarse for {late:.1} s; {changes} changes, {close} of them close");
        assert!(late < 1. && close == 0 && changes > 0);
    }
}
