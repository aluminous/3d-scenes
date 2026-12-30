//! Draws the rocks (`crowd.rs`), and what they do to the light. From near by their triangles are cut up finely enough that their
//! edges can be ragged (`picture.rs`). All triangles lie in a few large buffers (`pool.rs`), so that a handful of steps draws a
//! whole tableland.

use crate::ahead::{Gaze, Wants, Way};
use crate::cast::{self, Firsts, Shot, POINTS, SHOTS};
use crate::crowd::{finish, less, middle, Broken, Corners, Crowd, Form, Rock, NEAR};
use crate::drifts;
use crate::gpu::*;
use crate::land::Land;
use crate::lens::{dot, V3};
use crate::picture::{cut, Change, Draw, Lists, Picture, CHANGES, CUTS};
use crate::pool::Room;
use crate::rocks::{Body, Breaking, Raster};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::*;

/// So many of them have a picture of the sand beside them.
const PILES: usize = 3;
/// How many seconds it takes until a rock has gone over from one kind into another. The next ones wait for that.
const CHANGE: f32 = 0.8;
/// Nobody sees that of a rock that is no more than so many pixels high.
const SMALL: f32 = 12.;
/// How many triangles are looked at in one frame for a picture that the lamp will take, if there is no hurry.
const CAUGHT: usize = 1 << 15;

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
        let mut all = false;
        if !still {
            let others = self.crowd.judge(eye);
            self.show(&others, &gaze, pixel);
            all = self.look(gpu, gaze, pixel);
        }
        // to look at all takes long enough: what else there is to do waits for the next picture, but not again and again
        self.waits = all && !self.waits;
        self.pile(gpu);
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
