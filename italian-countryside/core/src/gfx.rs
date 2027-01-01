//! Thin helpers over wgpu: terse layouts, bind groups, pipelines and textures.

use crate::wgsl::wgsl;
use std::cell::RefCell;
use std::collections::HashMap;
use timer::Timer;
use wgpu::*;

/// One entry of a bind group layout. Bindings are numbered in order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum B {
    /// Uniform buffer.
    Uni,
    /// Uniform buffer with a dynamic offset.
    UniDyn,
    /// Read-only storage buffer.
    Buf,
    /// Read-write storage buffer.
    Rw,
    Tex,
    /// 2D float texture that is only read with `textureLoad`.
    TexNf,
    TexArr,
    /// Array of a format that cannot be filtered.
    TexNfArr,
    Tex3,
    Depth,
    DepthArr,
    Samp,
    SampCmp,
    /// Write-only storage textures.
    Out(TextureFormat),
    OutArr(TextureFormat),
    Out3(TextureFormat),
}

/// A resource to bind.
#[derive(Clone, Copy)]
pub enum R<'a> {
    V(&'a TextureView),
    S(&'a Sampler),
    B(&'a Buffer),
    /// Buffer bound with a fixed window size, for dynamic offsets.
    Win(&'a Buffer, u64),
}

pub struct Gfx {
    pub device: Device,
    pub queue: Queue,
    layouts: RefCell<HashMap<(ShaderStages, Vec<B>), BindGroupLayout>>,
    /// Times every pass, for a tool that wants to know.
    pub timer: Option<Timer>,
}

pub const CS: ShaderStages = ShaderStages::COMPUTE;
pub const VF: ShaderStages = ShaderStages::VERTEX_FRAGMENT;
pub const FS: ShaderStages = ShaderStages::FRAGMENT;

pub const HDR: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

/// Options for a raster pipeline; the defaults draw an opaque fullscreen triangle.
pub struct Raster<'a> {
    pub label: &'a str,
    pub layouts: &'a [&'a BindGroupLayout],
    pub module: &'a ShaderModule,
    pub vs: &'a str,
    pub fs: Option<&'a str>,
    pub targets: &'a [Option<ColorTargetState>],
    pub buffers: &'a [Option<VertexBufferLayout<'a>>],
    pub depth: Option<(TextureFormat, bool, CompareFunction)>,
    pub bias: DepthBiasState,
    pub cull: Option<Face>,
    pub topology: PrimitiveTopology,
}

pub fn target(format: TextureFormat) -> Option<ColorTargetState> {
    Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })
}

pub fn blended(format: TextureFormat, blend: BlendState) -> Option<ColorTargetState> {
    Some(ColorTargetState { format, blend: Some(blend), write_mask: ColorWrites::ALL })
}

/// A target of the pass that this pipeline leaves alone.
pub fn untouched(format: TextureFormat) -> Option<ColorTargetState> {
    Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::empty() })
}

/// Prints what is wrong with a shader and where.
#[cfg(not(target_arch = "wasm32"))]
fn complain(label: &str, m: &ShaderModule, parts: &[&str]) {
    use std::task::{Context, Poll, Waker};
    let mut info = Box::pin(m.get_compilation_info());
    if let Poll::Ready(info) = info.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        for m in &info.messages {
            let at = m.location.map_or(0, |l| l.line_number as usize);
            let text = parts.join("\n");
            let lines = text.lines().skip(at.saturating_sub(2)).take(3).collect::<Vec<_>>().join("\n");
            eprintln!("shader {label}, line {at}: {}\n{lines}", m.message);
        }
    }
}

impl Gfx {
    pub fn new(device: Device, queue: Queue) -> Self {
        Self { device, queue, layouts: RefCell::default(), timer: None }
    }

