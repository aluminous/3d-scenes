//! What every shader can see: the numbers of the frame, maps of the land, noise, sky, clouds and sun shadows.
use super::kit::{DEPTH, Gpu, HDR};
use super::rim::Rim;
use super::textures::{Packer, mipped, smooth};
use crate::{engine::Step, frame::Frame};
use grow::{volume, world};
use wgpu::{AddressMode, TextureFormat, TextureUsages};

/// Side of the map of the hills, one texel every six metres.
const HILLS_SIZE: u32 = 256;
const SKY_SIZE: (u32, u32) = (256, 128);
const NOISE_SIZE: u32 = 64;

/// The views a frame is drawn from, in the order their `Frame`s lie in the buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Camera,
    /// The same view, for the passes that make the picture out of the scene.
    Picture,
    NearShadow,
    FarShadow,
}

pub struct Common {
    frames: wgpu::Buffer,
    rim: Rim,
    land: Land,
    shared: Shared,
    /// Height below which the hills hide the sun, and that of the land itself.
    pub hills: wgpu::TextureView,
    /// The clear sky in every direction.
    pub sky: wgpu::TextureView,
    /// The clouds in every direction, light and transparency.
    pub cloud: wgpu::TextureView,
    near_shadow: wgpu::TextureView,
    /// One of these is in use while the other is being drawn.
    far_shadows: [wgpu::TextureView; 2],
    in_use: usize,
    /// Bind group 0 with everything in it, once with each of the far shadow maps.
    full: [wgpu::BindGroup; 2],
    /// The same with blanks for sky, clouds and shadows, for passes that are only just making those.
    pub blank: wgpu::BindGroup,
}

/// Maps of the land, rewritten when a new world is grown.
struct Land {
    height: wgpu::Texture,
    slope: wgpu::Texture,
    biomes: [wgpu::Texture; 2],
}

/// Bindings that stay the same in every variant of the group.
struct Shared {
    samplers: [wgpu::Sampler; 4],
    land: [wgpu::TextureView; 4],
    noise: wgpu::TextureView,
    no_color: wgpu::TextureView,
    no_depth: wgpu::TextureView,
}

impl Common {
    /// Distance between two `Frame`s in a uniform buffer; dynamic offsets are multiples of 256.
    pub const STRIDE: u64 = (size_of::<Frame>() as u64).next_multiple_of(256);

    pub fn new(gpu: &Gpu, shadow_size: u32, cloud_size: u32) -> Self {
        let uniform = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let frames = gpu.space("frames", Self::STRIDE * 4, uniform);
        let land = Land::new(gpu);
        let shared = Shared::new(gpu, &land);
        let hills = gpu.target("hills", HILLS_SIZE, HILLS_SIZE, TextureFormat::Rg16Float);
        let sky = gpu.target("sky", SKY_SIZE.0, SKY_SIZE.1, HDR);
        let cloud = gpu.target("clouds", cloud_size, cloud_size, HDR);
        let shadow = |label| gpu.target(label, shadow_size, shadow_size, DEPTH);
        let near_shadow = shadow("near shadow");
        let far_shadows = ["far shadow a", "far shadow b"].map(shadow);
        let no = &shared.no_color;
        let blank = shared.bind(gpu, &frames, [no, no, no], [&shared.no_depth, &shared.no_depth]);
        let full =
            far_shadows.each_ref().map(|far| shared.bind(gpu, &frames, [&hills, &sky, &cloud], [&near_shadow, far]));
        let rim = Rim::new(gpu);
        Common { frames, rim, land, shared, hills, sky, cloud, near_shadow, far_shadows, in_use: 0, full, blank }
    }

    pub fn set_world(&self, gpu: &Gpu, packer: &Packer, world: &world::World) {
        let land = &self.land;
        write(gpu, &land.biomes[0], &world.ba);
        write(gpu, &land.biomes[1], &world.bb);
        let [height, slope] = [Rim::HEIGHT, Rim::SLOPE].map(|format| plain(gpu, "grown", land.height.size(), format));
        write(gpu, &height, bytemuck::cast_slice(&world.h));
        write(gpu, &slope, &world.nrm);
        self.rim.cut(gpu, [&height, &slope], [&land.height, &land.slope]);
        [height, slope].iter().for_each(wgpu::Texture::destroy);
        packer.fill_mips(gpu, &land.slope);
    }

    /// Bind group 0 with everything in it.
    pub fn full(&self) -> &wgpu::BindGroup {
        &self.full[self.in_use]
    }

    /// The shadow maps to draw into.
    pub fn shadows(&self) -> [&wgpu::TextureView; 2] {
        [&self.near_shadow, &self.far_shadows[1 - self.in_use]]
    }

