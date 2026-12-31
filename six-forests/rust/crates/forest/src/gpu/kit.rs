//! Short ways to make the wgpu objects the scene needs.
use super::{clock::Clock, shader};
use wgpu::{BufferUsages, TextureUsages, util::DeviceExt};

pub const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// What most pictures are for.
const DRAWN_AND_READ: TextureUsages = TextureUsages::RENDER_ATTACHMENT.union(TextureUsages::TEXTURE_BINDING);
/// Samples per pixel in the scene pass.
pub const SAMPLES: u32 = 4;
/// What a buffer has to put up with when shaders count the instances of indirect draws in it.
pub const COUNTED: BufferUsages = BufferUsages::STORAGE.union(BufferUsages::INDIRECT).union(BufferUsages::COPY_DST);

/// The device, and the first bind group layout, which every pipeline shares: the frame's numbers and the common
/// textures.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub common: wgpu::BindGroupLayout,
    /// Whether a browser knows `TRANSIENT_ATTACHMENT`: one that doesn't would refuse the texture. Elsewhere it is always there.
    pub brief: bool,
    /// Set by tools that want to know where the time goes.
    pub clock: Option<Clock>,
}

/// What goes into one binding. Bindings are numbered in the order they are listed.
#[derive(Clone, Copy)]
pub enum Slot {
    /// A 2D texture that can be filtered.
    Tex,
    /// A 2D texture read texel by texel, such as 32-bit floats.
    Raw,
    Array,
    Volume,
    Depth,
    DepthMs,
    Sampler,
    Compare,
    Uniform,
    /// A uniform buffer with a dynamic offset.
    UniformAt,
    /// Storage buffers: read-only anywhere, or writable in compute.
    Read,
    Write,
    /// A storage texture written by compute.
    Store(wgpu::TextureFormat),
}

impl Slot {
    fn entry(self, binding: u32) -> wgpu::BindGroupLayoutEntry {
        use wgpu::{
            BindingType as B, BufferBindingType as Buf, SamplerBindingType as S, TextureSampleType as T,
            TextureViewDimension as D,
        };
        let texture =
            |sample_type, view_dimension, multisampled| B::Texture { sample_type, view_dimension, multisampled };
        let buffer = |ty, has_dynamic_offset| B::Buffer { ty, has_dynamic_offset, min_binding_size: None };
        const SMOOTH: T = T::Float { filterable: true };
        let ty = match self {
            Slot::Tex => texture(SMOOTH, D::D2, false),
            Slot::Raw => texture(T::Float { filterable: false }, D::D2, false),
            Slot::Array => texture(SMOOTH, D::D2Array, false),
            Slot::Volume => texture(SMOOTH, D::D3, false),
            Slot::Depth => texture(T::Depth, D::D2, false),
            Slot::DepthMs => texture(T::Depth, D::D2, true),
            Slot::Sampler => B::Sampler(S::Filtering),
            Slot::Compare => B::Sampler(S::Comparison),
            Slot::Uniform => buffer(Buf::Uniform, false),
            Slot::UniformAt => buffer(Buf::Uniform, true),
            Slot::Read => buffer(Buf::Storage { read_only: true }, false),
            Slot::Write => buffer(Buf::Storage { read_only: false }, false),
            Slot::Store(format) => {
                B::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format, view_dimension: D::D2 }
            }
        };
        let visibility = match self {
            Slot::Write | Slot::Store(_) => wgpu::ShaderStages::COMPUTE,
            _ => wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE,
        };
        wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None }
    }
}

/// A pipeline that draws. Start from `solid_in_scene` or `over_all` and change what differs.
#[derive(Clone)]
pub struct Raster<'a> {
    pub label: &'a str,
    pub shader: &'a wgpu::ShaderModule,
    pub vs: &'a str,
    /// `None` for depth only.
    pub fs: Option<&'a str>,
    /// Bind group layouts after the common one.
    pub groups: &'a [&'a wgpu::BindGroupLayout],
    pub buffers: &'a [wgpu::VertexBufferLayout<'a>],
    pub constants: &'a [(&'a str, f64)],
    pub targets: &'a [wgpu::TextureFormat],
    /// Pictures of the same pass, after those, that stay as they are.
    pub others: &'a [wgpu::TextureFormat],
    /// Whether colours are written, or only depth.
    pub color: bool,
    pub blend: Option<wgpu::BlendState>,
    pub depth: Option<wgpu::DepthStencilState>,
    pub samples: u32,
    /// Turn alpha into partial cover of a pixel.
    pub coverage: bool,
    pub cull: Option<wgpu::Face>,
}