    pub fn layout(&self, vis: ShaderStages, entries: &[B]) -> BindGroupLayout {
        let key = (vis, entries.to_vec());
        if let Some(l) = self.layouts.borrow().get(&key) {
            return l.clone();
        }
        let list: Vec<_> = entries
            .iter()
            .enumerate()
            .map(|(i, b)| BindGroupLayoutEntry { binding: i as u32, visibility: vis, ty: binding_type(*b), count: None })
            .collect();
        let l = self.device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &list });
        self.layouts.borrow_mut().insert(key, l.clone());
        l
    }

    pub fn bind(&self, label: &str, layout: &BindGroupLayout, res: &[R]) -> BindGroup {
        let entries: Vec<_> = res
            .iter()
            .enumerate()
            .map(|(i, r)| BindGroupEntry {
                binding: i as u32,
                resource: match r {
                    R::V(v) => BindingResource::TextureView(v),
                    R::S(s) => BindingResource::Sampler(s),
                    R::B(b) => b.as_entire_binding(),
                    R::Win(b, n) => BindingResource::Buffer(BufferBinding { buffer: b, offset: 0, size: BufferSize::new(*n) }),
                },
            })
            .collect();
        self.device.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    /// Record some work and hand it to the graphics card right away.
    pub fn once(&self, work: impl FnOnce(&mut CommandEncoder)) {
        let mut enc = self.device.create_command_encoder(&Default::default());
        work(&mut enc);
        self.queue.submit([enc.finish()]);
    }

    /// Concatenate WGSL pieces into one module.
    pub fn shader(&self, label: &str, parts: &[&str]) -> ShaderModule {
        #[cfg(not(target_arch = "wasm32"))]
        if let Ok(dir) = std::env::var("COUNTRY_DUMP") {
            let _ = std::fs::write(format!("{dir}/{}.wgsl", label.replace(' ', "_")), parts.join("\n"));
        }
        let m = self
            .device
            .create_shader_module(ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(parts.join("\n").into()) });
        #[cfg(not(target_arch = "wasm32"))]
        complain(label, &m, parts);
        m
    }

    fn pipeline_layout(&self, layouts: &[&BindGroupLayout]) -> PipelineLayout {
        let l: Vec<_> = layouts.iter().map(|l| Some(*l)).collect();
        self.device.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &l, immediate_size: 0 })
    }

    pub fn compute(&self, label: &str, layouts: &[&BindGroupLayout], module: &ShaderModule, entry: &str) -> ComputePipeline {
        self.device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&self.pipeline_layout(layouts)),
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    }

    pub fn raster(&self, r: Raster) -> RenderPipeline {
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(r.label),
            layout: Some(&self.pipeline_layout(r.layouts)),
            vertex: VertexState { module: r.module, entry_point: Some(r.vs), compilation_options: Default::default(), buffers: r.buffers },
            primitive: PrimitiveState { topology: r.topology, cull_mode: r.cull, ..Default::default() },
            depth_stencil: r.depth.map(|(format, write, compare)| DepthStencilState {
                format,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil: Default::default(),
                bias: r.bias,
            }),
            multisample: Default::default(),
            fragment: r.fs.map(|fs| FragmentState {
                module: r.module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: r.targets,
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Fullscreen-triangle pipeline using `vs_full` from the common shader.
    pub fn fullscreen(
        &self,
        label: &str,
        layouts: &[&BindGroupLayout],
        module: &ShaderModule,
        fs: &str,
        targets: &[Option<ColorTargetState>],
    ) -> RenderPipeline {
        self.raster(Raster { label, layouts, module, vs: "vs_full", fs: Some(fs), targets, ..Raster::new(module) })
    }

    pub fn tex(&self, label: &str, w: u32, h: u32, format: TextureFormat, usage: TextureUsages) -> Tex {
        self.tex_full(label, Extent3d { width: w, height: h, depth_or_array_layers: 1 }, 1, format, usage, TextureDimension::D2)
    }

    pub fn tex_full(
        &self,
        label: &str,
        size: Extent3d,
        mips: u32,
        format: TextureFormat,
        usage: TextureUsages,
        dimension: TextureDimension,
    ) -> Tex {
        let t = self.device.create_texture(&TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: mips,
            sample_count: 1,
            dimension,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let v = t.create_view(&Default::default());
        Tex { t, v }
    }

    pub fn buffer(&self, label: &str, size: u64, usage: BufferUsages) -> Buffer {
        self.device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
    }

    pub fn buffer_init<T: bytemuck::Pod>(&self, label: &str, data: &[T], usage: BufferUsages) -> Buffer {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        let size = (bytes.len() as u64).div_ceil(4).max(4) * 4;
        let b = self.buffer(label, size, usage | BufferUsages::COPY_DST);
        self.queue.write_buffer(&b, 0, bytes);
        b
    }

    pub fn upload<T: bytemuck::Pod>(&self, t: &Texture, data: &[T], bytes_per_row: u32) {
        self.queue.write_texture(
            t.as_image_copy(),
            bytemuck::cast_slice(data),
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: None },
            t.size(),
        );
    }
}

impl<'a> Raster<'a> {
    pub fn new(module: &'a ShaderModule) -> Self {
        Self {
            label: "",
            layouts: &[],
            module,
            vs: "vs",
            fs: Some("fs"),
            targets: &[],
            buffers: &[],
            depth: None,
            bias: Default::default(),
            cull: None,
            topology: PrimitiveTopology::TriangleList,
        }
    }
}

/// A texture with its default view.
#[derive(Clone)]
pub struct Tex {
    pub t: Texture,
    pub v: TextureView,
}

impl Tex {
    /// View of one mip as a 2D array, for storage writes and mip building.
    pub fn mip_arr(&self, mip: u32) -> TextureView {
        self.t.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            base_mip_level: mip,
            mip_level_count: Some(1),
            ..Default::default()
        })
    }
    pub fn layer(&self, layer: u32) -> TextureView {
        self.t.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        })
    }
    pub fn array(&self) -> TextureView {
        self.t.create_view(&TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..Default::default() })
    }
}

