//! Where the sun shines: its shadow maps (`shade.wgsl`).

use crate::bake::{stack_of, Sun};
use crate::gpu::*;
use crate::math::*;
use crate::mesh::Corner;
use crate::near::Chunk;
use crate::scene::{draw_chunk, in_sight};
use crate::shaders;
use wgpu::*;

/// How far it reaches from the middle, in tiles.
const REACH: f64 = 128.;

/// `Shade` in `shade.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    clip: Mat4,
    sun: [f32; 4],
}

/// Where the maps have their middle, where counting begins, and which chunks are in them.
type Drawn = ([[f64; 2]; 2], Vec<[i32; 2]>);

pub struct Shade {
    /// Two maps: below the highest pane in each line of light, and below the lowest one.
    pub depth: TextureView,
    maps: [TextureView; 2],
    /// How high these panes are.
    heights: [TextureView; 2],
    side: u32,
    uniform: Buffer,
    /// What they were last drawn for.
    drawn: Option<Drawn>,
    all: BindGroup,
    above: [BindGroup; 2],
    panes: [RenderPipeline; 2],
    opening: RenderPipeline,
    shadow: RenderPipeline,
}

impl Shade {
    /// `side`: how many pixels wide and high its maps are.
    pub fn new(gpu: &Gpu, tables: &Buffer, places: &Buffer, side: u32) -> Self {
        let module = gpu.module("shade", shaders::shade());
        let all = gpu.layout("shade", ShaderStages::VERTEX, &[Kind::Uniform, Kind::Uniform, Kind::Uniform]);
        let above = gpu.layout("heights", ShaderStages::FRAGMENT, &[Kind::Depth]);
        let corners = VertexBufferLayout {
            array_stride: size_of::<Corner>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &[
                VertexAttribute { format: VertexFormat::Sint16x4, offset: 0, shader_location: 0 },
                VertexAttribute { format: VertexFormat::Snorm8x4, offset: 8, shader_location: 1 },
                VertexAttribute { format: VertexFormat::Uint8x4, offset: 24, shader_location: 2 },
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
        let depth = gpu.texture(&plain("shade", [side, side, 2], DEPTH, usage));
        let heights = ["highest panes", "lowest panes"].map(|name| {
            gpu.texture(&plain(name, [side / 2, side / 2, 1], DEPTH, usage)).create_view(&Default::default())
        });
        let uniform = gpu.buffer("shade", BufferUsages::UNIFORM, size_of::<Uniform>() as u64);
        let bound = [uniform.as_entire_binding(), tables.as_entire_binding(), places.as_entire_binding()];
        Self {
            panes: [Hides::Yes, Hides::Lowest].map(|h| look("panes", None, &[&all], h)),
            opening: look("opening", None, &[&all, &above], Hides::Anyway),
            shadow: look("shadow", Some("below"), &[&all, &above], Hides::Shadow),
            all: gpu.bind("shade", &all, &bound),
            above: [0, 1].map(|i| gpu.bind("heights", &above, &[view(&heights[i])])),
            maps: [0, 1].map(|i| layer(&depth, i)),
            depth: stack_of(&depth),
            heights,
            side,
            uniform,
            drawn: None,
        }
    }
    /// How high the highest panes are, and the lowest ones.
    pub fn heights(&self) -> &[TextureView; 2] {
        &self.heights
    }

    /// What is shown now is somewhere else.
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// Brings it up to date. `eye`: x and z in the maze. `base`: where the graphics card begins to count. Returns the way into it.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut CommandEncoder,
        sun: Sun,
        eye: [f64; 2],
        base: [f64; 2],
        seen: &[&Chunk],
    ) -> Mat4 {
        let mid = eye.map(|v| (v / 16.).round() * 16.);
        let clip = clip(sun, [mid[0] - base[0], 0., mid[1] - base[1]], self.side);
        let [x, y, z] = sun.to.map(|v| v as f32);
        gpu.write(&self.uniform, 0, &[Uniform { clip, sun: [x, y, z, 0.] }]);
        let within = |c: &&&Chunk| {
            let local = |[x, y, z]: V3| [x - base[0], y, z - base[1]];
            in_sight(&clip, local(c.lo), local(c.hi))
        };
        let seen: Vec<&Chunk> = seen.iter().filter(within).copied().collect();
        let mut there: Vec<_> = seen.iter().map(|c| c.at).collect();
        there.sort();
        let now = Some(([mid, base], there));
        if self.drawn == now {
            return clip;
        }
        self.drawn = now;
        for i in 0..2 {
            let mut begin = depths(&self.heights[i], true);
            begin.depth_ops = Some(Operations { load: LoadOp::Clear([0., 1.][i]), store: StoreOp::Store });
            let mut pass = gpu.draw(encoder, "panes", &[], Some(begin));
            pass.set_bind_group(0, &self.all, &[]);
            pass.set_pipeline(&self.panes[i]);
            for c in seen.iter().filter(|c| c.sky) {
                draw_chunk(&mut pass, c, 0..c.above);
            }
            drop(pass);
            let mut dark = depths(&self.maps[i], true);
            dark.depth_ops = Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store });
            let mut pass = gpu.draw(encoder, "shadow", &[], Some(dark));
            pass.set_bind_group(0, &self.all, &[]);
            pass.set_bind_group(1, &self.above[i], &[]);
            pass.set_pipeline(&self.opening);
            for c in seen.iter().filter(|c| c.sky) {
                draw_chunk(&mut pass, c, 0..c.above);
            }
            pass.set_pipeline(&self.shadow);
            for c in &seen {
                draw_chunk(&mut pass, c, 0..c.above + c.under);
            }
        }
        clip
    }
}

/// The sun's view of the maze, with its middle at `mid`. It moves by whole pixels only, so that the edges of shadows keep still.
fn clip(sun: Sun, mid: V3, side: u32) -> Mat4 {
    let ahead = mul(sun.to, -1.);
    let right = norm(cross(ahead, [0., 1., 0.]));
    let up = cross(right, ahead);
    let pixel = 2. * REACH / f64::from(side);
    let whole = |v: f64| (v / pixel).round() * pixel;
    let across = add(mul(right, whole(dot(mid, right))), mul(up, whole(dot(mid, up))));
    let at = add(across, mul(ahead, dot(mid, ahead) - 220.));
    mul4(&ortho(REACH, 0., 440.), &seen_from(at, right, up, ahead))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaders::tests::same;

    #[test]
    fn shaders_know_the_same_fields() {
        same!(Uniform, "Shade" in shaders::shade(), clip sun);
    }
}
