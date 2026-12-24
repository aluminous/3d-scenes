//! Trees too far away to be drawn leaf by leaf: flat pictures of every kind of tree, taken from eight sides while the
//! forest loads. A compute shader chooses which to draw (see impostor.wgsl).
use super::{
    common::{Common, View},
    kit::{COUNTED, DEPTH, Gpu, Raster, Slot, solid_in_scene},
    plants::{CORNER, Fades, Meshes, PLANT, Plant, TREES, Whole},
    textures::{Materials, Packer, mipped, smooth},
};
use crate::frame::Frame;
use bytemuck::Zeroable;
use glam::{Vec3, camera::rh, vec3};
use grow::species;
use std::f32::consts::TAU;
use wgpu::{BufferUsages, IndexFormat, util::DrawIndexedIndirectArgs};

pub struct Pictures {
    choose: wgpu::ComputePipeline,
    shape: wgpu::RenderPipeline,
    light: wgpu::RenderPipeline,
    kinds: wgpu::Buffer,
    /// The pictures, and what the drawing shader has to know about them.
    album: wgpu::BindGroup,
    /// Two triangles.
    quad: wgpu::Buffer,
    /// How many trees were chosen, as arguments of an indirect draw; and the same with none chosen yet.
    chosen: wgpu::Buffer,
    none_chosen: wgpu::Buffer,
    forest_layout: wgpu::BindGroupLayout,
    forest: Option<Forest>,
}

/// All trees of a world.
struct Forest {
    count: u32,
    buffers: wgpu::BindGroup,
    all: wgpu::Buffer,
    /// Room for the chosen ones.
    seen: wgpu::Buffer,
}

/// `Kind` in impostor.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Picture {
    cell: [f32; 4],
    size: [f32; 4],
}

impl Pictures {
    /// `shader` is the one that draws the trees themselves.
    pub fn new(
        gpu: &Gpu,
        common: &Common,
        packer: &Packer,
        materials: &Materials,
        fades: &Fades,
        shader: &wgpu::ShaderModule,
        meshes: &Meshes,
    ) -> Self {
        let subjects = arrange(meshes.trees());
        let photos = photograph(gpu, common, materials, shader, meshes, &subjects);
        photos.iter().for_each(|photo| packer.fill_mips(gpu, photo));
        let kinds: Vec<Picture> = subjects.iter().zip(species::trees()).map(|(s, tree)| s.picture(tree)).collect();
        let kinds = gpu.buffer("kinds of trees", bytemuck::cast_slice(&kinds), BufferUsages::STORAGE);

        let forest_layout = gpu.layout("forest", &[Slot::Read, Slot::Read, Slot::Uniform, Slot::Write, Slot::Write]);
        let choose =
            gpu.compute("distant trees", &gpu.shader("impostor", &["CULL"]), "cs_cull", &[&forest_layout], &[]);

        let album_layout = gpu.layout("album", &[Slot::Sampler, Slot::Tex, Slot::Tex, Slot::Read, Slot::Uniform]);
        let shader = gpu.shader("impostor", &[]);
        let light = Raster {
            groups: &[&materials.plants_layout, &album_layout],
            buffers: &[PLANT],
            ..solid_in_scene("distant trees", &shader, ["vs_impostor", "fs_impostor"])
        };
        let shape = gpu.raster(&Raster { fs: Some("fs_impostor_shape"), ..light.clone() }.cut_out());
        let light = gpu.raster(&light.on_shape());
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            anisotropy_clamp: 4,
            ..smooth("album", wgpu::AddressMode::ClampToEdge)
        });
        let [color, normal] = photos.map(|photo| packer.squeezed(gpu, photo, false).create_view(&Default::default()));
        let album = gpu.bind(
            "album",
            &album_layout,
            &[
                wgpu::BindingResource::Sampler(&sampler),
                wgpu::BindingResource::TextureView(&color),
                wgpu::BindingResource::TextureView(&normal),
                kinds.as_entire_binding(),
                fades.picture(),
            ],
        );

        let none = DrawIndexedIndirectArgs { index_count: 6, ..Default::default() };
        Pictures {
            choose,
            shape,
            light,
            kinds,
            album,
            quad: gpu.buffer("quad", bytemuck::cast_slice(&[0u16, 1, 2, 0, 2, 3]), BufferUsages::INDEX),
            chosen: gpu.space("distant trees chosen", size_of_val(&none) as u64, COUNTED),
            none_chosen: gpu.buffer("no distant trees", none.as_bytes(), BufferUsages::COPY_SRC),
            forest_layout,
            forest: None,
        }
    }

    pub fn set_trees(&mut self, gpu: &Gpu, fades: &Fades, trees: &[Plant]) {
        let all = gpu.buffer("trees", bytemuck::cast_slice(trees), BufferUsages::STORAGE);
        let seen = gpu.space("distant trees in view", all.size(), BufferUsages::STORAGE | BufferUsages::VERTEX);
        let buffers = gpu.bind(
            "forest",
            &self.forest_layout,
            &[
                all.as_entire_binding(),
                self.kinds.as_entire_binding(),
                fades.picture(),
                seen.as_entire_binding(),
                self.chosen.as_entire_binding(),
            ],
        );
        let last = self.forest.replace(Forest { count: trees.len() as u32, buffers, all, seen });
        if let Some(Forest { all, seen, .. }) = last {
            [all, seen].iter().for_each(wgpu::Buffer::destroy); // a browser would keep them until it tidies up
        }
    }

    pub fn choose(&self, enc: &mut wgpu::CommandEncoder, common: &Common) {
        let Some(forest) = &self.forest else { return };
        enc.copy_buffer_to_buffer(&self.none_chosen, 0, &self.chosen, 0, None);
        let label = Some("distant trees");
        let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor { label, timestamp_writes: None });
        pass.set_pipeline(&self.choose);
        pass.set_bind_group(0, &common.blank, &[Common::offset(View::Camera)]);
        pass.set_bind_group(1, &forest.buffers, &[]);
        pass.dispatch_workgroups(forest.count.div_ceil(64), 1, 1);
    }

    pub fn draw_shapes(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, &self.shape);
    }

    /// Light what has turned out to be in front.
    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        self.paint(pass, &self.light);
    }

    fn paint(&self, pass: &mut wgpu::RenderPass, pipeline: &wgpu::RenderPipeline) {
        let Some(forest) = &self.forest else { return };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(2, &self.album, &[]);
        pass.set_vertex_buffer(0, forest.seen.slice(..));
        pass.set_index_buffer(self.quad.slice(..), IndexFormat::Uint16);
        pass.draw_indexed_indirect(&self.chosen, 0);
    }
}

