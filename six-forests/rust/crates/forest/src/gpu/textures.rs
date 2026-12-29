//! The photo-scanned pictures of leaves, bark and soil: packed into array textures on the GPU, with smaller copies.
use super::{
    kit::{Gpu, Slot, draw_into},
    squeeze::Squeezer,
};
use grow::species;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// One atlas: a grid of square cells, the same in all three of its source pictures.
#[derive(Clone, Copy, Debug)]
pub struct Atlas {
    /// File name without `_c.jpg`, `_n.jpg` and `_m.jpg`.
    pub name: &'static str,
    pub columns: u32,
    pub layers: u32,
    /// Whether the mask cuts shapes out, instead of holding heights.
    pub cutout: bool,
}

pub const LEAF: Atlas = Atlas { name: "leaf", columns: 4, layers: 24, cutout: true };
pub const BARK: Atlas = Atlas { name: "bark", columns: 4, layers: 16, cutout: false };
pub const GROUND: Atlas = Atlas { name: "ground", columns: 3, layers: 6, cutout: false };

/// The three source pictures of an atlas: colour; slope x, slope y, roughness; height (or cut-out), occlusion (or
/// twig).
pub struct Sources {
    pub color: wgpu::Texture,
    pub normal: wgpu::Texture,
    pub mask: wgpu::Texture,
}

/// A source picture from its texels: red, green, blue and alpha, a byte each.
pub fn picture(gpu: &Gpu, width: u32, height: u32, rgba: &[u8]) -> wgpu::Texture {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas picture"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let layout =
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) };
    gpu.queue.write_texture(texture.as_image_copy(), rgba, layout, size);
    texture
}

/// The two arrays made from them: colour + height, and slope x, slope y, roughness, occlusion.
pub struct Arrays {
    pub color: wgpu::Texture,
    pub normal: wgpu::Texture,
}

/// Makes array textures from atlases, and smaller copies of any texture.
pub struct Packer {
    cells: wgpu::BindGroupLayout,
    color: wgpu::RenderPipeline,
    normal: wgpu::RenderPipeline,
    halver: Halver,
    squeezer: Option<Squeezer>,
}

impl Packer {
    /// `squeeze` says whether textures may be compressed, see `Squeezer`.
    pub fn new(gpu: &Gpu, squeeze: bool) -> Self {
        let cells = gpu.layout("atlas cell", &[Slot::Sampler, Slot::Tex, Slot::Tex, Slot::Tex, Slot::UniformAt]);
        let shader = gpu.shader("pack", &[]);
        let pipeline = |label, entry| gpu.tool(label, &shader, entry, &cells, FORMAT);
        let (color, normal) = (pipeline("pack colour", "fs_color"), pipeline("pack normal", "fs_normal"));
        Packer {
            color,
            normal,
            cells,
            halver: Halver::new(gpu),
            squeezer: squeeze.then(|| Squeezer::new(gpu)).flatten(),
        }
    }

