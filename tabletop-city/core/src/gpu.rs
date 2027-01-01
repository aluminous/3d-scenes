//! Small helpers over wgpu: buffers, textures, bindings, pipelines, passes.

use wgpu::*;

use crate::code::numbers;
use crate::timer::Timer;

/// Colours on the way to the finished picture.
pub const COLOUR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth24Plus;
/// Parts of a uniform buffer that are bound one at a time begin at multiples of this.
pub const SLOT: u64 = 256;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    /// Whether textures that live no longer than one pass may be `TRANSIENT_ATTACHMENT`: phones keep them on the graphics chip
    /// then, where they take up no memory. Not every browser knows this.
    pub brief: bool,
    /// Measures every pass. Only for tests.
    pub timer: Option<Timer>,
}

/// What a binding holds.
#[derive(Clone, Copy)]
pub enum Kind {
    Uniform,
    Texture,
    /// a stack of pictures
    Layers,
    Volume,
    /// read pixel by pixel only
    Pixels,
    Depth,
    DepthSamples,
    Sampler,
    /// takes single pixels, also where a texture cannot be smoothed
    Nearest,
    Compare,
    /// a buffer that shaders read
    List,
    /// written by a compute shader
    Canvas(TextureFormat),
    CanvasVolume(TextureFormat),
    /// what rays meet
    Scene,
}
impl Kind {
    fn ty(self) -> BindingType {
        use TextureViewDimension::{D2Array, D2, D3};
        let texture = |sample_type, view_dimension, multisampled| BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled,
        };
        let smooth = TextureSampleType::Float { filterable: true };
        let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let canvas = |format, view_dimension| BindingType::StorageTexture {
            access: StorageTextureAccess::WriteOnly,
            format,
            view_dimension,
        };
        match self {
            Kind::Uniform => buffer(BufferBindingType::Uniform),
            Kind::List => buffer(BufferBindingType::Storage { read_only: true }),
            Kind::Texture => texture(smooth, D2, false),
            Kind::Layers => texture(smooth, D2Array, false),
            Kind::Volume => texture(smooth, D3, false),
            Kind::Pixels => texture(TextureSampleType::Float { filterable: false }, D2, false),
            Kind::Depth => texture(TextureSampleType::Depth, D2, false),
            Kind::DepthSamples => texture(TextureSampleType::Depth, D2, true),
            Kind::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
            Kind::Nearest => BindingType::Sampler(SamplerBindingType::NonFiltering),
            Kind::Compare => BindingType::Sampler(SamplerBindingType::Comparison),
            Kind::Canvas(format) => canvas(format, D2Array),
            Kind::CanvasVolume(format) => canvas(format, D3),
            Kind::Scene => BindingType::AccelerationStructure { vertex_return: false },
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
    /// `None` for one that this shader does not need.
    pub buffers: &'a [Option<VertexBufferLayout<'a>>],
    pub targets: &'a [TextureFormat],
    pub depth: Option<Hides>,
    /// It is closed: what faces away need not be drawn.
    pub closed: bool,
    /// As much of it as the blend constant says takes the place of what is there.
    pub mixes: bool,
    pub samples: u32,
}
/// How something and its surroundings hide each other.
#[derive(Clone, Copy, PartialEq)]
pub enum Hides {
    /// It hides what is behind it, and the other way round. Of two things equally far away the last one shows.
    Yes,
    /// The same, but the first one shows.
    First,
    /// It lies behind everything.
    Never,
    /// It throws shadows, from a little further back than it is.
    Shadow,
    /// It is light: it is added to what is there, and hides nothing.
    Light,
    /// It is there already, and something else is to be painted where it shows.
    Again,
}

impl Gpu {
    /// Whether its shaders can trace rays.
    pub fn traces(&self) -> bool {
        self.device.features().contains(Features::EXPERIMENTAL_RAY_QUERY)
    }

    pub fn buffer(&self, label: &str, usage: BufferUsages, size: u64) -> Buffer {
        let usage = usage | BufferUsages::COPY_DST;
        let size = size.next_multiple_of(4).max(4);
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }
    pub fn filled<T: bytemuck::NoUninit>(&self, label: &str, usage: BufferUsages, data: &[T]) -> Buffer {
        let buffer = self.buffer(label, usage, size_of_val(data) as u64);
        self.write(&buffer, data);
        buffer
    }
    /// `T` must be a multiple of four bytes long.
    pub fn write<T: bytemuck::NoUninit>(&self, buffer: &Buffer, data: &[T]) {
        if !data.is_empty() {
            self.queue.write_buffer(buffer, 0, bytemuck::cast_slice(data));
        }
    }

