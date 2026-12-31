//! Draws the maze: what is near, its water, and everything on the way to the finished picture.

use crate::bake::{stack_of, Baker, Care, Sun};
use crate::gpu::*;
use crate::math::*;
use crate::mesh::Corner;
use crate::near::{Chunk, Maze, Near};
use crate::waves::Waves;
use crate::lists::slot;
use wgpu::*;

/// Who looks, and which way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: V3,
    /// To the right from `-z`, and up.
    pub turn: f64,
    pub up: f64,
    /// Height of view, in radians.
    pub fov: f64,
}
impl Eye {
    pub fn looking(at: V3, to: V3, fov: f64) -> Self {
        let [turn, up] = turns(sub(to, at));
        Self { at, turn, up, fov }
    }
}

/// `View` in `scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    clip: Mat4,
    eye: [f32; 4],
    ahead: [f32; 4],
    sun: [f32; 4],
    sun_under: [f32; 4],
    sunlight: [f32; 4],
    shade: Mat4,
    size: [f32; 4],
    ways: [f32; 4],
}

/// How near something can be and still be seen, in tiles. Also in `scene.wgsl`.
const NEAREST: f64 = 0.4;
/// The shadow map: pixels along its side, and how far it reaches from the middle.
const SHADE: u32 = 2048;
const SHADE_REACH: f64 = 128.;

/// The pictures that are drawn into, as large as the finished one asks for.
struct Canvases {
    size: [u32; 2],
    many: TextureView,
    many_depth: TextureView,
    whole: TextureView,
    mirror: [TextureView; 2],
    under: [TextureView; 2],
    water: BindGroup,
    post: BindGroup,
}

pub struct Scene {
    pub gpu: Gpu,
    baker: Baker,
    pub near: Near,
    waves: Waves,
    pub eye: Eye,
    pub time: f64,
    pub wind: f64,
    pub exposure: f64,
    canvases: Canvases,
    views: Buffer,
    places: Buffer,
    shade: Texture,
    shade_clip: Buffer,
    /// Where the shadow map has its middle, and how many chunks there were when it was drawn.
    shaded: Option<([f64; 2], usize)>,
    frame: BindGroup,
    shadow: BindGroup,
    surface_look: [RenderPipeline; 2],
    water_look: RenderPipeline,
    shadow_look: RenderPipeline,
    post_look: RenderPipeline,
    water_layout: BindGroupLayout,
    post_layout: BindGroupLayout,
    smooth: Sampler,
}

const SAMPLES: u32 = 4;
const VIEW: u64 = size_of::<View>() as u64;

const CORNER: VertexBufferLayout<'static> = VertexBufferLayout {
    array_stride: size_of::<Corner>() as u64,
    step_mode: VertexStepMode::Vertex,
    attributes: &vertex_attr_array![0 => Sint16x4, 1 => Snorm8x4, 2 => Snorm8x4, 3 => Sint16x2, 4 => Uint16x2, 5 => Uint8x4],
};

