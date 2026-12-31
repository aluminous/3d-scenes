//! Small helpers for talking to the graphics card.
use crate::materials::Picture;
use wgpu::*;

/// What a shader finds at a binding.
#[derive(Clone, Copy)]
pub enum Slot {
    Uniform,
    Rows,
    /// Rows that a compute pass writes.
    Fills,
    Picture,
    Volume,
    Numbers,
    Depth,
    Sampler,
    /// A sampler that compares with a depth.
    Compare,
}
/// How a pass draws.
pub struct Recipe<'a> {
    pub name: &'a str,
    pub code: &'a ShaderModule,
    pub vertex: &'a str,
    pub fragment: Option<&'a str>,
    pub groups: [Option<&'a BindGroupLayout>; 3],
    pub buffers: &'a [VertexBufferLayout<'a>],
    pub targets: &'a [ColorTargetState],
    pub depth: Option<DepthStencilState>,
}

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
}
impl Gpu {
    pub fn shader(&self, name: &str, code: &str) -> ShaderModule {
        let code = [code, &crate::builder::numbers()].concat();
        self.device.create_shader_module(ShaderModuleDescriptor { label: Some(name), source: ShaderSource::Wgsl(code.into()) })
    }
    pub fn layout(&self, slots: &[Slot]) -> BindGroupLayout {
        let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let texture = |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let float = TextureSampleType::Float { filterable: true };
        let entry = |(i, slot): (usize, &Slot)| BindGroupLayoutEntry {
            binding: i as u32,
            visibility: ShaderStages::COMPUTE | if let Slot::Fills = slot { ShaderStages::NONE } else { ShaderStages::VERTEX_FRAGMENT },
            count: None,
            ty: match slot {
                Slot::Uniform => buffer(BufferBindingType::Uniform),
                Slot::Rows => buffer(BufferBindingType::Storage { read_only: true }),
                Slot::Fills => buffer(BufferBindingType::Storage { read_only: false }),
                Slot::Picture => texture(float, TextureViewDimension::D2),
                Slot::Volume => texture(float, TextureViewDimension::D3),
                Slot::Numbers => texture(TextureSampleType::Uint, TextureViewDimension::D2),
                Slot::Depth => texture(TextureSampleType::Depth, TextureViewDimension::D2),
                Slot::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
                Slot::Compare => BindingType::Sampler(SamplerBindingType::Comparison),
            },
        };
        let entries: Vec<_> = slots.iter().enumerate().map(entry).collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &entries })
    }
    pub fn bind(&self, layout: &BindGroupLayout, what: Vec<BindingResource>) -> BindGroup {
        let entry = |(i, resource)| BindGroupEntry { binding: i as u32, resource };
        let entries: Vec<_> = what.into_iter().enumerate().map(entry).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries })
    }
    pub fn pipeline(&self, r: Recipe) -> RenderPipeline {
        let layout = PipelineLayoutDescriptor { label: Some(r.name), bind_group_layouts: &r.groups, immediate_size: 0 };
        let layout = self.device.create_pipeline_layout(&layout);
        let buffers: Vec<_> = r.buffers.iter().cloned().map(Some).collect();
        let targets: Vec<_> = r.targets.iter().cloned().map(Some).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(r.name),
            layout: Some(&layout),
            vertex: VertexState { module: r.code, entry_point: Some(r.vertex), compilation_options: Default::default(), buffers: &buffers },
            primitive: Default::default(),
            depth_stencil: r.depth,
            multisample: Default::default(),
            fragment: r.fragment.map(|f| FragmentState {
                module: r.code,
                entry_point: Some(f),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }
    pub fn compute(&self, name: &str, code: &str, entry: &str, groups: [&BindGroupLayout; 3]) -> ComputePipeline {
        let layout = PipelineLayoutDescriptor { label: Some(name), bind_group_layouts: &groups.map(Some), immediate_size: 0 };
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(name),
            layout: Some(&self.device.create_pipeline_layout(&layout)),
            module: &self.shader(name, code),
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    }

    pub fn buffer(&self, usage: BufferUsages, size: u64) -> Buffer {
        self.device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false })
    }
    pub fn filled(&self, usage: BufferUsages, data: &[u8]) -> Buffer {
        let buffer = self.buffer(usage | BufferUsages::COPY_DST, data.len() as u64);
        self.queue.write_buffer(&buffer, 0, data);
        buffer
    }
    /// A picture that passes draw into and look things up in.
    pub fn target(&self, [w, h]: [u32; 2], format: TextureFormat, more: TextureUsages) -> TextureView {
        let usage = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | more;
        self.texture(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, 1, format, usage).create_view(&Default::default())
    }
    /// Depths that nobody asks for after the pass. Many phones need no memory for them.
    pub fn passing(&self, [w, h]: [u32; 2]) -> TextureView {
        let saves = self.device.adapter_info().transient_saves_memory == Some(true);
        let usage = TextureUsages::RENDER_ATTACHMENT | if saves { TextureUsages::TRANSIENT_ATTACHMENT } else { TextureUsages::empty() };
        self.texture(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, 1, DEPTH, usage).create_view(&Default::default())
    }
    fn texture(&self, size: Extent3d, mip_level_count: u32, format: TextureFormat, usage: TextureUsages) -> Texture {
        let dimension = if size.depth_or_array_layers > 1 { TextureDimension::D3 } else { TextureDimension::D2 };
        let view_formats = &[];
        self.device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count,
            sample_count: 1,
            dimension,
            format,
            usage,
            view_formats,
            texture_binding_view_dimension: None,
        })
    }
    /// A drawing with all four channels or only the first, and perhaps with ever smaller copies for things far away.
    pub fn picture(&self, mut p: Picture, format: TextureFormat, small: bool) -> TextureView {
        let levels = if small { p.w.max(p.h).ilog2() + 1 } else { 1 };
        let size = |p: &Picture| Extent3d { width: p.w as u32, height: p.h as u32, depth_or_array_layers: 1 };
        let texture = self.texture(size(&p), levels, format, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        for level in 0..levels {
            if level > 0 {
                p = p.halved();
            }
            let size = size(&p);
            if format == TextureFormat::R8Unorm {
                self.write(&texture, level, size, &p.data.iter().step_by(4).copied().collect::<Vec<_>>());
            } else {
                self.write(&texture, level, size, &p.data);
            }
        }
        texture.create_view(&Default::default())
    }
    /// A block of single numbers, as wide as it is deep.
    pub fn volume(&self, n: usize, data: &[u8]) -> TextureView {
        let size = Extent3d { width: n as u32, height: n as u32, depth_or_array_layers: n as u32 };
        let texture = self.texture(size, 1, TextureFormat::R8Unorm, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        self.write(&texture, 0, size, data);
        texture.create_view(&Default::default())
    }
    fn write(&self, texture: &Texture, mip_level: u32, size: Extent3d, data: &[u8]) {
        let to = TexelCopyTextureInfo { texture, mip_level, origin: Origin3d::ZERO, aspect: TextureAspect::All };
        let row = texture.format().block_copy_size(None).unwrap_or(4) * size.width;
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(size.height) };
        self.queue.write_texture(to, data, layout, size);
    }
    pub fn sampler(&self, around: AddressMode, small: bool, compare: Option<CompareFunction>) -> Sampler {
        self.device.create_sampler(&SamplerDescriptor {
            address_mode_u: around,
            address_mode_v: around,
            address_mode_w: around,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: if small { MipmapFilterMode::Linear } else { MipmapFilterMode::Nearest },
            anisotropy_clamp: if small { 4 } else { 1 },
            compare,
            ..Default::default()
        })
    }
}

