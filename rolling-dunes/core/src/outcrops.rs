//! Draws the rocks (`rocks.rs`), and what they do to the light. From near by they are whole blocks, whose triangles are cut
//! up finely enough that their edges can be ragged; the farther away, the fewer and larger the blocks.

use crate::gpu::*;
use crate::land::Land;
use crate::lens::{cross, dot, unit, V3};
use crate::places::Which;
use crate::rocks::{self, Body, Breaking, Corner, Outcrop, Part};
use std::collections::HashMap;
use std::ops::Range;
use wgpu::*;

/// Farther away than this, in meters, nobody sees them for the haze.
const REACH: f32 = 5000.;
/// How near a rock has to be for blocks no smaller than this, in meters.
const FORMS: [(f32, f32); 4] = [(300., 0.), (800., 1.7), (1700., 3.4), (REACH, 6.)];
/// So many have shadows of their own, of so many points each way.
const DARK: usize = 3;
const POINTS: u32 = 2048;
/// Points along the side of the picture of the sky that they leave.
const FREE: usize = 128;
/// Triangles can be cut into so many along each side.
const CUTS: [usize; 7] = [1, 2, 3, 4, 6, 8, 12];
/// A side of a triangle takes about so many pixels.
const PIXELS: f32 = 26.;
/// How much of a rock is broken in one frame, in pieces of about 0.2 ms.
const PIECES: usize = 10;

struct Form {
    kind: usize,
    corners: Buffer,
    parts: Vec<Part>,
    middle: V3,
    half: V3,
    body: Body,
}

