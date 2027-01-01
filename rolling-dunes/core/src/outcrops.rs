//! Draws the rocks (`crowd.rs`), and what they do to the light. From near by their triangles are cut up finely enough that their
//! edges can be ragged (`picture.rs`). All triangles lie in a few large buffers (`pool.rs`), so that a handful of steps draws a
//! whole tableland.

use crate::ahead::{Gaze, Wants, Way};
use crate::cast::{self, Added, Firsts, Shot, POINTS, SHOTS};
use crate::crowd::{finish, less, middle, Broken, Corners, Crowd, Form, Rock, NEAR};
use crate::drifts;
use crate::gpu::*;
use crate::land::Land;
use crate::lens::{dot, V3};
use crate::picture::{cut, Change, Draw, Picture, CHANGES, CUTS};
use crate::piles::{Piles, PILES};
use crate::pool::Room;
use crate::rocks::{Body, Breaking, Raster};
use crate::work::{now, Work};
use std::collections::HashSet;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::*;

/// How many seconds it takes until a rock has gone over from one kind into another. The next ones wait for that.
const CHANGE: f32 = 0.8;
/// Nobody sees that of a rock that is no more than so many pixels high.
const SMALL: f32 = 12.;
/// How many triangles are looked at in one frame for a picture that the lamp will take, if there is no hurry.
const CAUGHT: usize = 1 << 15;

/// A rock, its kind, and where its triangles are: in which buffer, and from which on.
type Known = (usize, usize, usize, u32);

/// What the lamp sees of one rock in one of its pictures: some triangles that are cut in the same way (`CUTS`).
struct Caught {
    what: Known,
    cuts: usize,
    list: Vec<u32>,
    firsts: Added,
}