/// A buffer that is written anew whenever its contents change, and that grows when it has to.
pub struct Stream(pub Buffer);
impl Stream {
    pub fn new(gpu: &Gpu, usage: BufferUsages) -> Self {
        Stream(gpu.buffer(usage | BufferUsages::COPY_DST, 256))
    }
    pub fn write<T: bytemuck::Pod>(&mut self, gpu: &Gpu, data: &[T]) {
        let data: &[u8] = bytemuck::cast_slice(data);
        let size = data.len() as u64;
        if size > self.0.size() {
            self.0 = gpu.buffer(self.0.usage(), (size + size / 2).next_multiple_of(4));
        }
        gpu.queue.write_buffer(&self.0, 0, data);
    }
}

pub const DEPTH: TextureFormat = TextureFormat::Depth24Plus;
/// One number for every group of 64 that is drawn.
pub const GROUPS: VertexBufferLayout =
    VertexBufferLayout { array_stride: 4, step_mode: VertexStepMode::Instance, attributes: &vertex_attr_array![0 => Uint32] };

/// Whatever is nearer than everything before it is drawn.
pub fn ahead_of_others() -> DepthStencilState {
    DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(true),
        depth_compare: Some(CompareFunction::LessEqual),
        stencil: Default::default(),
        bias: Default::default(),
    }
}
/// A picture to draw into, starting from one colour.
pub fn color(view: &TextureView, from: Color) -> RenderPassColorAttachment<'_> {
    let ops = Operations { load: LoadOp::Clear(from), store: StoreOp::Store };
    RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops }
}
/// Depths to draw into, starting afresh or going on with what is there.
pub fn depth(view: &TextureView, fresh: bool, store: StoreOp) -> RenderPassDepthStencilAttachment<'_> {
    let load = if fresh { LoadOp::Clear(1.0) } else { LoadOp::Load };
    RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load, store }), stencil_ops: None }
}
