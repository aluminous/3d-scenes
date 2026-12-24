//! Squeezes textures into the compressed format of the graphics device while loading. They take a quarter of the memory
//! then, and a quarter of the traffic every time they are looked at.
use super::{
    kit::{Gpu, Slot},
    textures::one_level,
};
use wgpu::{AstcBlock, AstcChannel, Features, TextureFormat};

/// Formats that hold 4 by 4 texels in 16 bytes, and the features they need. A device has one of them, or none.
const FORMATS: [(Features, TextureFormat, &[&str]); 2] = [
    (Features::TEXTURE_COMPRESSION_BC, TextureFormat::Bc7RgbaUnorm, &[]),
    (
        Features::TEXTURE_COMPRESSION_ASTC,
        TextureFormat::Astc { block: AstcBlock::B4x4, channel: AstcChannel::Unorm },
        &["ASTC"],
    ),
];
const BLOCK: u32 = 16;

pub struct Squeezer {
    format: TextureFormat,
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
    tables: wgpu::Buffer,
}

impl Squeezer {
    /// Worth asking a device for.
    pub const FEATURES: Features = Features::TEXTURE_COMPRESSION_BC.union(Features::TEXTURE_COMPRESSION_ASTC);

    /// Nothing if the device cannot sample any of the formats.
    pub fn new(gpu: &Gpu) -> Option<Self> {
        let (_, format, defines) = FORMATS.into_iter().find(|(f, ..)| gpu.device.features().contains(*f))?;
        let layout = gpu.layout("squeeze", &[Slot::Raw, Slot::Write, Slot::UniformAt, Slot::Uniform]);
        Some(Squeezer {
            format,
            pipeline: gpu.tool_compute("squeeze", &gpu.shader("squeeze", defines), "squeeze", &layout),
            layout,
            tables: gpu.buffer("squeeze tables", bytemuck::cast_slice(&tables()), wgpu::BufferUsages::UNIFORM),
        })
    }

