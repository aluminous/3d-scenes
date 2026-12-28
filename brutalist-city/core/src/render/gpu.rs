//! Small helpers over wgpu: buffers, textures, bindings, pipelines, and passes that can be timed.

use std::num::NonZeroU64;
use std::sync::Mutex;
use wgpu::*;

/// Light on its way to the screen can be a thousand times as bright as white paper.
pub const LIGHT: TextureFormat = TextureFormat::Rgba16Float;
pub const BYTES: TextureFormat = TextureFormat::Rgba8Unorm;
/// Two numbers are enough.
pub const PAIR: TextureFormat = TextureFormat::Rg16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

/// Joins shader files, as WGSL has no way to include one in another.
macro_rules! wgsl {
    ($($name:literal)+) => { concat!($(include_str!(concat!("../shaders/", $name, ".wgsl")), "\n"),+) };
}
pub(crate) use wgsl;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    /// Measures every pass. Only for tests.
    pub timer: Option<Timer>,
    /// Whether what is drawn can be read back. Only for tests.
    pub readable: bool,
}

/// What a binding of a layout holds.
#[derive(Clone, Copy)]
pub enum Holds {
    /// A uniform of that many bytes; one of many in a buffer, picked when it is bound, if `Slot`.
    Uniform(u64),
    Slot(u64),
    /// A list, to be read or to be filled.
    List,
    Fill,
    Texture,
    Layers,
    /// A texture that has a depth as well, to be read or to be filled.
    Space,
    FillSpace,
    /// Read texel by texel only.
    Depth,
    DepthLayers,
    Sampler,
    /// Takes the nearest texel, which is all that depth allows.
    Nearest,
    Compare,
    /// What rays may meet: see rays.rs.
    Scene,
}

impl Holds {
    fn ty(self) -> BindingType {
        use TextureViewDimension::{D2, D2Array, D3};
        let uniform = |has_dynamic_offset, size| BindingType::Buffer {
            ty: BufferBindingType::Uniform,
            has_dynamic_offset,
            min_binding_size: NonZeroU64::new(size),
        };
        let list = |read_only| BindingType::Buffer {
            ty: BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let texture =
            |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let color = TextureSampleType::Float { filterable: true };
        match self {
            Holds::Uniform(size) => uniform(false, size),
            Holds::Slot(size) => uniform(true, size),
            Holds::List => list(true),
            Holds::Fill => list(false),
            Holds::Texture => texture(color, D2),
            Holds::Layers => texture(color, D2Array),
            Holds::Space => texture(color, D3),
            Holds::FillSpace => BindingType::StorageTexture {
                access: StorageTextureAccess::WriteOnly,
                format: LIGHT,
                view_dimension: D3,
            },
            Holds::Depth => texture(TextureSampleType::Depth, D2),
            Holds::DepthLayers => texture(TextureSampleType::Depth, D2Array),
            Holds::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
            Holds::Nearest => BindingType::Sampler(SamplerBindingType::NonFiltering),
            Holds::Compare => BindingType::Sampler(SamplerBindingType::Comparison),
            Holds::Scene => BindingType::AccelerationStructure { vertex_return: false },
        }
    }
}

/// How something is drawn.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub label: &'a str,
    pub module: &'a ShaderModule,
    pub vertex: &'a str,
    /// Without one only depth is written.
    pub fragment: Option<&'a str>,
    pub layouts: &'a [&'a BindGroupLayout],
    pub buffers: &'a [VertexBufferLayout<'a>],
    pub constants: &'a [(&'a str, f64)],
    pub targets: &'a [ColorTargetState],
    /// `true`: it also hides what is behind it.
    pub depth: Option<bool>,
    pub depth_compare: CompareFunction,
    /// Moves depth away from the light in shadow maps.
    pub bias: DepthBiasState,
    /// Leaves out one side of every face. The front is the side from which its corners run counterclockwise.
    pub cull: Option<Face>,
}

impl<'a> Look<'a> {
    pub fn new(label: &'a str, module: &'a ShaderModule, vertex: &'a str, fragment: Option<&'a str>) -> Self {
        Self {
            label,
            module,
            vertex,
            fragment,
            layouts: &[],
            buffers: &[],
            constants: &[],
            targets: &[],
            depth: None,
            depth_compare: CompareFunction::LessEqual,
            bias: DepthBiasState { constant: 0, slope_scale: 0., clamp: 0. },
            cull: None,
        }
    }
}

pub const fn target(format: TextureFormat, blend: Option<BlendState>) -> ColorTargetState {
    ColorTargetState { format, blend, write_mask: ColorWrites::ALL }
}

/// Adds to what is there.
pub const ADD: BlendState = {
    let add =
        BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
    BlendState { color: add, alpha: add }
};

/// Adds to what is there, of which only the share alpha is left.
pub const OVER: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::SrcAlpha,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::Zero,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    },
};

impl Gpu {
    /// Whether shaders can ask what a ray meets.
    pub fn traces(&self) -> bool {
        self.device.features().contains(Features::EXPERIMENTAL_RAY_QUERY)
    }

