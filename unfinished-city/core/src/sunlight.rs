//! What the sun does. Two shadow maps, near and far, follow the eye in steps; a new far one is drawn a slice at a time beside the old,
//! which stays in use until the new one is done. And light falls between towers nobody can see: broad bands that lie along the sun's
//! bearing, so that they land on walls as raking diagonals.
use crate::{gather::*, gpu::*, grove::MANY, lens::*, math::*, plan::P};
use bytemuck::{Pod, Zeroable};
use wgpu::*;

/// The side of a map in pixels, how far the near and the far one reach to either side, and how deep.
const SIDE: u32 = 2048;
const REACH: [f64; 2] = [420.0, 1900.0];
const DEEP: f64 = 2600.0;
/// Its steps are 8 cm, far less than what the surfaces keep from their own shadows.
const MAP: TextureFormat = TextureFormat::Depth16Unorm;
/// So many groups are drawn into the next far map in every frame.
const SLICE: usize = 800;
/// The side of the picture of all bands.
const BANDS: u32 = 512;

const SHADOW: &str = concat!(include_str!("shaders/table.wgsl"), include_str!("shaders/shadow.wgsl"));
const BARS: &str = concat!(include_str!("shaders/card.wgsl"), include_str!("shaders/bars.wgsl"));

/// As in shadow.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Light {
    view: M4,
    sun: [f32; 4],
    eye: [f32; 4],
}
/// How a map is, or will be, drawn: from which eye, around which point.
struct Plan {
    m: M4,
    eye: V3,
    middle: V3,
    count: usize,
}
struct Cascade {
    light: Buffer,
    group: BindGroup,
    list: Stream,
    /// What is in the map now. None once nothing in it can be used any more.
    plan: Option<Plan>,
    /// The sun has moved on a little since.
    late: bool,
}

pub struct Sunlight {
    /// The way to the sun.
    pub sun: V3,
    pub bands: TextureView,
    /// The near map, and two far ones of which `far` says which is in use.
    pub maps: [TextureView; 3],
    pub far: usize,
    cascades: [Cascade; 2],
    /// The next far map, and how much of it is there.
    job: Option<(Plan, usize)>,
    bars: Stream,
    /// The bands have to be drawn anew.
    turned: bool,
    cast: RenderPipeline,
    lay: RenderPipeline,
}

impl Sunlight {
    pub fn new(gpu: &Gpu, rows: &BindGroupLayout) -> Self {
        let light = gpu.layout(&[Slot::Uniform]);
        let bias = DepthBiasState { slope_scale: 1.6, ..Default::default() };
        let cast = gpu.pipeline(Recipe {
            name: "shadow",
            code: &gpu.shader("shadow", SHADOW),
            vertex: "cast_shadow",
            fragment: None,
            groups: [Some(&light), Some(rows), None],
            buffers: &[GROUPS],
            targets: &[],
            depth: Some(DepthStencilState { format: MAP, bias, ..ahead_of_others() }),
        });
        let format = TextureFormat::R8Unorm;
        let bars = VertexBufferLayout {
            array_stride: 28,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![0 => Float32x4, 1 => Float32x3],
        };
        let lay = gpu.pipeline(Recipe {
            name: "bands",
            code: &gpu.shader("bands", BARS),
            vertex: "lay",
            fragment: Some("shade"),
            groups: [None; 3],
            buffers: &[bars],
            targets: &[ColorTargetState { format, blend: Some(BlendState::ALPHA_BLENDING), write_mask: ColorWrites::ALL }],
            depth: None,
        });
        let cascade = || {
            let buffer = gpu.buffer(BufferUsages::UNIFORM | BufferUsages::COPY_DST, size_of::<Light>() as u64);
            let group = gpu.bind(&light, vec![buffer.as_entire_binding()]);
            Cascade { light: buffer, group, list: Stream::new(gpu, BufferUsages::VERTEX), plan: None, late: false }
        };
        Sunlight {
            sun: [0.0, 1.0, 0.0],
            bands: gpu.target([BANDS; 2], format, TextureUsages::empty()),
            maps: std::array::from_fn(|_| gpu.target([SIDE; 2], MAP, TextureUsages::empty())),
            far: 1,
            cascades: [cascade(), cascade()],
            job: None,
            bars: Stream::new(gpu, BufferUsages::VERTEX),
            turned: true,
            cast,
            lay,
        }
    }

    /// Moves the sun: bearing and height.
    pub fn shine(&mut self, [bearing, height]: P2) {
        let sun = norm([bearing.sin() * height.cos(), height.sin(), bearing.cos() * height.cos()]);
        // while it creeps the old shadows will do until the new ones are ready
        for c in &mut self.cascades {
            if dot(self.sun, sun) > 0.995 {
                c.late = true;
            } else {
                c.plan = None;
            }
        }
        (self.sun, self.turned) = (sun, true);
    }
    /// Shadows are still on their way.
    pub fn busy(&self) -> bool {
        self.job.is_some() || self.cascades.iter().any(|c| c.late)
    }
    /// From metres around this eye to both maps.
    pub fn matrices(&self, eye: V3) -> [M4; 2] {
        self.cascades.each_ref().map(|c| c.plan.as_ref().map_or([0.0; 16], |p| moved(p.m, sub(eye, p.eye))))
    }