/// One of the pictures that the lamp takes.
struct Taken {
    /// As it is, as it should be next, and whether any rock has changed since. And where the eye was.
    shot: Option<Shot>,
    next: Option<Shot>,
    changed: bool,
    eye: V3,
    /// As it would be if it were taken now.
    due: Option<Shot>,
    /// Which rocks it shows, in order. And what is known about it: if some rocks change the others do not have to be looked at.
    shows: Vec<Known>,
    caught: Vec<Caught>,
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
    /// Whether the last one is out of date because a rock has changed, and whether it is right but for that.
    changed: bool,
    same: bool,
    /// What may throw a shadow there: which rock, its form, and where that stands (`Rock::moved`). And how many parts of the last
    /// of them have been looked at.
    left: Vec<(Known, Rc<Form>, (V3, u32))>,
    done: usize,
    /// What has been found of that one, and of all before.
    lists: [Vec<u32>; CUTS.len()],
    firsts: Firsts,
    found: Vec<Caught>,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Beside {
    /// See `Shot::rows`, and `Shot::from`.
    boxes: [[[f32; 4]; 4]; SHOTS],
    eyes: [[[f32; 4]; 2]; SHOTS],
    /// For each picture of sand its corner, 1 / its side, and which part of it is in use. And how much of that sand has come.
    wide: [[f32; 4]; PILES],
    there: [[f32; 4]; PILES],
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
    /// So much of it is done.
    Breaking(Breaking, usize),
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
    /// What will be needed, as far as anybody knows. And whether all is there that anybody needs by now.
    wants: Wants,
    done: bool,
    /// Whether this picture has enough to do already.
    waits: bool,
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
    /// The rocks with a picture of the sand beside them.
    piles: Piles,
    /// One layer for each of these pictures, and `firsts` in the last.
    sand: Texture,
    beside: Buffer,
    /// What `beside` should hold, and what it holds.
    known: Beside,
    told: Option<Beside>,
}

impl Outcrops {
    /// `module`: of `rock.wgsl`. `noise`: the picture of it, and how that is read.
    pub fn new(gpu: &Gpu, module: &ShaderModule, noise: (&TextureView, &Sampler)) -> Self {
        let layout = gpu.layout(
            "beside rocks",
            ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE,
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
                due: None,
                shows: vec![],
                caught: vec![],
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
            waits: false,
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
            piles: Piles::default(),
            sand,
            beside,
            known: Beside::default(),
            told: None,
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
        let crowd = now(Crowd::new(land, middle, &mut Work::default()));
        let jobs = crowd.jobs();
        let bodies = finish(jobs.iter().map(|j| crowd.begin(*j, land)).collect());
        self.take(gpu, Broken::all(crowd, jobs.into_iter().zip(bodies).collect()), land);
    }

    /// The same with rocks that are broken already.
    pub fn take(&mut self, gpu: &Gpu, mut broken: Broken, land: &mut Land) {
        while !broken.go_on(gpu, &self.own) {}
        self.crowd = broken.crowd;
        self.piles = Piles::default();
        self.coming = None;
        self.catching = None;
        self.picture.forget();
        self.wants = Wants::default();
        self.changes = [None; CHANGES];
        self.leaps = true;
        self.taken.iter_mut().for_each(|t| (t.shot, t.caught) = (None, vec![]));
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

    /// Goes on with those that have come near, or will: breaks so many pieces, and gives so many triangles to the graphics card.
    fn go_on(&mut self, gpu: &Gpu, land: &mut Land, gaze: &Gaze, (mut pieces, mut triangles): (usize, usize)) {
        let (mut shows, mut near, mut any) = (false, false, false);
        // small ones take less than one picture has time for
        loop {
            let (job, coming) = match self.coming.take() {
                Some(coming) => coming,
                None if pieces == 0 => break,
                None => {
                    // to find out which one it is takes about as long as a piece
                    pieces -= 1;
                    let job = self.crowd.next(gaze, &self.wants);
                    self.done = job.is_none();
                    let Some(job) = job else { break };
                    (job, Coming::Breaking(self.crowd.begin(job, land), 0))
                }
            };
            let (body, room, from, mut points) = match coming {
                Coming::Going(body, room, from, points) => (body, room, from, points),
                Coming::Breaking(mut breaking, done) => {
                    let before = pieces;
                    let body = std::iter::from_fn(|| {
                        pieces = pieces.checked_sub(1)?;
                        Some(breaking.go_on(1))
                    });
                    let Some(body) = body.flatten().next() else {
                        self.coming = Some((job, Coming::Breaking(breaking, done + before)));
                        break;
                    };
                    let room = self.crowd.pool.room(gpu, &self.own, body.triangles.len() as u32, 0);
                    let points = Corners::new(job.1, &body);
                    (body.into(), room, 0, points)
                }
            };
            let to = (from + triangles).min(body.triangles.len());
            triangles -= to - from;
            self.crowd.pool.write(gpu, room, from, &body.triangles[from..to]);
            points.add(job.1, &body.triangles[from..to]);
            if to < body.triangles.len() {
                self.coming = Some((job, Coming::Going(body, room, to, points)));
                break;
            }
            (any, near) = (true, near | (job.1 < NEAR));
            shows |= self.crowd.give(job, *body, room, points);
        }
        if any {
            let Self { crowd, wants, changes, .. } = self;
            let fades = |i, kind| changes.iter().flatten().any(|c| (c.rock, c.from) == (i, kind));
            if crowd.forget(|i, kind| wants.keeps(i, kind) || fades(i, kind)) {
                // others will have their room, but not in this picture
                self.stop();
                near = true;
            }
        }
        if near {
            land.rocks = self.tops();
        }
        if shows {
            self.picture.forget();
        }
    }

    /// Finds out what is in the picture, and tells the graphics card. Returns whether it had to look at all.
    fn look(&mut self, gpu: &Gpu, gaze: Gaze, pixel: f32) -> bool {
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
        new[1]
    }

    /// Begins to find out what the lamp sees in picture number `k`, instead of in another one.
    fn begin(&mut self, k: usize, new: Shot, eye: V3) {
        self.stop();
        let (crowd, t) = (&self.crowd, &mut self.taken[k]);
        // if only some rocks have changed, whatever is known of the others still holds
        let same = t.next.is_none() && t.shot.is_some_and(|s| t.changed && s.stale(&new) == 0.);
        let (shot, eye) = t.shot.filter(|_| same).map_or((new, eye), |s| (s, t.eye));
        let point = shot.point();
        let form = |(i, r): (usize, &Rock)| {
            let (middle, half) = middle(r.from, r.to);
            r.best.filter(|_| shot.catches(middle, half))?;
            // no finer than this picture can show, but there is no use in having others than those that are seen
            let mut right = r.right;
            while right + 1 < r.kinds().len() && r.finest(right + 1) < 3. * point {
                right += 1;
            }
            let (kind, form) = r.form(right)?;
            Some(((i, *kind, form.room.page, form.room.first), form.clone(), r.moved(*kind, crowd.side)))
        };
        let mut left: Vec<_> = crowd.rocks.iter().enumerate().filter_map(form).collect();
        let mut found = vec![];
        if same {
            let all: HashSet<Known> = left.iter().map(|l| l.0).collect();
            found = std::mem::take(&mut t.caught);
            found.retain(|c| all.contains(&c.what));
            let there: HashSet<Known> = found.iter().map(|c| c.what).collect();
            left.retain(|l| !there.contains(&l.0));
        }
        let mut firsts = Firsts::new();
        firsts.clear();
        let (changed, lists) = (std::mem::take(&mut t.changed), Default::default());
        self.catching = Some(Catching { k, shot, eye, changed, same, left, done: 0, lists, firsts, found });
    }

    /// Forgets about that picture for now.
    fn stop(&mut self) {
        if let Some(c) = self.catching.take() {
            let t = &mut self.taken[c.k];
            t.changed |= c.changed;
            if c.same {
                t.caught = c.found;
            }
        }
    }

    /// Goes on to find out what is in that picture, for so many triangles. After the last of them the lamp can take it.
    fn catch(&mut self, gpu: &Gpu, mut triangles: usize) {
        let hurry = triangles == usize::MAX;
        let Some(c) = &mut self.catching else { return };
        let point = c.shot.point();
        while let Some((what, form, (moved, bits))) = c.left.last() {
            let (shot, eye) = (Shot { middle: less(c.shot.middle, *moved), ..c.shot }, less(c.eye, *moved));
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
                    if what.1 > 0 || point > 0.3 {
                        c.lists[0].push(own << 12 | bits);
                        continue;
                    }
                    // chips have to be where the eye sees them, or some would lie in the shade of what is not there
                    let (cuts, one) = cut(own, &form.points.of(number), ball.hidden(), |p, q| {
                        let way = less(p, q);
                        (dot(way, way) / (15. * point).max(0.3).powi(2)).min(16.)
                    });
                    c.lists[cuts].push(one);
                }
            }
            // whatever it is, there is something to tell that it has been looked at
            let firsts = c.firsts.take();
            c.found.push(Caught { what: *what, cuts: 0, list: c.lists[0].clone(), firsts });
            for (cuts, list) in c.lists.iter().enumerate().skip(1).filter(|l| !l.1.is_empty()) {
                c.found.push(Caught { what: *what, cuts, list: list.clone(), firsts: Added::default() });
            }
            c.lists.iter_mut().for_each(Vec::clear);
            c.left.pop();
            c.done = 0;
        }
        // where a rock goes over into another kind its shadow does so in the middle of that
        let t = &mut self.taken[c.k];
        let new = |x: &&Change| c.found.iter().any(|f| f.what.0 == x.rock && t.shows.binary_search(&f.what).is_err());
        let done = self.changes.iter().flatten().filter(new).map(|x| x.done).reduce(f32::max);
        if !hurry && done.is_some_and(|d| d < 0.5) {
            return;
        }
        let Some(mut c) = self.catching.take() else { return };
        let mut shows: Vec<Known> = c.found.iter().map(|f| f.what).collect();
        shows.sort_unstable();
        shows.dedup();
        // some changes make no difference there
        if !c.same || shows != t.shows {
            self.all.clear();
            t.draws.clear();
            // what is cut into the most pieces is nearest, and hides others
            c.found.sort_unstable_by_key(|f| (std::cmp::Reverse(f.cuts), f.what.2));
            for some in c.found.chunk_by(|a, b| (a.cuts, a.what.2) == (b.cuts, b.what.2)) {
                let first = self.all.len() as u32;
                some.iter().for_each(|f| self.all.extend_from_slice(&f.list));
                let list = first..self.all.len() as u32;
                if !list.is_empty() {
                    t.draws.push(Draw { page: some[0].what.2, cuts: some[0].cuts, code: 0, list });
                }
            }
            write(gpu, &mut t.list, &self.all);
            c.found.iter().for_each(|f| c.firsts.put(&f.firsts));
            self.firsts[c.k] = c.firsts;
            (t.next, t.eye, t.shows) = (Some(c.shot), c.eye, shows);
        }
        t.caught = c.found;
    }