    pub fn texture(&self, label: &str, size: [u32; 3], format: TextureFormat, usage: TextureUsages) -> Texture {
        self.device.create_texture(&plain(label, size, format, usage))
    }
    /// A texture that is only read.
    pub fn image(&self, label: &str, size: [u32; 2], format: TextureFormat, data: &[u8]) -> TextureView {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let texture = self.texture(label, [size[0], size[1], 1], format, usage);
        let layout = TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: format.block_copy_size(None).map(|b| b * size[0]),
            rows_per_image: Some(size[1]),
        };
        self.queue.write_texture(texture.as_image_copy(), data, layout, texture.size());
        texture.create_view(&Default::default())
    }

    pub fn sampler(&self, label: &str, tiled: [bool; 2], levels: bool, anisotropy: u16) -> Sampler {
        let edge = |t| if t { AddressMode::Repeat } else { AddressMode::ClampToEdge };
        self.device.create_sampler(&SamplerDescriptor {
            label: Some(label),
            address_mode_u: edge(tiled[0]),
            address_mode_v: edge(tiled[1]),
            address_mode_w: edge(tiled[1]),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: if levels { MipmapFilterMode::Linear } else { MipmapFilterMode::Nearest },
            anisotropy_clamp: anisotropy,
            ..Default::default()
        })
    }

    /// Shaders can also use all of `code::numbers`.
    pub fn module(&self, label: &str, parts: &[&str]) -> ShaderModule {
        let mut source = parts.concat() + &numbers();
        // Graphics cards leave out hidden pixels by themselves; software drivers only do so when they are told.
        let early = !source.contains("discard") && !source.contains("frag_depth");
        if early && self.device.features().contains(Features::SHADER_EARLY_DEPTH_TEST) {
            source = source.replace("@fragment", "@early_depth_test(force) @fragment");
        }
        let descriptor = ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(source.into()) };
        // A graphics card may stop for good over a ray whose direction is not a number, so rays keep their guards.
        let checks =
            ShaderRuntimeChecks { ray_query_initialization_tracking: true, ..ShaderRuntimeChecks::unchecked() };
        // Safety: these are our own shaders. Their loops all end and their indices stay in range, so no other guards are needed.
        unsafe { self.device.create_shader_module_trusted(descriptor, checks) }
    }
    /// Bindings are numbered in order.
    pub fn layout(&self, label: &str, visibility: ShaderStages, kinds: &[Kind]) -> BindGroupLayout {
        let entries: Vec<_> = (0..)
            .zip(kinds)
            .map(|(binding, kind)| BindGroupLayoutEntry { binding, visibility, ty: kind.ty(), count: None })
            .collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }
    pub fn bind(&self, label: &str, layout: &BindGroupLayout, resources: &[BindingResource]) -> BindGroup {
        let entries: Vec<_> = (0..)
            .zip(resources)
            .map(|(binding, resource)| BindGroupEntry { binding, resource: resource.clone() })
            .collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }
    fn pipeline_layout(&self, label: &str, layouts: &[&BindGroupLayout]) -> PipelineLayout {
        let bind_group_layouts: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
        self.device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &bind_group_layouts,
            immediate_size: 0,
        })
    }

    pub fn pipeline(&self, look: &Look) -> RenderPipeline {
        let light = look.depth == Some(Hides::Light);
        let add = BlendComponent {
            src_factor: BlendFactor::One,
            dst_factor: BlendFactor::One,
            operation: BlendOperation::Add,
        };
        let mix = BlendComponent {
            src_factor: BlendFactor::Constant,
            dst_factor: BlendFactor::OneMinusConstant,
            operation: BlendOperation::Add,
        };
        let blend = if look.mixes {
            Some(BlendState { color: mix, alpha: mix })
        } else {
            light.then_some(BlendState { color: add, alpha: BlendComponent::REPLACE })
        };
        let target = |format| ColorTargetState {
            format,
            blend,
            write_mask: if light { ColorWrites::COLOR } else { ColorWrites::ALL },
        };
        let targets: Vec<_> = look.targets.iter().map(|f| Some(target(*f))).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(look.label),
            layout: Some(&self.pipeline_layout(look.label, look.layouts)),
            vertex: VertexState {
                module: look.module,
                entry_point: Some(look.vertex),
                compilation_options: Default::default(),
                buffers: look.buffers,
            },
            primitive: PrimitiveState {
                // pictures lie upside down, and so the corners go round the other way
                front_face: FrontFace::Cw,
                cull_mode: look.closed.then_some(Face::Back),
                ..Default::default()
            },
            depth_stencil: look.depth.map(|hides| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(!matches!(hides, Hides::Never | Hides::Light | Hides::Again)),
                depth_compare: Some(if hides == Hides::First {
                    CompareFunction::Less
                } else {
                    CompareFunction::LessEqual
                }),
                stencil: Default::default(),
                bias: match hides {
                    Hides::Shadow => DepthBiasState { constant: 3, slope_scale: 1.5, clamp: 0.0 },
                    // another shader may round a little differently
                    Hides::Again => DepthBiasState { constant: -8, slope_scale: -1.0, clamp: 0.0 },
                    _ => Default::default(),
                },
            }),
            multisample: MultisampleState { count: look.samples, ..Default::default() },
            fragment: look.fragment.map(|entry| FragmentState {
                module: look.module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }
    /// The shader's entry point is `cs`.
    pub fn compute(&self, label: &str, module: &ShaderModule, layouts: &[&BindGroupLayout]) -> ComputePipeline {
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&self.pipeline_layout(label, layouts)),
            module,
            entry_point: Some("cs"),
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
        colours: &[Option<RenderPassColorAttachment>],
        depth: Option<RenderPassDepthStencilAttachment>,
    ) -> RenderPass<'e> {
        let timestamp_writes = self.time(label).map(|(query_set, i)| RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        });
        encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: colours,
            depth_stencil_attachment: depth,
            timestamp_writes,
            ..Default::default()
        })
    }
    /// Begins a pass that computes.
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
    fn time(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        self.timer.as_ref()?.next(pass)
    }
}