    /// A squeezed copy of an array with all its smaller copies. `cutout` says that its alpha is opacity, so that
    /// nobody sees the colours where it is low.
    pub fn squeeze(&self, gpu: &Gpu, texture: &wgpu::Texture, cutout: bool) -> wgpu::Texture {
        let squeezed = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("squeezed"),
            size: texture.size(),
            mip_level_count: texture.mip_level_count(),
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let levels = Level::all(texture);
        let last = levels.last().expect("a texture has at least one level");
        let blocks = gpu.space(
            "blocks",
            u64::from((last.first + last.row * last.high) * BLOCK),
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        let mut jobs = vec![0u8; levels.len() * Level::STRIDE as usize];
        for (level, job) in levels.iter().zip(jobs.chunks_mut(Level::STRIDE as usize)) {
            job[..16].copy_from_slice(bytemuck::bytes_of(&[level.first, level.row, u32::from(cutout), 0]));
        }
        let jobs = gpu.buffer("squeeze jobs", &jobs, wgpu::BufferUsages::UNIFORM);

        // Layer by layer through the same buffer
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for layer in 0..texture.depth_or_array_layers() {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            for (i, level) in levels.iter().enumerate() {
                let bind = self.bind(gpu, &one_level(texture, layer, i as u32), &blocks, &jobs);
                pass.set_bind_group(0, &bind, &[i as u32 * Level::STRIDE]);
                pass.dispatch_workgroups(level.wide.div_ceil(8), level.high.div_ceil(8), 1);
            }
            drop(pass);
            for (i, level) in levels.iter().enumerate() {
                level.copy(&mut enc, &blocks, &squeezed, layer, i as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
        blocks.destroy();
        squeezed
    }

    fn bind(&self, gpu: &Gpu, from: &wgpu::TextureView, blocks: &wgpu::Buffer, jobs: &wgpu::Buffer) -> wgpu::BindGroup {
        use wgpu::BindingResource as R;
        let job = wgpu::BufferBinding { buffer: jobs, offset: 0, size: wgpu::BufferSize::new(16) };
        let items = [R::TextureView(from), blocks.as_entire_binding(), R::Buffer(job), self.tables.as_entire_binding()];
        gpu.bind("squeeze", &self.layout, &items)
    }
}

/// Where one of the smaller copies goes in the buffer, all counted in blocks.
struct Level {
    wide: u32,
    high: u32,
    first: u32,
    /// From one row to the next: copies want rows of a multiple of 256 bytes.
    row: u32,
}

impl Level {
    /// Distance between jobs in their buffer.
    const STRIDE: u32 = 256;

    fn all(texture: &wgpu::Texture) -> Vec<Level> {
        let mut first = 0;
        let level = |i: u32| {
            let blocks = |side: u32| (side >> i).max(1).div_ceil(4);
            let (wide, high) = (blocks(texture.width()), blocks(texture.height()));
            let row = wide.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT / BLOCK);
            let level = Level { wide, high, first, row };
            first += row * high;
            level
        };
        (0..texture.mip_level_count()).map(level).collect()
    }

    fn copy(&self, enc: &mut wgpu::CommandEncoder, blocks: &wgpu::Buffer, to: &wgpu::Texture, layer: u32, level: u32) {
        let layout = wgpu::TexelCopyBufferLayout {
            offset: u64::from(self.first * BLOCK),
            bytes_per_row: Some(self.row * BLOCK),
            rows_per_image: Some(self.high),
        };
        let place = wgpu::TexelCopyTextureInfo {
            texture: to,
            mip_level: level,
            origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
            aspect: wgpu::TextureAspect::All,
        };
        let size = wgpu::Extent3d { width: self.wide * 4, height: self.high * 4, depth_or_array_layers: 1 };
        enc.copy_buffer_to_texture(wgpu::TexelCopyBufferInfo { buffer: blocks, layout }, place, size);
    }
}

/// `TABLES` of squeeze.wgsl: what ASTC makes of colour values in 192 steps, and of digits from 0 to 2.
fn tables() -> [u32; 512] {
    let mut tables = [0; 512];
    let steps: Vec<(u32, u32)> = (0..192).map(|code| (astc_value(code), code)).collect();
    for (value, entry) in tables[..256].iter_mut().enumerate() {
        let nearest = steps.iter().min_by_key(|(v, _)| v.abs_diff(value as u32)).expect("there are 192");
        *entry = nearest.0 << 8 | nearest.1;
    }
    for packed in (0..256).rev() {
        tables[256 + astc_digits(packed) as usize] = packed;
    }
    tables
}

/// The value from 0 to 255 that a code stands for: a digit from 0 to 2 times 64, plus six bits.
fn astc_value(code: u32) -> u32 {
    let (digit, bits) = (code >> 6, code & 63);
    let a = if bits & 1 == 1 { 511 } else { 0 };
    let high = bits >> 1;
    let b = high << 4 | high >> 4;
    let t = (digit * 5 + b) ^ a;
    a & 0x80 | t >> 2
}

/// The five digits from 0 to 2 that eight bits stand for, as d0 + 3 d1 + 9 d2 + 27 d3 + 81 d4.
fn astc_digits(packed: u32) -> u32 {
    let bits = |low: u32, count: u32| packed >> low & ((1 << count) - 1);
    let (c, d3, d4) = if bits(2, 3) == 7 {
        (bits(5, 3) << 2 | bits(0, 2), 2, 2)
    } else if bits(5, 2) == 3 {
        (bits(0, 5), bits(7, 1), 2)
    } else {
        (bits(0, 5), bits(5, 2), bits(7, 1))
    };
    let (d0, d1, d2) = if c & 3 == 3 {
        ((c >> 3 & 1) << 1 | (c >> 2 & 1 & !(c >> 3)), c >> 4, 2)
    } else if c >> 2 & 3 == 3 {
        (c & 3, 2, 2)
    } else {
        ((c >> 1 & 1) << 1 | (c & 1 & !(c >> 1)), c >> 2 & 3, c >> 4)
    };
    d0 + 3 * d1 + 9 * d2 + 27 * d3 + 81 * d4
}