    /// Finds out which triangles to draw, and breaks the rocks that come near. No frame does much of all that at once. `way`: how
    /// it goes on, if somebody knows that.
    pub fn choose(&mut self, gpu: &Gpu, land: &mut Land, sight: &Sight, way: Option<Way>) {
        let Sight { gaze, high, pixel, lamp, dt } = *sight;
        let (eye, leaps) = (gaze.eye, self.leaps);
        self.change(dt);
        // as long as the eye hardly moves or turns all stays the same
        let still = self.picture.holds(&gaze, pixel);
        let mut all = false;
        if !still {
            let others = self.crowd.judge(eye);
            self.show(&others, &gaze, pixel);
            all = self.look(gpu, gaze, pixel);
        }
        // to look at all takes long enough: what else there is to do waits for the next picture, but not again and again
        self.waits = all && !self.waits;
        self.pile(gpu, &gaze, dt, leaps);
        self.aim(gpu, lamp, eye, high);
        let (seen, rests) = (|gaze| self.crowd.seen(gaze), still && self.done);
        let new = match way {
            Some(way) => self.wants.look(&way, seen),
            None => self.wants.guess(&gaze, dt, rests, seen),
        };
        self.done = rests && !new;
        if self.done || self.waits {
            return;
        }
        let doing = self.coming.as_ref().and_then(|(job, coming)| match coming {
            Coming::Breaking(_, done) => Some((*job, *done)),
            Coming::Going(..) => None,
        });
        let much = self.crowd.much(dt, still, &self.wants, doing);
        self.go_on(gpu, land, &gaze, much);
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
                known.come[free] = 0.;
                outdate(taken, r);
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
            change.done += dt / CHANGE;
            let t = change.done.min(1.);
            *come = t * t * (3. - 2. * t);
            if t >= 1. {
                // the old one is not drawn any more
                *c = None;
                self.picture.forget();
            }
        }
    }

