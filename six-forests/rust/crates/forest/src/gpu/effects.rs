//! Everything that moves through the air: rain and its splashes, drips from the trees, snow, blown leaves, fireflies
//! and lightning. The CPU only says how much there is of each. Where every single one is, a compute shader works out
//! from random numbers and the time; see falling.wgsl.
use super::{
    common::{Common, View},
    kit::{Gpu, HDR, Raster, Slot, over_all},
    textures::Materials,
};
use crate::engine::Step;
use grow::noise::Rng;
use wgpu::{
    BindGroup, BindGroupLayout, BlendComponent, BlendFactor, Buffer, BufferUsages, CommandEncoder, ComputePipeline,
    RenderPass, RenderPipeline, ShaderModule, TextureView, VertexAttribute, VertexBufferLayout, VertexStepMode,
};

pub struct Effects {
    /// In the order they are drawn.
    layers: Vec<Layer>,
    lightning: RenderPipeline,
    /// The triangles of the last bolt, and the number of their corners.
    bolt: Option<(Buffer, u32)>,
    leaves: BindGroup,
    behind: BindGroupLayout,
}

/// One kind of thing in the air.
struct Layer {
    /// The share of it that is there right now, 0 to 1.
    share: fn(&Step) -> f32,
    pipeline: RenderPipeline,
    /// `None` if a single shader draws them all over the whole picture.
    specks: Option<Specks>,
}

/// Things drawn one by one, each on a small flat patch.
struct Specks {
    count: u32,
    /// Picks out those that can be seen.
    find: ComputePipeline,
    group: BindGroup,
    /// The ones it found, as `Speck` in falling.wgsl, and the draw call for them, as `List`.
    seen: Buffer,
    list: Buffer,
}

impl Effects {
    /// `quality` is the share of drops and flakes that this machine can manage.
    pub fn new(gpu: &Gpu, materials: &Materials, quality: f32) -> Self {
        let behind = gpu.layout("behind", &[Slot::Raw]);
        let maker = Maker { gpu, layouts: [&materials.plants_layout, &behind], quality };
        let layers = maker.layers();
        let corner = VertexBufferLayout {
            array_stride: size_of::<[f32; 3]>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
        };
        let lightning = maker.pipeline(&gpu.shader("bolt", &[]), ["vs_bolt", "fs_bolt"], &[corner]);
        Effects { layers, lightning, bolt: None, leaves: materials.plants.clone(), behind }
    }

    /// What `draw` needs to know about the picture: `water` holds the distance of everything solid.
    pub fn behind(&self, gpu: &Gpu, water: &TextureView) -> BindGroup {
        gpu.bind("behind", &self.behind, &[wgpu::BindingResource::TextureView(water)])
    }

    /// Finds everything that can be seen.
    pub fn update(&mut self, gpu: &Gpu, enc: &mut CommandEncoder, common: &Common, step: &Step) {
        if let Some(corners) = &step.bolt {
            let buffer = gpu.buffer("bolt", bytemuck::cast_slice(corners), BufferUsages::VERTEX);
            self.bolt = Some((buffer, corners.len() as u32));
        }
        let mut pass = enc.begin_compute_pass(&Default::default());
        pass.set_bind_group(0, common.full(), &[Common::offset(View::Picture)]);
        for layer in &self.layers {
            let count = layer.count(step);
            if let Some(specks) = layer.specks.as_ref().filter(|_| count > 0) {
                specks.find(gpu, &mut pass, count);
            }
        }
    }

    /// Draws all of it over the picture, back to front. Bind group 0 must be set.
    pub fn draw(&self, pass: &mut RenderPass, behind: &BindGroup, step: &Step) {
        pass.set_bind_group(1, &self.leaves, &[]);
        pass.set_bind_group(2, behind, &[]);
        if let Some((corners, count)) = self.bolt.as_ref().filter(|_| step.show_bolt) {
            pass.set_pipeline(&self.lightning);
            pass.set_vertex_buffer(0, corners.slice(..));
            pass.draw(0..*count, 0..1);
        }
        for layer in self.layers.iter().filter(|layer| layer.count(step) > 0) {
            pass.set_pipeline(&layer.pipeline);
            if let Some(specks) = &layer.specks {
                pass.set_vertex_buffer(0, specks.seen.slice(..));
                pass.draw_indirect(&specks.list, 0);
            } else {
                pass.draw(0..3, 0..1);
            }
        }
    }
}

impl Layer {
    /// How many there are right now. What covers the whole picture is there once or not at all.
    fn count(&self, step: &Step) -> u32 {
        let most = self.specks.as_ref().map_or(1, |specks| specks.count);
        (most as f32 * (self.share)(step)) as u32
    }
}

impl Specks {
    /// Goes through the first `count` of them.
    fn find(&self, gpu: &Gpu, pass: &mut wgpu::ComputePass, count: u32) {
        const CORNERS: u32 = 6;
        gpu.queue.write_buffer(&self.list, 0, bytemuck::bytes_of(&[CORNERS, 0, 0, 0, count]));
        pass.set_pipeline(&self.find);
        pass.set_bind_group(1, &self.group, &[]);
        pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
    }
}

/// Everything if there is more than a trace of it.
fn any(amount: f32) -> f32 {
    f32::from(amount > 0.01)
}

struct Maker<'a> {
    gpu: &'a Gpu,
    /// The bind group layouts that all drawing shares, after the common one.
    layouts: [&'a BindGroupLayout; 2],
    quality: f32,
}

