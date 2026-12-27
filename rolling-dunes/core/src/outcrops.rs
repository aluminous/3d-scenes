//! Draws the rocks (`rocks.rs`), and what they do to the light. From near by they are whole blocks, whose triangles are cut
//! up finely enough that their edges can be ragged; the farther away, the fewer and larger the blocks.

use crate::drifts::{self, Drifts};
use crate::gpu::*;
use crate::land::Land;
use crate::lens::{cross, dot, unit, V3};
use crate::rocks::{self, Ball, Body, Breaking, Outcrop, Part, Raster, Triangle};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use wgpu::*;

/// Farther away than this, in meters, nobody sees them for the haze.
const REACH: f32 = 5000.;
/// A small one is too small to be seen even from there: from so many times its height.
pub const SEEN: f32 = 350.;
/// How near a rock has to be for blocks no smaller than this, in meters.
const FORMS: [(f32, f32); 4] = [(300., 0.), (800., 1.7), (1700., 3.4), (REACH, 6.)];
/// So many have shadows of their own, of so many points each way.
const DARK: usize = 3;
const POINTS: u32 = 2048;
/// Triangles can be cut into so many along each side, at most 16.
const CUTS: [usize; 7] = [1, 2, 3, 4, 6, 8, 12];
/// Then a side takes about so many pixels.
const PIXELS: f32 = 18.;
/// What is in the picture is found out anew when the eye has moved by such a share of the way to the nearest rock, or turned by
/// such an angle.
const MOVED: f32 = 0.02;
const TURNED: f32 = 0.025;
/// How much of a rock is broken in one frame, in pieces of about 0.2 ms.
const PIECES: usize = 10;

struct Form {
    kind: usize,
    group: BindGroup,
    triangles: Vec<Triangle>,
    balls: Vec<Ball>,
    parts: Vec<Part>,
    middle: V3,
    half: V3,
    /// For the camera (`Body::lift`).
    lift: Raster,
    drifts: Drifts,
}

/// One of the rocks of a land, and where it stands. As the land goes round, it may stand there more than once.
#[derive(Clone, Copy)]
pub struct Stone {
    /// No other has the same.
    pub id: [i32; 4],
    pub number: usize,
    /// Another one makes another rock.
    pub seed: u32,
    /// As the land has it.
    pub outcrop: Outcrop,
    /// Where it is on the land.
    pub at: [f32; 2],
}

/// Where a land begins anew the same rock again would be noticed, and so would another one on every such spot: some are not
/// there. `by`: how often it has gone round.
pub fn gone(by: [i32; 2]) -> bool {
    let chance = (by[0] * 31 + by[1] * 17).rem_euclid(997) as u32;
    by != [0, 0] && (chance.wrapping_mul(2_654_435_761) >> 16) % 100 < 35
}

