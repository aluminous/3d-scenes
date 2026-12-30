//! Which rocks stand round a place, in which of their forms, and which of these have to be broken next. From near by a rock
//! (`rocks.rs`, `walls.rs`) is whole; the farther away, the fewer and larger its triangles are.

use crate::ahead::{Gaze, Wants, SOON};
use crate::drifts::Drifts;
use crate::gpu::Gpu;
use crate::land::Land;
use crate::lens::V3;
use crate::pool::{Pool, Room};
use crate::rocks::{self, again, Ball, Body, Breaking, Outcrop, Part, Raster, Triangle, NONE};
use crate::work::Work;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use wgpu::BindGroupLayout;

/// Farther away than this, in meters, nobody sees them for the haze, and nobody sees the tableland.
const REACH: f32 = 5000.;
pub const FAR: f32 = 9000.;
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
pub const NEAR: usize = 2;
/// About how much work it is to break a rock into each of the finer kinds: so many pieces (`PIECES`) for each square of its
/// surface along half its length and half its width, or for each meter of these if it is not a piece of the tableland.
const WORK: [[f32; 2]; SHARED] = [[17., 8.], [7.5, 2.6], [4.7, 1.3]];
/// How much of a rock is broken in one frame, in pieces of about 0.15 ms, if nothing else changes. Else so much each second, but
/// at least so much at once. And more than either if some would come too late: so many times what that seems to take, but at most
/// so much each second.
const PIECES: usize = 10;
const MOVING: (f32, f32) = (240., 4.);
const HURRY: (f32, f32) = (1.25, 1500.);
/// How many triangles go to the graphics card in one frame, if there are 60 a second and there is no hurry.
const TRIANGLES: usize = 1 << 13;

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
pub fn finest(o: &Outcrop, kind: usize) -> f32 {
    kinds(o.mesa.is_some())[kind].1 * against(o)
}

/// Up to which distance a kind is right, in meters.
pub fn until(o: &Outcrop, kind: usize) -> f32 {
    kinds(o.mesa.is_some())[kind].0 * against(o)
}

/// Up to which distance a stone of this size is there: the kinds that follow do without it, as from there it is hardly more
/// than a dot.
pub fn lasts(o: &Outcrop, size: f32) -> f32 {
    let least = |kind: usize| if o.mesa.is_some() { until(o, kind - 1) / 300. } else { 0.8 * finest(o, kind) };
    until(o, (1..kinds(o.mesa.is_some()).len()).take_while(|k| size > least(*k)).last().unwrap_or(0))
}

/// Where the corners of triangles are, to a few millimeters: that is enough to know how finely to cut them, and takes half the
/// memory. Where two of them have a corner in common it is the same for both.
pub struct Corners {
    middle: V3,
    step: f32,
    all: Vec<[[i16; 3]; 3]>,
}

impl Corners {
    /// Of a body of this kind. One that is far away is never cut, and nobody has to know them.
    pub fn new(kind: usize, body: &Body) -> Self {
        let (middle, half) = middle(body.from, body.to);
        let step = half[0].max(half[1]).max(half[2]).max(1.) / 32000.;
        Self { middle, step, all: Vec::with_capacity(if kind < NEAR { body.triangles.len() } else { 0 }) }
    }

    pub fn add(&mut self, kind: usize, some: &[Triangle]) {
        let Self { middle, step, all } = self;
        let near = |p: V3| [0, 1, 2].map(|k| ((p[k] - middle[k]) / *step).round() as i16);
        all.extend(some.iter().filter(|_| kind < NEAR).map(|t| t.points.map(|p| near(p.at))));
    }

    pub fn of(&self, number: u32) -> [V3; 3] {
        self.all[number as usize].map(|p| [0, 1, 2].map(|k| self.middle[k] + f32::from(p[k]) * self.step))
    }
}

pub fn less(a: V3, b: V3) -> V3 {
    [0, 1, 2].map(|k| a[k] - b[k])
}

/// The middle of a box between two points, and half of its sides.
pub fn middle(from: V3, to: V3) -> (V3, V3) {
    ([0, 1, 2].map(|k| (from[k] + to[k]) / 2.), [0, 1, 2].map(|k| (to[k] - from[k]) / 2.))
}

