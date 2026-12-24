//! Shorthands for what wgpu wants to have spelled out.

use wgpu::util::{BufferInitDescriptor, DeviceExt, TextureDataOrder};
use wgpu::*;

pub const PICTURE: BindingType = image(TextureViewDimension::D2, TextureSampleType::Float { filterable: true });
pub const NUMBERS: BindingType = image(TextureViewDimension::D2, TextureSampleType::Float { filterable: false });
pub const LAYERS: BindingType = image(TextureViewDimension::D2Array, TextureSampleType::Float { filterable: true });
pub const SOLID: BindingType = image(TextureViewDimension::D3, TextureSampleType::Float { filterable: true });
pub const DEPTHS: BindingType = image(TextureViewDimension::D2, TextureSampleType::Depth);
pub const COUNTS: BindingType = image(TextureViewDimension::D2, TextureSampleType::Uint);
pub const SMOOTHLY: BindingType = BindingType::Sampler(SamplerBindingType::Filtering);
pub const COMPARING: BindingType = BindingType::Sampler(SamplerBindingType::Comparison);
pub const UNIFORM: BindingType = uniform(false);
/// For compute shaders: a list to read, one to change as well, and a picture to write to.
pub const LIST: BindingType = list(true);
pub const OPEN_LIST: BindingType = list(false);
pub const fn written(format: TextureFormat) -> BindingType {
    BindingType::StorageTexture { access: StorageTextureAccess::WriteOnly, format, view_dimension: TextureViewDimension::D2 }
}
/// One of many in the same buffer, STRIDE bytes apart.
pub const UNIFORMS: BindingType = uniform(true);
pub const STRIDE: u64 = 256;

const fn image(view_dimension: TextureViewDimension, sample_type: TextureSampleType) -> BindingType {
    BindingType::Texture { sample_type, view_dimension, multisampled: false }
}
const fn list(read_only: bool) -> BindingType {
    BindingType::Buffer { ty: BufferBindingType::Storage { read_only }, has_dynamic_offset: false, min_binding_size: None }
}
const fn uniform(has_dynamic_offset: bool) -> BindingType {
    BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset, min_binding_size: None }
}

pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

/// What differs between pipelines.
#[derive(Clone, Copy)]
pub struct Recipe<'a> {
    pub layout: &'a PipelineLayout,
    pub code: &'a ShaderModule,
    /// Entry points.
    pub mesh: &'a str,
    pub paint: Option<&'a str>,
    pub into: &'a [TextureFormat],
    pub blend: Option<BlendState>,
    /// Whether there is a depth buffer, and whether to write to it.
    pub depth: Option<bool>,
    pub samples: u32,
    pub strip: bool,
    /// The sides of triangles that are left out.
    pub hidden: Option<Face>,
    pub buffers: &'a [Option<VertexBufferLayout<'a>>],
    pub constants: &'a [(&'a str, f64)],
}

/// A picture to draw into and to look things up in later. It may have layers, and smaller copies of itself.
pub struct Map {
    pub view: TextureView,
    /// One for each layer.
    pub into: Vec<TextureView>,
    /// Layer by layer, one after the other: a copy, and what it is made from.
    smaller: Vec<Vec<(TextureView, BindGroup)>>,
    format: TextureFormat,
}

/// What a shell gives to draw with.
#[derive(Clone)]
pub struct Chip {
    pub device: Device,
    pub queue: Queue,
    /// Of the pictures to draw into. What they get is ready for the screen.
    pub format: TextureFormat,
    /// Whether a texture that lives no longer than one pass can stay on the chip, where it takes up no memory. Phones and
    /// Macs can do that.
    pub brief: bool,
}
impl Chip {
    /// In a browser only the shell can find out what `brief` is.
    pub fn new(device: Device, queue: Queue, format: TextureFormat) -> Self {
        let brief = device.adapter_info().transient_saves_memory == Some(true);
        Chip { device, queue, format, brief }
    }
}

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    brief: bool,
    pub smoothly: Sampler,
    /// For shaders that work on a single picture.
    pub picture: BindGroupLayout,
    halve: [(TextureFormat, RenderPipeline); 3],
    halve_two: RenderPipeline,
}