// ---------------------------------------------------------------- taking the pictures

/// Size of the atlas in pixels, and the number of sides from which each tree is taken.
const ATLAS: [u32; 2] = [4096, 2048];
const SIDES: u32 = 8;
/// A picture shows this much below the foot of the tree, in metres.
const BELOW: f32 = 0.4;

/// A kind of tree that has its picture taken.
struct Subject {
    /// Half the width of its pictures, and their height, in metres.
    r: f32,
    h: f32,
    /// Corner and size of the first picture in the atlas, in pixels. The others follow to the right.
    cell: [u32; 4],
}

impl Subject {
    fn picture(&self, tree: &species::Species) -> Picture {
        let [x, y, w, h] = self.cell.map(|v| v as f32);
        let [width, height] = ATLAS.map(|v| v as f32);
        Picture {
            cell: [x / width, y / height, w / width, h / height],
            size: [self.r, self.h, tree.pal as f32, tree.far],
        }
    }

    /// The camera for one of its sides.
    fn camera(&self, side: u32) -> Frame {
        const DISTANCE: f32 = 150.0;
        let a = side as f32 * TAU / SIDES as f32;
        let cam = vec3(a.cos(), 0.0, a.sin()) * DISTANCE;
        // This lens has y pointing down, as pictures that are stored bottom row first need it
        let lens = rh::proj::vulkan::orthographic(-self.r, self.r, -BELOW, self.h - BELOW, 1.0, 400.0);
        let view_proj = lens * rh::view::look_at_mat4(cam, Vec3::ZERO, Vec3::Y);
        Frame { view_proj, cam, sharp: 1.0, ..Frame::zeroed() } // at full size
    }
}

/// Finds room for the pictures of all trees, at the largest scale at which they fit into the atlas.
fn arrange<'a>(trees: impl Iterator<Item = &'a Whole>) -> Vec<Subject> {
    let mut subjects: Vec<_> =
        trees.map(|tree| Subject { r: tree.r * 1.05, h: tree.h * 1.01 + BELOW, cell: [0; 4] }).collect();
    let mut pixels_per_metre = 11.6;
    while !fill_shelves(&mut subjects, pixels_per_metre) {
        pixels_per_metre *= 0.96;
    }
    subjects
}

/// Puts the pictures on shelves, the tallest first. Says whether there was room for all of them.
fn fill_shelves(subjects: &mut [Subject], pixels_per_metre: f32) -> bool {
    const GAP: u32 = 2;
    let mut tallest_first: Vec<_> = subjects.iter_mut().collect();
    tallest_first.sort_by(|a, b| b.h.total_cmp(&a.h));
    let (mut x, mut y, mut shelf) = (0, 0, 0);
    for Subject { r, h, cell } in tallest_first {
        // Small trees are seen from closer by, and get more pixels
        let scale = pixels_per_metre * (9.0 / *h).clamp(1.0, 2.2);
        let (wide, high) = ((*r * 2.0 * scale).ceil() as u32, (*h * scale).ceil() as u32);
        if x + wide * SIDES > ATLAS[0] {
            x = 0;
            y += shelf + GAP;
            shelf = 0;
        }
        *cell = [x, y, wide, high];
        x += wide * SIDES + GAP;
        shelf = shelf.max(high);
    }
    y + shelf <= ATLAS[1]
}

