//! Small helpers over wgpu: buffers, textures, bindings, pipelines, passes.

pub use timer::Timer;
use wgpu::*;

/// What the scene is drawn in: colours squeezed so that ten bits hold the dimmest corner as well as a lamp (`squeeze` in
/// `common.wgsl`).
pub const COLOUR: TextureFormat = TextureFormat::Rgb10a2Unorm;
/// Light itself, and whatever else needs more than that.
pub const LIGHT: TextureFormat = TextureFormat::Rgba16Float;
/// Depth is 1 at the eye and 0 far away.
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;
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
    /// One of many in a buffer, picked when it is bound.
    Slot(u64),
    /// A buffer that shaders read, and one that they write, too.
    List,
    Output,
    Texture,
    /// A stack of pictures.
    Layers,
    Volume,
    /// Read pixel by pixel only.
    Pixels,
    Depth,
    DepthLayers,
    Sampler,
    Compare,
    /// Written by a compute shader.
    Canvas(TextureFormat),
    CanvasLayers(TextureFormat),
    CanvasVolume(TextureFormat),
}
impl Kind {
    fn ty(self) -> BindingType {
        use TextureViewDimension::{D2Array, D2, D3};
        let texture =
            |sample_type, view_dimension| BindingType::Texture { sample_type, view_dimension, multisampled: false };
        let smooth = TextureSampleType::Float { filterable: true };
        let buffer = |ty, size: u64| BindingType::Buffer {
            ty,
            has_dynamic_offset: size > 0,
            min_binding_size: BufferSize::new(size),
        };
        let canvas = |format, view_dimension| BindingType::StorageTexture {
            access: StorageTextureAccess::WriteOnly,
            format,
            view_dimension,
        };
        match self {
            Kind::Uniform => buffer(BufferBindingType::Uniform, 0),
            Kind::Slot(size) => buffer(BufferBindingType::Uniform, size),
            Kind::List => buffer(BufferBindingType::Storage { read_only: true }, 0),
            Kind::Output => buffer(BufferBindingType::Storage { read_only: false }, 0),
            Kind::Texture => texture(smooth, D2),
            Kind::Layers => texture(smooth, D2Array),
            Kind::Volume => texture(smooth, D3),
            Kind::Pixels => texture(TextureSampleType::Float { filterable: false }, D2),
            Kind::Depth => texture(TextureSampleType::Depth, D2),
            Kind::DepthLayers => texture(TextureSampleType::Depth, D2Array),
            Kind::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
            Kind::Compare => BindingType::Sampler(SamplerBindingType::Comparison),
            Kind::Canvas(format) => canvas(format, D2),
            Kind::CanvasLayers(format) => canvas(format, D2Array),
            Kind::CanvasVolume(format) => canvas(format, D3),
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
    pub buffers: &'a [Option<VertexBufferLayout<'a>>],
    pub targets: &'a [TextureFormat],
    pub depth: Option<Hides>,
    pub blend: Blend,
    /// What faces away need not be drawn.
    pub closed: bool,
    pub samples: u32,
}
/// How something and its surroundings hide each other.
#[derive(Clone, Copy, PartialEq)]
pub enum Hides {
    /// It hides what is behind it, and the other way round.
    Yes,
    /// Others hide it, but it hides nothing.
    Never,
    /// It throws shadows, from a little further back than it is.
    Shadow,
    /// Only the lowest of all counts, and the last one drawn.
    Lowest,
    Anyway,
}
/// How it goes together with what is there already.
#[derive(Clone, Copy, PartialEq)]
pub enum Blend {
    Over,
    Add,
    /// It lets through as much as its alpha says that it does not cover.
    Veil,
}

impl Look<'_> {
    /// Something that covers the whole picture.
    pub fn picture<'a>(
        label: &'a str,
        module: &'a ShaderModule,
        fragment: &'a str,
        layouts: &'a [&'a BindGroupLayout],
        targets: &'a [TextureFormat],
    ) -> Look<'a> {
        Look {
            label,
            module,
            vertex: "whole",
            fragment: Some(fragment),
            layouts,
            buffers: &[],
            targets,
            depth: None,
            blend: Blend::Over,
            closed: false,
            samples: 1,
        }
    }
}

impl Gpu {
    pub fn buffer(&self, label: &str, usage: BufferUsages, size: u64) -> Buffer {
        let usage = usage | BufferUsages::COPY_DST;
        // no shader reads less than four words at a time
        let size = size.next_multiple_of(4).max(16);
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }
    /// `data` must be a multiple of four bytes long.
    pub fn filled<T: bytemuck::NoUninit>(&self, label: &str, usage: BufferUsages, data: &[T]) -> Buffer {
        let buffer = self.buffer(label, usage, size_of_val(data) as u64);
        self.write(&buffer, 0, data);
        buffer
    }
    /// `offset` is in bytes.
    pub fn write<T: bytemuck::NoUninit>(&self, buffer: &Buffer, offset: u64, data: &[T]) {
        if !data.is_empty() {
            self.queue.write_buffer(buffer, offset, bytemuck::cast_slice(data));
        }
    }

