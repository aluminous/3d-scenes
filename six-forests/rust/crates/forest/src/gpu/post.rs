//! From the scene as it was drawn to the picture on the screen: shade in corners, water, air, anti-aliasing, whatever
//! falls or flies, and then what a lens and film make of it.
use super::{
    common::{Common, View},
    effects::Effects,
    kit::{Gpu, HDR, Raster, Slot, over_all},
    targets::{DEPTHS, PictureTargets, SHADE, SceneTargets, Targets, WIDTH},
};
use crate::engine::Step;
use std::array;
use wgpu::{
    BindGroup, BindGroupLayout, BindingResource, Buffer, CommandEncoder, ComputePipeline, RenderPass, RenderPipeline,
    ShaderModule, TextureFormat, TextureView,
};

pub struct Post {
    depth: Pass,
    ao: Pass,
    soften: Pass,
    water: Pass,
    air: Pass,
    fog: Pass,
    taa: Pass,
    widest: Pass,
    dof: Pass,
    first: Pass,
    down: Pass,
    up: Pass,
    meter: Meter,
    develop: Pass,
    inputs: Option<Inputs>,
    /// Which one in `PictureTargets::history` is the newest.
    newest: usize,
}

/// What each pass reads.
struct Inputs {
    /// One of the targets as large as the scene, and one as large as the picture. If they are others now, all are.
    made_for: [TextureView; 2],
    depth: BindGroup,
    ao: BindGroup,
    soften: BindGroup,
    water: BindGroup,
    air: BindGroup,
    fog: BindGroup,
    /// By which picture in the history is the last one.
    taa: [BindGroup; 2],
    behind: BindGroup,
    widest: BindGroup,
    dof: BindGroup,
    /// By where the picture is when the lens is done with it, see `shown`.
    first: [BindGroup; 3],
    down: [BindGroup; 5],
    up: [BindGroup; 5],
    meter: BindGroup,
    develop: [BindGroup; 3],
}

/// Where the picture is when the lens is done with it: still where it was, or blurred, in the older of the two pictures
/// of the history.
fn shown(blurred: bool, newest: usize) -> usize {
    if blurred { 2 - newest } else { 0 }
}