/// One rock. The land goes round, and where it begins anew the rocks are others.
struct Rock {
    number: usize,
    seed: u32,
    /// Where it is on the land, and against the middle of everything.
    at: [f32; 2],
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

/// Some triangles of a rock, cut up like this.
struct Draw {
    rock: usize,
    cuts: usize,
    far: f32,
    triangles: Range<u32>,
}

/// A rock with a shadow of its own.
struct Slot {
    rock: usize,
    kind: usize,
    /// For which lamp its picture was drawn, if there is one.
    lamp: Option<V3>,
    /// What there is to draw: how it is cut, and which triangles.
    draws: Vec<(usize, Range<u32>)>,
}

pub struct Outcrops {
    list: &'static [Outcrop],
    middle: [f32; 2],
    rocks: Vec<Rock>,
    /// Which rock is being broken, and into which form.
    breaking: Option<(usize, usize, Breaking)>,
    draws: Vec<Draw>,
    /// All ways to cut a triangle: the points, their order, and which of both belong to each.
    points: Buffer,
    order: Buffer,
    cuts: Vec<(Range<u32>, i32)>,
    pub layout: BindGroupLayout,
    dark: [TextureView; DARK],
    free: Texture,
    beside: Buffer,
    group: BindGroup,
    lamps: [(Buffer, BindGroup); DARK],
    pipeline: RenderPipeline,
    /// Of which rocks in which form there are shadows, and for which lamp each.
    slots: Vec<Slot>,
    lamp: V3,
    known: Beside,
}

/// How the corners of a triangle are laid out: which part of the way each point is to the second and to the third corner; then
/// one after the other from the same buffer what `Corner` holds, three of them for each triangle.
pub const LAYOUT: [VertexBufferLayout; 2] = {
    const SIZE: u64 = std::mem::size_of::<Corner>() as u64;
    const A: [VertexAttribute; 1] = vertex_attr_array![0 => Float32x2];
    const fn at(shader_location: u32, corner: u64, offset: u64, format: VertexFormat) -> VertexAttribute {
        VertexAttribute { shader_location, offset: corner * SIZE + offset, format }
    }
    use VertexFormat::{Float32x3, Snorm8x4, Uint32};
    const B: [VertexAttribute; 9] = [
        at(1, 0, 0, Float32x3),
        at(2, 0, 12, Snorm8x4),
        at(3, 1, 0, Float32x3),
        at(4, 1, 12, Snorm8x4),
        at(5, 2, 0, Float32x3),
        at(6, 2, 12, Snorm8x4),
        at(7, 0, 16, Snorm8x4),
        at(8, 0, 20, Snorm8x4),
        at(9, 0, 24, Uint32),
    ];
    [
        VertexBufferLayout { array_stride: 8, step_mode: VertexStepMode::Vertex, attributes: &A },
        VertexBufferLayout { array_stride: 3 * SIZE, step_mode: VertexStepMode::Instance, attributes: &B },
    ]
};

impl Form {
    fn new(gpu: &Gpu, kind: usize, body: &Body) -> Self {
        let half = [0, 1, 2].map(|k| (body.to[k] - body.from[k]) / 2.);
        Self {
            kind,
            corners: gpu.filled("rock", BufferUsages::VERTEX, &body.corners),
            parts: body.parts.clone(),
            middle: [0, 1, 2].map(|k| body.from[k] + half[k]),
            half,
            // the corners are needed only over there
            body: Body { corners: vec![], parts: vec![], from: body.from, to: body.to, tops: body.tops.clone() },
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
    fn far(&self, eye: V3) -> f32 {
        ((self.here[0] - eye[0]).hypot(self.here[1] - eye[1]) - self.radius).max(0.)
    }
}

impl Outcrops {
    /// `module`: of `rock.wgsl`.
    pub fn new(gpu: &Gpu, module: &ShaderModule) -> Self {
        let layout = gpu.layout(
            "beside rocks",
            ShaderStages::FRAGMENT,
            &[Kind::Uniform, Kind::Depths, Kind::Compare, Kind::Layers],
        );
        let own = gpu.layout("lamp", ShaderStages::VERTEX, &[Kind::Uniform]);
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
        let n = FREE as u32;
        let free = gpu.texture("sky beside rocks", [n, n, DARK as u32], TextureFormat::R8Unorm, usage, 1, 1);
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
                seen(&layers(&free)),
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
            let group = gpu.bind("lamp", &own, &[buffer.as_entire_binding()]);
            (buffer, group)
        });
        let pipeline = gpu.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("shade of rocks"),
            layout: Some(&gpu.pipeline_layout("shade of rocks", &[&own])),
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
            list: &[],
            middle: [0.; 2],
            rocks: vec![],
            breaking: None,
            draws: vec![],
            points: gpu.filled("cuts", BufferUsages::VERTEX, &points),
            order: gpu.filled("cuts", BufferUsages::INDEX, &order),
            cuts,
            layout,
            dark: [0, 1, 2].map(one),
            free,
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
    pub fn enter(&mut self, gpu: &Gpu, which: Which, middle: [f32; 2], land: &mut Land) {
        let list = rocks::of(which);
        if std::ptr::eq(list, self.list) && middle == self.middle {
            land.rocks = self.tops(land);
            return;
        }
        (self.list, self.middle) = (list, middle);
        self.rocks.clear();
        self.slots.clear();
        self.breaking = None;
        let side = land.levels[0].side();
        let round = (REACH / side).ceil() as i32;
        for (number, o) in list.iter().enumerate() {
            for k in 0..(2 * round + 1).pow(2) {
                let by = [k % (2 * round + 1) - round, k / (2 * round + 1) - round];
                let at = [0, 1].map(|i| o.at[i] + by[i] as f32 * side);
                let here = [0, 1].map(|i| at[i] - middle[i]);
                let radius = o.half[0].hypot(o.half[1]);
                // the same one comes again only after some of these rounds
                let seed = (by[0] + by[1] * 2).rem_euclid(4) as u32;
                let chance = (by[0] * 31 + by[1] * 17).rem_euclid(997) as u32;
                // the same rock again would be noticed, and so would another one on every such spot
                let gone = by != [0, 0] && (chance.wrapping_mul(2_654_435_761) >> 16) % 100 < 35;
                if here[0].hypot(here[1]) < REACH && !gone {
                    self.rocks.push(Rock { number, seed, at, here, radius, form: None });
                }
            }
        }
        self.break_all(gpu, land);
        land.rocks = self.tops(land);
    }

    /// Into which form a rock should be broken now, if it is not fine enough. Who has been closer sees no harm in having it
    /// finer.
    fn wants(r: &Rock, eye: V3) -> Option<usize> {
        let far = r.far(eye);
        let kind = FORMS.iter().position(|f| far < f.0).unwrap_or(FORMS.len() - 1);
        r.form.as_ref().is_none_or(|f| f.kind > kind).then_some(kind)
    }

    fn begin(&self, rock: usize, kind: usize, land: &Land) -> Breaking {
        let r = &self.rocks[rock];
        rocks::breaking(self.list, r.number, r.seed, r.at, FORMS[kind].1, self.middle, land)
    }

    /// All of them, as they are seen from the middle.
    fn break_all(&mut self, gpu: &Gpu, land: &Land) {
        let wanted: Vec<(usize, usize)> =
            self.rocks.iter().enumerate().filter_map(|(i, r)| Some((i, Self::wants(r, [0.; 3])?))).collect();
        // far away the same ones come again and again
        let mut known: HashMap<(usize, u32), usize> = HashMap::new();
        let (mut same, mut jobs) = (vec![], vec![]);
        for (i, kind) in wanted {
            let r = &self.rocks[i];
            let new = jobs.len();
            let job = if kind + 1 == FORMS.len() { *known.entry((r.number, r.seed)).or_insert(new) } else { new };
            if job == new {
                jobs.push(self.begin(i, kind, land));
            }
            same.push((i, kind, job));
        }
        let made = finish(jobs);
        let mut first: Vec<Option<[f32; 2]>> = vec![None; made.len()];
        for (i, kind, job) in same {
            let at = self.rocks[i].at;
            let from = *first[job].get_or_insert(at);
            let body = &made[job];
            if at == from {
                self.rocks[i].form = Some(Form::new(gpu, kind, body));
            } else {
                self.rocks[i].form = Some(Form::new(gpu, kind, &body.moved([0, 1].map(|k| at[k] - from[k]))));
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
                    .filter(|i| Self::wants(&self.rocks[*i], eye).is_some())
                    .min_by(|a, b| far(a).total_cmp(&far(b)));
                let Some(i) = next else { return false };
                let Some(kind) = Self::wants(&self.rocks[i], eye) else { return false };
                (i, kind, self.begin(i, kind, land))
            }
        };
        match breaking.go_on(PIECES) {
            Some(body) => {
                self.rocks[rock].form = Some(Form::new(gpu, kind, &body));
                true
            }
            None => {
                self.breaking = Some((rock, kind, breaking));
                false
            }
        }
    }

    /// Breaks the rocks that come near, and finds out which triangles to draw. `pixel`: how much of the view one takes, in
    /// radians.
    pub fn choose(&mut self, gpu: &Gpu, land: &mut Land, eye: V3, planes: &[V3; 4], pixel: f32, lamp: V3) {
        if self.go_on(gpu, land, eye) {
            land.rocks = self.tops(land);
        }
        // ───── what is in the picture ─────
        self.draws.clear();
        let mut near: Vec<usize> = (0..self.rocks.len()).collect();
        near.sort_by(|a, b| self.rocks[*a].far(eye).total_cmp(&self.rocks[*b].far(eye)));
        for i in &near {
            let Some(form) = &self.rocks[*i].form else { continue };
            let to = [0, 1, 2].map(|k| form.middle[k] - eye[k]);
            let seen = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * (form.half[k] + 1.)).sum::<f32>() > 0.;
            if !planes.iter().all(seen) {
                continue;
            }
            let start = self.draws.len();
            for p in &form.parts {
                let to = [0, 1, 2].map(|k| p.middle[k] - eye[k]);
                // chips can stand out a little
                let more = 0.1 * p.largest;
                let seen = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * (p.half[k] + more)).sum::<f32>() > 0.;
                if !planes.iter().all(seen) {
                    continue;
                }
                let out = [0, 1, 2].map(|k| (to[k].abs() - p.half[k]).max(0.));
                let far = dot(out, out).sqrt().max(0.3);
                // stones smaller than a pixel only flicker
                if p.largest * 1.1 < 0.6 * far * pixel {
                    continue;
                }
                let wants = p.side / (far * pixel * PIXELS);
                let cuts = CUTS.iter().position(|n| *n as f32 >= wants).unwrap_or(CUTS.len() - 1);
                match self.draws.last_mut() {
                    // a few that nobody sees cost less than another call
                    Some(d) if d.rock == *i && d.cuts == cuts && p.first < d.triangles.end + 60 => {
                        d.triangles.end = p.first + p.count;
                        d.far = d.far.min(far);
                    }
                    _ => self.draws.push(Draw { rock: *i, cuts, far, triangles: p.first..p.first + p.count }),
                }
            }
            // what stands in front hides the rest, if it comes first
            self.draws[start..].sort_by(|a, b| a.far.total_cmp(&b.far));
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
            let middle = self.middle;
            let open = form.body.open(FREE, |x, y| land.height(x + middle[0], y + middle[1]));
            gpu.fill(&self.free, k as u32, &[&open]);
            // one point of the picture, in meters
            let point = 2. * form.half.into_iter().fold(0., f32::max) / POINTS as f32;
            let mut draws: Vec<(usize, Range<u32>)> = vec![];
            for p in form.parts.iter().filter(|p| p.largest > 2. * point) {
                let cuts = usize::from(kind == 0 && p.side > 1.5);
                match draws.last_mut() {
                    Some(d) if d.0 == cuts && d.1.end == p.first => d.1.end = p.first + p.count,
                    _ => draws.push((cuts, p.first..p.first + p.count)),
                }
            }
            let slot = Slot { rock, kind, lamp: None, draws };
            if k < self.slots.len() {
                self.slots[k] = slot;
            } else {
                self.slots.push(slot);
            }
        }
    }

