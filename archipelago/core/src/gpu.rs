//! A thin layer over wgpu: textures, the generated programs, uniforms, mipmaps and reading pixels back.
use crate::programs::*;
use wgpu::*;

pub const HF: TextureFormat = TextureFormat::Rgba16Float;
pub const B8: TextureFormat = TextureFormat::Rgba8Unorm;
pub const DS: TextureFormat = TextureFormat::Depth24PlusStencil8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wrap { Tile, TileMips, TileNear, Clamp, ClampNear }

#[derive(Clone)]
pub struct Tex { pub tex: Texture, pub view: TextureView, pub samp: Sampler }
pub type Slots = [Option<Tex>; TEXTURES];

pub struct Prog { group: Option<BindGroupLayout>, layout: PipelineLayout }
pub struct Pipe { pub prog: usize, pub pipe: RenderPipeline }

const G_SIZE: u64 = 1024; // Globals, rounded up to the alignment every backend accepts
const D_SIZE: u64 = 256;
const G_SLOTS: u64 = 24;
const D_SLOTS: u64 = 128; // the most squares of trees there are

pub struct Gpu {
    pub device: Device, pub queue: Queue, progs: Vec<Prog>,
    samplers: [Sampler; 5], ubuf: Buffer, pub islands: Buffer, pub ugroup: BindGroup, staged: Vec<u8>, gn: u64, dn: u64,
    mip2: ShaderModule, mip3: ShaderModule,
}

/// What a pipeline does beyond drawing a full-screen pass.
#[derive(Default)]
pub struct Opt { pub blend: Option<BlendState>, pub depth: Option<DepthStencilState>, pub per_instance: bool, pub strip: bool }