impl Raster<'_> {
    /// Draws only where a shape drawn earlier is what one sees. That takes the same vertex shader, with an invariant
    /// position.
    pub fn on_shape(self) -> Self {
        let depth_compare = Some(wgpu::CompareFunction::Equal);
        let depth = Some(wgpu::DepthStencilState { depth_compare, ..depth_state(false, Default::default()) });
        Raster { depth, ..self }
    }

    /// Draws only the shape, for things that are cut out of pictures: alpha is the share of a pixel that is covered, and
    /// becomes as many of its samples.
    pub fn cut_out(self) -> Self {
        Raster { color: false, coverage: true, ..self }
    }
}

/// A pipeline for something solid in the scene. Callers add bind groups and vertex buffers.
pub fn solid_in_scene<'a>(label: &'a str, shader: &'a wgpu::ShaderModule, [vs, fs]: [&'a str; 2]) -> Raster<'a> {
    Raster {
        label,
        shader,
        vs,
        fs: Some(fs),
        groups: &[],
        buffers: &[],
        constants: &[],
        targets: &[HDR],
        others: &[],
        color: true,
        blend: None,
        depth: Some(depth_state(true, Default::default())),
        samples: SAMPLES,
        coverage: false,
        cull: None,
    }
}

pub fn depth_state(write: bool, bias: wgpu::DepthBiasState) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH,
        depth_write_enabled: Some(write),
        depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias,
    }
}