impl Gpu {
    pub fn new(Chip { device, queue, brief, .. }: Chip, finish: &ShaderModule) -> Self {
        let picture = layout(&device, ShaderStages::VERTEX_FRAGMENT, &[SMOOTHLY, PICTURE]);
        let place = pipeline_layout(&device, &[&picture]);
        let halve = [TextureFormat::R16Float, TextureFormat::Rgba16Float, TextureFormat::Rgba8Unorm]
            .map(|format| (format, pipeline(&device, Recipe { paint: Some("halve"), into: &[format], ..screen(&place, finish) })));
        let two = [TextureFormat::Rgba16Float, TextureFormat::Rg16Float];
        let halve_two = pipeline(&device, Recipe { paint: Some("halve_two"), into: &two, ..screen(&pipeline_layout(&device, &[&picture; 2]), finish) });
        let smoothly = device.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, ..Default::default() });
        Gpu { device, queue, brief, smoothly, picture, halve, halve_two }
    }

    pub fn layout(&self, entries: &[BindingType]) -> BindGroupLayout {
        layout(&self.device, ShaderStages::VERTEX_FRAGMENT, entries)
    }
    pub fn compute_layout(&self, entries: &[BindingType]) -> BindGroupLayout {
        layout(&self.device, ShaderStages::COMPUTE, entries)
    }
    pub fn pipeline_layout(&self, groups: &[&BindGroupLayout]) -> PipelineLayout {
        pipeline_layout(&self.device, groups)
    }
    pub fn pipeline(&self, recipe: Recipe) -> RenderPipeline {
        pipeline(&self.device, recipe)
    }
    pub fn compute(&self, groups: &[&BindGroupLayout], code: &ShaderModule, name: &str, constants: &[(&str, f64)]) -> ComputePipeline {
        let compilation_options = PipelineCompilationOptions { constants, ..Default::default() };
        self.device.create_compute_pipeline(&ComputePipelineDescriptor { label: Some(name), layout: Some(&self.pipeline_layout(groups)), module: code, entry_point: Some(name), compilation_options, cache: None })
    }
    pub fn bind(&self, layout: &BindGroupLayout, resources: &[BindingResource]) -> BindGroup {
        let entries: Vec<_> = (0..).zip(resources).map(|(binding, r)| BindGroupEntry { binding, resource: r.clone() }).collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries })
    }
    /// For a shader that works on one picture.
    pub fn look_at(&self, view: &TextureView) -> BindGroup {
        self.bind(&self.picture, &[BindingResource::Sampler(&self.smoothly), BindingResource::TextureView(view)])
    }

    pub fn buffer(&self, size: u64, usage: BufferUsages) -> Buffer {
        self.device.create_buffer(&BufferDescriptor { label: None, size, usage: usage | BufferUsages::COPY_DST, mapped_at_creation: false })
    }
    pub fn filled<T: bytemuck::NoUninit>(&self, data: &[T], usage: BufferUsages) -> Buffer {
        self.device.create_buffer_init(&BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(data), usage })
    }

    /// For triangles, in half the room if the corners are few enough.
    pub fn indices(&self, list: &[u32]) -> (Buffer, IndexFormat) {
        let short: Result<Vec<_>, _> = list.iter().map(|i| u16::try_from(*i)).collect();
        match short {
            Ok(short) => (self.filled(&short, BufferUsages::INDEX), IndexFormat::Uint16),
            Err(_) => (self.filled(list, BufferUsages::INDEX), IndexFormat::Uint32),
        }
    }

    /// A picture that comes from the processor. Its smaller copies still have to be made.
    pub fn picture_of<T: bytemuck::NoUninit>(&self, format: TextureFormat, side: u32, data: &[T]) -> Map {
        let map = self.map(format, [side, side], 1, side.ilog2() + 1);
        self.upload(&map.view, data);
        map
    }
    pub fn solid(&self, format: TextureFormat, [width, height, depth]: [u32; 3], data: &[u8]) -> TextureView {
        let size = Extent3d { width, height, depth_or_array_layers: depth };
        let about = TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D3, format, usage: TextureUsages::TEXTURE_BINDING, view_formats: &[], texture_binding_view_dimension: None };
        self.device.create_texture_with_data(&self.queue, &about, TextureDataOrder::LayerMajor, data).create_view(&Default::default())
    }
    /// A picture that the processor writes to now and then.
    pub fn sheet(&self, format: TextureFormat, side: u32) -> TextureView {
        self.texture(format, [side, side, 1], 1, 1, TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST).create_view(&Default::default())
    }
    pub fn upload<T: bytemuck::NoUninit>(&self, view: &TextureView, data: &[T]) {
        let texture = view.texture();
        let size = Extent3d { width: texture.width(), height: texture.height(), depth_or_array_layers: 1 };
        let row = size.width * texture.format().block_copy_size(None).unwrap_or(0);
        let lines = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
        self.queue.write_texture(texture.as_image_copy(), bytemuck::cast_slice(data), lines, size);
    }

    /// A picture that compute shaders write to.
    pub fn board(&self, format: TextureFormat, [w, h]: [u32; 2]) -> TextureView {
        self.texture(format, [w, h, 1], 1, 1, TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING).create_view(&Default::default())
    }

    fn texture(&self, format: TextureFormat, [width, height, layers]: [u32; 3], levels: u32, samples: u32, usage: TextureUsages) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width, height, depth_or_array_layers: layers },
            mip_level_count: levels,
            sample_count: samples,
            dimension: TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
    /// To draw into only, within a single pass, see `Chip::brief`. With samples > 1 the edges in it come out smooth.
    pub fn part(&self, format: TextureFormat, [w, h]: [u32; 2], samples: u32) -> TextureView {
        let usage = if self.brief { TextureUsages::TRANSIENT_ATTACHMENT } else { TextureUsages::empty() };
        self.texture(format, [w, h, 1], 1, samples, usage | TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default())
    }
    pub fn depths(&self, [w, h]: [u32; 2]) -> TextureView {
        self.texture(DEPTH, [w, h, 1], 1, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).create_view(&Default::default())
    }
    pub fn map(&self, format: TextureFormat, [w, h]: [u32; 2], layers: u32, levels: u32) -> Map {
        let texture = self.texture(format, [w, h, layers], levels, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST);
        let part = |layer, level| {
            texture.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2), base_array_layer: layer, array_layer_count: Some(1), base_mip_level: level, mip_level_count: Some(1), ..Default::default() })
        };
        let smaller = |layer| (1..levels).map(|level| (part(layer, level), self.look_at(&part(layer, level - 1)))).collect();
        Map { view: texture.create_view(&Default::default()), into: (0..layers).map(|layer| part(layer, 0)).collect(), smaller: (0..layers).map(smaller).collect(), format }
    }
    /// Makes the smaller copies of a layer.
    pub fn halve(&self, to: &mut CommandEncoder, map: &Map, layer: usize) {
        let (_, pipeline) = self.halve.iter().find(|(format, _)| *format == map.format).expect("a format that can be made smaller");
        for (view, from) in &map.smaller[layer] {
            paint(to, &[view], pipeline, &[from]);
        }
    }
    /// The same for two pictures at once, one of four channels and one of two.
    pub fn halve_two(&self, to: &mut CommandEncoder, [a, b]: [&Map; 2], layer: usize) {
        for ((a, from_a), (b, from_b)) in a.smaller[layer].iter().zip(&b.smaller[layer]) {
            paint(to, &[a, b], &self.halve_two, &[from_a, from_b]);
        }
    }
}