impl Gpu {
    pub fn new(device: Device, queue: Queue) -> Self {
        let samplers = [Wrap::Tile, Wrap::TileMips, Wrap::TileNear, Wrap::Clamp, Wrap::ClampNear].map(|w| {
            let a = if matches!(w, Wrap::Clamp | Wrap::ClampNear) { AddressMode::ClampToEdge } else { AddressMode::Repeat };
            let f = if matches!(w, Wrap::TileNear | Wrap::ClampNear) { FilterMode::Nearest } else { FilterMode::Linear };
            device.create_sampler(&SamplerDescriptor {
                address_mode_u: a, address_mode_v: a, address_mode_w: a, mag_filter: f, min_filter: f,
                mipmap_filter: if w == Wrap::TileMips { MipmapFilterMode::Linear } else { MipmapFilterMode::Nearest }, ..Default::default()
            })
        });
        let block = |binding, dynamic| BindGroupLayoutEntry {
            binding, visibility: ShaderStages::VERTEX_FRAGMENT, count: None,
            ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: dynamic, min_binding_size: None },
        };
        let ulayout = device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("uniforms"), entries: &[block(0, true), block(1, true), block(2, false)] });
        let buf = |label, size| device.create_buffer(&BufferDescriptor { label: Some(label), size, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let ubuf = buf("uniforms", G_SIZE * G_SLOTS + D_SIZE * D_SLOTS);
        let islands = buf("islands", size_of::<Islands>() as u64);
        let part = |b, offset, size: usize| BindingResource::Buffer(BufferBinding { buffer: b, offset, size: BufferSize::new(size as u64) });
        let ugroup = device.create_bind_group(&BindGroupDescriptor { label: Some("uniforms"), layout: &ulayout, entries: &[
            BindGroupEntry { binding: 0, resource: part(&ubuf, 0, size_of::<Globals>()) },
            BindGroupEntry { binding: 1, resource: part(&ubuf, G_SIZE * G_SLOTS, size_of::<PerDraw>()) },
            BindGroupEntry { binding: 2, resource: part(&islands, 0, size_of::<Islands>()) } ] });
        let progs = PROGRAMS.iter().map(|p| {
            let entries: Vec<_> = p.tex.iter().flat_map(|&(slot, stages)| {
                let vis = [ShaderStages::NONE, ShaderStages::VERTEX, ShaderStages::FRAGMENT, ShaderStages::VERTEX_FRAGMENT][stages as usize];
                [BindGroupLayoutEntry { binding: slot as u32 * 2, visibility: vis, count: None, ty: BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: if slot == t3 { TextureViewDimension::D3 } else { TextureViewDimension::D2 }, multisampled: false } },
                 BindGroupLayoutEntry { binding: slot as u32 * 2 + 1, visibility: vis, count: None, ty: BindingType::Sampler(SamplerBindingType::Filtering) }]
            }).collect();
            let group = (!entries.is_empty()).then(|| device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(p.name), entries: &entries }));
            let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor { label: Some(p.name), bind_group_layouts: &[Some(&ulayout), group.as_ref()][..1 + group.is_some() as usize], immediate_size: 0 });
            Prog { group, layout }
        }).collect();
        let vs = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4. - 1., 0., 1.); }\n";
        let own = |label: &str, body: &str| device.create_shader_module(ShaderModuleDescriptor { label: Some(label), source: ShaderSource::Wgsl(format!("{vs}{body}").into()) });
        let mip2 = own("mips", "@group(0) @binding(0) var t: texture_2d<f32>;
@fragment fn fs(@builtin(position) q: vec4f) -> @location(0) vec4f { let p = vec2i(q.xy) * 2;
  return (textureLoad(t, p, 0) + textureLoad(t, p + vec2i(1, 0), 0) + textureLoad(t, p + vec2i(0, 1), 0) + textureLoad(t, p + vec2i(1, 1), 0)) * .25; }");
        let mip3 = own("mips 3D", "@group(0) @binding(0) var t: texture_3d<f32>; @group(0) @binding(1) var<uniform> z: vec4u;
@fragment fn fs(@builtin(position) q: vec4f) -> @location(0) vec4f { let p = vec3i(vec2i(q.xy) * 2, i32(z.x) * 2); var s = vec4f(0.);
  for (var i = 0; i < 8; i++) { s += textureLoad(t, p + vec3i(i & 1, (i >> 1u) & 1, i >> 2u), 0); } return s * .125; }");
        Gpu { progs, samplers, ubuf, islands, ugroup, staged: vec![0; (G_SIZE * G_SLOTS + D_SIZE * D_SLOTS) as usize], gn: 0, dn: 0, mip2, mip3, device, queue }
    }

    pub fn tex(&self, w: u32, h: u32, d: u32, format: TextureFormat, wrap: Wrap) -> Tex {
        let mips = wrap == Wrap::TileMips;
        let tex = self.device.create_texture(&TextureDescriptor {
            label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: d }, mip_level_count: if mips { w.ilog2() + 1 } else { 1 }, sample_count: 1,
            dimension: if d > 1 { TextureDimension::D3 } else { TextureDimension::D2 }, format, view_formats: &[], texture_binding_view_dimension: None,
            usage: if format == DS { TextureUsages::RENDER_ATTACHMENT } else if format == TextureFormat::R8Unorm { TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST }
                else { TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::COPY_DST },
        });
        Tex { view: tex.create_view(&Default::default()), tex, samp: self.samplers[wrap as usize].clone() }
    }
    pub fn level(&self, t: &Tex, mip: u32) -> TextureView {
        t.tex.create_view(&TextureViewDescriptor { base_mip_level: mip, mip_level_count: Some(1), ..Default::default() })
    }

    pub fn pipe(&self, name: &str, targets: &[TextureFormat], o: Opt) -> Pipe {
        let prog = PROGRAMS.iter().position(|p| p.name == name).expect(name);
        let p = &PROGRAMS[prog];
        // Safety: these are our own shaders. Their loops all end and their array indices stay in range, so the translator's guards are not needed,
        // except that lights just outside the view look up a pixel beside the picture.
        let checks = ShaderRuntimeChecks { bounds_checks: name == "light", ..ShaderRuntimeChecks::unchecked() };
        // what `resolve` writes may only go beyond white if there is room for it
        let bright = name == "resolve" && targets[2] == TextureFormat::Rgba16Float;
        let module = |src: std::borrow::Cow<'static, str>| unsafe { self.device.create_shader_module_trusted(ShaderModuleDescriptor { label: Some(name), source: ShaderSource::Wgsl(src) }, checks) };
        let attr = [VertexAttribute { format: VertexFormat::Float32x4, offset: 0, shader_location: 0 }];
        let buffers = [Some(VertexBufferLayout { array_stride: 16, step_mode: VertexStepMode::Instance, attributes: &attr })];
        let targets: Vec<_> = targets.iter().map(|&format| Some(ColorTargetState { format, blend: o.blend, write_mask: ColorWrites::ALL })).collect();
        let pipe = self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(name), layout: Some(&self.progs[prog].layout), vertex: VertexState { module: &module(p.vs.into()), entry_point: Some("main"), compilation_options: Default::default(), buffers: if o.per_instance { &buffers } else { &[] } },
            fragment: Some(FragmentState { module: &module(if bright { brighter(p.fs).into() } else { p.fs.into() }), entry_point: Some("main"), compilation_options: Default::default(), targets: &targets }),
            primitive: PrimitiveState { topology: if o.strip { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList }, ..Default::default() }, depth_stencil: o.depth, multisample: Default::default(), multiview_mask: None, cache: None,
        });
        Pipe { prog, pipe }
    }

    /// Binds the textures a program reads.
    pub fn group(&self, p: &Pipe, slots: &Slots) -> Option<BindGroup> {
        let layout = self.progs[p.prog].group.as_ref()?;
        let entries: Vec<_> = PROGRAMS[p.prog].tex.iter().flat_map(|&(slot, _)| {
            let t = slots[slot].as_ref().unwrap_or_else(|| panic!("{}: texture slot {slot} is empty", PROGRAMS[p.prog].name));
            [BindGroupEntry { binding: slot as u32 * 2, resource: BindingResource::TextureView(&t.view) }, BindGroupEntry { binding: slot as u32 * 2 + 1, resource: BindingResource::Sampler(&t.samp) }]
        }).collect();
        Some(self.device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries }))
    }

    // Uniforms are gathered on the CPU and sent once, just before the frame is submitted.
    pub fn globals(&mut self, g: &Globals) -> u32 {
        let at = self.gn * G_SIZE; assert!(self.gn < G_SLOTS); self.gn += 1;
        self.staged[at as usize..][..size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(g)); at as u32
    }
    pub fn per_draw(&mut self, d: &PerDraw) -> u32 {
        let at = self.dn * D_SIZE; assert!(self.dn < D_SLOTS); self.dn += 1;
        self.staged[(G_SIZE * G_SLOTS + at) as usize..][..size_of::<PerDraw>()].copy_from_slice(bytemuck::bytes_of(d)); at as u32
    }
    pub fn submit(&mut self, e: CommandEncoder) {
        let d0 = G_SIZE * G_SLOTS;
        if self.gn > 0 { self.queue.write_buffer(&self.ubuf, 0, &self.staged[..(self.gn * G_SIZE) as usize]); }
        if self.dn > 0 { self.queue.write_buffer(&self.ubuf, d0, &self.staged[d0 as usize..(d0 + self.dn * D_SIZE) as usize]); }
        self.queue.submit([e.finish()]); self.gn = 0; self.dn = 0;
    }

    /// Starts a pass. `clear` false keeps what is there.
    pub fn pass<'a>(&self, e: &'a mut CommandEncoder, views: &[&TextureView], clear: bool, slice: Option<u32>, depth: Option<(&TextureView, bool)>) -> RenderPass<'a> {
        let load = if clear { LoadOp::Clear(Color::TRANSPARENT) } else { LoadOp::Load };
        let at: Vec<_> = views.iter().map(|&view| Some(RenderPassColorAttachment { view, depth_slice: slice, resolve_target: None, ops: Operations { load, store: StoreOp::Store } })).collect();
        e.begin_render_pass(&RenderPassDescriptor {
            label: None, color_attachments: &at, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
            depth_stencil_attachment: depth.map(|(view, clear)| RenderPassDepthStencilAttachment { view,
                depth_ops: Some(Operations { load: if clear { LoadOp::Clear(1.0) } else { LoadOp::Load }, store: if clear { StoreOp::Store } else { StoreOp::Discard } }),
                stencil_ops: Some(Operations { load: LoadOp::Clear(0), store: if clear { StoreOp::Store } else { StoreOp::Discard } }) }),
        })
    }
    pub fn encoder(&self) -> CommandEncoder { self.device.create_command_encoder(&Default::default()) }
    pub fn bind(&self, r: &mut RenderPass, p: &Pipe, g: u32, d: u32, group: &Option<BindGroup>) {
        r.set_pipeline(&p.pipe); r.set_bind_group(0, &self.ugroup, &[g, d]); if let Some(b) = group { r.set_bind_group(1, b, &[]); }
    }
    /// One full-screen draw.
    pub fn full(&mut self, e: &mut CommandEncoder, p: &Pipe, views: &[&TextureView], g: &Globals, slots: &Slots) {
        let (at, b) = (self.globals(g), self.group(p, slots));
        let mut r = self.pass(e, views, true, None, None);
        self.bind(&mut r, p, at, 0, &b); r.draw(0..3, 0..1);
    }

    /// Fills in the smaller copies of a texture.
    pub fn mips(&self, t: &Tex) {
        #[cfg(feature = "webgl")]
        if self.driver_mips(t) { return; }
        let (d3, f) = (t.tex.dimension() == TextureDimension::D3, t.tex.format());
        let m = if d3 { &self.mip3 } else { &self.mip2 };
        let pipe = self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("mips"), layout: None, vertex: VertexState { module: m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(FragmentState { module: m, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(f.into())] }),
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None,
        });
        for l in 1..t.tex.mip_level_count() {
            let (from, to) = (self.level(t, l - 1), self.level(t, l));
            for z in 0..if d3 { t.tex.depth_or_array_layers() >> l } else { 1 } {
                let zb = self.device.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::UNIFORM, mapped_at_creation: true });
                zb.slice(..).get_mapped_range_mut().unwrap().copy_from_slice(bytemuck::bytes_of(&[z, 0, 0, 0])); zb.unmap();
                let entries = [BindGroupEntry { binding: 0, resource: BindingResource::TextureView(&from) }, BindGroupEntry { binding: 1, resource: zb.as_entire_binding() }];
                let b = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &entries[..1 + d3 as usize] });
                let mut e = self.encoder();
                { let mut r = self.pass(&mut e, &[&to], true, d3.then_some(z), None); r.set_pipeline(&pipe); r.set_bind_group(0, &b, &[]); r.draw(0..3, 0..1); }
                self.queue.submit([e.finish()]);
            }
        }
    }

    /// On WebGL the driver fills them in. Drawing them one from the other, as the other backends do, leaves them empty on Adreno phones.
    #[cfg(feature = "webgl")]
    fn driver_mips(&self, t: &Tex) -> bool {
        use glow::HasContext;
        use hal::{api::Gles, gles::TextureInner};
        if unsafe { self.device.as_hal::<Gles>() }.is_none() { return false; }
        // wgpu blanks whatever it has not seen written, so have it do that first
        let mut e = self.encoder();
        for l in 1..t.tex.mip_level_count() {
            let to = self.level(t, l);
            if t.tex.dimension() == TextureDimension::D3 { for z in 0..t.tex.depth_or_array_layers() >> l { self.pass(&mut e, &[&to], true, Some(z), None); } } else { self.pass(&mut e, &[&to], true, None, None); }
        }
        self.queue.submit([e.finish()]);
        // Safety: the texture is alive, and wgpu binds textures afresh for every pass.
        unsafe {
            let (device, tex) = (self.device.as_hal::<Gles>().unwrap(), t.tex.as_hal::<Gles>().unwrap());
            let TextureInner::Texture { raw, target } = tex.inner else { return false };
            let gl = device.context().lock();
            gl.bind_texture(target, Some(raw));
            gl.tex_parameter_i32(target, glow::TEXTURE_BASE_LEVEL, 0);
            gl.tex_parameter_i32(target, glow::TEXTURE_MAX_LEVEL, t.tex.mip_level_count() as i32 - 1);
            gl.generate_mipmap(target);
            gl.bind_texture(target, None);
        }
        true
    }

    /// Reads a four-byte-per-pixel texture back.
    pub async fn read(&self, t: &Texture) -> Vec<u8> {
        let (w, h) = (t.width(), t.height());
        let row = (w * 4).next_multiple_of(256);
        let buf = self.device.create_buffer(&BufferDescriptor { label: Some("read"), size: (row * h) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.encoder();
        e.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &buf, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        self.queue.submit([e.finish()]);
        let done = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
        let d = done.clone();
        buf.slice(..).map_async(MapMode::Read, move |r| d.store(if r.is_ok() { 1 } else { 2 }, std::sync::atomic::Ordering::SeqCst));
        while done.load(std::sync::atomic::Ordering::SeqCst) == 0 { self.wait().await; }
        let all = buf.slice(..).get_mapped_range().expect("reading back");
        all.chunks(row as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect()
    }
    /// Lets the GPU get on with it: blocks natively, yields to the browser on the web.
    pub async fn wait(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.device.poll(PollType::Wait { submission_index: None, timeout: None }).unwrap();
        #[cfg(target_arch = "wasm32")]
        {
            let _ = self.device.poll(PollType::Poll);
            let p = js_sys::Promise::new(&mut |ok, _| { web_sys::window().unwrap().set_timeout_with_callback(&ok).unwrap(); });
            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
        }
    }
}

/// `resolve` for a screen that can be brighter than a white page, see `metalfx::brighter`. Its shader is made from GLSL, so this is put in afterwards: round its curve for bright light.
fn brighter(resolve: &str) -> String {
    let mut text = resolve.to_string();
    for (at, with) in [("* 1.06f);\n", "* 1.06f);\n    let by = above(x_4);\n    x_4 = (x_4 / by);\n"), ("clamp(_e141, vec3(0f), vec3(1f))", "brighter(clamp(_e141, vec3(0f), vec3(1f)), by)")] {
        assert_eq!(text.matches(at).count(), 1, "resolve.frag.wgsl has changed: look here again");
        text = text.replace(at, with);
    }
    metalfx::brighter(TextureFormat::Rgba16Float) + &text
}