    /// Draws whatever has to be drawn anew for this view.
    pub fn draw(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, city: &BindGroup, quads: &Buffer, faces: &mut Kind, view: &View) {
        if std::mem::take(&mut self.turned) {
            self.bands(gpu, encoder, quads);
        }
        let mut cast = |s: &Self, i: usize, map: usize, groups: std::ops::Range<usize>| {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("shadow"),
                depth_stencil_attachment: Some(depth(&s.maps[map], groups.start == 0, StoreOp::Store)),
                ..Default::default()
            });
            pass.set_pipeline(&s.cast);
            pass.set_bind_group(0, &s.cascades[i].group, &[]);
            pass.set_bind_group(1, city, &[]);
            pass.set_index_buffer(quads.slice(..), IndexFormat::Uint16);
            pass.set_vertex_buffer(0, s.cascades[i].list.0.slice(..));
            pass.draw_indexed(0..MANY as u32 * 6, 0, groups.start as u32..groups.end as u32);
        };

        let stale = |s: &Self, i: usize, far: f64| {
            let c = &s.cascades[i];
            c.late || c.plan.as_ref().is_none_or(|p| dist(middle(i, view), p.middle) > REACH[i] * far)
        };
        if self.cascades.iter().any(|c| c.plan.is_none()) {
            self.job = None;
            for (i, map) in [(0, 0), (1, self.far)] {
                let plan = self.aim(gpu, i, faces, view);
                cast(self, i, map, 0..plan.count);
                self.cascades[i].plan = Some(plan);
            }
            return;
        }
        if stale(self, 0, 0.1) {
            let plan = self.aim(gpu, 0, faces, view);
            cast(self, 0, 0, 0..plan.count);
            self.cascades[0].plan = Some(plan);
            if !self.cascades[1].late && self.job.is_none() {
                return; // one a frame is plenty
            }
        }
        if self.job.is_none() && stale(self, 1, 0.16) {
            self.job = Some((self.aim(gpu, 1, faces, view), 0));
        }
        if let Some((plan, done)) = self.job.take() {
            let (spare, next) = (3 - self.far, (done + SLICE).min(plan.count));
            cast(self, 1, spare, done..next);
            if next < plan.count {
                self.job = Some((plan, next));
            } else {
                self.cascades[1].plan = Some(plan);
                self.far = spare;
            }
        }
    }

    /// Plans a map around what lies ahead, and lists the groups that throw shadows into it.
    fn aim(&mut self, gpu: &Gpu, i: usize, faces: &mut Kind, view: &View) -> Plan {
        let (sun, reach, middle) = (self.sun, REACH[i], middle(i, view));
        let x = norm(cross([0.0, 1.0, 0.0], sun));
        let y = cross(sun, x);
        // it moves in whole pixels, so that edges do not crawl
        let texel = 2.0 * reach / SIDE as f64;
        let snap = |a: V3| round(dot(a, middle) / texel) * texel;
        let center = add(add(mul(x, snap(x)), mul(y, snap(y))), mul(sun, dot(sun, middle)));
        let to = sub(center, view.eye);
        let axes = [mul(x, 1.0 / reach), mul(y, 1.0 / reach), mul(sun, -1.0 / DEEP)];
        let mut m = [0.0; 16];
        for (r, axis) in axes.iter().enumerate() {
            for c in 0..3 {
                m[c * 4 + r] = axis[c] as f32;
            }
            m[12 + r] = -dot(*axis, to) as f32;
        }
        m[15] = 1.0;

        let sides = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)];
        let planes = sides.map(|(axis, sign)| plane(&m, axis, sign, 1.0));
        let search = Search { eye: view.eye, along: [0.0; 3], planes: &planes, least: 0.0, veil: None, order: Order::Fixed, casts: true };
        let list = faces.gather(&search);
        let c = &mut self.cascades[i];
        c.late = false;
        c.list.write(gpu, &list.groups);
        let eye = [wrap(view.eye[0], P), view.eye[1], wrap(view.eye[2], P)];
        let four = |v: V3| [v[0] as f32, v[1] as f32, v[2] as f32, 0.0];
        gpu.queue.write_buffer(&c.light, 0, bytemuck::bytes_of(&Light { view: m, sun: four(sun), eye: four(eye) }));
        Plan { m, eye: view.eye, middle, count: list.groups.len() }
    }

    fn bands(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, quads: &Buffer) {
        let (r, n) = (Rng::new(4242), BANDS as f64);
        let (k, along) = (n / P, (-self.sun[2]).atan2(-self.sun[0]));
        let mut bars: Vec<[f32; 7]> = vec![];
        for i in 0..74 {
            let (x, y) = (r.next() * n, r.next() * n);
            let (long, wide) = (r.range(240.0, 1150.0) * k, r.range(36.0, 150.0) * k);
            let (s, c) = (along + (r.next() - 0.5) * 0.05).sin_cos();
            let tone = if r.chance(0.72) { 0.0 } else { 90.0 / 255.0 };
            for copy in 0..9 {
                let (x, y) = (x + (copy / 3 - 1) as f64 * n, y + (copy % 3 - 1) as f64 * n);
                bars.push([x, y, c, s, long, wide, tone].map(|x| x as f32));
                if i % 3 == 0 {
                    let (x, y) = (x + c * long + s * wide * 0.275, y + s * long - c * wide * 0.275);
                    bars.push([x, y, c, s, long * 0.16, wide * 0.45, tone].map(|x| x as f32));
                }
            }
        }
        self.bars.write(gpu, &bars);
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("bands"),
            color_attachments: &[Some(color(&self.bands, Color::WHITE))],
            ..Default::default()
        });
        pass.set_pipeline(&self.lay);
        pass.set_index_buffer(quads.slice(..), IndexFormat::Uint16);
        pass.set_vertex_buffer(0, self.bars.0.slice(..));
        pass.draw_indexed(0..6, 0, 0..bars.len() as u32);
    }
}

/// What a map should be centred on: a good way ahead.
fn middle(i: usize, view: &View) -> V3 {
    let r = REACH[i];
    add(view.eye, [view.towards[0] * r * 0.62, view.towards[1] * r * 0.4, view.towards[2] * r * 0.62])
}
