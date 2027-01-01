//! Small helpers over wgpu: buffers, textures, bindings, pipelines.

use crate::numbers::numbers;
use wgpu::*;

/// Light on its way to the picture. In alpha: 1 / how far away it comes from, 0 for the sky.
pub const LIGHT: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    /// Whether textures may be `TRANSIENT_ATTACHMENT`: not every browser knows that.
    pub brief: bool,
    /// Measures every pass. Only for tests.
    pub timer: Option<Timer>,
}

/// What a binding of a layout holds.
#[derive(Clone, Copy)]
pub enum Kind {
    Uniform,
    /// A list that is only read.
    Input,
    Output,
    Texture,
    Layers,
    /// Layers of numbers that are read one by one, never blended.
    Exact,
    Sampler,
    /// Layers of depths, and what finds the nearest four of them.
    Depths,
    Nearest,
    /// Layers that a compute shader writes.
    Canvas,
}

impl Kind {
    fn ty(self) -> BindingType {
        use TextureViewDimension::{D2Array, D2};
        let buffer = |ty| BindingType::Buffer { ty, has_dynamic_offset: false, min_binding_size: None };
        let texture = |view_dimension| BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: true },
            view_dimension,
            multisampled: false,
        };
        match self {
            Kind::Uniform => buffer(BufferBindingType::Uniform),
            Kind::Input => buffer(BufferBindingType::Storage { read_only: true }),
            Kind::Output => buffer(BufferBindingType::Storage { read_only: false }),
            Kind::Texture => texture(D2),
            Kind::Layers => texture(D2Array),
            Kind::Exact => BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: false },
                view_dimension: D2Array,
                multisampled: false,
            },
            Kind::Sampler => BindingType::Sampler(SamplerBindingType::Filtering),
            Kind::Depths => BindingType::Texture {
                sample_type: TextureSampleType::Depth,
                view_dimension: D2Array,
                multisampled: false,
            },
            Kind::Nearest => BindingType::Sampler(SamplerBindingType::NonFiltering),
            Kind::Canvas => BindingType::StorageTexture {
                access: StorageTextureAccess::WriteOnly,
                format: LIGHT,
                view_dimension: D2Array,
            },
        }
    }
}

/// How something is drawn.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub label: &'a str,
    pub module: &'a ShaderModule,
    pub vertex: &'a str,
    pub fragment: &'a str,
    pub layouts: &'a [&'a BindGroupLayout],
    pub buffers: &'a [VertexBufferLayout<'a>],
    pub strip: bool,
    /// Draws only the side of a body that is turned away from the eye: it is there also for an eye in the body. For
    /// this its triangles have to run round to the left as seen from within.
    pub inside: bool,
    pub target: TextureFormat,
    pub blend: Option<BlendState>,
    /// How near something must be to be seen, and whether it hides what is behind it. Near is 1, far is 0.
    pub depth: Option<(CompareFunction, bool)>,
    pub samples: u32,
}

impl Gpu {
    pub fn buffer(&self, label: &str, usage: BufferUsages, size: usize) -> Buffer {
        let usage = usage | BufferUsages::COPY_DST;
        let size = size.next_multiple_of(4).max(16) as u64;
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }

    pub fn filled<T: bytemuck::NoUninit>(&self, label: &str, usage: BufferUsages, data: &[T]) -> Buffer {
        let mut bytes: Vec<u8> = bytemuck::cast_slice(data).to_vec();
        bytes.resize(bytes.len().next_multiple_of(4).max(16), 0);
        let buffer = self.buffer(label, usage, bytes.len());
        self.queue.write_buffer(&buffer, 0, &bytes);
        buffer
    }

