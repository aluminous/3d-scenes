//! Pictures that are painted when the scene is made: every tree from eight sides, which stand in for it far away, and sprays of
//! many twigs, which make up its crown at a middling distance.

use crate::assets::Set;
use crate::gfx::*;
use crate::mesh::{Mesh, Part};
use crate::trees::{PICTURES, Portrait};
use crate::wgsl::wgsl;
use wgpu::*;

pub const SIDES: u32 = 8;
const SIZE: u32 = 128;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct View {
    right: [f32; 4],
    to: [f32; 4],
    size: [f32; 4],
}

/// Colour with the cut-out multiplied in, and normal with occlusion, a layer for each side of each tree.
pub fn paint(g: &Gfx, mips: &MipGen, mat: &Set, plants: &Set, list: &[Portrait]) -> Set {
    let f8 = TextureFormat::Rgba8Unorm;
    let layers = list.len() as u32 * PICTURES as u32;
    let size = Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: layers };
    let usage = STORE | TextureUsages::RENDER_ATTACHMENT;
    let c = g.tex_full("trees afar", size, 7, f8, usage, TextureDimension::D2);
    let n = g.tex_full("trees afar, normals", size, 7, f8, usage, TextureDimension::D2);
    let depth = g.tex("trees afar, depth", SIZE, SIZE, DEPTH, TextureUsages::RENDER_ATTACHMENT);

    let align = g.device.limits().min_uniform_buffer_offset_alignment as u64;
    let step = (std::mem::size_of::<View>() as u64).next_multiple_of(align);
    let views = g.buffer("views of trees", step * layers as u64, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
    let samp = g.device.create_sampler(&SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: MipmapFilterMode::Linear,
        ..Default::default()
    });
    let layout = g.layout(VF, &[B::UniDyn, B::TexArr, B::TexArr, B::Samp, B::TexArr]);
    let bind = g.bind(
        "portraits",
        &layout,
        &[R::Win(&views, std::mem::size_of::<View>() as u64), R::V(&plants.c.v), R::V(&mat.c.v), R::S(&samp), R::V(&plants.n.v)],
    );
    let m = g.shader("portraits", &[wgsl!("portrait")]);
    let attrs = vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm16x2, 3 => Unorm8x4];
    let buffers = [Some(VertexBufferLayout { array_stride: 24, step_mode: VertexStepMode::Vertex, attributes: &attrs })];
    let pipe = |fs| {
        g.raster(Raster {
            label: "portraits",
            layouts: &[&layout],
            fs: Some(fs),
            targets: &[target(f8), target(f8)],
            buffers: &buffers,
            depth: Some((DEPTH, true, CompareFunction::Greater)),
            ..Raster::new(&m)
        })
    };
    let pipes = [pipe("fs_solid"), pipe("fs_leaf")];
    let one = |t: &Tex, layer: u32| {
        t.t.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_mip_level: 0,
            mip_level_count: Some(1),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        })
    };
    for (k, p) in list.iter().enumerate() {
        let first = k as u32 * PICTURES as u32;
        // the tree once and all its sprays, each with the views it is painted from
        let whole = (0..SIDES).map(|side| {
            let a = side as f32 / SIDES as f32 * std::f32::consts::TAU;
            View { right: [a.cos(), 0.0, -a.sin(), 0.0], to: [a.sin(), 0.0, a.cos(), 0.0], size: [p.mid, p.half, 0.0, 0.0] }
        });
        let flat = |half: f32| View { right: [1.0, 0.0, 0.0, 0.0], to: [0.0, 0.0, 1.0, 0.0], size: [half, half, 0.0, 0.0] };
        let mut jobs: Vec<(&Mesh, Vec<View>)> = vec![(&p.mesh, whole.collect())];
        jobs.extend(p.boughs.iter().map(|(m, half)| (m, vec![flat(*half)])));
        let mut layer = first;
        g.once(|enc| {
            for (mesh, from) in &jobs {
                let verts = g.buffer_init("portrait", &mesh.verts, BufferUsages::VERTEX);
                let idx = [Part::Solid, Part::Leaf].map(|part| {
                    (mesh.idx[part as usize].len() as u32, g.buffer_init("portrait", &mesh.idx[part as usize], BufferUsages::INDEX))
                });
                for v in from {
                    g.queue.write_buffer(&views, step * layer as u64, bytemuck::bytes_of(v));
                    let (vc, vn) = (one(&c, layer), one(&n, layer));
                    let clear = Some(Color::TRANSPARENT);
                    let mut pass = g.color_pass(enc, "portraits", &[(&vc, clear), (&vn, clear)], Some((&depth.v, Some(0.0))));
                    pass.set_bind_group(0, &bind, &[(step * layer as u64) as u32]);
                    pass.set_vertex_buffer(0, verts.slice(..));
                    for ((count, idx), pipe) in idx.iter().zip(&pipes) {
                        if *count > 0 {
                            pass.set_pipeline(pipe);
                            pass.set_index_buffer(idx.slice(..), IndexFormat::Uint32);
                            pass.draw_indexed(0..*count, 0, 0..1);
                        }
                    }
                    layer += 1;
                }
            }
        });
    }
    let steps = [mips.prepare(g, &c), mips.prepare(g, &n)];
    g.once(|enc| {
        let mut pass = g.compute_pass(enc, "portraits, smaller");
        for s in &steps {
            mips.run(&mut pass, f8, s);
        }
    });
    Set { c, n }
}