    /// What else a buffer with corners or triangles has to be good for if rays shall meet them.
    pub fn for_rays(&self) -> BufferUsages {
        if self.traces() { BufferUsages::BLAS_INPUT | BufferUsages::STORAGE } else { BufferUsages::empty() }
    }

    pub fn buffer(&self, label: &str, usage: BufferUsages, size: u64) -> Buffer {
        let usage = usage | BufferUsages::COPY_DST;
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }

    pub fn filled<T: bytemuck::NoUninit>(&self, label: &str, usage: BufferUsages, data: &[T]) -> Buffer {
        let bytes = bytemuck::cast_slice(data);
        let buffer = self.buffer(label, usage, bytes.len().next_multiple_of(4).max(4) as u64);
        self.queue.write_buffer(&buffer, 0, bytes);
        buffer
    }

    /// Something to draw on and to read later. `size`: width, height, layers.
    pub fn canvas(&self, label: &str, size: [u32; 3], format: TextureFormat, mips: u32) -> Texture {
        self.texture(label, size, format, mips, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING)
    }

    /// A texture that has a depth as well, for compute shaders to fill.
    pub fn space(&self, label: &str, size: [u32; 3]) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D3,
            format: LIGHT,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    pub fn texture(
        &self,
        label: &str,
        size: [u32; 3],
        format: TextureFormat,
        mips: u32,
        usage: TextureUsages,
    ) -> Texture {
        let usage = if self.readable { usage | TextureUsages::COPY_SRC } else { usage };
        self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
            mip_level_count: mips,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// A texture with this content. With `mips` above 1 the smaller versions are still to be filled in.
    pub fn image(&self, label: &str, size: [u32; 2], format: TextureFormat, mips: u32, data: &[u8]) -> Texture {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
        let texture = self.texture(label, [size[0], size[1], 1], format, mips, usage);
        let layout = TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: format.block_copy_size(None).map(|b| b * size[0]),
            rows_per_image: None,
        };
        self.queue.write_texture(texture.as_image_copy(), data, layout, texture.size());
        texture
    }

    pub fn module(&self, label: &str, source: &str) -> ShaderModule {
        let descriptor = ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(source.into()) };
        // A graphics card may stop for good over a ray whose direction is not a number, so rays keep their guards.
        let checks =
            ShaderRuntimeChecks { ray_query_initialization_tracking: true, ..ShaderRuntimeChecks::unchecked() };
        // Safety: these are our own shaders. Their loops all end and their indices stay in range, so no other guards are needed.
        unsafe { self.device.create_shader_module_trusted(descriptor, checks) }
    }

    pub fn layout(&self, label: &str, visibility: ShaderStages, kinds: &[(u32, Holds)]) -> BindGroupLayout {
        let entry =
            |&(binding, kind): &(u32, Holds)| BindGroupLayoutEntry { binding, visibility, ty: kind.ty(), count: None };
        let entries: Vec<_> = kinds.iter().map(entry).collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }

    pub fn bind(&self, label: &str, layout: &BindGroupLayout, resources: &[(u32, BindingResource)]) -> BindGroup {
        let entries: Vec<_> =
            resources.iter().map(|(b, r)| BindGroupEntry { binding: *b, resource: r.clone() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    pub fn pipeline(&self, look: &Look) -> RenderPipeline {
        let bind_group_layouts: Vec<_> = look.layouts.iter().map(|l| Some(*l)).collect();
        let layout = self.device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some(look.label),
            bind_group_layouts: &bind_group_layouts,
            immediate_size: 0,
        });
        let options = PipelineCompilationOptions { constants: look.constants, ..Default::default() };
        let buffers: Vec<_> = look.buffers.iter().cloned().map(Some).collect();
        let targets: Vec<_> = look.targets.iter().cloned().map(Some).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(look.label),
            layout: Some(&layout),
            vertex: VertexState {
                module: look.module,
                entry_point: Some(look.vertex),
                compilation_options: options.clone(),
                buffers: &buffers,
            },
            primitive: PrimitiveState {
                cull_mode: look.cull,
                // the pictures are drawn with their lowest row first, which turns every face round
                front_face: FrontFace::Cw,
                ..Default::default()
            },
            depth_stencil: look.depth.map(|write| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(look.depth_compare),
                stencil: Default::default(),
                bias: look.bias,
            }),
            multisample: Default::default(),
            fragment: look.fragment.map(|entry| FragmentState {
                module: look.module,
                entry_point: Some(entry),
                compilation_options: options.clone(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// A program that works out something without drawing.
    pub fn worker(
        &self,
        label: &str,
        module: &ShaderModule,
        entry: &str,
        layouts: &[&BindGroupLayout],
    ) -> ComputePipeline {
        let bind_group_layouts: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
        let layout =
            PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &bind_group_layouts, immediate_size: 0 };
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&self.device.create_pipeline_layout(&layout)),
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    }

    pub fn encoder(&self, label: &str) -> CommandEncoder {
        self.device.create_command_encoder(&CommandEncoderDescriptor { label: Some(label) })
    }

    /// Begins a pass that draws.
    pub fn draw<'e>(
        &self,
        encoder: &'e mut CommandEncoder,
        label: &'static str,
        color_attachments: &[Option<RenderPassColorAttachment>],
        depth_stencil_attachment: Option<RenderPassDepthStencilAttachment>,
    ) -> RenderPass<'e> {
        self.draw_and_count(encoder, label, color_attachments, depth_stencil_attachment, None)
    }

    /// The same for a pass that may count what it draws.
    pub fn draw_and_count<'e>(
        &self,
        encoder: &'e mut CommandEncoder,
        label: &'static str,
        color_attachments: &[Option<RenderPassColorAttachment>],
        depth_stencil_attachment: Option<RenderPassDepthStencilAttachment>,
        occlusion_query_set: Option<&QuerySet>,
    ) -> RenderPass<'e> {
        let timestamp_writes = self.time(label).map(|(query_set, i)| RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        });
        encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments,
            depth_stencil_attachment,
            timestamp_writes,
            occlusion_query_set,
            ..Default::default()
        })
    }

    /// Begins a pass that works something out.
    pub fn work<'e>(&self, encoder: &'e mut CommandEncoder, label: &'static str) -> ComputePass<'e> {
        let timestamp_writes = self.time(label).map(|(query_set, i)| ComputePassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        });
        encoder.begin_compute_pass(&ComputePassDescriptor { label: Some(label), timestamp_writes })
    }

    /// Hands the work over to the graphics card.
    pub fn submit(&self, mut encoder: CommandEncoder) {
        if let Some(t) = &self.timer {
            t.collect(&mut encoder);
        }
        self.queue.submit([encoder.finish()]);
    }

    /// The set to write the times of a pass to, and the number of its beginning.
    fn time(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        let timer = self.timer.as_ref()?;
        let mut passes = timer.passes.lock().ok()?;
        passes.push(pass);
        (passes.len() <= Timer::MOST as usize).then(|| (&timer.set, passes.len() as u32 * 2 - 2))
    }
}

