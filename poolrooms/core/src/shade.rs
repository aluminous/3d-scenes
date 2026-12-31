//! Where the sun shines: its shadow map (`shade.wgsl`).

use crate::bake::Sun;
use crate::gpu::*;
use crate::math::*;
use crate::mesh::Corner;
use crate::near::Chunk;
use crate::scene::draw_chunk;
use wgpu::*;

/// Pixels along its side, and how far it reaches from the middle, in tiles.
const SIDE: u32 = 2048;
const REACH: f64 = 128.;

pub struct Shade {
    pub depth: TextureView,
    heights: TextureView,
    clip: Buffer,
    /// Where it has its middle, and which chunks were in it.
    drawn: Option<([f64; 2], Vec<[i32; 2]>)>,
    all: BindGroup,
    above: BindGroup,
    panes: RenderPipeline,
    opening: RenderPipeline,
    shadow: RenderPipeline,
}

impl Shade {
    pub fn new(gpu: &Gpu, tables: &Buffer, places: &Buffer) -> Self {
        let module =
            gpu.module("shade", &[include_str!("shaders/common.wgsl"), include_str!("shaders/shade.wgsl")]);
        let all = gpu.layout("shade", ShaderStages::VERTEX, &[Kind::Uniform, Kind::Uniform, Kind::Uniform]);
        let above = gpu.layout("heights", ShaderStages::FRAGMENT, &[Kind::Depth]);
        let corners = VertexBufferLayout {
            array_stride: size_of::<Corner>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &[
                VertexAttribute { format: VertexFormat::Sint16x4, offset: 0, shader_location: 0 },
                VertexAttribute { format: VertexFormat::Uint8x4, offset: 24, shader_location: 1 },
            ],
        };
        let look = |vertex, fragment, layouts: &[&BindGroupLayout], hides| {
            gpu.pipeline(&Look {
                label: vertex,
                module: &module,
                vertex,
                fragment,
                layouts,
                buffers: &[Some(corners.clone())],
                targets: &[],
                depth: Some(hides),
                blend: Blend::Over,
                closed: false,
                samples: 1,
            })
        };
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        let make = |name, side| gpu.texture(&plain(name, [side, side, 1], DEPTH, usage)).create_view(&Default::default());
        let (depth, heights) = (make("shade", SIDE), make("panes", SIDE / 2));
        let clip = gpu.buffer("shade", BufferUsages::UNIFORM, 64);
        let bound = [clip.as_entire_binding(), tables.as_entire_binding(), places.as_entire_binding()];
        Self {
            panes: look("panes", None, &[&all], Hides::Lowest),
            opening: look("opening", None, &[&all, &above], Hides::Anyway),
            shadow: look("shadow", Some("below"), &[&all, &above], Hides::Shadow),
            all: gpu.bind("shade", &all, &bound),
            above: gpu.bind("heights", &above, &[view(&heights)]),
            depth,
            heights,
            clip,
            drawn: None,
        }
    }

    /// Brings it up to date. `eye`: x and z in the maze. `base`: where the graphics card begins to count. Returns the way into it.
    pub fn draw(&mut self, gpu: &Gpu, encoder: &mut CommandEncoder, sun: Sun, eye: [f64; 2], base: [f64; 2], seen: &[&Chunk]) -> Mat4 {
        let mid = eye.map(|v| (v / 16.).round() * 16.);
        let clip = clip(sun, [mid[0] - base[0], 0., mid[1] - base[1]]);
        gpu.write(&self.clip, 0, &[clip]);
        let mut there: Vec<_> = seen.iter().map(|c| c.at).collect();
        there.sort();
        let now = Some((mid, there));
        if self.drawn == now {
            return clip;
        }
        self.drawn = now;
        let mut dark = depths(&self.heights, true);
        dark.depth_ops = Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store });
        let mut pass = gpu.draw(encoder, "panes", &[], Some(dark));
        pass.set_bind_group(0, &self.all, &[]);
        pass.set_pipeline(&self.panes);
        for c in seen.iter().filter(|c| c.sky) {
            draw_chunk(&mut pass, c, 0..c.above);
        }
        drop(pass);
        let mut dark = depths(&self.depth, true);
        dark.depth_ops = Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store });
        let mut pass = gpu.draw(encoder, "shadow", &[], Some(dark));
        pass.set_bind_group(0, &self.all, &[]);
        pass.set_bind_group(1, &self.above, &[]);
        pass.set_pipeline(&self.opening);
        for c in seen.iter().filter(|c| c.sky) {
            draw_chunk(&mut pass, c, 0..c.above);
        }
        pass.set_pipeline(&self.shadow);
        for c in seen {
            draw_chunk(&mut pass, c, 0..c.above + c.under);
        }
        clip
    }
}

/// The sun's view of the maze, with its middle at `mid`. It moves by whole pixels only, so that the edges of shadows keep still.
fn clip(sun: Sun, mid: V3) -> Mat4 {
    let ahead = mul(sun.to, -1.);
    let right = norm(cross(ahead, [0., 1., 0.]));
    let up = cross(right, ahead);
    let pixel = 2. * REACH / f64::from(SIDE);
    let whole = |v: f64| (v / pixel).round() * pixel;
    let across = add(mul(right, whole(dot(mid, right))), mul(up, whole(dot(mid, up))));
    let at = add(across, mul(ahead, dot(mid, ahead) - 220.));
    mul4(&ortho(REACH, 0., 440.), &seen_from(at, right, up, ahead))
}