fn binding_type(b: B) -> BindingType {
    let tex = |filterable, view_dimension| BindingType::Texture {
        sample_type: TextureSampleType::Float { filterable },
        view_dimension,
        multisampled: false,
    };
    let depth = |view_dimension| BindingType::Texture { sample_type: TextureSampleType::Depth, view_dimension, multisampled: false };
    let out = |format, view_dimension| BindingType::StorageTexture { access: StorageTextureAccess::WriteOnly, format, view_dimension };
    let buf = |ty, has_dynamic_offset| BindingType::Buffer { ty, has_dynamic_offset, min_binding_size: None };
    use TextureViewDimension as D;
    match b {
        B::Uni => buf(BufferBindingType::Uniform, false),
        B::UniDyn => buf(BufferBindingType::Uniform, true),
        B::Buf => buf(BufferBindingType::Storage { read_only: true }, false),
        B::Rw => buf(BufferBindingType::Storage { read_only: false }, false),
        B::Tex => tex(true, D::D2),
        B::TexNf => tex(false, D::D2),
        B::TexArr => tex(true, D::D2Array),
        B::TexNfArr => tex(false, D::D2Array),
        B::Tex3 => tex(true, D::D3),
        B::Depth => depth(D::D2),
        B::DepthArr => depth(D::D2Array),
        B::Samp => BindingType::Sampler(SamplerBindingType::Filtering),
        B::SampCmp => BindingType::Sampler(SamplerBindingType::Comparison),
        B::Out(f) => out(f, D::D2),
        B::OutArr(f) => out(f, D::D2Array),
        B::Out3(f) => out(f, D::D3),
    }
}

pub const TEX: TextureUsages = TextureUsages::TEXTURE_BINDING;
pub const STORE: TextureUsages = TextureUsages::STORAGE_BINDING.union(TextureUsages::TEXTURE_BINDING);
pub const RT: TextureUsages = TextureUsages::RENDER_ATTACHMENT.union(TextureUsages::TEXTURE_BINDING);