    /// Those that matter most show the sand beside them.
    fn pile(&mut self, gpu: &Gpu, gaze: &Gaze, dt: f32, leaps: bool) {
        let Self { crowd, piles, sand, known, .. } = self;
        let right = piles.right(crowd, gaze);
        for k in piles.go_on(&right, dt, leaps) {
            let form = piles.0[k].and_then(|p| crowd.rocks[p.rock].of(p.kind));
            let Some((_, d)) = form.and_then(|f| f.1.beside.as_ref()) else { continue };
            gpu.patch(sand, k as u32, d.n as u32, bytemuck::cast_slice(&d.map));
            let side = drifts::SIDE as f32;
            known.wide[k] = [d.more.from[0], d.more.from[1], 1. / (d.cell * side), (d.n as f32 - 0.5) / side];
        }
        known.there = piles.come().map(|come| [come, 0., 0., 0.]);
        known.many[0] = piles.many() as f32;
    }

    /// Finds out which pictures the lamp has to take: now those where a shadow would be missing or clearly wrong, and else one of
    /// them after the other, as long as the lamp or the eye moves.
    fn aim(&mut self, gpu: &Gpu, lamp: V3, eye: V3, high: f32) {
        let foot = [eye[0], eye[1], eye[2] - high];
        let mut soon: Option<(f32, usize, Shot)> = None;
        let mut now = vec![];
        for (k, t) in self.taken.iter_mut().enumerate() {
            let new = Shot::new(k, lamp, foot, high);
            t.due = Some(new);
            let stale = t.shot.map_or(9., |s| s.stale(&new).max(if t.changed { 0.5 } else { 0. }));
            if stale >= 1. {
                now.push((k, new));
            } else if stale > 0. && soon.is_none_or(|s| stale > s.0) {
                soon = Some((stale, k, new));
            }
        }
        if now.is_empty() && !self.waits {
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
        let mut piles = self.piles.0.iter().zip(&self.known.wide).filter(|p| p.0.is_some());
        piles.any(|p| beside(p.1)) || self.taken.iter().zip(&self.firsts).any(shade)
    }

    /// The lamp takes its pictures (`aim`).
    pub fn shade(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        if self.taken.iter().any(|t| t.next.is_some()) {
            let firsts = Firsts::pack(&self.firsts);
            gpu.patch(&self.sand, PILES as u32, cast::TILES as u32, bytemuck::cast_slice(&firsts));
        }
        for k in 0..SHOTS {
            let Some(shot) = self.taken[k].next.take() else { continue };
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
        for (t, eye) in self.taken.iter().zip(&mut self.known.eyes) {
            *eye = t.shot.zip(t.due).map_or([[0.; 4]; 2], |(shot, due)| shot.from(&due));
        }
        if self.told != Some(self.known) {
            gpu.queue.write_buffer(&self.beside, 0, bytemuck::bytes_of(&self.known));
            self.told = Some(self.known);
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
    use crate::numbers::{layout, ours};

    /// Two fields that change places in only one of the two would give a wrong picture and no error.
    #[test]
    fn what_shadows_need_is_the_same_for_the_shaders() {
        let ours = ours! { super::Beside: boxes, eyes, wide, there, many, full, come };
        let text = concat!(
            include_str!("shaders/grain.wgsl"),
            include_str!("shaders/common.wgsl"),
            include_str!("shaders/beside.wgsl")
        );
        assert_eq!(layout(text, "Outcrops"), ours);
    }
}