/// Describes a texture; `size`: width, height, layers.
pub fn plain(label: &str, size: [u32; 3], format: TextureFormat, usage: TextureUsages) -> TextureDescriptor<'_> {
    TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}
/// How many times a side can be halved.
pub fn levels(side: u32) -> u32 {
    side.max(1).ilog2() + 1
}

/// A part of a uniform buffer.
pub fn part(buffer: &Buffer, offset: u64, size: u64) -> BindingResource<'_> {
    BindingResource::Buffer(BufferBinding { buffer, offset, size: BufferSize::new(size) })
}
/// A picture to draw on.
pub fn paint<'a>(view: &'a TextureView, resolve_target: Option<&'a TextureView>) -> RenderPassColorAttachment<'a> {
    // what has been resolved is not needed any more
    let store = if resolve_target.is_some() { StoreOp::Discard } else { StoreOp::Store };
    let load = LoadOp::Clear(Color::TRANSPARENT);
    RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: Operations { load, store } }
}
/// A picture to go on with.
pub fn paint_more(view: &TextureView) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment { ops: Operations { load: LoadOp::Load, store: StoreOp::Store }, ..paint(view, None) }
}
/// Depth that begins as far away as can be.
pub fn depths(view: &TextureView) -> RenderPassDepthStencilAttachment<'_> {
    let depth_ops = Some(Operations { load: LoadOp::Clear(1.0), store: StoreOp::Store });
    RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops: None }
}
/// Depth that stays as it is.
pub fn same_depths(view: &TextureView) -> RenderPassDepthStencilAttachment<'_> {
    RenderPassDepthStencilAttachment { view, depth_ops: None, stencil_ops: None }
}
/// Depth that goes on from what is there.
pub fn more_depths(view: &TextureView) -> RenderPassDepthStencilAttachment<'_> {
    let depth_ops = Some(Operations { load: LoadOp::Load, store: StoreOp::Store });
    RenderPassDepthStencilAttachment { depth_ops, ..depths(view) }
}