impl Gfx {
    /// Begin a render pass that draws over whole attachments. A colour or depth of `None` keeps what is there.
    pub fn color_pass<'e>(
        &self,
        enc: &'e mut CommandEncoder,
        label: &'static str,
        colors: &[(&TextureView, Option<Color>)],
        depth: Option<(&TextureView, Option<f32>)>,
    ) -> RenderPass<'e> {
        let list: Vec<_> = colors
            .iter()
            .map(|(view, clear)| {
                Some(RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: clear.map_or(LoadOp::Load, LoadOp::Clear), store: StoreOp::Store },
                })
            })
            .collect();
        enc.begin_render_pass(&RenderPassDescriptor {
            label: Some(label),
            color_attachments: &list,
            depth_stencil_attachment: depth.map(|(view, clear)| RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(Operations { load: clear.map_or(LoadOp::Load, LoadOp::Clear), store: StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: self.timer.as_ref().and_then(|t| t.next(label)).map(|(query_set, i)| RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: Some(i),
                end_of_pass_write_index: Some(i + 1),
            }),
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    pub fn compute_pass<'e>(&self, enc: &'e mut CommandEncoder, label: &'static str) -> ComputePass<'e> {
        let times = self.timer.as_ref().and_then(|t| t.next(label));
        let timestamp_writes = times.map(|(query_set, i)| ComputePassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: Some(i),
            end_of_pass_write_index: Some(i + 1),
        });
        enc.begin_compute_pass(&ComputePassDescriptor { label: Some(label), timestamp_writes })
    }
}

/// Builds mip chains for array textures with a box filter.
pub struct MipGen {
    pipes: HashMap<(TextureFormat, bool), ComputePipeline>,
}

impl MipGen {
    pub fn new(g: &Gfx) -> Self {
        let mut pipes = HashMap::new();
        for (format, name, root) in
            [(TextureFormat::Rgba8Unorm, "rgba8unorm", false), (TextureFormat::Rgba8Unorm, "rgba8unorm", true), (HDR, "rgba16float", false)]
        {
            let src = wgsl!("mips").replace("FORMAT", name).replace("ROOT", if root { "true" } else { "false" });
            let layout = g.layout(CS, &[B::TexArr, B::OutArr(format)]);
            let m = g.shader("mips", &[&src]);
            pipes.insert((format, root), g.compute("mips", &[&layout], &m, "main"));
        }
        Self { pipes }
    }

    /// Bind groups for each level step of `t`; keep them for textures rebuilt often.
    pub fn prepare(&self, g: &Gfx, t: &Tex) -> Vec<(BindGroup, [u32; 3])> {
        let layout = g.layout(CS, &[B::TexArr, B::OutArr(t.t.format())]);
        (1..t.t.mip_level_count())
            .map(|m| {
                let bg = g.bind("mips", &layout, &[R::V(&t.mip_arr(m - 1)), R::V(&t.mip_arr(m))]);
                let w = (t.t.width() >> m).max(1).div_ceil(8);
                let h = (t.t.height() >> m).max(1).div_ceil(8);
                (bg, [w, h, t.t.depth_or_array_layers()])
            })
            .collect()
    }

    pub fn run(&self, pass: &mut ComputePass, format: TextureFormat, steps: &[(BindGroup, [u32; 3])]) {
        self.run_as(pass, format, false, steps);
    }

    /// `root`: the texture has the square roots of colours, and the colours themselves are averaged.
    pub fn run_as(&self, pass: &mut ComputePass, format: TextureFormat, root: bool, steps: &[(BindGroup, [u32; 3])]) {
        pass.set_pipeline(&self.pipes[&(format, root)]);
        for (bg, n) in steps {
            pass.set_bind_group(0, bg, &[]);
            pass.dispatch_workgroups(n[0], n[1], n[2]);
        }
    }
}