    /// `size` is the side of a layer in texels. The slopes keep the size of their source if that is smaller. They are
    /// not squeezed: they would suffer, as their channels vary by themselves.
    pub fn pack(&self, gpu: &Gpu, atlas: Atlas, src: &Sources, size: u32) -> Arrays {
        let side = |t: &wgpu::Texture| size.min(t.width() / atlas.columns);
        let arrays =
            Arrays { color: array(gpu, atlas, side(&src.color)), normal: array(gpu, atlas, side(&src.normal)) };
        let bind = self.bind_cells(gpu, atlas, src);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for layer in 0..atlas.layers {
            for (pipeline, texture) in [(&self.color, &arrays.color), (&self.normal, &arrays.normal)] {
                let view = one_level(texture, layer, 0);
                let mut pass = draw_into(&mut enc, atlas.name, &view, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, &bind, &[layer * CELL_STRIDE]);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
        self.halver.fill(gpu, &arrays.color);
        self.halver.fill(gpu, &arrays.normal);
        Arrays { color: self.squeezed(gpu, arrays.color, atlas.cutout), ..arrays }
    }

    /// The same texture in a quarter of the memory, if the device was asked for `Squeezer::FEATURES`. `cutout` says that
    /// its alpha is opacity, and its colours count for little where that is low.
    pub fn squeezed(&self, gpu: &Gpu, texture: wgpu::Texture, cutout: bool) -> wgpu::Texture {
        let Some(squeezer) = &self.squeezer else { return texture };
        let small = squeezer.squeeze(gpu, &texture, cutout);
        texture.destroy(); // a browser would keep it until it next collects garbage
        small
    }

    fn bind_cells(&self, gpu: &Gpu, atlas: Atlas, src: &Sources) -> wgpu::BindGroup {
        let rows = atlas.layers.div_ceil(atlas.columns);
        let mut cells = vec![0u8; (atlas.layers * CELL_STRIDE) as usize];
        for layer in 0..atlas.layers {
            let cell = [layer % atlas.columns, layer / atlas.columns, atlas.columns, rows].map(|v| v as f32);
            let at = (layer * CELL_STRIDE) as usize;
            cells[at..at + 16].copy_from_slice(bytemuck::bytes_of(&cell));
        }
        let cells = gpu.buffer("atlas cells", &cells, wgpu::BufferUsages::UNIFORM);
        let view = |t: &wgpu::Texture| t.create_view(&Default::default());
        let (color, normal, mask) = (view(&src.color), view(&src.normal), view(&src.mask));
        use wgpu::BindingResource as R;
        let smooth = gpu.device.create_sampler(&smooth("atlas", wgpu::AddressMode::ClampToEdge));
        gpu.bind(
            "atlas",
            &self.cells,
            &[
                R::Sampler(&smooth),
                R::TextureView(&color),
                R::TextureView(&normal),
                R::TextureView(&mask),
                R::Buffer(wgpu::BufferBinding { buffer: &cells, offset: 0, size: wgpu::BufferSize::new(16) }),
            ],
        )
    }

    /// Fill all smaller copies of a texture from its largest one.
    pub fn fill_mips(&self, gpu: &Gpu, texture: &wgpu::Texture) {
        self.halver.fill(gpu, texture);
    }
}

/// Dynamic uniform offsets must be multiples of this.
const CELL_STRIDE: u32 = 256;

/// Each smaller copy is the average of two by two texels of the one before.
struct Halver {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
}

impl Halver {
    fn new(gpu: &Gpu) -> Self {
        let layout = gpu.layout("halve", &[Slot::Sampler, Slot::Tex]);
        let pipeline = gpu.tool("halve", &gpu.shader("pack", &["HALVE"]), "fs_halve", &layout, FORMAT);
        let sampler = gpu.device.create_sampler(&smooth("halve", wgpu::AddressMode::ClampToEdge));
        Halver { layout, pipeline, sampler }
    }

    /// The GPU gets one layer after another and is waited for. Every pass holds some memory until it is done: with all of
    /// them on their way at once, that came to about 1 GB on a Mac. (In a browser nobody can wait, and the call does
    /// nothing.)
    fn fill(&self, gpu: &Gpu, texture: &wgpu::Texture) {
        for layer in 0..texture.depth_or_array_layers() {
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            for level in 1..texture.mip_level_count() {
                let from = one_level(texture, layer, level - 1);
                let items = [wgpu::BindingResource::Sampler(&self.sampler), wgpu::BindingResource::TextureView(&from)];
                let bind = gpu.bind("halve", &self.layout, &items);
                let to = one_level(texture, layer, level);
                let mut pass = draw_into(&mut enc, "halve", &to, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &bind, &[]);
                pass.draw(0..3, 0..1);
            }
            gpu.queue.submit([enc.finish()]);
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        }
    }
}

pub fn one_level(texture: &wgpu::Texture, layer: u32, level: u32) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2),
        base_mip_level: level,
        mip_level_count: Some(1),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

fn array(gpu: &Gpu, atlas: Atlas, size: u32) -> wgpu::Texture {
    mipped(gpu, atlas.name, size, size, atlas.layers)
}

/// An empty colour texture with room for all its smaller copies; see `Packer::fill_mips`.
pub fn mipped(gpu: &Gpu, label: &str, width: u32, height: u32, layers: u32) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: layers },
        mip_level_count: width.max(height).ilog2() + 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// A sampler that blends between texels and between sizes.
pub fn smooth(label: &'static str, edge: wgpu::AddressMode) -> wgpu::SamplerDescriptor<'static> {
    wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: edge,
        address_mode_v: edge,
        address_mode_w: edge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    }
}

/// The bind groups with all scanned materials (see plants.wgsl and soil.wgsl).
pub struct Materials {
    pub plants_layout: wgpu::BindGroupLayout,
    pub plants: wgpu::BindGroup,
    pub ground_layout: wgpu::BindGroupLayout,
    pub ground: wgpu::BindGroup,
}

impl Materials {
    pub fn new(gpu: &Gpu, leaf: &Arrays, bark: &Arrays, ground: &Arrays) -> Self {
        use wgpu::BindingResource as R;
        let sharp = |label, edge| {
            let desc = wgpu::SamplerDescriptor { anisotropy_clamp: 8, ..smooth(label, edge) };
            gpu.device.create_sampler(&desc)
        };
        let clamped = sharp("leaf", wgpu::AddressMode::ClampToEdge);
        let repeating = sharp("material", wgpu::AddressMode::Repeat);
        let view = |t: &wgpu::Texture| {
            let dimension = Some(wgpu::TextureViewDimension::D2Array);
            t.create_view(&wgpu::TextureViewDescriptor { dimension, ..Default::default() })
        };
        let palette = gpu.buffer("palette", &palette_bytes(), wgpu::BufferUsages::UNIFORM);

        let array = Slot::Array;
        let plants_layout =
            gpu.layout("plants", &[Slot::Sampler, Slot::Sampler, array, array, array, array, Slot::Uniform]);
        let plants = gpu.bind(
            "plants",
            &plants_layout,
            &[
                R::Sampler(&clamped),
                R::Sampler(&repeating),
                R::TextureView(&view(&leaf.color)),
                R::TextureView(&view(&leaf.normal)),
                R::TextureView(&view(&bark.color)),
                R::TextureView(&view(&bark.normal)),
                palette.as_entire_binding(),
            ],
        );
        let ground_layout = gpu.layout("ground", &[Slot::Sampler, array, array]);
        let ground = gpu.bind(
            "ground",
            &ground_layout,
            &[R::Sampler(&repeating), R::TextureView(&view(&ground.color)), R::TextureView(&view(&ground.normal))],
        );
        Materials { plants_layout, plants, ground_layout, ground }
    }
}

/// `Palette` in plants.wgsl: leaf colours, then bark tints, each padded to four floats.
fn palette_bytes() -> Vec<u8> {
    let padded = species::palette().into_iter().chain(species::tints()).map(|[r, g, b]| [r, g, b, 0.0f32]);
    padded.flat_map(|c| bytemuck::bytes_of(&c).to_vec()).collect()
}