impl Scene {
    pub fn new(gpu: Gpu, format: TextureFormat, care: Care, size: [u32; 2], eye: Eye) -> Self {
        let baker = Baker::new(&gpu, care);
        let near = Near::new(&gpu, &baker, [eye.at[0], eye.at[2]]);
        let waves = Waves::new(&gpu, 512, 160);
        let common = include_str!("shaders/common.wgsl");
        let module = gpu.module("scene", &[common, include_str!("shaders/scene.wgsl")]);
        let shade_module = gpu.module("shade", &[common, include_str!("shaders/shade.wgsl")]);
        let post_module = gpu.module("post", &[common, include_str!("shaders/post.wgsl")]);

        let both = ShaderStages::VERTEX_FRAGMENT;
        let frame_layout = gpu.layout(
            "frame",
            both,
            &[
                Kind::Slot(VIEW),
                Kind::Uniform,
                Kind::Uniform,
                Kind::Layers,
                Kind::Layers,
                Kind::Texture,
                Kind::Texture,
                Kind::Texture,
                Kind::Texture,
                Kind::Depth,
                Kind::Sampler,
                Kind::Sampler,
                Kind::Compare,
            ],
        );
        let water_layout = gpu.layout(
            "water",
            ShaderStages::FRAGMENT,
            &[Kind::Texture, Kind::Depth, Kind::Texture, Kind::Depth],
        );
        let shadow_layout =
            gpu.layout("shadow", ShaderStages::VERTEX, &[Kind::Uniform, Kind::Uniform, Kind::Uniform]);
        let post_layout = gpu.layout("post", ShaderStages::FRAGMENT, &[Kind::Texture, Kind::Sampler]);

        let views = gpu.buffer("views", BufferUsages::UNIFORM, 3 * SLOT);
        let places = gpu.buffer("places", BufferUsages::UNIFORM, 64 * 16);
        let shade_clip = gpu.buffer("shade", BufferUsages::UNIFORM, 64);
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let shade = gpu.texture(&plain("shade", [SHADE, SHADE, 1], DEPTH, usage));
        let shade_view = shade.create_view(&Default::default());
        let (smooth, again) = (gpu.sampler("smooth", false, 1), gpu.sampler("again", true, 1));
        let compare = gpu.device.create_sampler(&SamplerDescriptor {
            label: Some("compare"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::GreaterEqual),
            ..Default::default()
        });
        let (light, path) = (stack_of(&near.pictures.light), stack_of(&near.pictures.path));
        let frame = gpu.bind(
            "frame",
            &frame_layout,
            &[
                part(&views, 0, VIEW),
                baker.tables.as_entire_binding(),
                places.as_entire_binding(),
                view(&light),
                view(&path),
                view(&waves.nets[0]),
                view(&waves.nets[1]),
                view(&waves.slopes[0]),
                view(&waves.slopes[1]),
                view(&shade_view),
                sampler(&smooth),
                sampler(&again),
                sampler(&compare),
            ],
        );
        let shadow = gpu.bind(
            "shadow",
            &shadow_layout,
            &[shade_clip.as_entire_binding(), baker.tables.as_entire_binding(), places.as_entire_binding()],
        );

        let surfaces = |label, samples| {
            gpu.pipeline(&Look {
                label,
                module: &module,
                vertex: "surface",
                fragment: Some("tiles"),
                layouts: &[&frame_layout],
                buffers: &[Some(CORNER)],
                targets: &[COLOUR],
                depth: Some(Hides::Yes),
                blend: Blend::Over,
                closed: false,
                samples,
            })
        };
        let surface_look = [surfaces("tiles", SAMPLES), surfaces("tiles in a mirror", 1)];
        let flat = VertexBufferLayout {
            array_stride: 8,
            step_mode: VertexStepMode::Vertex,
            attributes: &vertex_attr_array![0 => Float32x2],
        };
        let water_look = gpu.pipeline(&Look {
            label: "water",
            module: &module,
            vertex: "pool",
            fragment: Some("water"),
            layouts: &[&frame_layout, &water_layout],
            buffers: &[Some(flat)],
            targets: &[COLOUR],
            depth: Some(Hides::Yes),
            blend: Blend::Over,
            closed: false,
            samples: SAMPLES,
        });
        let dark = VertexBufferLayout {
            attributes: &[
                VertexAttribute { format: VertexFormat::Sint16x4, offset: 0, shader_location: 0 },
                VertexAttribute { format: VertexFormat::Uint8x4, offset: 24, shader_location: 1 },
            ],
            ..CORNER
        };
        let shadow_look = gpu.pipeline(&Look {
            label: "shadow",
            module: &shade_module,
            vertex: "shadow",
            fragment: None,
            layouts: &[&shadow_layout],
            buffers: &[Some(dark)],
            targets: &[],
            depth: Some(Hides::Shadow),
            blend: Blend::Over,
            closed: false,
            samples: 1,
        });
        let post_look = gpu.pipeline(&Look::picture("post", &post_module, "post", &[&post_layout], &[format]));
        let canvases = Canvases::new(&gpu, size, &water_layout, &post_layout, &smooth);
        Self {
            gpu,
            baker,
            near,
            waves,
            eye,
            time: 0.,
            wind: 1.,
            exposure: 1.,
            canvases,
            views,
            places,
            shade,
            shade_clip,
            shaded: None,
            frame,
            shadow,
            surface_look,
            water_look,
            shadow_look,
            post_look,
            water_layout,
            post_layout,
            smooth,
        }
    }