/// Measures how long each pass takes on the graphics card. The device needs `Features::TIMESTAMP_QUERY`.
pub struct Timer {
    set: QuerySet,
    ticks: Buffer,
    /// For the processor to read: a beginning and an end for each pass.
    pub read: Buffer,
    pub passes: Mutex<Vec<&'static str>>,
}

impl Timer {
    const MOST: u32 = 64;

    pub fn new(device: &Device) -> Self {
        let size = u64::from(Self::MOST) * 16;
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor { label: Some("ticks"), size, usage, mapped_at_creation: false })
        };
        let set = QuerySetDescriptor { label: Some("ticks"), ty: QueryType::Timestamp, count: Self::MOST * 2 };
        Self {
            set: device.create_query_set(&set),
            ticks: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            passes: Mutex::default(),
        }
    }

    /// Puts all times where the processor can read them.
    fn collect(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.set, 0..Self::MOST * 2, &self.ticks, 0);
        encoder.copy_buffer_to_buffer(&self.ticks, 0, &self.read, 0, self.ticks.size());
    }
}

/// One of many equally large parts of a uniform buffer.
pub fn slot(buffer: &Buffer, size: u64) -> BindingResource<'_> {
    BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: NonZeroU64::new(size) })
}

/// A picture to draw on. It is empty at first, or what is there stays.
pub fn paint(view: &TextureView, keep: bool) -> Option<RenderPassColorAttachment<'_>> {
    let load = if keep { LoadOp::Load } else { LoadOp::Clear(Color::TRANSPARENT) };
    let ops = Operations { load, store: StoreOp::Store };
    Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })
}

/// Depth, which begins as far away as can be.
pub fn depths(view: &TextureView) -> Option<RenderPassDepthStencilAttachment<'_>> {
    let depth_ops = Some(Operations { load: LoadOp::Clear(1.), store: StoreOp::Store });
    Some(RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops: None })
}

/// Depth that goes on from what is there.
pub fn depths_so_far(view: &TextureView) -> Option<RenderPassDepthStencilAttachment<'_>> {
    let depth_ops = Some(Operations { load: LoadOp::Load, store: StoreOp::Store });
    Some(RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops: None })
}

/// Depth that is only compared with. Shaders may read it at the same time.
pub fn depths_as_they_are(view: &TextureView) -> Option<RenderPassDepthStencilAttachment<'_>> {
    Some(RenderPassDepthStencilAttachment { view, depth_ops: None, stencil_ops: None })
}

/// One layer or one size of a texture.
pub fn part(texture: &Texture, layer: u32, level: u32) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2),
        base_array_layer: layer,
        array_layer_count: Some(1),
        base_mip_level: level,
        mip_level_count: Some(1),
        ..Default::default()
    })
}

/// How many sizes a texture has, down to a single texel.
pub fn all_mips(size: [u32; 2]) -> u32 {
    size[0].max(size[1]).ilog2() + 1
}