/// One of the uniforms in a buffer of many.
pub fn one_of(buffer: &Buffer) -> BindingResource<'_> {
    BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: BufferSize::new(STRIDE) })
}

fn layout(device: &Device, visibility: ShaderStages, entries: &[BindingType]) -> BindGroupLayout {
    let entries: Vec<_> = (0..).zip(entries).map(|(binding, ty)| BindGroupLayoutEntry { binding, visibility, ty: *ty, count: None }).collect();
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &entries })
}
fn pipeline_layout(device: &Device, groups: &[&BindGroupLayout]) -> PipelineLayout {
    let groups: Vec<_> = groups.iter().map(|g| Some(*g)).collect();
    device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &groups, immediate_size: 0 })
}

/// To cover a whole picture. What is painted, and into what, still has to be filled in.
pub fn screen<'a>(layout: &'a PipelineLayout, code: &'a ShaderModule) -> Recipe<'a> {
    Recipe { layout, code, mesh: "screen", paint: None, into: &[], blend: None, depth: None, samples: 1, strip: false, hidden: None, buffers: &[], constants: &[] }
}

fn pipeline(device: &Device, r: Recipe) -> RenderPipeline {
    let compilation_options = PipelineCompilationOptions { constants: r.constants, ..Default::default() };
    let targets: Vec<_> = r.into.iter().map(|format| Some(ColorTargetState { format: *format, blend: r.blend, write_mask: ColorWrites::ALL })).collect();
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(r.paint.unwrap_or(r.mesh)),
        layout: Some(r.layout),
        vertex: VertexState { module: r.code, entry_point: Some(r.mesh), compilation_options: compilation_options.clone(), buffers: r.buffers },
        primitive: PrimitiveState { topology: if r.strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList }, cull_mode: r.hidden, ..Default::default() },
        depth_stencil: r.depth.map(|write| DepthStencilState { format: DEPTH, depth_write_enabled: Some(write), depth_compare: Some(CompareFunction::LessEqual), stencil: Default::default(), bias: Default::default() }),
        multisample: MultisampleState { count: r.samples, ..Default::default() },
        fragment: r.paint.map(|paint| FragmentState { module: r.code, entry_point: Some(paint), compilation_options, targets: &targets }),
        multiview_mask: None,
        cache: None,
    })
}