    /// For the camera: how high above the sand the rocks close by reach.
    fn tops(&self, land: &Land) -> Vec<rocks::Raster> {
        let near = self.rocks.iter().filter_map(|r| r.form.as_ref()).filter(|f| f.kind < 2);
        near.map(|f| f.body.lift(self.middle, |x, y| land.height(x, y))).collect()
    }

    /// How many triangles are in the picture, and in how many steps they are drawn.
    pub fn count(&self) -> [usize; 2] {
        [self.draws.iter().map(|d| d.triangles.len() * CUTS[d.cuts].pow(2)).sum(), self.draws.len()]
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
            let t = &form.body.tops;
            self.known.wide[k] = [t.from[0], t.from[1], 1. / (t.n[0] as f32 * t.cell), 0.];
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
            self.ready(&mut pass);
            pass.set_vertex_buffer(1, form.corners.slice(..));
            for (cuts, triangles) in &slot.draws {
                let (order, base) = &self.cuts[*cuts];
                pass.draw_indexed(order.clone(), *base, triangles.clone());
            }
            drop(pass);
            self.slots[k].lamp = Some(self.lamp);
        }
        self.known.many = [self.slots.len() as f32, 0., 0., 0.];
        gpu.queue.write_buffer(&self.beside, 0, bytemuck::bytes_of(&self.known));
    }

    fn ready(&self, pass: &mut RenderPass) {
        pass.set_vertex_buffer(0, self.points.slice(..));
        pass.set_index_buffer(self.order.slice(..), IndexFormat::Uint16);
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        self.ready(pass);
        let mut last = usize::MAX;
        for d in &self.draws {
            let Some(form) = &self.rocks[d.rock].form else { continue };
            if last != d.rock {
                pass.set_vertex_buffer(1, form.corners.slice(..));
                last = d.rock;
            }
            let (order, base) = &self.cuts[d.cuts];
            pass.draw_indexed(order.clone(), *base, d.triangles.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::load;

    /// How much there is of it, and how long it takes to break it.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_much() {
        for which in [Which::Pan, Which::Star] {
            let land = load(which);
            let list = rocks::of(which);
            for (_, finest) in FORMS.into_iter().rev() {
                let t = std::time::Instant::now();
                let (mut most, mut all, mut parts, mut longest) = (0, 0, 0, 0f32);
                for (i, o) in list.iter().enumerate() {
                    let mut breaking = rocks::breaking(list, i, 0, o.at, finest, o.at, &land);
                    let b = loop {
                        let t = std::time::Instant::now();
                        let b = breaking.go_on(PIECES);
                        longest = longest.max(t.elapsed().as_secs_f32() * 1000.);
                        if let Some(b) = b {
                            break b;
                        }
                    };
                    most = most.max(b.corners.len() / 3);
                    all += b.corners.len() / 3;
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