    /// The new far shadow map is complete: use it from now on.
    pub fn swap_far_shadows(&mut self) {
        self.in_use = 1 - self.in_use;
    }

    /// Hand the numbers of this frame to the shaders. The shadow views differ only in their projection.
    pub fn upload(&self, gpu: &Gpu, step: &Step) {
        let [near, far] = step.shadow_vp.map(|view_proj| Frame { view_proj, ..step.frame });
        let views = [
            (View::Camera, step.frame),
            (View::Picture, step.picture),
            (View::NearShadow, near),
            (View::FarShadow, far),
        ];
        for (view, frame) in views {
            gpu.queue.write_buffer(&self.frames, Self::offset(view) as u64, bytemuck::bytes_of(&frame));
        }
    }

    /// The dynamic offset that selects a view.
    pub fn offset(view: View) -> u32 {
        view as u32 * Self::STRIDE as u32
    }

    /// A blank group over a buffer of other `Frame`s, `STRIDE` bytes apart.
    pub fn view_group(&self, gpu: &Gpu, frames: &wgpu::Buffer) -> wgpu::BindGroup {
        let no = &self.shared.no_color;
        self.shared.bind(gpu, frames, [no, no, no], [&self.shared.no_depth, &self.shared.no_depth])
    }
}

impl Land {
    fn new(gpu: &Gpu) -> Self {
        let (n, b) = (world::N as u32, world::BN as u32);
        Land {
            height: gpu.target("height", n, n, Rim::HEIGHT).texture().clone(),
            slope: mipped(gpu, "slope", n, n, 1),
            biomes: ["biomes a", "biomes b"].map(|label| plain(gpu, label, flat(b), TextureFormat::Rgba8Unorm)),
        }
    }
}

impl Shared {
    fn new(gpu: &Gpu, land: &Land) -> Self {
        let sampler = |desc| gpu.device.create_sampler(&desc);
        let samplers = [
            sampler(wgpu::SamplerDescriptor { anisotropy_clamp: 4, ..smooth("clamped", AddressMode::ClampToEdge) }),
            sampler(smooth("repeating", AddressMode::Repeat)),
            sampler(wgpu::SamplerDescriptor {
                address_mode_v: AddressMode::ClampToEdge,
                ..smooth("sky", AddressMode::Repeat)
            }),
            sampler(wgpu::SamplerDescriptor {
                compare: Some(wgpu::CompareFunction::LessEqual),
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..smooth("shadow", AddressMode::ClampToEdge)
            }),
        ];
        let cube = wgpu::Extent3d { depth_or_array_layers: NOISE_SIZE, ..flat(NOISE_SIZE) };
        let noise = plain(gpu, "noise", cube, TextureFormat::Rg8Unorm);
        write(gpu, &noise, &volume::volume_noise());
        Shared {
            samplers,
            land: [&land.height, &land.slope, &land.biomes[0], &land.biomes[1]].map(whole),
            noise: whole(&noise),
            no_color: gpu.target("no colour", 1, 1, HDR),
            no_depth: gpu.target("no depth", 1, 1, DEPTH),
        }
    }

    /// The bindings of common.wgsl, in order.
    fn bind(
        &self,
        gpu: &Gpu,
        frames: &wgpu::Buffer,
        air: [&wgpu::TextureView; 3],
        shadow: [&wgpu::TextureView; 2],
    ) -> wgpu::BindGroup {
        use wgpu::BindingResource as R;
        let size = wgpu::BufferSize::new(size_of::<Frame>() as u64);
        let mut items = vec![R::Buffer(wgpu::BufferBinding { buffer: frames, offset: 0, size })];
        items.extend(self.samplers.iter().map(R::Sampler));
        let textures = self.land.iter().chain(air).chain([&self.noise]).chain(shadow);
        items.extend(textures.map(R::TextureView));
        gpu.bind("common", &gpu.common, &items)
    }
}

fn whole(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&Default::default())
}

fn flat(side: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 }
}

/// A texture that is written by the CPU. More than one layer deep, it is a volume.
fn plain(gpu: &Gpu, label: &str, size: wgpu::Extent3d, format: TextureFormat) -> wgpu::Texture {
    let deep = size.depth_or_array_layers > 1;
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: if deep { wgpu::TextureDimension::D3 } else { wgpu::TextureDimension::D2 },
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Fill the largest level of a texture.
fn write(gpu: &Gpu, texture: &wgpu::Texture, data: &[u8]) {
    let size = texture.size();
    let texel = texture.format().block_copy_size(None).expect("a plain colour format");
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(size.width * texel),
        rows_per_image: Some(size.height),
    };
    gpu.queue.write_texture(texture.as_image_copy(), data, layout, size);
}