    pub fn resize(&mut self, size: [u32; 2]) {
        if size != self.canvases.size {
            self.canvases = Canvases::new(&self.gpu, size, &self.water_layout, &self.post_layout, &self.smooth);
        }
    }

    /// Builds and lights what is near. `rays`: how much work to do. Returns whether there was any.
    pub fn prepare(&mut self, maze: &dyn Maze, rays: f64) -> bool {
        self.near.step(&self.gpu, &self.baker, maze, [self.eye.at[0], self.eye.at[2]], rays)
    }

    pub fn draw(&mut self, to: &TextureView, sun: Option<Sun>) {
        let gpu = &self.gpu;
        let base = self.near.base();
        let local = |p: V3| [p[0] - base[0], p[1], p[2] - base[1]];
        let eye = local(self.eye.at);
        let mut places = [[0f32; 4]; 64];
        let mut seen: Vec<&Chunk> = self.near.chunks().filter(|c| c.layer.is_some()).collect();
        for c in &seen {
            let [x, z] = c.corner();
            let seed = (c.at[0].rem_euclid(97) * 31 + c.at[1].rem_euclid(89) * 17) as f32;
            places[slot(c.at)] =
                [(f64::from(x) - base[0]) as f32, (f64::from(z) - base[1]) as f32, c.layer.unwrap_or(0) as f32, seed];
        }
        gpu.write(&self.places, 0, &places);

        let [w, h] = self.canvases.size.map(f64::from);
        let ahead = ahead(self.eye.turn, self.eye.up);
        let right = norm(cross(ahead, [0., 1., 0.]));
        let clip = mul4(
            &persp(self.eye.fov, w / h, NEAREST),
            &seen_from(eye, right, cross(right, ahead), ahead),
        );
        // what is near hides what is far, so it is drawn first
        let far = |c: &Chunk| {
            let [x, z] = c.corner().map(|n| f64::from(n) + 32.);
            (x - self.eye.at[0]).powi(2) + (z - self.eye.at[2]).powi(2)
        };
        seen.sort_by(|a, b| far(a).total_cmp(&far(b)));

        let mut encoder = gpu.encoder("frame");
        self.waves.draw(gpu, &mut encoder, self.time, self.wind);

        let mut shade = [0f32; 16];
        if let Some(sun) = sun {
            let mid = [self.eye.at[0], self.eye.at[2]].map(|v| (v / 16.).round() * 16.);
            shade = shade_clip(sun, local([mid[0], 0., mid[1]]));
            gpu.write(&self.shade_clip, 0, &[shade]);
            if self.shaded != Some((mid, seen.len())) {
                self.shaded = Some((mid, seen.len()));
                let depth = self.shade.create_view(&Default::default());
                let mut pass = gpu.draw(&mut encoder, "shadow", &[], Some(depths(&depth, true)));
                pass.set_pipeline(&self.shadow_look);
                pass.set_bind_group(0, &self.shadow, &[]);
                for c in &seen {
                    draw_chunk(&mut pass, c, 0..c.above + c.under);
                }
            }
        }

        let four = |[x, y, z]: V3, w: f64| [x, y, z, w].map(|v| v as f32);
        let mut one = View {
            clip,
            eye: four(eye, 2. * (self.eye.fov / 2.).tan() / h),
            ahead: four(ahead, 0.),
            shade,
            size: [w, h, 1. / w, 1. / h].map(|v| v as f32),
            ways: [self.wind, 0., self.exposure, 0.].map(|v| v as f32),
            ..View::default()
        };
        if let Some(sun) = sun {
            one.sun = four(sun.to, 0.);
            one.sun_under = four(sun.under(), 0.);
            one.sunlight = four(sun.light, 1.);
        }
        for i in 0..3 {
            one.ahead[3] = i as f32;
            gpu.write(&self.views, i * SLOT, &[one]);
        }

        let c = &self.canvases;
        for (i, name, [colour, depth]) in [(1u32, "mirror", &c.mirror), (2, "under water", &c.under)] {
            let mut pass = gpu.draw(&mut encoder, name, &[Some(paint(colour, None))], Some(depths(depth, true)));
            pass.set_pipeline(&self.surface_look[1]);
            pass.set_bind_group(0, &self.frame, &[i * SLOT as u32]);
            for c in &seen {
                let range = if i == 1 { 0..c.above } else { c.above..c.above + c.under };
                draw_chunk(&mut pass, c, range);
            }
        }
        let colours = [Some(paint(&c.many, Some(&c.whole)))];
        let mut pass = gpu.draw(&mut encoder, "scene", &colours, Some(depths(&c.many_depth, false)));
        pass.set_pipeline(&self.surface_look[0]);
        pass.set_bind_group(0, &self.frame, &[0]);
        for c in &seen {
            draw_chunk(&mut pass, c, 0..c.above);
        }
        pass.set_pipeline(&self.water_look);
        pass.set_bind_group(1, &c.water, &[]);
        for c in seen.iter().filter(|c| c.wet > 0) {
            pass.set_vertex_buffer(0, c.water.slice(..));
            let i = slot(c.at) as u32;
            pass.draw(0..c.wet, i..i + 1);
        }
        drop(pass);

        let mut pass = gpu.draw(&mut encoder, "post", &[Some(paint(to, None))], None);
        pass.set_pipeline(&self.post_look);
        pass.set_bind_group(0, &c.post, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        gpu.submit(encoder);
    }
}

fn draw_chunk(pass: &mut RenderPass, c: &Chunk, range: std::ops::Range<u32>) {
    if range.is_empty() {
        return;
    }
    pass.set_vertex_buffer(0, c.corners.slice(..));
    pass.set_index_buffer(c.indices.slice(..), IndexFormat::Uint32);
    let i = slot(c.at) as u32;
    pass.draw_indexed(range, 0, i..i + 1);
}

/// The sun's view of the maze, with its middle at `mid`. It moves by whole pixels only, so that the edges of shadows keep still.
fn shade_clip(sun: Sun, mid: V3) -> Mat4 {
    let ahead = mul(sun.to, -1.);
    let right = norm(cross(ahead, [0., 1., 0.]));
    let up = cross(right, ahead);
    let pixel = 2. * SHADE_REACH / f64::from(SHADE);
    let whole = |v: f64| (v / pixel).round() * pixel;
    let at = add(add(mul(right, whole(dot(mid, right))), mul(up, whole(dot(mid, up)))), mul(ahead, dot(mid, ahead) - 220.));
    mul4(&ortho(SHADE_REACH, 0., 440.), &seen_from(at, right, up, ahead))
}

impl Canvases {
    fn new(
        gpu: &Gpu,
        size: [u32; 2],
        water: &BindGroupLayout,
        post: &BindGroupLayout,
        smooth: &Sampler,
    ) -> Self {
        let size = size.map(|n| n.max(1));
        let read = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let make = |name, size: [u32; 2], format, usage, samples| {
            let of = plain(name, [size[0], size[1], 1], format, usage);
            gpu.texture(&TextureDescriptor { sample_count: samples, ..of }).create_view(&Default::default())
        };
        let once = if gpu.brief { TextureUsages::TRANSIENT_ATTACHMENT } else { TextureUsages::empty() };
        let once = TextureUsages::RENDER_ATTACHMENT | once;
        let half = size.map(|n| n.div_ceil(2));
        let two = |name, size| [make(name, size, COLOUR, read, 1), make(name, size, DEPTH, read, 1)];
        let (mirror, under) = (two("mirror", half), two("under water", size));
        let whole = make("whole", size, COLOUR, read, 1);
        Self {
            size,
            many: make("scene", size, COLOUR, once, SAMPLES),
            many_depth: make("scene depth", size, DEPTH, once, SAMPLES),
            water: gpu.bind("water", water, &[view(&mirror[0]), view(&mirror[1]), view(&under[0]), view(&under[1])]),
            post: gpu.bind("post", post, &[view(&whole), sampler(smooth)]),
            whole,
            mirror,
            under,
        }
    }
}