/// Takes all pictures in one pass: one atlas of colours, one of normals (see `fs_bake` in flora.wgsl).
fn photograph(
    gpu: &Gpu,
    common: &Common,
    materials: &Materials,
    shader: &wgpu::ShaderModule,
    meshes: &Meshes,
    subjects: &[Subject],
) -> [wgpu::Texture; 2] {
    let photos = ["tree colours", "tree normals"].map(|label| mipped(gpu, label, ATLAS[0], ATLAS[1], 1));
    let pipeline = gpu.raster(&Raster {
        groups: &[&materials.plants_layout],
        buffers: &[CORNER],
        constants: &[TREES],
        targets: &photos.each_ref().map(|photo| photo.format()),
        samples: 1,
        ..solid_in_scene("tree pictures", shader, ["vs_bake", "fs_bake"])
    });
    let cameras = common.view_group(gpu, &all_cameras(gpu, subjects));
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    let depth = gpu.target("tree pictures depth", ATLAS[0], ATLAS[1], DEPTH);
    let mut pass = open_shutter(&mut enc, &photos, &depth);
    pass.set_pipeline(&pipeline);
    pass.set_bind_group(1, &materials.plants, &[]);
    for (i, (tree, Subject { cell: [x, y, w, h], .. })) in meshes.trees().zip(subjects).enumerate() {
        for side in 0..SIDES {
            let x = x + side * w;
            pass.set_viewport(x as f32, *y as f32, *w as f32, *h as f32, 0.0, 1.0);
            pass.set_scissor_rect(x, *y, *w, *h);
            pass.set_bind_group(0, &cameras, &[(i as u32 * SIDES + side) * Common::STRIDE as u32]);
            meshes.draw_one(&mut pass, tree);
        }
    }
    drop(pass);
    gpu.queue.submit([enc.finish()]);
    depth.texture().destroy(); // it is large, and a browser would not hurry
    photos
}

/// A pass that draws into both pictures.
fn open_shutter<'e>(
    enc: &'e mut wgpu::CommandEncoder,
    photos: &[wgpu::Texture; 2],
    depth: &wgpu::TextureView,
) -> wgpu::RenderPass<'e> {
    let largest = wgpu::TextureViewDescriptor { mip_level_count: Some(1), ..Default::default() };
    let views = photos.each_ref().map(|photo| photo.create_view(&largest));
    let colors = views.each_ref().map(|view| {
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })
    });
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("tree pictures"),
        color_attachments: &colors,
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
            stencil_ops: None,
        }),
        ..Default::default()
    })
}

/// A buffer with the cameras for all sides of all trees.
fn all_cameras(gpu: &Gpu, subjects: &[Subject]) -> wgpu::Buffer {
    let stride = Common::STRIDE as usize;
    let cameras = subjects.iter().flat_map(|subject| (0..SIDES).map(|side| subject.camera(side)));
    let mut bytes = vec![0; subjects.len() * SIDES as usize * stride];
    for (room, camera) in bytes.chunks_exact_mut(stride).zip(cameras) {
        room[..size_of::<Frame>()].copy_from_slice(bytemuck::bytes_of(&camera));
    }
    gpu.buffer("tree cameras", &bytes, BufferUsages::UNIFORM)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::plants::Fade;
    use grow::species::NT;

    #[test]
    fn pictures_fit_into_the_atlas_side_by_side() {
        let tree = |i: usize| Whole {
            parts: 0..0,
            fade: Fade::NearTree,
            r: 1.0 + (i * 7 % 11) as f32,
            h: 2.0 + (i * 5 % 40) as f32,
            twigs: 0..0,
            leaves_from: 0.0,
        };
        let trees: Vec<Whole> = (0..NT).map(tree).collect();
        let strips: Vec<[u32; 4]> = arrange(trees.iter())
            .iter()
            .map(|Subject { cell: [x, y, w, h], .. }| [*x, *y, x + w * SIDES, y + h])
            .collect();
        for (i, a) in strips.iter().enumerate() {
            assert!(a[2] <= ATLAS[0] && a[3] <= ATLAS[1], "{a:?} is outside");
            for b in &strips[..i] {
                assert!(a[0] >= b[2] || b[0] >= a[2] || a[1] >= b[3] || b[1] >= a[3], "{a:?} and {b:?} overlap");
            }
        }
    }
}
