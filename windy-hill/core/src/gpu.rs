//! Small helpers over wgpu: buffers, textures, bindings, pipelines.

use std::sync::Mutex;
use wgpu::*;

/// Every picture on the way to the page holds colours as they will be shown.
pub const COLOR: TextureFormat = TextureFormat::Rgba8Unorm;
pub const DEPTH: TextureFormat = TextureFormat::Depth24Plus;
/// What the first pass over the rocks notes (`lay.wgsl`).
pub const NOTES: TextureFormat = TextureFormat::Rg32Uint;
/// What is left where something has moved through grass or water (`stir.wgsl`), and mist (`mist.wgsl`).
pub const FIELD: TextureFormat = TextureFormat::Rgba16Float;
/// In a shadow map: steps of 12 mm.
pub const SHADE: TextureFormat = TextureFormat::Depth16Unorm;
/// Uniforms that share a buffer begin at multiples of this.
pub const SLOT: u64 = 256;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    /// Measures every pass. Only for tests.
    pub timer: Option<Timer>,
}

/// What a binding of a layout holds.
#[derive(Clone, Copy)]
pub enum Kind {
    Uniform,
    /// One of many in a buffer, picked when it is bound.
    Slot(u64),
    Storage,
    Output,
    Texture,
    Texture3,
    /// Read pixel by pixel only.
    Pixels,
    /// The same, but whole numbers.
    Notes,
    Depth,
    DepthSamples,
    Sampler,
    Compare,
    /// A texture that a compute shader writes.
    Canvas,
    Canvas3,
    /// The same, with numbers of 16 bits.
    Field,
    Field3,
}

impl Kind {
    fn ty(self) -> BindingType {
        use TextureViewDimension::{D2, D3};
        let buffer = |ty, size: u64| BindingType::Buffer {
            ty,
            has_dynamic_offset: size > 0,
            min_binding_size: BufferSize::new(size),
        };
        let texture = |sample_type, view_dimension, multisampled| BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled,
        };
        let canvas = |format, view_dimension| BindingType::StorageTexture {
            access: StorageTextureAccess::WriteOnly,
            format,
            view_dimension,
        };
        match self {
            Kind::Uniform => buffer(BufferBindingType::Uniform, 0),
            Kind::Slot(size) => buffer(BufferBindingType::Uniform, size),
            Kind::Storage => buffer(BufferBindingType::Storage { read_only: true }, 0),
            Kind::Output => buffer(BufferBindingType::Storage { read_only: false }, 0),
            Kind::Texture => texture(TextureSampleType::Float { filterable: true }, D2, false),
            Kind::Texture3 => texture(TextureSampleType::Float { filterable: true }, D3, false),
            Kind::Pixels => texture(TextureSampleType::Float { filterable: false }, D2, false),
            Kind::Notes => texture(TextureSampleType::Uint, D2, false),
            Kind::Depth => texture(TextureSampleType::Depth, D2, false),
            Kind::DepthSamples => texture(TextureSampleType::Depth, D2, true),
            Kind::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
            Kind::Compare => BindingType::Sampler(SamplerBindingType::Comparison),
            Kind::Canvas => canvas(COLOR, D2),
            Kind::Canvas3 => canvas(COLOR, D3),
            Kind::Field => canvas(FIELD, D2),
            Kind::Field3 => canvas(FIELD, D3),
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
    pub strip: bool,
    /// Closed on all sides: what faces away from us need not be drawn.
    pub closed: bool,
    pub targets: &'a [ColorTargetState],
    /// How depth is kept. `true`: it also hides what is behind it.
    pub depth: Option<(TextureFormat, bool)>,
    pub samples: u32,
    /// Edges are softened by the alpha of the first target.
    pub soft: bool,
}

pub const fn target(format: TextureFormat, blend: Option<BlendState>) -> ColorTargetState {
    ColorTargetState { format, blend, write_mask: ColorWrites::ALL }
}

impl Gpu {
    pub fn buffer(&self, label: &str, usage: BufferUsages, size: u64) -> Buffer {
        let usage = usage | BufferUsages::COPY_DST;
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }

    pub fn filled<T: bytemuck::NoUninit>(&self, label: &str, usage: BufferUsages, data: &[T]) -> Buffer {
        let mut bytes: Vec<u8> = bytemuck::cast_slice(data).to_vec();
        bytes.resize(bytes.len().next_multiple_of(4).max(4), 0);
        let buffer = self.buffer(label, usage, bytes.len() as u64);
        self.queue.write_buffer(&buffer, 0, &bytes);
        buffer
    }

