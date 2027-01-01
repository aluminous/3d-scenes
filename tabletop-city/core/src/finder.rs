//! What rays find out about every pixel before the city itself is painted, on graphics cards that can trace them: how much
//! light comes from all sides, how much of the sun is seen, and what glass and water mirror.
//!
//! The shaders that paint the city only look this up. They must not trace rays themselves: on an M5 the mere possibility made
//! them several times slower, even where it was never used.
//!
//! In this order: `shapes` notes how far away everything is, which way it faces and what it is. `around` looks for light, from
//! one pixel in four and with the help of earlier pictures, and for the sun. `smooth` takes averages of that. `marks` picks the
//! pixels for which that is not enough, and `sun` and `mirrors` look only from there. Shaders: `shaders/rays/`.

use bytemuck::{Pod, Zeroable};
use wgpu::*;

use crate::camera::{Shot, FAR};
use crate::code::*;
use crate::gpu::*;
use crate::math::Mat;
use crate::rays::Traced;
use crate::stage::{Looks, Part, Stage, View};

/// How many pictures are remembered at most: while all stays as it is, and while the light or the look changes.
const MEMORY: [f32; 2] = [32.0, 5.0];

/// For `shaders/rays/round.wgsl`; the order is that of the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct Round {
    to_world: [[f32; 4]; 4],
    before: [[f32; 4]; 4],
    spread: [f32; 2],
    shift: [f32; 2],
    near: f32,
    far: f32,
    memory: f32,
    number: f32,
}

pub struct Finder {
    traced: Traced,
    looks: Looks,
    settings: Buffer,
    layout: BindGroupLayout,
    around: RenderPipeline,
    smooth: RenderPipeline,
    marks: RenderPipeline,
    sun: RenderPipeline,
    mirrors: RenderPipeline,
    /// for `shaders/found.wgsl`
    pub found_layout: BindGroupLayout,
    pictures: Option<Pictures>,
    /// the camera of the picture before
    before: Option<Mat>,
    number: u32,
}

/// Light is found by turns in one of two pictures, with the help of what the other one has from the picture before.
struct Pictures {
    size: [u32; 2],
    depth: TextureView,
    shapes: TextureView,
    light: [TextureView; 2],
    known: [TextureView; 2],
    smooth: [TextureView; 2],
    marks: TextureView,
    sun: TextureView,
    mirrors: TextureView,
    /// what the passes read: with either of the two, and with their average
    groups: [BindGroup; 3],
    found: BindGroup,
}
impl Drop for Pictures {
    /// Like those of a `Canvas`.
    fn drop(&mut self) {
        let single = [&self.depth, &self.shapes, &self.marks, &self.sun, &self.mirrors];
        let pairs = [&self.light, &self.known, &self.smooth];
        single.into_iter().chain(pairs.into_iter().flatten()).for_each(|view| view.texture().destroy());
    }
}

/// Two numbers for each pixel.
const PAIR: TextureFormat = TextureFormat::Rg16Float;

impl Finder {
    /// `layouts`: of the frame, of the pictures around, and of what rays meet.
    pub fn new(gpu: &Gpu, layouts: [&BindGroupLayout; 3], traced: Traced) -> Self {
        let kinds = [Kind::Uniform, Kind::Depth, Kind::Pixels, Kind::Pixels, Kind::Pixels];
        let layout = gpu.layout("round", ShaderStages::FRAGMENT, &kinds);
        let [frame, around, scene] = layouts;
        let pass = |label, own: &str, vertex, targets: &[TextureFormat], depth| {
            const SHAPES: &str = include_str!("shaders/shapes.wgsl");
            const WAVES: &str = include_str!("shaders/waves.wgsl");
            const ROUND: &str = concat!(
                include_str!("shaders/flat.wgsl"),
                include_str!("shaders/rays/round.wgsl"),
                include_str!("shaders/rays/edges.wgsl")
            );
            let seeks = format!("const SEEK_LIGHT = {};\nconst SEEK_SUN = {};\n", traced.sky, traced.sun);
            let parts = [ENABLE_RAYS, FRAME, AROUND, COATS, SHAPES, WAVES, PIXEL, RAYS, ROUND, &seeks, own];
            gpu.pipeline(&Look {
                label,
                module: &gpu.module(label, &parts),
                vertex,
                fragment: Some("fs"),
                layouts: &[frame, around, scene, &layout],
                buffers: &[],
                targets,
                depth,
                closed: false,
                mixes: false,
                samples: 1,
            })
        };
        let marked = Some(Hides::Never);
        Self {
            traced,
            looks: Looks::shapes(gpu, frame, around),
            settings: gpu.buffer("round", BufferUsages::UNIFORM, size_of::<Round>() as u64),
            around: pass("light around", include_str!("shaders/rays/around.wgsl"), "vs", &[COLOUR, COLOUR], None),
            smooth: pass("smooth light", include_str!("shaders/rays/smooth.wgsl"), "vs", &[COLOUR, PAIR], None),
            marks: pass("marks", include_str!("shaders/rays/marks.wgsl"), "vs", &[PAIR], Some(Hides::Yes)),
            sun: pass("sun", include_str!("shaders/rays/sun.wgsl"), "vs_sun", &[PAIR], marked),
            mirrors: pass("mirrors", include_str!("shaders/rays/mirrors.wgsl"), "vs_mirrors", &[COLOUR], marked),
            found_layout: gpu.layout("found", ShaderStages::FRAGMENT, &[Kind::Pixels; 4]),
            layout,
            pictures: None,
            before: None,
            number: 0,
        }
    }