/// A rock as it can be drawn. For each triangle there are its corners and a ball round it.
pub struct Form {
    pub room: Room,
    pub points: Corners,
    pub balls: Vec<Ball>,
    pub parts: Vec<Part>,
    pub middle: V3,
    pub half: V3,
    /// Only of a rock that is near: for the camera (`Body::lift`), and the sand beside it.
    pub beside: Option<(Raster, Drifts)>,
}

/// Where a land begins anew the same rock again would be noticed, and so would another one on every such spot: some are not
/// there. `by`: how often it has gone round. The tableland goes on instead, more or less worn (`Mesa::again`).
fn gone(by: [i32; 2]) -> bool {
    let chance = (by[0] * 31 + by[1] * 17).rem_euclid(997) as u32;
    by != [0, 0] && (chance.wrapping_mul(2_654_435_761) >> 16) % 100 < 35
}

/// One of the rocks of a land. As that goes round, it may stand there more than once. There are thousands of them, and each is
/// looked at for almost every picture: so what that takes stands here, and not only in `forms`.
pub struct Rock {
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
    pub from: V3,
    pub to: V3,
    /// How far away it was when somebody asked last (`judge`).
    pub away: f32,
    /// All kinds of it that there are, the finest first; which one would be right from where the eye is; which of those that
    /// there are should show (`form`); and which one does, or is about to (`Change`).
    pub forms: Vec<(usize, Rc<Form>)>,
    pub right: usize,
    pub best: Option<usize>,
    pub shows: Option<usize>,
}

impl Rock {
    fn far(&self, eye: V3) -> f32 {
        let (half, d) = (self.half, [0, 1].map(|k| eye[k] - self.here[k]));
        let beyond = |d: f32, half: f32| (d.abs() - half).max(0.);
        let level = if self.wall {
            let [s, c] = self.along;
            beyond(d[0] * c + d[1] * s, half[0]).hypot(beyond(d[1] * c - d[0] * s, half[1]))
        } else {
            beyond(d[0].hypot(d[1]), half[0].hypot(half[1]))
        };
        // nobody knows how high it is before there is any of it, and some lie under the sand
        let below = if self.to[2] < self.from[2] { 0. } else { (eye[2] - self.to[2]).max(0.) };
        level.hypot(below)
    }

    pub fn kinds(&self) -> &'static [(f32, f32)] {
        kinds(self.wall)
    }

    /// See `until`, and `finest`.
    fn until(&self, kind: usize) -> f32 {
        self.kinds()[kind].0 * self.against
    }
    pub fn finest(&self, kind: usize) -> f32 {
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

    /// About how much work it is to break it into a kind that is not `SHARED`.
    fn work(&self, kind: usize) -> f32 {
        let size = self.half[0] + self.half[1];
        if self.wall {
            WORK[kind][0] * size / self.finest(kind)
        } else {
            WORK[kind][1] * size
        }
    }

    /// Whether it is there in this kind, or only a little finer.
    pub fn there(&self, kind: usize) -> bool {
        self.forms.iter().any(|f| f.0 == kind || f.0 + 1 == kind)
    }

    /// Exactly this kind.
    pub fn of(&self, kind: usize) -> Option<&(usize, Rc<Form>)> {
        self.forms.iter().find(|f| f.0 == kind)
    }

    /// The kind with a picture of the sand beside it that fits what one sees of it, if there is one.
    pub fn piled(&self) -> Option<&(usize, Rc<Form>)> {
        let shows = self.shows.and_then(|kind| self.of(kind)).filter(|f| f.1.beside.is_some());
        shows.or(self.forms.first()).filter(|f| f.1.beside.is_some())
    }

    /// The one to be seen: just as fine as it should be, or finer, or else the best there is. `right`: which one should be.
    pub fn form(&self, right: usize) -> Option<&(usize, Rc<Form>)> {
        self.forms.iter().rev().find(|f| f.0 <= right).or(self.forms.first())
    }

    /// Where a body stands that was made for the first of all those that are the same: how far away from that, and the same as
    /// the shader wants to know it, in lands.
    pub fn moved(&self, kind: usize, side: f32) -> (V3, u32) {
        if kind < SHARED {
            return ([0.; 3], 0);
        }
        let by = [self.by[0] - self.seed as i32, self.by[1]];
        debug_assert!(by.iter().all(|b| (-8..8).contains(b)));
        ([by[0] as f32 * side, by[1] as f32 * side, 0.], by[0] as u32 & 15 | (by[1] as u32 & 15) << 4)
    }
}