impl Maker<'_> {
    fn layers(&self) -> Vec<Layer> {
        let shader = |name| self.gpu.shader(name, &[]);
        let (rain, snow, leaves, fireflies) = (shader("rain"), shader("snow"), shader("leaves"), shader("fireflies"));
        let drip = self.gpu.shader("rain", &["DRIP"]);

        let speck =
            VertexBufferLayout { array_stride: SPECK_SIZE, step_mode: VertexStepMode::Instance, attributes: &SPECK };
        let sprite = |shader, fs| self.pipeline(shader, ["vs_speck", fs], std::slice::from_ref(&speck));
        let (streak, splash) = (sprite(&rain, "fs_streak"), sprite(&rain, "fs_splash"));
        let flake = sprite(&snow, "fs_flakes");
        let veil = |name, fs| self.pipeline(&shader(name), ["vs_screen", fs], &[]);

        // every kind gets the next numbers in line, so the order counts
        let mut rng = Rng::new(17);
        let [near, drips, far, flakes, close_flakes, drift, blown, flies] =
            [8500.0, 1800.0, 20000.0, 70000.0, 21000.0, 3500.0, 15000.0, 650.0]
                .map(|count| self.seeds(&mut rng, count));

        let raining = |s: &Step| any(s.frame.amt_rain);
        let dripping = |s: &Step| any(s.frame.amt_drip);
        let snowing = |s: &Step| if s.snowing { s.flakes } else { 0.0 };
        let layer = |share, pipeline: &RenderPipeline, specks| Layer { share, pipeline: pipeline.clone(), specks };
        let some = |seeds, shader, entry, constants: &[_]| Some(self.specks(seeds, shader, entry, constants));
        vec![
            layer(|s| f32::from(s.frame.amt_rain > 0.02), &veil("veil", "fs_veil"), None),
            layer(raining, &streak, some(&far, &rain, "cs_rain", &[("BOX", 44.0)])),
            layer(raining, &streak, some(&near, &rain, "cs_rain", &[("BOX", 13.0)])),
            layer(raining, &splash, some(&near, &rain, "cs_splash", &[("BOX", 13.0)])),
            layer(dripping, &streak, some(&drips, &drip, "cs_rain", &[("BOX", 26.0)])),
            layer(dripping, &splash, some(&drips, &drip, "cs_splash", &[("BOX", 26.0)])),
            layer(|s| f32::from(s.snowing), &veil("flurry", "fs_flurry"), None),
            layer(snowing, &flake, some(&flakes, &snow, "cs_flakes", &[("WIDE", 56.0), ("HIGH", 24.0)])),
            layer(snowing, &flake, some(&close_flakes, &snow, "cs_flakes", &[("WIDE", 16.0), ("HIGH", 10.0)])),
            layer(|s| any(s.frame.amt_drift), &streak, some(&drift, &snow, "cs_drift", &[])),
            layer(|s| any(s.frame.amt_leaf), &sprite(&leaves, "fs_leaves"), some(&blown, &leaves, "cs_leaves", &[])),
            layer(
                |s| any(s.frame.amt_fire),
                &sprite(&fireflies, "fs_fireflies"),
                some(&flies, &fireflies, "cs_fireflies", &[]),
            ),
        ]
    }

    /// Four random numbers for each of so many things.
    fn seeds(&self, rng: &mut Rng, count: f32) -> Buffer {
        let count = (count * self.quality) as usize;
        let seeds: Vec<f32> = (0..count * 4).map(|_| rng.next() as f32).collect();
        self.gpu.buffer("seeds", bytemuck::cast_slice(&seeds), BufferUsages::STORAGE)
    }

    fn specks(&self, seeds: &Buffer, shader: &ShaderModule, entry: &str, constants: &[(&str, f64)]) -> Specks {
        let gpu = self.gpu;
        let count = seeds.size() / size_of::<[f32; 4]>() as u64;
        let seen = gpu.space("specks", count * SPECK_SIZE, BufferUsages::STORAGE | BufferUsages::VERTEX);
        let usage = BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_DST;
        let list = gpu.space("speck list", size_of::<[u32; 5]>() as u64, usage);
        let layout = gpu.layout("specks", &[Slot::Read, Slot::Write, Slot::Write]);
        Specks {
            count: count as u32,
            find: gpu.compute(entry, shader, entry, &[&layout], constants),
            group: gpu.bind("specks", &layout, &[seeds, &seen, &list].map(Buffer::as_entire_binding)),
            seen,
            list,
        }
    }

    fn pipeline(&self, shader: &ShaderModule, [vs, fs]: [&str; 2], buffers: &[VertexBufferLayout]) -> RenderPipeline {
        // they come at the end of the pass that also keeps a copy of the picture for the next frame
        self.gpu.raster(&Raster {
            vs,
            buffers,
            others: &[HDR],
            ..over_all(fs, shader, fs, &self.layouts, &[HDR], Some(over()))
        })
    }
}

/// `Speck` in falling.wgsl, as the vertex shader sees it.
const SPECK: [VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float16x4, 2 => Float16x4, 3 => Float16x4];
const SPECK_SIZE: u64 = 40;

/// Lays a colour, already multiplied by its cover, over the picture. The picture's own alpha is the blur of the lens
/// and stays as it is.
fn over() -> wgpu::BlendState {
    let part = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: wgpu::BlendOperation::Add };
    wgpu::BlendState {
        color: part(BlendFactor::One, BlendFactor::OneMinusSrcAlpha),
        alpha: part(BlendFactor::Zero, BlendFactor::One),
    }
}