/// How to begin with a part of a pass.
pub const BLANK: Operations<Color> = Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store };
pub const ADD: Operations<Color> = Operations { load: LoadOp::Load, store: StoreOp::Store };

pub fn onto(view: &TextureView, ops: Operations<Color>) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })
}
/// Many samples to a pixel, which are then put together in another picture.
pub fn resolved<'a>(view: &'a TextureView, into: &'a TextureView) -> Option<RenderPassColorAttachment<'a>> {
    let ops = Operations { store: StoreOp::Discard, ..BLANK };
    Some(RenderPassColorAttachment { view, depth_slice: None, resolve_target: Some(into), ops })
}
pub fn pass<'a>(to: &'a mut CommandEncoder, colours: &[Option<RenderPassColorAttachment>], depth: Option<(&TextureView, StoreOp)>) -> RenderPass<'a> {
    to.begin_render_pass(&RenderPassDescriptor {
        color_attachments: colours,
        depth_stencil_attachment: depth.map(|(view, store)| RenderPassDepthStencilAttachment { view, depth_ops: Some(Operations { load: LoadOp::Clear(1.0), store }), stencil_ops: None }),
        ..Default::default()
    })
}
/// Covers whole pictures.
pub fn paint(to: &mut CommandEncoder, into: &[&TextureView], pipeline: &RenderPipeline, groups: &[&BindGroup]) {
    let into: Vec<_> = into.iter().map(|view| onto(view, BLANK)).collect();
    cover(&mut pass(to, &into, None), pipeline, groups);
}
pub fn cover(pass: &mut RenderPass, pipeline: &RenderPipeline, groups: &[&BindGroup]) {
    pass.set_pipeline(pipeline);
    for (i, group) in (0..).zip(groups) {
        pass.set_bind_group(i, *group, &[]);
    }
    pass.draw(0..3, 0..1);
}