impl Gpu {
    /// The scene needs no more of a device than what WebGPU promises everywhere: 16 textures in a shader, for one, which
    /// distant trees use up. Two features help if they are there: see `Squeezer::FEATURES` and `Clock::FEATURES`.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let common = layout_on(&device, "common", &{
            let mut slots =
                vec![Slot::UniformAt, Slot::Sampler, Slot::Sampler, Slot::Sampler, Slot::Compare, Slot::Raw];
            slots.extend([Slot::Tex; 6]);
            slots.extend([Slot::Volume, Slot::Depth, Slot::Depth]);
            slots
        });
        Gpu { device, queue, common, brief: true, clock: None }
    }

    /// The work since the last mark belongs to `part`, if anyone is measuring.
    pub fn mark(&self, enc: &mut wgpu::CommandEncoder, part: &'static str) {
        if let Some(clock) = &self.clock {
            clock.mark(enc, part);
        }
    }

    pub fn shader(&self, name: &str, defines: &[&str]) -> wgpu::ShaderModule {
        self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(name),
            source: wgpu::ShaderSource::Wgsl(shader::source(name, defines).into()),
        })
    }

    /// A buffer filled with `data`.
    pub fn buffer(&self, label: &str, data: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        let desc = wgpu::util::BufferInitDescriptor { label: Some(label), contents: data, usage };
        self.device.create_buffer_init(&desc)
    }

    /// An empty buffer.
    pub fn space(&self, label: &str, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage,
            mapped_at_creation: false,
        })
    }

    pub fn layout(&self, label: &str, slots: &[Slot]) -> wgpu::BindGroupLayout {
        layout_on(&self.device, label, slots)
    }

    pub fn bind(
        &self,
        label: &str,
        layout: &wgpu::BindGroupLayout,
        items: &[wgpu::BindingResource],
    ) -> wgpu::BindGroup {
        let entries: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(i, r)| wgpu::BindGroupEntry { binding: i as u32, resource: r.clone() })
            .collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    fn pipeline_layout(&self, label: &str, groups: &[&wgpu::BindGroupLayout]) -> wgpu::PipelineLayout {
        let all: Vec<_> = std::iter::once(&self.common).chain(groups.iter().copied()).map(Some).collect();
        self.layout_of(label, &all)
    }

    fn layout_of(&self, label: &str, groups: &[Option<&wgpu::BindGroupLayout>]) -> wgpu::PipelineLayout {
        self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: groups,
            immediate_size: 0,
        })
    }

    pub fn raster(&self, r: &Raster) -> wgpu::RenderPipeline {
        self.raster_with(&self.pipeline_layout(r.label, r.groups), r)
    }

    fn raster_with(&self, layout: &wgpu::PipelineLayout, r: &Raster) -> wgpu::RenderPipeline {
        let options = wgpu::PipelineCompilationOptions { constants: r.constants, ..Default::default() };
        let target = |format, blend, written| {
            let write_mask = if written { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() };
            Some(wgpu::ColorTargetState { format, blend, write_mask })
        };
        let own = r.targets.iter().map(|&format| target(format, r.blend, r.color));
        let targets: Vec<_> = own.chain(r.others.iter().map(|&format| target(format, None, false))).collect();
        let buffers: Vec<_> = r.buffers.iter().cloned().map(Some).collect();
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(r.label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: r.shader,
                entry_point: Some(r.vs),
                compilation_options: options.clone(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                // Clip-space y is turned over (see frame.wgsl), so counter-clockwise triangles come out clockwise
                front_face: wgpu::FrontFace::Cw,
                cull_mode: r.cull,
                ..Default::default()
            },
            depth_stencil: r.depth.clone(),
            multisample: wgpu::MultisampleState { count: r.samples, mask: !0, alpha_to_coverage_enabled: r.coverage },
            fragment: r.fs.map(|fs| wgpu::FragmentState {
                module: r.shader,
                entry_point: Some(fs),
                compilation_options: options.clone(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// A pass over the whole picture. The shader must include `screen`.
    pub fn screen(
        &self,
        label: &str,
        shader: &wgpu::ShaderModule,
        fs: &str,
        groups: &[&wgpu::BindGroupLayout],
        format: wgpu::TextureFormat,
        blend: Option<wgpu::BlendState>,
    ) -> wgpu::RenderPipeline {
        self.raster(&over_all(label, shader, fs, groups, &[format], blend))
    }

    /// The same for work outside of a frame, when there is no common group to bind: `own` is group 0 and the only one.
    pub fn tool(
        &self,
        label: &str,
        shader: &wgpu::ShaderModule,
        fs: &str,
        own: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> wgpu::RenderPipeline {
        self.raster_with(&self.layout_of(label, &[Some(own)]), &over_all(label, shader, fs, &[], &[format], None))
    }

    pub fn compute(
        &self,
        label: &str,
        shader: &wgpu::ShaderModule,
        entry: &str,
        groups: &[&wgpu::BindGroupLayout],
        constants: &[(&str, f64)],
    ) -> wgpu::ComputePipeline {
        self.compute_with(&self.pipeline_layout(label, groups), label, shader, entry, constants)
    }

    /// The same for work outside of a frame, with `own` as group 0 and the only one.
    pub fn tool_compute(
        &self,
        label: &str,
        shader: &wgpu::ShaderModule,
        entry: &str,
        own: &wgpu::BindGroupLayout,
    ) -> wgpu::ComputePipeline {
        self.compute_with(&self.layout_of(label, &[Some(own)]), label, shader, entry, &[])
    }

    fn compute_with(
        &self,
        layout: &wgpu::PipelineLayout,
        label: &str,
        shader: &wgpu::ShaderModule,
        entry: &str,
        constants: &[(&str, f64)],
    ) -> wgpu::ComputePipeline {
        self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            module: shader,
            entry_point: Some(entry),
            compilation_options: wgpu::PipelineCompilationOptions { constants, ..Default::default() },
            cache: None,
        })
    }

    /// A picture to draw into and read from later.
    pub fn target(&self, label: &str, w: u32, h: u32, format: wgpu::TextureFormat) -> wgpu::TextureView {
        self.texture(label, w, h, format, 1, DRAWN_AND_READ)
    }

    /// A multisampled picture. If it is not `kept`, it exists only inside a pass: phones hold it tile by tile then, and
    /// never give it any memory.
    pub fn target_ms(&self, label: &str, w: u32, h: u32, format: wgpu::TextureFormat, kept: bool) -> wgpu::TextureView {
        let usage = if kept || !self.brief {
            DRAWN_AND_READ
        } else {
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TRANSIENT_ATTACHMENT
        };
        self.texture(label, w, h, format, SAMPLES, usage)
    }

    fn texture(
        &self,
        label: &str,
        w: u32,
        h: u32,
        format: wgpu::TextureFormat,
        samples: u32,
        usage: TextureUsages,
    ) -> wgpu::TextureView {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        texture.create_view(&Default::default())
    }
}

/// A pipeline that fills the whole picture, without depth. The shader must include `screen`.
pub fn over_all<'a>(
    label: &'a str,
    shader: &'a wgpu::ShaderModule,
    fs: &'a str,
    groups: &'a [&'a wgpu::BindGroupLayout],
    targets: &'a [wgpu::TextureFormat],
    blend: Option<wgpu::BlendState>,
) -> Raster<'a> {
    Raster {
        label,
        shader,
        vs: "vs_screen",
        fs: Some(fs),
        groups,
        buffers: &[],
        constants: &[],
        targets,
        others: &[],
        color: true,
        blend,
        depth: None,
        samples: 1,
        coverage: false,
        cull: None,
    }
}

fn layout_on(device: &wgpu::Device, label: &str, slots: &[Slot]) -> wgpu::BindGroupLayout {
    let entries: Vec<_> = slots.iter().enumerate().map(|(i, s)| s.entry(i as u32)).collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

/// Begin a pass that draws into one picture.
pub fn draw_into<'e>(
    enc: &'e mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'e> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    })
}