struct Rock {
    stone: Stone,
    /// Where it is against the middle of everything.
    here: [f32; 2],
    radius: f32,
    form: Option<Form>,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
struct Beside {
    /// For each its middle and size; then to the right, up, and away from the lamp as that picture was taken.
    boxes: [[[f32; 4]; 4]; DARK],
    wide: [[f32; 4]; DARK],
    many: [f32; 4],
}

/// Some triangles of a rock, cut up like this. `list`: which of those in the picture, or in the shadow.
struct Draw {
    rock: usize,
    cuts: usize,
    list: Range<u32>,
}

/// A rock with a shadow of its own.
struct Slot {
    rock: usize,
    kind: usize,
    /// For which lamp its picture was drawn, if there is one.
    lamp: Option<V3>,
    /// What there is to draw, and which triangles that means.
    draws: Vec<Draw>,
    list: Buffer,
}

pub struct Outcrops {
    list: Arc<[Outcrop]>,
    /// So near a rock has to be to need its finest form.
    fine: f32,
    middle: [f32; 2],
    rocks: Vec<Rock>,
    /// Which rock is being broken, and into which form.
    breaking: Option<(usize, usize, Breaking)>,
    /// What is in the picture: which triangles, and how each of their sides is cut (`cut`). Then for which picture that is,
    /// and how it is drawn.
    chosen: Vec<u32>,
    picture: Buffer,
    seen: Option<(V3, f32, [V3; 4], f32)>,
    draws: Vec<Draw>,
    /// All ways to cut a triangle: the points, their order, and which of both belong to each.
    points: Buffer,
    order: Buffer,
    cuts: Vec<(Range<u32>, i32)>,
    /// Of what all rocks do to the light, and of the triangles of one.
    pub layout: BindGroupLayout,
    pub own: BindGroupLayout,
    dark: [TextureView; DARK],
    sand: Texture,
    beside: Buffer,
    group: BindGroup,
    lamps: [(Buffer, BindGroup); DARK],
    pipeline: RenderPipeline,
    /// Of which rocks in which form there are shadows, and for which lamp each.
    slots: Vec<Slot>,
    lamp: V3,
    known: Beside,
}

/// For each point of a cut triangle: which part of the way it is to the second and to the third corner. Then for each triangle
/// one number (`cut`).
pub const LAYOUT: [VertexBufferLayout; 2] = [
    VertexBufferLayout {
        array_stride: 8,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0 => Float32x2],
    },
    VertexBufferLayout {
        array_stride: 4,
        step_mode: VertexStepMode::Instance,
        attributes: &vertex_attr_array![1 => Uint32],
    },
];

/// Into how many pieces each side of a triangle goes: `wants` tells for the way from one corner to another. All that hangs on
/// that side alone, so its neighbor cuts it at the same points, and no gap opens. Returns what `CUTS` the triangle needs, and
/// what the graphics card has to know: its number, and the three sides.
fn cut(number: u32, t: &Triangle, wants: impl Fn(V3, V3) -> f32) -> (usize, u32) {
    let [a, b, c] = t.points.map(|p| p.at);
    let sides = [(a, b), (b, c), (c, a)].map(|(p, q)| {
        let wants = wants(p, q);
        CUTS.iter().position(|n| *n as f32 >= wants).unwrap_or(CUTS.len() - 1)
    });
    let most = sides[0].max(sides[1]).max(sides[2]);
    (most, number << 12 | (0..).zip(sides).map(|(k, s)| (CUTS[s] as u32 - 1) << (4 * k)).sum::<u32>())
}

/// Puts lists for each way to cut one after the other.
fn join(rock: usize, lists: &mut [Vec<u32>; CUTS.len()], all: &mut Vec<u32>, draws: &mut Vec<Draw>) {
    for (cuts, some) in lists.iter_mut().enumerate().rev().filter(|l| !l.1.is_empty()) {
        let first = all.len() as u32;
        all.append(some);
        draws.push(Draw { rock, cuts, list: first..all.len() as u32 });
    }
}