    /// `size` is in pixels: width, height, depth.
    pub fn texture(
        &self,
        label: &str,
        size: [u32; 3],
        format: TextureFormat,
        usage: TextureUsages,
        mips: u32,
        samples: u32,
    ) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: size[2] },
            mip_level_count: mips,
            sample_count: samples,
            dimension: if size[2] > 1 { TextureDimension::D3 } else { TextureDimension::D2 },
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// A texture that is only read. `levels`: its pixels, then those of its smaller versions.
    pub fn image(&self, label: &str, size: [u32; 3], format: TextureFormat, levels: &[&[u8]]) -> TextureView {
        let usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
        let texture = self.texture(label, size, format, usage, levels.len() as u32, 1);
        for (level, data) in (0..).zip(levels) {
            let size = texture.size().mip_level_size(level, texture.dimension());
            self.queue.write_texture(
                TexelCopyTextureInfo { mip_level: level, ..texture.as_image_copy() },
                data,
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: format.block_copy_size(None).map(|b| b * size.width),
                    rows_per_image: Some(size.height),
                },
                size,
            );
        }
        texture.create_view(&Default::default())
    }

    pub fn module(&self, label: &str, source: &str) -> ShaderModule {
        let source = ShaderSource::Wgsl(source.into());
        let descriptor = ShaderModuleDescriptor { label: Some(label), source };
        // Safety: these are our own shaders. Their loops all end and their indices stay in range, so the guards are not needed.
        unsafe { self.device.create_shader_module_trusted(descriptor, ShaderRuntimeChecks::unchecked()) }
    }

    pub fn layout(&self, label: &str, visibility: ShaderStages, kinds: &[(u32, Kind)]) -> BindGroupLayout {
        let entry =
            |&(binding, kind): &(u32, Kind)| BindGroupLayoutEntry { binding, visibility, ty: kind.ty(), count: None };
        let entries: Vec<_> = kinds.iter().map(entry).collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }

    pub fn bind(&self, label: &str, layout: &BindGroupLayout, resources: &[(u32, BindingResource)]) -> BindGroup {
        let entries: Vec<_> =
            resources.iter().map(|(b, r)| BindGroupEntry { binding: *b, resource: r.clone() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    fn pipeline_layout(&self, label: &str, layouts: &[&BindGroupLayout]) -> PipelineLayout {
        let bind_group_layouts: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
        let descriptor =
            PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &bind_group_layouts, immediate_size: 0 };
        self.device.create_pipeline_layout(&descriptor)
    }

    pub fn pipeline(&self, look: &Look) -> RenderPipeline {
        let module = look.module;
        let compilation_options = PipelineCompilationOptions { constants: look.constants, ..Default::default() };
        let buffers: Vec<_> = look.buffers.iter().cloned().map(Some).collect();
        let targets: Vec<_> = look.targets.iter().cloned().map(Some).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(look.label),
            layout: Some(&self.pipeline_layout(look.label, look.layouts)),
            vertex: VertexState {
                module,
                entry_point: Some(look.vertex),
                compilation_options: compilation_options.clone(),
                buffers: &buffers,
            },
            primitive: PrimitiveState {
                topology: if look.strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
                // our pictures lie upside down (`clip` in `frame.wgsl`), and so the corners go round the other way
                front_face: FrontFace::Cw,
                cull_mode: look.closed.then_some(Face::Back),
                ..Default::default()
            },
            depth_stencil: look.depth.map(|(format, write)| DepthStencilState {
                format,
                depth_write_enabled: Some(write),
                depth_compare: Some(CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: MultisampleState { count: look.samples, mask: !0, alpha_to_coverage_enabled: look.soft },
            fragment: look.fragment.map(|entry| FragmentState {
                module,
                entry_point: Some(entry),
                compilation_options: compilation_options.clone(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    pub fn compute(
        &self,
        label: &str,
        source: &str,
        layouts: &[&BindGroupLayout],
        constants: &[(&str, f64)],
    ) -> ComputePipeline {
        let [only] = self.steps(label, source, layouts, constants, ["cs"]);
        only
    }

    /// Several programs from one text, which begin at these functions.
    pub fn steps<const N: usize>(
        &self,
        label: &str,
        source: &str,
        layouts: &[&BindGroupLayout],
        constants: &[(&str, f64)],
        entries: [&str; N],
    ) -> [ComputePipeline; N] {
        let (layout, module) = (self.pipeline_layout(label, layouts), self.module(label, source));
        entries.map(|entry| {
            self.device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: PipelineCompilationOptions { constants, ..Default::default() },
                cache: None,
            })
        })
    }

    pub fn encoder(&self, label: &str) -> CommandEncoder {
        self.device.create_command_encoder(&CommandEncoderDescriptor { label: Some(label) })
    }

    /// Fills in the smaller versions of a texture on the graphics card, each from the one before.
    pub fn shrink(&self, texture: &Texture) {
        let solid = texture.dimension() == TextureDimension::D3;
        let (kinds, source, group) = if solid {
            ([(0, Kind::Texture3), (1, Kind::Canvas3)], include_str!("shaders/shrink3.wgsl"), 4)
        } else {
            ([(0, Kind::Texture), (1, Kind::Canvas)], include_str!("shaders/shrink.wgsl"), 8)
        };
        let layout = self.layout("shrink", ShaderStages::COMPUTE, &kinds);
        let pipeline = self.compute("shrink", source, &[&layout], &[]);
        let level = |l| {
            texture.create_view(&TextureViewDescriptor {
                base_mip_level: l,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let mut encoder = self.encoder("shrink");
        for l in 1..texture.mip_level_count() {
            let (from, to) = (level(l - 1), level(l));
            let resources = [(0, BindingResource::TextureView(&from)), (1, BindingResource::TextureView(&to))];
            let bound = self.bind("shrink", &layout, &resources);
            let size = texture.size().mip_level_size(l, texture.dimension());
            let mut pass = self.work(&mut encoder, "shrink");
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bound, &[]);
            let depth = if solid { size.depth_or_array_layers.div_ceil(group) } else { 1 };
            pass.dispatch_workgroups(size.width.div_ceil(group), size.height.div_ceil(group), depth);
        }
        self.submit(encoder);
    }
}

/// Measures how long each pass takes on the graphics card. The device needs `Features::TIMESTAMP_QUERY`.
pub struct Timer {
    set: QuerySet,
    ticks: Buffer,
    /// For the processor to read.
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
        Self {
            set: device.create_query_set(&QuerySetDescriptor {
                label: None,
                ty: QueryType::Timestamp,
                count: Self::MOST * 2,
            }),
            ticks: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            passes: Mutex::default(),
        }
    }

    /// Puts all times where the processor can read them: a beginning and an end for each pass.
    fn collect(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.set, 0..Self::MOST * 2, &self.ticks, 0);
        encoder.copy_buffer_to_buffer(&self.ticks, 0, &self.read, 0, self.ticks.size());
    }
}

impl Gpu {
    /// The set to write the times of a pass to, and the number of its beginning.
    fn time(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        let timer = self.timer.as_ref()?;
        let mut passes = timer.passes.lock().ok()?;
        passes.push(pass);
        (passes.len() <= Timer::MOST as usize).then(|| (&timer.set, passes.len() as u32 * 2 - 2))
    }

    /// Begins a pass that draws.
    pub fn draw<'e>(
        &self,
        encoder: &'e mut CommandEncoder,
        label: &'static str,
        color_attachments: &[Option<RenderPassColorAttachment>],
        depth_stencil_attachment: Option<RenderPassDepthStencilAttachment>,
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
}

/// A buffer that is written anew in every frame. It grows when it has to.
pub struct Stream {
    label: &'static str,
    pub buffer: Buffer,
}

impl Stream {
    pub fn new(gpu: &Gpu, label: &'static str, size: usize) -> Self {
        Self { label, buffer: gpu.buffer(label, BufferUsages::VERTEX | BufferUsages::STORAGE, size.max(4) as u64) }
    }

    /// Returns whether it is another buffer now.
    pub fn write<T: bytemuck::NoUninit>(&mut self, gpu: &Gpu, data: &[T]) -> bool {
        let bytes = bytemuck::cast_slice(data);
        let small = bytes.len() as u64 > self.buffer.size();
        if small {
            *self = Self::new(gpu, self.label, bytes.len() * 2);
        }
        gpu.queue.write_buffer(&self.buffer, 0, bytes);
        small
    }
}

/// One of many equally large parts of a uniform buffer.
pub fn slot(buffer: &Buffer, size: u64) -> BindingResource<'_> {
    BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: BufferSize::new(size) })
}

/// A picture to draw on; it is empty at first.
pub fn paint<'a>(view: &'a TextureView, resolve_target: Option<&'a TextureView>) -> RenderPassColorAttachment<'a> {
    // what has been resolved is not needed any more
    let store = if resolve_target.is_some() { StoreOp::Discard } else { StoreOp::Store };
    let load = LoadOp::Clear(Color::TRANSPARENT);
    RenderPassColorAttachment { view, depth_slice: None, resolve_target, ops: Operations { load, store } }
}

/// Depth, which begins as far away as can be.
pub fn depths(view: &TextureView, store: StoreOp) -> RenderPassDepthStencilAttachment<'_> {
    let depth_ops = Some(Operations { load: LoadOp::Clear(1.), store });
    RenderPassDepthStencilAttachment { view, depth_ops, stencil_ops: None }
}