/// Breaks them all, on as many processors as there are.
#[cfg(not(target_arch = "wasm32"))]
pub fn finish(jobs: Vec<Breaking>) -> Vec<Body> {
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
pub fn finish(jobs: Vec<Breaking>) -> Vec<Body> {
    jobs.into_iter().map(Breaking::finish).collect()
}

/// All rocks round a place, and room for their triangles.
#[derive(Default)]
pub struct Crowd {
    pub list: Arc<[Outcrop]>,
    pub middle: [f32; 2],
    pub side: f32,
    /// How high the highest stands above the sand.
    pub high: f32,
    pub rocks: Vec<Rock>,
    /// Those of a kind up to `NEAR`.
    pub close: Vec<usize>,
    /// Far away the same ones come again and again, for each number and seed.
    shared: HashMap<(usize, u32, usize), Rc<Form>>,
    pub pool: Pool,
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
    pub fn new(land: &Land, middle: [f32; 2]) -> Self {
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
    pub fn jobs(&self) -> Vec<(usize, usize)> {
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

    pub fn begin(&self, (rock, kind): (usize, usize), land: &Land) -> Breaking {
        let r = &self.rocks[rock];
        let outcrop = self.list[r.number];
        // see `Rock::moved`
        let by = if kind < SHARED { r.by } else { [r.seed as i32, 0] };
        let at = [0, 1].map(|k| outcrop.at[k] + by[k] as f32 * self.side);
        rocks::breaking(outcrop, r.number, r.seed, at, kind, self.middle, land)
    }

    /// The same with a body that comes at once.
    pub fn give_all(&mut self, job: (usize, usize), body: Body, room: Room) {
        let mut points = Corners::new(job.1, &body);
        points.add(job.1, &body.triangles);
        self.give(job, body, room, points);
    }

    /// From now on this rock, and all that are the same, have this kind of body. Returns whether one of them should show it now.
    pub fn give(&mut self, (rock, kind): (usize, usize), body: Body, room: Room, points: Corners) -> bool {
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
        let mut shows = false;
        let mut add = |r: &mut Rock| {
            let k = r.forms.partition_point(|f| f.0 < kind);
            r.forms.insert(k, (kind, form.clone()));
            r.best = r.form(r.right).map(|f| f.0);
            shows |= r.best == Some(kind);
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
        shows
    }

    /// Which rocks are in a picture, the nearest first, and which kind is right for each. Not those that are so far away that
    /// they are `SHARED`: they are broken in a moment, and nobody sees them change.
    pub fn seen(&self, gaze: Gaze) -> impl Iterator<Item = (usize, usize)> {
        let near = |r: &Rock| (0..2).all(|k| (r.here[k] - gaze.eye[k]).abs() < 1200.);
        let some = self.rocks.iter().enumerate().filter(|(_, r)| near(r)).filter_map(|(i, r)| {
            let far = r.far(gaze.eye);
            let kind = r.due(far);
            let (middle, half) = r.boxed();
            // the eye may turn a little before anybody asks again
            (kind < SHARED && gaze.catches(middle, half, 0.15 * far)).then_some((far, (i, kind)))
        });
        let mut some: Vec<_> = some.collect();
        some.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        some.into_iter().map(|s| s.1)
    }

    /// Finds out how far away each rock is, and which kind would be right for it. Returns those that should show another kind
    /// than they do, the nearest first.
    pub fn judge(&mut self, eye: V3) -> Vec<(f32, usize)> {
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

    /// Which rock has to be broken next, and into which kind. `wants`: what will be needed, as far as anybody knows.
    pub fn next(&self, gaze: &Gaze, wants: &Wants) -> Option<(usize, usize)> {
        let first = wants.first(|i, kind| self.rocks[i].there(kind));
        if let Some((rock, kind, _)) = first.filter(|f| f.2 < 1.) {
            return Some((rock, kind));
        }
        // what is far away takes no time, but should not have to wait for all that is near. And somebody may turn round
        let (mut quick, mut other) = (None::<(f32, usize, usize)>, None::<(f32, usize, usize)>);
        for (i, r) in self.rocks.iter().enumerate() {
            let Some(kind) = r.needs() else { continue };
            let (middle, half) = r.boxed();
            let sees = gaze.catches(middle, half, 0.);
            if !sees && !wants.free() {
                continue;
            }
            let late = if sees { r.away } else { 50. + 3. * r.away };
            let best = if sees && kind >= SHARED { &mut quick } else { &mut other };
            if best.is_none_or(|b| late < b.0) {
                *best = Some((late, i, kind));
            }
        }
        let first = first.map(|f| (f.2, f.0, f.1));
        quick.or(first.filter(|f| f.0 < SOON)).or(other).or(first).map(|b| (b.1, b.2))
    }

    /// How much to do in a frame of `dt` seconds: how many pieces to break, and how many triangles to give to the graphics card.
    /// `still`: whether nothing else changes; `wants`: see `next`; `doing`: which rock is being broken into which kind, and how
    /// much of that is done.
    pub fn much(&self, dt: f32, still: bool, wants: &Wants, doing: Option<((usize, usize), usize)>) -> (usize, usize) {
        let left = |rock: usize, kind| {
            let (r, done) = (&self.rocks[rock], doing.filter(|d| d.0 == (rock, kind)).map_or(0, |d| d.1));
            let all = if r.there(kind) { 0. } else { r.work(kind) };
            (all - done as f32).max(0.1 * all)
        };
        let hurry = (HURRY.0 * wants.rate(left)).min(HURRY.1);
        // if a picture has taken long, the next one must not take longer still
        let dt = dt.min(0.05);
        let some = if still { PIECES } else { ((dt * MOVING.0).max(MOVING.1) as usize).min(PIECES) };
        let pieces = some.max((dt * hurry).ceil() as usize);
        // whoever has few pictures a second has more time for each
        let more = (dt * 60.).max(pieces as f32 / PIECES as f32).max(1.);
        (pieces, (TRIANGLES as f32 * more) as usize)
    }

    /// Forgets those that are far finer than anybody would see from here, but none that anybody `keeps`. Whether there were any.
    pub fn forget(&mut self, keeps: impl Fn(usize, usize) -> bool) -> bool {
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
    pub crowd: Crowd,
    /// Those that the graphics card does not have yet, and how many triangles they have.
    pub bodies: Vec<((usize, usize), Body)>,
    left: u32,
}

impl Broken {
    pub fn all(crowd: Crowd, bodies: Vec<((usize, usize), Body)>) -> Self {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ahead::Way;
    use crate::places::{Which, PLACES};
    use crate::scene::load;
    use crate::sites::{self, What};
    use crate::work::now;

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

    /// Somebody goes a way among rocks, which is known beforehand or not. For how many seconds a wall in the picture is far
    /// coarser than it should be; how many of them change there, and how many of those close before the eye.
    fn go(crowd: &mut Crowd, land: &Land, way: &dyn Fn(f32) -> Option<Gaze>, known: bool) -> (f32, usize, usize) {
        const STEP: f32 = 1. / 20.;
        let (mut wants, mut coming) = (Wants::default(), None);
        let (mut late, mut close, mut changes) = (0., 0, 0);
        for i in 0.. {
            let time = i as f32 * STEP;
            let Some(gaze) = way(time) else { break };
            // where one flight ends and the next begins all may change
            let leaps = way(time + 0.5).is_none() || way(time - 0.5).is_none();
            crowd.judge(gaze.eye);
            let mut any = false;
            for r in crowd.rocks.iter_mut().filter(|r| r.right < SHARED) {
                let Some((kind, form)) = r.form(r.right) else { continue };
                let (kind, (moved, _)) = (*kind, r.moved(*kind, crowd.side));
                let sees = gaze.catches([0, 1, 2].map(|k| form.middle[k] + moved[k]), form.half, 0.);
                any |= sees && kind > r.right && r.until(r.right) > 1.3 * r.away;
                let new = r.shows.replace(kind).is_some_and(|was| was != kind);
                if new && sees && !leaps {
                    changes += 1;
                    close += usize::from(r.away < 60.);
                }
            }
            late += if any { STEP } else { 0. };
            // as `Outcrops::choose`
            if known {
                wants.look(&Way { now: time, at: way }, |gaze| crowd.seen(gaze));
            } else {
                wants.guess(&gaze, STEP, false, |gaze| crowd.seen(gaze));
            }
            let doing = coming.as_ref().map(|(job, _, done)| (*job, *done));
            for _ in 0..crowd.much(STEP, false, &wants, doing).0 {
                if coming.is_none() {
                    coming = crowd.next(&gaze, &wants).map(|job| (job, crowd.begin(job, land), 0));
                }
                let Some((job, mut breaking, done)) = coming.take() else { break };
                match breaking.go_on(1) {
                    None => coming = Some((job, breaking, done + 1)),
                    Some(body) => {
                        crowd.give_all(job, body, Room::default());
                        crowd.forget(|i, kind| wants.keeps(i, kind));
                    }
                }
            }
        }
        println!("walls too coarse for {late:.1} s; {changes} changes, {close} of them close");
        (late, changes, close)
    }

    /// Rocks round there with all that somebody sees at once, or in the first seconds.
    fn round(land: &Land, middle: [f32; 2], first: impl Iterator<Item = Gaze>) -> Crowd {
        let mut broken = now(Broken::new(land, middle, &mut Work::default()));
        now(broken.ahead(land, first, &mut Work::default()));
        let Broken { mut crowd, bodies, .. } = broken;
        for (job, body) in bodies {
            crowd.give_all(job, body, Room::default());
        }
        crowd
    }

    /// Two flights past walls, one after the other. While a wall is in the picture it must not be far coarser than it should be,
    /// and none may change close before the eye.
    #[test]
    fn walls_are_ready_in_time() {
        use crate::flights::{Plan, READY};
        use crate::relief::Relief;
        use crate::track::Kind as Sort;
        let mut land = load(Which::Rocks);
        let site = now(sites::find(What::Ridge, &land, &mut Work::default()))[1];
        land.rocks = now(Broken::new(&land, site.flat, &mut Work::default())).tops();
        let relief = Rc::new(now(Relief::new(&land, site.at, &mut Work::default())));
        let plan = |sort| {
            let plan = Plan::new(land.bare(), relief.clone(), site, sort, 0, 15., 3, (30, f32::MAX));
            now(plan).expect("there is a way")
        };
        let plans = [plan(Sort::Wall), plan(Sort::Across)];
        let long = plans[0].track.long();
        let way = |t: f32| {
            let (k, t) = if t < long { (0, t) } else { (1, t - long) };
            (0. ..plans[k].track.long()).contains(&t).then(|| plans[k].gaze(t, site.flat, [1200., 900.]))
        };
        let mut crowd = round(&land, site.flat, (0..READY).filter_map(|t| way(t as f32)));
        let (late, changes, close) = go(&mut crowd, &land, &way, true);
        assert!(late < 1. && close == 0 && changes > 0);
    }

    /// The same for somebody who steers past walls, and toward them. Nobody knows beforehand where they go.
    #[test]
    fn walls_are_ready_for_whoever_steers() {
        use crate::lens::Lens;
        let land = load(Which::Rocks);
        let site = now(sites::find(What::Ridge, &land, &mut Work::default()))[1];
        let [s, c] = <[f32; 2]>::from(site.along.to_radians().sin_cos());
        // how high they are, how far beside the walls, which way they go against these, and for how long
        for (up, beside, turn, long) in [(10., 40., 0., 40.), (30., 60., 0., 25.), (30., 0., 70., 20.)] {
            let (speed, to) = (1.5 + 1.2 * up, site.along + turn);
            let (east, north) = (to.to_radians().cos(), to.to_radians().sin());
            let way = |t: f32| {
                let far = speed * (t - long / 2.);
                let at = [site.at[0] + s * beside + east * far, site.at[1] - c * beside + north * far];
                let height = land.height(at[0], at[1]).max(land.height(site.flat[0], site.flat[1])) + up;
                let eye = [at[0] - site.flat[0], at[1] - site.flat[1], height];
                let planes = Lens::new(eye.map(f64::from), to, -6., 74., [1200., 900.]).planes();
                (0. ..long).contains(&t).then_some(Gaze { eye, planes })
            };
            let (late, ..) = go(&mut round(&land, site.flat, way(0.).into_iter()), &land, &way, false);
            assert!(late < 0.1 * long, "{up} m up, {turn} degrees toward the walls");
        }
    }
}