impl Form {
    fn new(gpu: &Gpu, own: &BindGroupLayout, kind: usize, body: &Body) -> Self {
        let half = [0, 1, 2].map(|k| (body.to[k] - body.from[k]) / 2.);
        let triangles = gpu.filled("rock", BufferUsages::STORAGE, &body.triangles);
        Self {
            kind,
            group: gpu.bind("rock", own, &[triangles.as_entire_binding()]),
            triangles: body.triangles.clone(),
            balls: body.balls.clone(),
            parts: body.parts.clone(),
            middle: [0, 1, 2].map(|k| body.from[k] + half[k]),
            half,
            lift: body.lift.clone(),
            drifts: body.drifts.clone(),
        }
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
    fn new(stone: Stone, middle: [f32; 2]) -> Self {
        let half = stone.outcrop.half;
        let here = [0, 1].map(|i| stone.at[i] - middle[i]);
        Self { stone, here, radius: half[0].hypot(half[1]), form: None }
    }

    fn far(&self, eye: V3) -> f32 {
        ((self.here[0] - eye[0]).hypot(self.here[1] - eye[1]) - self.radius).max(0.)
    }
}

impl Outcrops {
    /// `module`: of `rock.wgsl`.
    pub fn new(gpu: &Gpu, module: &ShaderModule) -> Self {
        let layout = gpu.layout(
            "beside rocks",
            ShaderStages::VERTEX_FRAGMENT,
            &[Kind::Uniform, Kind::Depths, Kind::Compare, Kind::Layers],
        );
        let lamp = gpu.layout("lamp", ShaderStages::VERTEX, &[Kind::Uniform]);
        let own = gpu.layout("rock", ShaderStages::VERTEX, &[Kind::Input]);
        let (mut points, mut order, mut cuts) = (vec![], vec![], vec![]);
        for n in CUTS {
            let (base, first) = (points.len() as i32, order.len() as u32);
            let row = |j: usize| (j * (n + 1) - j * j.saturating_sub(1) / 2) as u16;
            for j in 0..=n {
                for i in 0..=n - j {
                    points.push([i as f32 / n as f32, j as f32 / n as f32]);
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
        let dark =
            gpu.texture("shade of rocks", [POINTS, POINTS, DARK as u32], TextureFormat::Depth16Unorm, usage, 1, 1);
        let usage = TextureUsages::COPY_DST | TextureUsages::TEXTURE_BINDING;
        let n = drifts::SIDE as u32;
        let sand = gpu.texture("sand beside rocks", [n, n, DARK as u32], TextureFormat::Rgba16Float, usage, 1, 1);
        let beside = gpu.buffer("beside rocks", BufferUsages::UNIFORM, std::mem::size_of::<Beside>());
        let compare = gpu.device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::LessEqual),
            ..Default::default()
        });
        let group = gpu.bind(
            "beside rocks",
            &layout,
            &[
                beside.as_entire_binding(),
                seen(&layers(&dark)),
                BindingResource::Sampler(&compare),
                seen(&layers(&sand)),
            ],
        );
        let one = |base_array_layer| {
            dark.create_view(&TextureViewDescriptor {
                dimension: Some(TextureViewDimension::D2),
                base_array_layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        let lamps = [(); DARK].map(|()| {
            let buffer = gpu.buffer("lamp", BufferUsages::UNIFORM, 64);
            let group = gpu.bind("lamp", &lamp, &[buffer.as_entire_binding()]);
            (buffer, group)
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
            list: [].into(),
            fine: FORMS[0].0,
            middle: [0.; 2],
            rocks: vec![],
            breaking: None,
            chosen: vec![],
            picture: gpu.buffer("rocks in the picture", BufferUsages::VERTEX, 1 << 16),
            seen: None,
            draws: vec![],
            points: gpu.filled("cuts", BufferUsages::VERTEX, &points),
            order: gpu.filled("cuts", BufferUsages::INDEX, &order),
            cuts,
            layout,
            own,
            dark: [0, 1, 2].map(one),
            sand,
            beside,
            group,
            lamps,
            pipeline,
            slots: vec![],
            lamp: [0.; 3],
            known: Beside::default(),
        }
    }

    pub fn group(&self) -> &BindGroup {
        &self.group
    }

    /// Goes to a place with its middle there. Gives the land its rocks.
    pub fn enter(&mut self, gpu: &Gpu, middle: [f32; 2], land: &mut Land) {
        let list = land.outcrops.clone();
        if Arc::ptr_eq(&list, &self.list) && middle == self.middle {
            land.rocks = self.tops();
            return;
        }
        (self.list, self.middle, self.fine) = (list.clone(), middle, FORMS[0].0);
        self.rocks.clear();
        self.slots.clear();
        self.breaking = None;
        self.seen = None;
        let side = land.levels[0].side();
        let round = (REACH / side).ceil() as i32;
        for (number, o) in list.iter().enumerate() {
            for k in 0..(2 * round + 1).pow(2) {
                let by = [k % (2 * round + 1) - round, k / (2 * round + 1) - round];
                let at = [0, 1].map(|i| o.at[i] + by[i] as f32 * side);
                // the same one comes again only after some of these rounds
                let seed = (by[0] + by[1] * 2).rem_euclid(4) as u32;
                let id = [0, number as i32, by[0], by[1]];
                let rock = Rock::new(Stone { id, number, seed, outcrop: *o, at }, middle);
                if rock.here[0].hypot(rock.here[1]) < REACH.min(o.top * SEEN) && !gone(by) {
                    self.rocks.push(rock);
                }
            }
        }
        self.break_all(gpu, land);
        land.rocks = self.tops();
    }

    /// Other rocks stand round about now. Those that are there already stay as they are.
    pub fn follow(&mut self, stones: &[Stone]) {
        let mut old: Vec<Option<Rock>> = std::mem::take(&mut self.rocks).into_iter().map(Some).collect();
        let was: HashMap<[i32; 4], usize> =
            old.iter().enumerate().filter_map(|(i, r)| Some((r.as_ref()?.stone.id, i))).collect();
        // where each of them is in the list now
        let mut is = vec![None; old.len()];
        for stone in stones {
            let k = was.get(&stone.id).copied();
            let rock = k.and_then(|k| old[k].take()).unwrap_or_else(|| Rock::new(*stone, self.middle));
            if let Some(k) = k {
                is[k] = Some(self.rocks.len());
            }
            self.rocks.push(rock);
        }
        self.breaking = self.breaking.take().and_then(|(rock, kind, b)| Some((is[rock]?, kind, b)));
        self.slots = std::mem::take(&mut self.slots)
            .into_iter()
            .map(|mut s| {
                match is[s.rock] {
                    Some(rock) => {
                        s.rock = rock;
                        s.draws.iter_mut().for_each(|d| d.rock = rock);
                    }
                    // another one has to take its place
                    None => s.rock = usize::MAX,
                }
                s
            })
            .collect();
        self.draws.clear();
        self.seen = None;
        // it is not the list of a land any more. And they should not be finer than the land around them
        (self.list, self.fine) = ([].into(), 230.);
    }

    /// The rocks as a camera needs them, for another land.
    pub fn give(&self, land: &mut Land) {
        land.rocks = self.tops();
    }

    /// Into which form a rock should be broken now, if it is not fine enough. Who has been closer sees no harm in having it
    /// finer.
    fn wants(&self, r: &Rock, eye: V3) -> Option<usize> {
        let far = r.far(eye);
        let near = |k: usize| if k == 0 { self.fine } else { FORMS[k].0 };
        let kind = (0..FORMS.len()).position(|k| far < near(k)).unwrap_or(FORMS.len() - 1);
        r.form.as_ref().is_none_or(|f| f.kind > kind).then_some(kind)
    }

    fn begin(&self, rock: usize, kind: usize, land: &Land) -> Breaking {
        let s = &self.rocks[rock].stone;
        rocks::breaking(s.outcrop, s.number, s.seed, s.at, FORMS[kind].1, self.middle, &land.whole())
    }

    /// All of them, as they are seen from the middle.
    fn break_all(&mut self, gpu: &Gpu, land: &Land) {
        let wanted: Vec<(usize, usize)> =
            self.rocks.iter().enumerate().filter_map(|(i, r)| Some((i, self.wants(r, [0.; 3])?))).collect();
        // far away the same ones come again and again
        let mut known: HashMap<(usize, u32), usize> = HashMap::new();
        let (mut same, mut jobs) = (vec![], vec![]);
        for (i, kind) in wanted {
            let r = &self.rocks[i];
            let new = jobs.len();
            let job =
                if kind + 1 == FORMS.len() { *known.entry((r.stone.number, r.stone.seed)).or_insert(new) } else { new };
            if job == new {
                jobs.push(self.begin(i, kind, land));
            }
            same.push((i, kind, job));
        }
        let made = finish(jobs);
        let mut first: Vec<Option<[f32; 2]>> = vec![None; made.len()];
        for (i, kind, job) in same {
            let at = self.rocks[i].stone.at;
            let from = *first[job].get_or_insert(at);
            let body = &made[job];
            if at == from {
                self.rocks[i].form = Some(Form::new(gpu, &self.own, kind, body));
            } else {
                self.rocks[i].form =
                    Some(Form::new(gpu, &self.own, kind, &body.moved([0, 1].map(|k| at[k] - from[k]))));
            }
        }
    }

    /// Goes on with one that has come near. Whether it is done.
    fn go_on(&mut self, gpu: &Gpu, land: &Land, eye: V3) -> bool {
        let (rock, kind, mut breaking) = match self.breaking.take() {
            Some(b) => b,
            None => {
                let far = |i: &usize| self.rocks[*i].far(eye);
                let next = (0..self.rocks.len())
                    .filter(|i| self.wants(&self.rocks[*i], eye).is_some())
                    .min_by(|a, b| far(a).total_cmp(&far(b)));
                let Some(i) = next else { return false };
                let Some(kind) = self.wants(&self.rocks[i], eye) else { return false };
                (i, kind, self.begin(i, kind, land))
            }
        };
        match breaking.go_on(PIECES) {
            Some(body) => {
                self.rocks[rock].form = Some(Form::new(gpu, &self.own, kind, &body));
                true
            }
            None => {
                self.breaking = Some((rock, kind, breaking));
                false
            }
        }
    }

    /// Finds out which triangles are in the picture, and how finely each has to be cut there. That is done here one by one,
    /// as it spares the graphics card seven of eight: those that look away, those beside the picture, and all the cuts that
    /// a triangle far away got because of a near one. Returns how far away the nearest is.
    fn look(&mut self, gpu: &Gpu, near: &[usize], eye: V3, planes: &[V3; 4], pixel: f32) -> f32 {
        let mut nearest = REACH;
        self.draws.clear();
        self.chosen.clear();
        let mut lists: [Vec<u32>; CUTS.len()] = Default::default();
        let mut parts: Vec<(f32, &Part)> = vec![];
        let less = |a: V3, b: V3| [0, 1, 2].map(|k| a[k] - b[k]);
        for i in near {
            let Some(form) = &self.rocks[*i].form else { continue };
            // whether a box, or more than that, reaches into the picture, or will as soon as the eye has moved a little
            let seen = |middle: V3, half: V3, more: f32| {
                let to = less(middle, eye);
                let more = more + (MOVED + TURNED) * dot(to, to).sqrt();
                planes.iter().all(|n| (0..3).map(|k| n[k] * to[k] + n[k].abs() * half[k]).sum::<f32>() > -more)
            };
            if !seen(form.middle, form.half, 1.) {
                continue;
            }
            parts.clear();
            for p in &form.parts {
                let out = [0, 1, 2].map(|k| ((p.middle[k] - eye[k]).abs() - p.half[k]).max(0.));
                let far = dot(out, out).sqrt().max(0.3);
                // stones smaller than a pixel only flicker
                if p.largest * 1.1 > 0.6 * far * pixel && seen(p.middle, p.half, 0.1 * p.largest) {
                    parts.push((far, p));
                }
            }
            // what stands in front hides the rest, if it comes first
            parts.sort_by(|a, b| a.0.total_cmp(&b.0));
            nearest = parts.first().map_or(nearest, |p| p.0.min(nearest));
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
                    if 2. * ball.radius <= (far - ball.radius) * pixel * PIXELS {
                        lists[0].push(number << 12);
                        continue;
                    }
                    let (cuts, what) = cut(number, &form.triangles[number as usize], |p, q| {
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
            join(*i, &mut lists, &mut self.chosen, &mut self.draws);
        }
        let size = std::mem::size_of_val(&self.chosen[..]);
        if size as u64 > self.picture.size() {
            self.picture = gpu.buffer("rocks in the picture", BufferUsages::VERTEX, size.next_power_of_two());
        }
        gpu.queue.write_buffer(&self.picture, 0, bytemuck::cast_slice(&self.chosen));
        nearest
    }

    /// Breaks the rocks that come near, and finds out which triangles to draw. `pixel`: how much of the view one takes, in
    /// radians.
    pub fn choose(&mut self, gpu: &Gpu, land: &mut Land, eye: V3, planes: &[V3; 4], pixel: f32, lamp: V3) {
        if self.go_on(gpu, land, eye) {
            land.rocks = self.tops();
            self.seen = None;
        }
        let mut near: Vec<usize> = (0..self.rocks.len()).collect();
        near.sort_by(|a, b| self.rocks[*a].far(eye).total_cmp(&self.rocks[*b].far(eye)));
        // as long as the eye hardly moves or turns that stays the same
        let still = self.seen.is_some_and(|(from, by, before, size)| {
            let off = |a: V3, b: V3| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
            off(from, eye) < MOVED * by
                && planes.iter().zip(before).all(|(a, b)| off(*a, b) < TURNED)
                && (pixel / size - 1.).abs() < 0.02
        });
        if !still {
            let by = self.look(gpu, &near, eye, planes, pixel);
            self.seen = Some((eye, by, *planes, pixel));
        }

        // ───── whose shadows ─────
        let some: Vec<(usize, usize)> = (near.iter())
            .filter(|i| self.rocks[**i].far(eye) < 1700.)
            .filter_map(|i| Some((*i, self.rocks[*i].form.as_ref()?.kind)))
            .take(DARK)
            .collect();
        self.lamp = lamp;
        self.slots.truncate(some.len());
        for (k, (rock, kind)) in some.into_iter().enumerate() {
            if self.slots.get(k).is_some_and(|s| (s.rock, s.kind) == (rock, kind)) {
                continue;
            }
            let Some(form) = &self.rocks[rock].form else { continue };
            let d = &form.drifts;
            gpu.patch(&self.sand, k as u32, d.n as u32, bytemuck::cast_slice(&d.map));
            let side = drifts::SIDE as f32;
            self.known.wide[k] = [d.more.from[0], d.more.from[1], 1. / (d.cell * side), (d.n as f32 - 0.5) / side];
            // one point of the picture, in meters
            let point = 2. * form.half.into_iter().fold(0., f32::max) / POINTS as f32;
            let mut lists: [Vec<u32>; CUTS.len()] = Default::default();
            for p in form.parts.iter().filter(|p| p.largest > 2. * point) {
                for number in p.first..p.first + p.count {
                    let (cuts, what) = cut(number, &form.triangles[number as usize], |p, q| {
                        let long = (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f32>();
                        if kind == 0 && long > 1.5 * 1.5 {
                            2.
                        } else {
                            1.
                        }
                    });
                    lists[cuts].push(what);
                }
            }
            let (mut list, mut draws) = (vec![], vec![]);
            join(rock, &mut lists, &mut list, &mut draws);
            let list = gpu.filled("rock in its shadow", BufferUsages::VERTEX, &list);
            let slot = Slot { rock, kind, lamp: None, draws, list };
            if k < self.slots.len() {
                self.slots[k] = slot;
            } else {
                self.slots.push(slot);
            }
        }
    }

    /// For the camera: how high above the sand the rocks close by reach.
    fn tops(&self) -> Vec<Raster> {
        let near = self.rocks.iter().filter_map(|r| r.form.as_ref()).filter(|f| f.kind < 2);
        near.map(|f| f.lift.moved(self.middle)).collect()
    }

    /// How many triangles are in the picture, and in how many steps they are drawn.
    pub fn count(&self) -> [usize; 2] {
        [self.draws.iter().map(|d| d.list.len() * CUTS[d.cuts].pow(2)).sum(), self.draws.len()]
    }

    /// Looks at them from the lamp: at once where a shadow would be missing or clearly wrong, and else at one of them a
    /// frame, as long as the lamp moves.
    pub fn shade(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder) {
        let off = |s: &Slot| match s.lamp {
            Some(l) => (0..3).map(|k| (l[k] - self.lamp[k]).abs()).fold(0., f32::max),
            None => 9.,
        };
        let most = self.slots.iter().map(off).fold(0., f32::max);
        if most <= 6e-4 && self.known.many[0] == self.slots.len() as f32 {
            return;
        }
        let to = unit(self.lamp.map(|v| -v));
        let right = unit(cross(to, [0., 0., 1.]));
        let up = cross(right, to);
        let four = |v: V3, w: f32| [v[0], v[1], v[2], w];
        let mut now: Vec<usize> = (0..self.slots.len()).filter(|k| off(&self.slots[*k]) > 0.02).collect();
        if now.is_empty() && most > 6e-4 {
            now.extend(self.slots.iter().position(|s| off(s) == most));
        }
        for k in now {
            let slot = &self.slots[k];
            let Some(form) = &self.rocks[slot.rock].form else { continue };
            let reach = |w: V3| (0..3).map(|k| w[k].abs() * form.half[k]).sum::<f32>();
            let half = reach(right).max(reach(up)).max(reach(to)) + 1.;
            let lamp = [four(form.middle, 1. / half), four(right, 0.), four(up, 0.), four(to, 0.)];
            self.known.boxes[k] = lamp;
            gpu.queue.write_buffer(&self.lamps[k].0, 0, bytemuck::cast_slice(&lamp));
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("shade of rocks"),
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.dark[k],
                    depth_ops: Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.lamps[k].1, &[]);
            self.run(&mut pass, &slot.draws, &slot.list);
            drop(pass);
            self.slots[k].lamp = Some(self.lamp);
        }
        self.known.many = [self.slots.len() as f32, 0., 0., 0.];
        gpu.queue.write_buffer(&self.beside, 0, bytemuck::bytes_of(&self.known));
    }

    fn run(&self, pass: &mut RenderPass, draws: &[Draw], list: &Buffer) {
        pass.set_vertex_buffer(0, self.points.slice(..));
        pass.set_vertex_buffer(1, list.slice(..));
        pass.set_index_buffer(self.order.slice(..), IndexFormat::Uint16);
        for d in draws {
            let Some(form) = &self.rocks[d.rock].form else { continue };
            pass.set_bind_group(1, &form.group, &[]);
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
    use crate::places::Which;
    use crate::scene::load;

    /// How much there is of it, and how long it takes to break it.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_much() {
        for which in [Which::Pan, Which::Star] {
            let land = load(which);
            let list = land.outcrops.clone();
            for (_, finest) in FORMS.into_iter().rev() {
                let t = std::time::Instant::now();
                let (mut most, mut all, mut parts, mut longest) = (0, 0, 0, 0f32);
                for (i, o) in list.iter().enumerate() {
                    let mut breaking = rocks::breaking(*o, i, 0, o.at, finest, o.at, &land);
                    let b = loop {
                        let t = std::time::Instant::now();
                        let b = breaking.go_on(PIECES);
                        longest = longest.max(t.elapsed().as_secs_f32() * 1000.);
                        if let Some(b) = b {
                            break b;
                        }
                    };
                    most = most.max(b.triangles.len());
                    all += b.triangles.len();
                    parts += b.parts.len();
                }
                let each = t.elapsed().as_secs_f32() * 1000. / list.len() as f32;
                let n = list.len();
                println!(
                    "{finest:4.1} m: {:6} triangles, at most {most:6}; {:5} blocks; {each:.0} ms, {longest:.1} at once",
                    all / n,
                    parts / n
                );
            }
        }
    }
}
