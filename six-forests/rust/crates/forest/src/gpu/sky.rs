//! The sky: light in the air, clouds, and the shade behind hills. Maps of all three are kept up to date here, for the
//! other shaders to look up.
use super::{
    common::{Common, View},
    kit::{Gpu, HDR, Raster, SAMPLES, Slot, depth_state, draw_into, over_all},
};
use crate::engine::Step;
use wgpu::{BindGroup, BlendComponent, BlendFactor, CommandEncoder, LoadOp, RenderPass, RenderPipeline, TextureView};

/// How much of the newest clouds goes into the map in a sixtieth of a second. The rest is what was there, which hides
/// the dither.
const RENEWED: f64 = 0.09;

pub struct Sky {
    hills: RenderPipeline,
    light: RenderPipeline,
    clouds: RenderPipeline,
    blend: RenderPipeline,
    dome: RenderPipeline,
    /// The clouds as drawn last, one strip a frame; and the same picture for `blend` to read.
    strips: TextureView,
    newest: BindGroup,
    /// Whose turn it is.
    strip: u32,
}

impl Sky {
    pub fn new(gpu: &Gpu, common: &Common) -> Self {
        let map = |name, entry, to: &TextureView| {
            gpu.screen(name, &gpu.shader(name, &[]), entry, &[], to.texture().format(), None)
        };
        let size = common.cloud.texture().width();
        let strips = gpu.target("cloud strips", size, size, HDR);
        let layout = gpu.layout("cloud strips", &[Slot::Raw]);
        let newest = gpu.bind("cloud strips", &layout, &[wgpu::BindingResource::TextureView(&strips)]);
        let copy = gpu.shader("copy", &[]);
        Sky {
            hills: map("hills", "fs_hills", &common.hills),
            light: map("sky_lut", "fs_lut", &common.sky),
            clouds: map("clouds", "fs_clouds", &strips),
            blend: gpu.screen("blend clouds", &copy, "fs_copy", &[&layout], HDR, Some(by_share())),
            dome: dome(gpu),
            strips,
            newest,
            strip: 0,
        }
    }

    /// Brings the maps up to date. Each takes several frames, unless the picture starts afresh.
    pub fn update(&mut self, enc: &mut CommandEncoder, common: &Common, step: &Step) {
        if step.frame.jit % 4.0 == 1.0 || step.snap {
            fill(enc, "hills", &self.hills, &common.blank, &common.hills);
        }
        if step.frame.jit % 2.0 == 0.0 || step.snap {
            fill(enc, "sky", &self.light, &common.blank, &common.sky);
        }
        self.draw_clouds(enc, common, step);
        self.blend_clouds(enc, common, step);
    }

    fn draw_clouds(&mut self, enc: &mut CommandEncoder, common: &Common, step: &Step) {
        let mut pass = begin(enc, "clouds", &self.clouds, common.full(), &self.strips);
        if !step.snap {
            let size = self.strips.texture().width();
            let count = step.quality.cloud;
            let height = size.div_ceil(count);
            let start = self.strip % count * height;
            pass.set_scissor_rect(0, start, size, height.min(size - start));
            self.strip = (self.strip + 1) % count;
        }
        pass.draw(0..3, 0..1);
    }

    fn blend_clouds(&self, enc: &mut CommandEncoder, common: &Common, step: &Step) {
        let share = if step.snap { 1.0 } else { 1.0 - (1.0 - RENEWED).powf(step.dt * 60.0) };
        let mut pass = begin(enc, "blend clouds", &self.blend, &common.blank, &common.cloud);
        pass.set_bind_group(1, &self.newest, &[]);
        pass.set_blend_constant(wgpu::Color { r: share, g: share, b: share, a: share });
        pass.draw(0..3, 0..1);
    }

    /// Draws the sky wherever nothing else is. Bind group 0 must be set.
    pub fn draw(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.dome);
        pass.draw(0..3, 0..1);
    }
}

fn dome(gpu: &Gpu) -> RenderPipeline {
    gpu.raster(&Raster {
        depth: Some(depth_state(false, Default::default())),
        samples: SAMPLES,
        ..over_all("sky", &gpu.shader("sky", &[]), "fs_sky", &[], &[HDR], None)
    })
}

/// Mixes by the blend constant.
fn by_share() -> wgpu::BlendState {
    let mixed = BlendComponent {
        src_factor: BlendFactor::Constant,
        dst_factor: BlendFactor::OneMinusConstant,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: mixed, alpha: mixed }
}

fn begin<'e>(
    enc: &'e mut CommandEncoder,
    label: &str,
    pipeline: &RenderPipeline,
    common: &BindGroup,
    to: &TextureView,
) -> RenderPass<'e> {
    let mut pass = draw_into(enc, label, to, LoadOp::Load);
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, common, &[Common::offset(View::Camera)]);
    pass
}

fn fill(enc: &mut CommandEncoder, label: &str, pipeline: &RenderPipeline, common: &BindGroup, to: &TextureView) {
    begin(enc, label, pipeline, common, to).draw(0..3, 0..1);
}