    pub fn texture(&self, of: &TextureDescriptor) -> Texture {
        self.device.create_texture(of)
    }
    /// A texture that is only read.
    pub fn image(&self, label: &str, size: [u32; 2], format: TextureFormat, data: &[u8]) -> TextureView {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let texture = self.texture(&plain(label, [size[0], size[1], 1], format, usage));
        let layout = TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: format.block_copy_size(None).map(|b| b * size[0]),
            rows_per_image: Some(size[1]),
        };
        self.queue.write_texture(texture.as_image_copy(), data, layout, texture.size());
        texture.create_view(&Default::default())
    }
    pub fn sampler(&self, label: &str, repeat: bool, anisotropy: u16) -> Sampler {
        let edge = if repeat { AddressMode::Repeat } else { AddressMode::ClampToEdge };
        self.device.create_sampler(&SamplerDescriptor {
            label: Some(label),
            address_mode_u: edge,
            address_mode_v: edge,
            address_mode_w: edge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp: anisotropy,
            ..Default::default()
        })
    }

    /// `source`: one of `shaders.rs`.
    pub fn module(&self, label: &str, mut source: String) -> ShaderModule {
        // Graphics cards leave out hidden pixels by themselves; software drivers only do so when they are told.
        let early = !source.contains("discard") && !source.contains("frag_depth");
        if early && self.device.features().contains(Features::SHADER_EARLY_DEPTH_TEST) {
            source = source.replace("@fragment", "@early_depth_test(force) @fragment");
        }
        let descriptor = ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(source.into()) };
        // Safety: these are our own shaders. Their loops all end and their indices stay in range, so the guards are not needed.
        unsafe { self.device.create_shader_module_trusted(descriptor, ShaderRuntimeChecks::unchecked()) }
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
        let part = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: BlendOperation::Add };
        let blend = match look.blend {
            Blend::Over => None,
            Blend::Add => {
                let add = part(BlendFactor::One, BlendFactor::One);
                Some(BlendState { color: add, alpha: add })
            }
            Blend::Veil => {
                let veil = part(BlendFactor::One, BlendFactor::OneMinusSrcAlpha);
                Some(BlendState { color: veil, alpha: veil })
            }
        };
        let target = |f: &TextureFormat| Some(ColorTargetState { format: *f, blend, write_mask: ColorWrites::ALL });
        let targets: Vec<_> = look.targets.iter().map(target).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(look.label),
            layout: Some(&self.pipeline_layout(look.label, look.layouts)),
            vertex: VertexState {
                module: look.module,
                entry_point: Some(look.vertex),
                compilation_options: Default::default(),
                buffers: look.buffers,
            },
            primitive: PrimitiveState { cull_mode: look.closed.then_some(Face::Back), ..Default::default() },
            depth_stencil: look.depth.map(|hides| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(hides != Hides::Never),
                depth_compare: Some(match hides {
                    Hides::Lowest => CompareFunction::Less,
                    Hides::Anyway => CompareFunction::Always,
                    _ => CompareFunction::GreaterEqual,
                }),
                stencil: Default::default(),
                bias: match hides {
                    Hides::Shadow => DepthBiasState { constant: -2, slope_scale: -1.5, clamp: 0.0 },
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
    pub fn compute(&self, module: &ShaderModule, entry: &str, layouts: &[&BindGroupLayout]) -> ComputePipeline {
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&self.pipeline_layout(entry, layouts)),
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
        size: Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: size[2].max(1) },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}
/// A look at one level of a texture.
pub fn level(texture: &Texture, level: u32) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        base_mip_level: level,
        mip_level_count: Some(1),
        ..Default::default()
    })
}
/// A look at one layer of a texture.
pub fn layer(texture: &Texture, layer: u32) -> TextureView {
    texture.create_view(&TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2),
        base_array_layer: layer,
        array_layer_count: Some(1),
        ..Default::default()
    })
}

/// A part of a uniform buffer.
pub fn part(buffer: &Buffer, offset: u64, size: u64) -> BindingResource<'_> {
    BindingResource::Buffer(BufferBinding { buffer, offset, size: BufferSize::new(size) })
}
pub fn view(of: &TextureView) -> BindingResource<'_> {
    BindingResource::TextureView(of)
}
pub fn sampler(of: &Sampler) -> BindingResource<'_> {
    BindingResource::Sampler(of)
}
/// A picture to draw on.
pub fn paint<'a>(view: &'a TextureView, resolve_target: Option<&'a TextureView>) -> RenderPassColorAttachment<'a> {
    // what has been resolved is not needed any more
    let store = if resolve_target.is_some() { StoreOp::Discard } else { StoreOp::Store };
    let load = LoadOp::Clear(Color::TRANSPARENT);
    RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: Operations { load, store } }
}
/// Depth that begins as far away as can be. `keep`: it is needed later.
pub fn depths(view: &TextureView, keep: bool) -> RenderPassDepthStencilAttachment<'_> {
    let store = if keep { StoreOp::Store } else { StoreOp::Discard };
    RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(Operations { load: LoadOp::Clear(0.0), store }),
        stencil_ops: None,
    }
}