impl Post {
    /// `format` is that of the pictures on the screen.
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        use Slot::{DepthMs, Raw, Tex};
        let shader = |name| gpu.shader(name, &[]);
        let pass = |label, shader: &ShaderModule, fs, reads: &[_], targets: &[_]| {
            Pass::new(gpu, label, shader, ["vs_screen", fs], reads, targets)
        };
        let (ao, dof, bloom) = (shader("ao"), shader("dof"), shader("bloom"));
        Post {
            depth: pass("depth", &shader("depth"), "fs_depth", &[DepthMs], &[DEPTHS]),
            ao: pass("ao", &ao, "fs_ao", &[Raw], &[SHADE]),
            soften: pass("ao", &ao, "fs_soften", &[Raw], &[SHADE]),
            water: pass("water", &shader("water"), "fs_water", &[Tex, Raw, Tex], &[HDR]),
            air: pass("air", &shader("air"), "fs_air", &[Raw], &[HDR]),
            fog: pass("fog", &shader("fog"), "fs_fog", &[Raw, Raw], &[HDR]),
            taa: pass("taa", &shader("taa"), "fs_taa", &[Raw, Tex], &[HDR, HDR]),
            widest: pass("dof", &dof, "fs_widest", &[Tex], &[WIDTH]),
            dof: pass("dof", &dof, "fs_dof", &[Tex, Tex], &[HDR]),
            first: pass("glow", &bloom, "fs_first", &[Tex], &[HDR]),
            down: pass("glow", &bloom, "fs_down", &[Tex], &[HDR]),
            up: pass("glow", &bloom, "fs_up", &[Tex, Tex], &[HDR]),
            meter: Meter::new(gpu),
            develop: Self::film(gpu, format),
            inputs: None,
            newest: 0,
        }
    }

    /// The last pass, for pictures of this format.
    fn film(gpu: &Gpu, format: TextureFormat) -> Pass {
        let defines: &[_] = match format {
            HDR => &["HDR"],
            // the film's colours are ready for the screen; a picture that encodes them once more needs that undone
            _ if format.has_srgb_suffix() => &["SRGB"],
            _ => &[],
        };
        let shader = gpu.shader("develop", defines);
        let reads = [Slot::Tex, Slot::Tex, Slot::Read];
        Pass::new(gpu, "develop", &shader, ["vs_develop", "fs_develop"], &reads, &[format])
    }

    /// Which one in `PictureTargets::history` is the last picture.
    pub fn newest(&self) -> usize {
        self.newest
    }

    /// The pictures on the screen have another format from now on.
    pub fn set_format(&mut self, gpu: &Gpu, format: TextureFormat) {
        self.develop = Self::film(gpu, format);
        self.inputs = None;
    }

    /// Takes the scene from `targets` through all passes and into `out`.
    #[allow(clippy::too_many_arguments)] // everything comes together here
    pub fn run(
        &mut self,
        gpu: &Gpu,
        enc: &mut CommandEncoder,
        common: &Common,
        targets: &Targets,
        effects: &mut Effects,
        step: &Step,
        out: &TextureView,
    ) {
        let inputs = match self.inputs.take() {
            Some(inputs) if inputs.made_for == [&targets.scene.fog, &targets.picture.merged].map(Clone::clone) => {
                inputs
            }
            _ => self.inputs(gpu, targets, effects),
        };
        let mut painter = Painter { gpu, enc, common: common.full(), view: View::Camera };
        self.land_and_air(&mut painter, &inputs, &targets.scene, step.quality.ao);
        effects.update(gpu, painter.enc, common, step);
        painter.view = View::Picture;
        self.merge(&mut painter, &inputs, &targets.picture, |pass| effects.draw(pass, &inputs.behind, step));
        self.lens_and_film(&mut painter, &inputs, &targets.picture, step.quality.dof, out);
        self.inputs = Some(inputs);
    }

    fn land_and_air(&self, painter: &mut Painter, inputs: &Inputs, to: &SceneTargets, ao: bool) {
        painter.paint(&self.depth, &inputs.depth, &[&to.depth]);
        if ao {
            painter.paint(&self.ao, &inputs.ao, &[&to.ao]);
            painter.paint(&self.soften, &inputs.soften, &[&to.ao_soft]);
        }
        painter.paint(&self.water, &inputs.water, &[&to.water]);
        painter.paint(&self.air, &inputs.air, &[&to.air]);
        painter.paint(&self.fog, &inputs.fog, &[&to.fog]);
    }

    /// Merges this frame with the last ones, and draws whatever falls or flies over it.
    fn merge(
        &mut self,
        painter: &mut Painter,
        inputs: &Inputs,
        to: &PictureTargets,
        effects: impl FnOnce(&mut RenderPass),
    ) {
        let last = self.newest;
        self.newest = 1 - last;
        let mut pass = painter.begin(self.taa.label, &[&to.merged, &to.history[self.newest]]);
        self.taa.draw(&mut pass, &inputs.taa[last]);
        effects(&mut pass);
        drop(pass);
        painter.mark(self.taa.label);
    }

    fn lens_and_film(
        &self,
        painter: &mut Painter,
        inputs: &Inputs,
        to: &PictureTargets,
        blur: bool,
        out: &TextureView,
    ) {
        if blur {
            painter.paint(&self.widest, &inputs.widest, &[&to.blurs]);
            painter.paint(&self.dof, &inputs.dof, &[&to.history[1 - self.newest]]);
        }
        let shown = shown(blur, self.newest);
        painter.paint(&self.first, &inputs.first[shown], &[&to.down[0]]);
        for (input, smaller) in inputs.down.iter().zip(&to.down[1..]) {
            painter.paint(&self.down, input, &[smaller]);
        }
        for (input, sum) in inputs.up.iter().zip(&to.up).rev() {
            painter.paint(&self.up, input, &[sum]);
        }
        painter.measure(&self.meter, &inputs.meter);
        painter.paint(&self.develop, &inputs.develop[shown], &[out]);
    }

    fn inputs(&self, gpu: &Gpu, Targets { scene, picture, .. }: &Targets, effects: &Effects) -> Inputs {
        let PictureTargets { history, merged, blurs, down, up, .. } = picture;
        let smallest = &down[5];
        let brightness = self.meter.brightness.as_entire_binding();
        let done = [merged, &history[0], &history[1]]; // see `shown`
        Inputs {
            made_for: [scene.fog.clone(), merged.clone()],
            depth: self.depth.bind(gpu, &[&scene.depth_ms]),
            ao: self.ao.bind(gpu, &[&scene.depth]),
            soften: self.soften.bind(gpu, &[&scene.ao]),
            water: self.water.bind(gpu, &[&scene.scene, &scene.depth, &scene.ao_soft]),
            air: self.air.bind(gpu, &[&scene.water]),
            fog: self.fog.bind(gpu, &[&scene.water, &scene.air]),
            taa: history.each_ref().map(|last| self.taa.bind(gpu, &[&scene.fog, last])),
            behind: effects.behind(gpu, &scene.water),
            widest: self.widest.bind(gpu, &[merged]),
            dof: self.dof.bind(gpu, &[merged, blurs]),
            first: done.map(|picture| self.first.bind(gpu, &[picture])),
            down: array::from_fn(|i| self.down.bind(gpu, &[&down[i]])),
            up: array::from_fn(|i| self.up.bind(gpu, &[up.get(i + 1).unwrap_or(smallest), &down[i]])),
            meter: gpu.bind("meter", &self.meter.layout, &[BindingResource::TextureView(smallest), brightness.clone()]),
            develop: done.map(|picture| {
                let [picture, glow] = [picture, &up[0]].map(BindingResource::TextureView);
                gpu.bind("develop", &self.develop.layout, &[picture, glow, brightness.clone()])
            }),
        }
    }
}