    /// `size`: width, height, layers.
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
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// Fills one layer of a texture, and its smaller versions if `data` has more than one.
    pub fn fill(&self, texture: &Texture, layer: u32, data: &[&[u8]]) {
        for (mip_level, data) in (0..).zip(data) {
            let size = texture.size().mip_level_size(mip_level, texture.dimension());
            let mut to = TexelCopyTextureInfo { mip_level, ..texture.as_image_copy() };
            to.origin.z = layer;
            let bytes_per_row = texture.format().block_copy_size(None).map(|b| b * size.width);
            let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row, rows_per_image: Some(size.height) };
            self.queue.write_texture(to, data, layout, Extent3d { depth_or_array_layers: 1, ..size });
        }
    }

    /// Writes some rows of a layer, from this one on.
    pub fn rows(&self, texture: &Texture, layer: u32, mip_level: u32, first: u32, data: &[u8]) {
        let size = texture.size().mip_level_size(mip_level, texture.dimension());
        let mut to = TexelCopyTextureInfo { mip_level, ..texture.as_image_copy() };
        (to.origin.y, to.origin.z) = (first, layer);
        let bytes_per_row = texture.format().block_copy_size(None).map(|b| b * size.width);
        let height = data.len() as u32 / bytes_per_row.expect("a color");
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row, rows_per_image: Some(height) };
        self.queue.write_texture(to, data, layout, Extent3d { width: size.width, height, depth_or_array_layers: 1 });
    }

    /// Writes only the first `n` points each way of a layer.
    pub fn patch(&self, texture: &Texture, layer: u32, n: u32, data: &[u8]) {
        let mut to = texture.as_image_copy();
        to.origin.z = layer;
        let bytes_per_row = texture.format().block_copy_size(None).map(|b| b * n);
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row, rows_per_image: Some(n) };
        self.queue.write_texture(to, data, layout, Extent3d { width: n, height: n, depth_or_array_layers: 1 });
    }

    pub fn module(&self, label: &str, source: &str) -> ShaderModule {
        let source = ShaderSource::Wgsl((source.to_string() + &numbers()).into());
        let descriptor = ShaderModuleDescriptor { label: Some(label), source };
        // Safety: these are our own shaders. Their loops all end and their indices stay in range, so the guards are not needed.
        unsafe { self.device.create_shader_module_trusted(descriptor, ShaderRuntimeChecks::unchecked()) }
    }

    pub fn layout(&self, label: &str, visibility: ShaderStages, kinds: &[Kind]) -> BindGroupLayout {
        self.layout_of(label, visibility, (0..).zip(kinds.iter().copied()))
    }

    /// With the number that each has in the shader.
    pub fn layout_of(
        &self,
        label: &str,
        visibility: ShaderStages,
        kinds: impl Iterator<Item = (u32, Kind)>,
    ) -> BindGroupLayout {
        let entries: Vec<_> = kinds
            .map(|(binding, kind)| BindGroupLayoutEntry { binding, visibility, ty: kind.ty(), count: None })
            .collect();
        self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }

    pub fn bind(&self, label: &str, layout: &BindGroupLayout, resources: &[BindingResource]) -> BindGroup {
        self.bind_of(label, layout, (0..).zip(resources.iter().cloned()))
    }

    pub fn bind_of<'a>(
        &self,
        label: &str,
        layout: &BindGroupLayout,
        resources: impl Iterator<Item = (u32, BindingResource<'a>)>,
    ) -> BindGroup {
        let entries: Vec<_> = resources.map(|(binding, resource)| BindGroupEntry { binding, resource }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    pub fn pipeline_layout(&self, label: &str, layouts: &[&BindGroupLayout]) -> PipelineLayout {
        let bind_group_layouts: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
        let descriptor =
            PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &bind_group_layouts, immediate_size: 0 };
        self.device.create_pipeline_layout(&descriptor)
    }

    pub fn pipeline(&self, look: &Look) -> RenderPipeline {
        self.pipeline_with(look, &[])
    }

    /// `constants`: what the shader leaves open (`override`) for what is seen.
    pub fn pipeline_with(&self, look: &Look, constants: &[(&str, f64)]) -> RenderPipeline {
        let module = look.module;
        let buffers: Vec<_> = look.buffers.iter().cloned().map(Some).collect();
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(look.label),
            layout: Some(&self.pipeline_layout(look.label, look.layouts)),
            vertex: VertexState {
                module,
                entry_point: Some(look.vertex),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: PrimitiveState {
                topology: if look.strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
                cull_mode: look.inside.then_some(Face::Back),
                ..Default::default()
            },
            depth_stencil: look.depth.map(|(compare, write)| DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: MultisampleState { count: look.samples, ..Default::default() },
            fragment: Some(FragmentState {
                module,
                entry_point: Some(look.fragment),
                compilation_options: PipelineCompilationOptions { constants, ..Default::default() },
                targets: &[Some(ColorTargetState {
                    format: look.target,
                    blend: look.blend,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Several programs from one text, which begin at these functions.
    pub fn steps<const N: usize>(
        &self,
        label: &str,
        source: &str,
        layouts: &[&BindGroupLayout],
        entries: [&str; N],
    ) -> [ComputePipeline; N] {
        let (layout, module) = (self.pipeline_layout(label, layouts), self.module(label, source));
        entries.map(|entry| {
            self.device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        })
    }

    pub fn encoder(&self, label: &str) -> CommandEncoder {
        self.device.create_command_encoder(&CommandEncoderDescriptor { label: Some(label) })
    }

    /// The set to write the times of a pass to, and the number of its beginning.
    fn time(&self, pass: &'static str) -> Option<(&QuerySet, u32)> {
        self.timer.as_ref()?.passes.next(pass)
    }

    /// Begins a pass that draws over all there was. With several samples a pixel, `to` gets their average.
    pub fn draw<'e>(
        &self,
        encoder: &'e mut CommandEncoder,
        label: &'static str,
        to: &TextureView,
        samples: Option<&TextureView>,
        depth: Option<&TextureView>,
    ) -> RenderPass<'e> {
        let timestamp_writes = self.time(label).map(|(query_set, i)| RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        });
        encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: samples.unwrap_or(to),
                depth_slice: None,
                resolve_target: samples.map(|_| to),
                ops: Operations {
                    load: LoadOp::Clear(Color::TRANSPARENT),
                    store: if samples.is_some() { StoreOp::Discard } else { StoreOp::Store },
                },
            })],
            depth_stencil_attachment: depth.map(|view| RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(Operations { load: LoadOp::Clear(0.), store: StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes,
            ..Default::default()
        })
    }

    /// Counts what is drawn by `draw`, if anybody wants to know.
    pub fn count(&self, pass: &mut RenderPass, part: u32, draw: impl FnOnce(&mut RenderPass)) {
        let counter = self.timer.as_ref().and_then(|t| t.counter.as_ref());
        if let Some(counter) = counter {
            pass.begin_pipeline_statistics_query(&counter.set, part);
        }
        draw(pass);
        if counter.is_some() {
            pass.end_pipeline_statistics_query();
        }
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

/// Measures how long each pass takes on the graphics card, and counts how often shaders run. The device needs
/// `Features::TIMESTAMP_QUERY`, and to count `Features::PIPELINE_STATISTICS_QUERY`.
pub struct Timer {
    pub passes: timer::Timer,
    counter: Option<Counter>,
}

/// How many points and pixels were worked out for each part of the land: ground before all rock, rock, other ground and sky.
struct Counter {
    set: QuerySet,
    counts: Buffer,
    /// For the processor to read.
    read: Buffer,
}

impl Timer {
    /// How many things are counted.
    const PARTS: u32 = 4;

    pub fn new(device: &Device) -> Self {
        let counter = device.features().contains(Features::PIPELINE_STATISTICS_QUERY).then(|| {
            let what = PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
                | PipelineStatisticsTypes::FRAGMENT_SHADER_INVOCATIONS;
            let size = u64::from(Self::PARTS) * 16;
            let buffer = |usage| {
                device.create_buffer(&BufferDescriptor {
                    label: Some("counts"),
                    size,
                    usage,
                    mapped_at_creation: false,
                })
            };
            Counter {
                set: device.create_query_set(&QuerySetDescriptor {
                    label: None,
                    ty: QueryType::PipelineStatistics(what),
                    count: Self::PARTS,
                }),
                counts: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
                read: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            }
        });
        Self { passes: timer::Timer::new(device), counter }
    }

    /// Puts all times and counts where the processor can read them.
    fn collect(&self, encoder: &mut CommandEncoder) {
        self.passes.collect(encoder);
        if let Some(c) = &self.counter {
            encoder.resolve_query_set(&c.set, 0..Self::PARTS, &c.counts, 0);
            encoder.copy_buffer_to_buffer(&c.counts, 0, &c.read, 0, c.counts.size());
        }
    }

    /// Waits for the frame, and tells how many points and pixels were worked out for each part of the land. Nothing if the
    /// graphics card cannot count.
    pub fn counts(&self, device: &Device) -> Vec<[u64; 2]> {
        let Some(c) = &self.counter else { return vec![] };
        c.read.map_async(MapMode::Read, .., |r| r.expect("no counts"));
        device.poll(PollType::wait_indefinitely()).expect("the graphics device is gone");
        let bytes = c.read.get_mapped_range(..).expect("no counts");
        let number = |b: &[u8]| u64::from_le_bytes(b.try_into().expect("8 bytes"));
        let counts = bytes.chunks_exact(16).map(|b| [number(&b[..8]), number(&b[8..])]).collect();
        drop(bytes);
        c.read.unmap();
        counts
    }
}

/// Everything of a texture, as layers.
pub fn layers(t: &Texture) -> TextureView {
    t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
}

pub fn seen(view: &TextureView) -> BindingResource<'_> {
    BindingResource::TextureView(view)
}

/// A number in 16 bits. Without a branch, so that the processor can do several at once.
pub fn half(v: f32) -> u32 {
    let v = v.clamp(-65504., 65504.);
    // 2^-112 brings the power to where 16 bits have it. What is too small for a power of its own comes out right by itself
    let much = (v.abs() * f32::from_bits(0x0780_0000)).to_bits();
    (much + 0x1000) >> 13 | v.to_bits() >> 16 & 0x8000
}

pub fn halves(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|v| (half(*v) as u16).to_le_bytes()).collect()
}

/// Two numbers for every point, in 16 bits each.
pub fn pairs(a: &[f32], b: &[f32]) -> Vec<u32> {
    a.iter().zip(b).map(|(a, b)| half(*a) | half(*b) << 16).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn halves_are_right() {
        for (v, h) in [
            (0., 0),
            (1., 0x3c00),
            (-2., 0xc000),
            (-0., 0x8000),
            (1e9, 0x7bff),
            (6e-8, 1),
            (0.5, 0x3800),
            (65504., 0x7bff),
            (6.0e-5, 0x03ef),
            (0.1, 0x2e66),
        ] {
            assert_eq!(super::half(v), h, "{v}");
        }
    }
}