    /// Prepares for pictures of this size.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.pictures.as_ref().is_some_and(|p| p.size == size) {
            return;
        }
        // the old ones go first
        self.pictures = None;
        let picture = |label, [w, h]: [u32; 2], format| {
            let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
            gpu.texture(label, [w, h, 1], format, usage).create_view(&Default::default())
        };
        let small = size.map(|s| s.div_ceil(2));
        let (depth, shapes) = (picture("shape depth", size, DEPTH), picture("shapes", size, COLOUR));
        let marks = picture("marks", size, DEPTH);
        let (sun, mirrors) = (picture("sun", size, PAIR), picture("mirrors", size, COLOUR));
        let light = ["light found", "light found before"].map(|label| picture(label, small, COLOUR));
        let known = ["known", "known before"].map(|label| picture(label, small, COLOUR));
        let smooth = [picture("light", small, COLOUR), picture("rough sun", small, PAIR)];
        let view = BindingResource::TextureView;
        let group = |light, known| {
            let maps = [&depth, &shapes, light, known].map(view);
            let all: Vec<_> = std::iter::once(self.settings.as_entire_binding()).chain(maps).collect();
            gpu.bind("round", &self.layout, &all)
        };
        self.pictures = Some(Pictures {
            size,
            groups: [group(&light[0], &known[0]), group(&light[1], &known[1]), group(&smooth[0], &smooth[1])],
            found: gpu.bind("found", &self.found_layout, &[&smooth[0], &shapes, &sun, &mirrors].map(view)),
            depth,
            shapes,
            light,
            known,
            smooth,
            marks,
            sun,
            mirrors,
        });
        self.forget();
    }
    /// Everything looks different from now on.
    pub fn forget(&mut self) {
        self.before = None;
    }
    /// All that has been found, for `shaders/found.wgsl`.
    pub fn found(&self) -> Option<&BindGroup> {
        self.pictures.as_ref().map(|p| &p.found)
    }

    /// `groups`: of the frame, of the pictures around, and of what rays meet. `changes`: whether the light or the look is on
    /// its way to another one.
    #[allow(clippy::too_many_arguments)]
    pub fn find(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        stage: &Stage,
        view: &View,
        shot: &Shot,
        groups: [&BindGroup; 3],
        changes: bool,
    ) {
        let Some(pictures) = &self.pictures else { return };
        self.number = (self.number + 1) % 1024;
        let (now, other) = (self.number as usize % 2, (self.number as usize + 1) % 2);
        let settings = Round {
            to_world: shot.stand.outward().single(),
            before: self.before.unwrap_or(shot.clip).single(),
            spread: shot.spread.map(|v| v as f32),
            shift: shot.shift.map(|v| v as f32),
            near: shot.near as f32,
            far: FAR as f32,
            memory: if self.before.is_some() { MEMORY[usize::from(changes)] } else { 0.0 },
            number: self.number as f32,
        };
        gpu.write(&self.settings, &[settings]);
        self.before = Some(shot.clip);

        let shapes = [Some(paint(&pictures.shapes, None))];
        let mut pass = gpu.draw(encoder, "shapes", &shapes, Some(depths(&pictures.depth)));
        pass.set_bind_group(0, groups[0], &[]);
        pass.set_bind_group(1, groups[1], &[]);
        stage.draw(&mut pass, &self.looks, &View { part: Part::Shapes, ..*view });
        drop(pass);

        let new = |view| Some(paint(view, None));
        let mut run = |label, pipeline, own, targets: &[_], depth| {
            let mut pass = gpu.draw(encoder, label, targets, depth);
            pass.set_pipeline(pipeline);
            for (i, group) in (0..).zip(groups.into_iter().chain([own])) {
                pass.set_bind_group(i, group, &[]);
            }
            pass.draw(0..3, 0..1);
        };
        let [first, second, average] = &pictures.groups;
        let [smooth, rough_sun] = &pictures.smooth;
        if self.traced.sky || self.traced.sun {
            let before = if other == 0 { first } else { second };
            run("light around", &self.around, before, &[new(&pictures.light[now]), new(&pictures.known[now])], None);
            let after = if now == 0 { first } else { second };
            run("smooth light", &self.smooth, after, &[new(smooth), new(rough_sun)], None);
        }
        let marks = &pictures.marks;
        if self.traced.sun || self.traced.mirrors {
            run("marks", &self.marks, average, &[new(&pictures.sun)], Some(depths(marks)));
        }
        if self.traced.sun {
            run("sun", &self.sun, average, &[Some(paint_more(&pictures.sun))], Some(more_depths(marks)));
        }
        if self.traced.mirrors {
            run("mirrors", &self.mirrors, average, &[new(&pictures.mirrors)], Some(more_depths(marks)));
        }
    }
}