/// A shader that fills whole pictures.
struct Pass {
    label: &'static str,
    layout: BindGroupLayout,
    pipeline: RenderPipeline,
}

impl Pass {
    fn new(
        gpu: &Gpu,
        label: &'static str,
        shader: &ShaderModule,
        [vs, fs]: [&str; 2],
        reads: &[Slot],
        targets: &[TextureFormat],
    ) -> Self {
        let layout = gpu.layout(label, reads);
        let pipeline = gpu.raster(&Raster { vs, ..over_all(label, shader, fs, &[&layout], targets, None) });
        Pass { label, layout, pipeline }
    }

    fn bind(&self, gpu: &Gpu, pictures: &[&TextureView]) -> BindGroup {
        let items: Vec<_> = pictures.iter().copied().map(BindingResource::TextureView).collect();
        gpu.bind(self.label, &self.layout, &items)
    }

    fn draw(&self, pass: &mut RenderPass, inputs: &BindGroup) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, inputs, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Measures how bright the picture is.
struct Meter {
    layout: BindGroupLayout,
    pipeline: ComputePipeline,
    /// The brightness that the eye has got used to, a single number.
    brightness: Buffer,
}

impl Meter {
    fn new(gpu: &Gpu) -> Self {
        let layout = gpu.layout("meter", &[Slot::Tex, Slot::Write]);
        let pipeline = gpu.compute("meter", &gpu.shader("meter", &[]), "cs_meter", &[&layout], &[]);
        let brightness = gpu.space("brightness", size_of::<f32>() as u64, wgpu::BufferUsages::STORAGE);
        Meter { layout, pipeline, brightness }
    }
}

/// Records one pass after another.
struct Painter<'a> {
    gpu: &'a Gpu,
    enc: &'a mut CommandEncoder,
    common: &'a BindGroup,
    /// Whether they work on the scene or on the picture.
    view: View,
}

impl Painter<'_> {
    /// Fills all pictures in `to`.
    fn paint(&mut self, pass: &Pass, inputs: &BindGroup, to: &[&TextureView]) {
        pass.draw(&mut self.begin(pass.label, to), inputs);
        self.mark(pass.label);
    }

    /// Begins a pass into all pictures in `to`. What they held before is lost.
    fn begin(&mut self, label: &str, to: &[&TextureView]) -> RenderPass<'_> {
        let attachments: Vec<_> = to
            .iter()
            .map(|view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations::default(),
                })
            })
            .collect();
        let mut pass = self.enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(label),
            color_attachments: &attachments,
            ..Default::default()
        });
        pass.set_bind_group(0, self.common, &[Common::offset(self.view)]);
        pass
    }

    fn mark(&mut self, part: &'static str) {
        self.gpu.mark(self.enc, part);
    }

    fn measure(&mut self, meter: &Meter, inputs: &BindGroup) {
        let mut pass = self.enc.begin_compute_pass(&Default::default());
        pass.set_pipeline(&meter.pipeline);
        pass.set_bind_group(0, self.common, &[Common::offset(self.view)]);
        pass.set_bind_group(1, inputs, &[]);
        pass.dispatch_workgroups(1, 1, 1);
        drop(pass);
        self.mark("meter");
    }
}
