//! The mountains past the edge of the map. Shaders shape them whenever a new world is grown, and draw them from maps of
//! what they made.
use super::{
    common::{Common, View},
    ground::Bounds,
    kit::{Gpu, Raster, Slot, draw_into, solid_in_scene},
    shapes::Shapes,
    textures::{Materials, Packer, mipped, one_level},
};
use crate::engine::Step;
use glam::{DVec3, dvec3};
use grow::{noise::Rng, small};
use std::{f64::consts::TAU, ops::Range};
use wgpu::{BindGroup, BindingResource, BufferUsages, LoadOp, RenderPipeline, Texture, TextureFormat, TextureView};

/// Texels of the maps round the horizon, and outwards.
const MAP_SIZE: (u32, u32) = (2048, 512);
/// The ring is drawn in as many pieces, each a grid of cells: a fine one that shows every crest, or a coarse one.
const SECTORS: u32 = 16;
const CELLS: [(u16, u16); 2] = [(128, 168), (64, 56)];
/// Where it begins and ends, in metres from the middle of the map (see ring.wgsl), and between which heights.
const RADII: [f64; 2] = [745.0, 5945.0];
const HEIGHTS: [f64; 2] = [-60.0, 900.0];

pub struct Mountains {
    /// Where in the endless noise those of this world lie.
    origin: wgpu::Buffer,
    /// Finds their heights, then their slopes.
    shaping: [Shaping; 2],
    slopes: Texture,
    pipeline: RenderPipeline,
    maps: BindGroup,
    sector: Shapes,
    /// Which of the grids is used.
    grid: usize,
    bounds: Vec<Bounds>,
    in_view: Vec<Range<u32>>,
}

/// A pass that fills a map.
struct Shaping {
    label: &'static str,
    pipeline: RenderPipeline,
    reads: BindGroup,
    to: TextureView,
}

impl Mountains {
    pub fn new(gpu: &Gpu, materials: &Materials) -> Self {
        let origin = gpu.space("origin", 16, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let heights = gpu.target("mountain heights", MAP_SIZE.0, MAP_SIZE.1, TextureFormat::R16Float);
        let slopes = mipped(gpu, "mountain slopes", MAP_SIZE.0, MAP_SIZE.1, 1);
        let shader = gpu.shader("peaks", &[]);
        let shaping = |label, entry, slots: &[Slot], items: &[BindingResource], to: TextureView| {
            let layout = gpu.layout(label, slots);
            let format = to.texture().format();
            let pipeline = gpu.screen(label, &shader, entry, &[&layout], format, None);
            Shaping { label, pipeline, reads: gpu.bind(label, &layout, items), to }
        };
        let height = BindingResource::TextureView(&heights);
        let both = [origin.as_entire_binding(), height.clone()];
        let rise = shaping("rise", "fs_rise", &[Slot::Uniform], &both[..1], heights.clone());
        let carve = shaping("carve", "fs_carve", &[Slot::Uniform, Slot::Tex], &both, one_level(&slopes, 0, 0));

        let layout = gpu.layout("mountains", &[Slot::Tex, Slot::Tex]);
        let slope = slopes.create_view(&Default::default());
        let pipeline = gpu.raster(&Raster {
            groups: &[&materials.ground_layout, &layout],
            buffers: &[Shapes::PLACE],
            constants: &[("SECTORS", SECTORS.into())],
            ..solid_in_scene("mountains", &gpu.shader("mountains", &[]), ["vs_mountains", "fs_mountains"])
        });
        let maps = gpu.bind("mountains", &layout, &[height, BindingResource::TextureView(&slope)]);
        Mountains {
            origin,
            shaping: [rise, carve],
            slopes,
            pipeline,
            maps,
            sector: Shapes::new(gpu, "mountains", &CELLS.map(|(round, outwards)| small::grid(round, outwards)), 3),
            grid: 0,
            bounds: (0..SECTORS).map(bounds_of).collect(),
            in_view: Vec::new(),
        }
    }

    /// `common` must have the land of that world already.
    pub fn set_world(&self, gpu: &Gpu, common: &Common, packer: &Packer, seed: u32) {
        let mut rand = Rng::new(seed);
        let origin = [rand.next() * 900.0, rand.next() * 900.0, 0.0, 0.0].map(|x| x as f32);
        gpu.queue.write_buffer(&self.origin, 0, bytemuck::bytes_of(&origin));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for step in &self.shaping {
            let mut pass = draw_into(&mut enc, step.label, &step.to, LoadOp::Clear(wgpu::Color::BLACK));
            pass.set_pipeline(&step.pipeline);
            pass.set_bind_group(0, &common.blank, &[Common::offset(View::Camera)]);
            pass.set_bind_group(1, &step.reads, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        packer.fill_mips(gpu, &self.slopes);
    }

    /// Choose the sectors in view.
    pub fn gather(&mut self, step: &Step) {
        self.grid = if step.quality.crests { 0 } else { 1 };
        self.in_view.clear();
        for (sector, _) in (0..).zip(&self.bounds).filter(|(_, bounds)| bounds.in_view(&step.planes)) {
            match self.in_view.last_mut() {
                Some(row) if row.end == sector => row.end += 1,
                _ => self.in_view.push(sector..sector + 1),
            }
        }
    }

    /// Bind group 1 must be the one for the ground.
    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(2, &self.maps, &[]);
        self.sector.bind(pass);
        for sectors in &self.in_view {
            self.sector.parts[self.grid].draw(pass, sectors.clone());
        }
    }
}

/// A box around a sector.
fn bounds_of(sector: u32) -> Bounds {
    let angle = |side: u32| f64::from(sector + side) / f64::from(SECTORS) * TAU;
    // Between its corners the rim bulges out: corners a little farther away enclose it
    let bulge = 1.0 / (TAU / f64::from(SECTORS) / 2.0).cos();
    let corners = [RADII[0], RADII[1] * bulge]
        .into_iter()
        .flat_map(|r| [angle(0), angle(1)].map(|a| dvec3(a.cos() * r, 0.0, a.sin() * r)));
    let (low, high) =
        corners.fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(low, high), corner| (low.min(corner), high.max(corner)));
    Bounds { low: dvec3(low.x, HEIGHTS[0], low.z), high: dvec3(high.x, HEIGHTS[1], high.z) }
}
