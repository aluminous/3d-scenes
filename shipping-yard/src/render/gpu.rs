//! Thin helpers over wgpu: shader assembly, bind layouts, pipelines, targets.
use std::borrow::Cow;
use wgpu::*;

macro_rules! shaders {
    ($($n:literal),*) => { &[$(($n, include_str!(concat!("../../shaders/", $n, ".wgsl")))),*] };
}
static SRC: &[(&str, &str)] = shaders![
    "common",
    "geom",
    "foliage",
    "hard",
    "ground",
    "shadow_lib",
    "gi_lib",
    "light",
    "ao",
    "sky",
    "gi",
    "gi_copy",
    "fog",
    "taa",
    "post",
    "fx"
];

/// Native builds read shaders from disk so they can be edited without a rebuild.
fn source(name: &str) -> Cow<'static, str> {
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    if let Ok(s) = std::fs::read_to_string(format!("{}/shaders/{name}.wgsl", env!("CARGO_MANIFEST_DIR"))) {
        return s.into();
    }
    SRC.iter().find(|s| s.0 == name).map(|s| s.1).unwrap_or_else(|| panic!("no shader {name}")).into()
}

fn expand(src: &str, flags: &[&str], out: &mut String) {
    let mut skip = false;
    for line in src.lines() {
        let t = line.trim();
        if let Some(f) = t.strip_prefix("#if ") {
            skip = !flags.contains(&f.trim());
        } else if t == "#endif" {
            skip = false;
        } else if skip {
        } else if let Some(f) = t.strip_prefix("//#include ") {
            expand(&source(f.trim()), flags, out);
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
}

/// Join shader parts behind a block of constants, resolving includes and flags.
pub fn assemble(parts: &[&str], consts: &str, flags: &[&str]) -> String {
    let mut out = format!("{consts}\n");
    for p in parts {
        expand(&source(p), flags, &mut out);
    }
    out
}

/// Binding kinds used by the passes.
#[derive(Clone, Copy)]
pub enum K {
    Uni,
    UniDyn,
    Tex2,
    TexArr,
    Tex3,
    Depth,
    DepthArr,
    Read,
    Write,
    Store3,
    Samp,
    Cmp,
}

pub struct Gpu {
    pub dev: Device,
    pub q: Queue,
}

pub struct Tex {
    pub t: Texture,
    pub v: TextureView,
}

impl Gpu {
    pub fn layout(&self, label: &str, vis: ShaderStages, ks: &[(u32, K)]) -> BindGroupLayout {
        let tex = |filterable: bool, view_dimension| BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable },
            view_dimension,
            multisampled: false,
        };
        let depth = |view_dimension| BindingType::Texture {
            sample_type: TextureSampleType::Depth,
            view_dimension,
            multisampled: false,
        };
        let buf = |ty, has_dynamic_offset| BindingType::Buffer { ty, has_dynamic_offset, min_binding_size: None };
        let entries: Vec<_> = ks
            .iter()
            .map(|&(binding, k)| BindGroupLayoutEntry {
                binding,
                visibility: vis,
                count: None,
                ty: match k {
                    K::Uni => buf(BufferBindingType::Uniform, false),
                    K::UniDyn => buf(BufferBindingType::Uniform, true),
                    K::Tex2 => tex(true, TextureViewDimension::D2),
                    K::TexArr => tex(true, TextureViewDimension::D2Array),
                    K::Tex3 => tex(true, TextureViewDimension::D3),
                    K::Depth => depth(TextureViewDimension::D2),
                    K::DepthArr => depth(TextureViewDimension::D2Array),
                    K::Read => buf(BufferBindingType::Storage { read_only: true }, false),
                    K::Write => buf(BufferBindingType::Storage { read_only: false }, false),
                    K::Store3 => BindingType::StorageTexture {
                        access: StorageTextureAccess::WriteOnly,
                        format: TextureFormat::Rgba16Float,
                        view_dimension: TextureViewDimension::D3,
                    },
                    K::Samp => BindingType::Sampler(SamplerBindingType::Filtering),
                    K::Cmp => BindingType::Sampler(SamplerBindingType::Comparison),
                },
            })
            .collect();
        self.dev.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
    }

    pub fn group(&self, label: &str, layout: &BindGroupLayout, es: &[(u32, BindingResource)]) -> BindGroup {
        let entries: Vec<_> =
            es.iter().map(|(binding, r)| BindGroupEntry { binding: *binding, resource: r.clone() }).collect();
        self.dev.create_bind_group(&BindGroupDescriptor { label: Some(label), layout, entries: &entries })
    }

    pub fn shader(&self, label: &str, src: String) -> ShaderModule {
        #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
        if let Ok(d) = std::env::var("DUMP_WGSL") {
            std::fs::write(format!("{d}/{}.wgsl", label.replace(' ', "_")), &src).unwrap();
        }
        #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
        let lines: Vec<String> = src.lines().map(String::from).collect();
        let m = self.dev.create_shader_module(ShaderModuleDescriptor {
            label: Some(label),
            source: ShaderSource::Wgsl(src.into()),
        });
        #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
        for e in pollster::block_on(m.get_compilation_info()).messages {
            let n = e.location.map_or(0, |l| l.line_number as usize);
            eprintln!("[{label}] {}", e.message);
            for (k, line) in lines.iter().enumerate().take(n + 1).skip(n.saturating_sub(2)) {
                eprintln!("  {:>4} {line}", k + 1);
            }
        }
        m
    }

    pub fn pipe_layout(&self, ls: &[&BindGroupLayout]) -> PipelineLayout {
        let l: Vec<_> = ls.iter().map(|l| Some(*l)).collect();
        self.dev.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &l,
            immediate_size: 0,
        })
    }

    /// Full-screen triangle pass.
    pub fn full(
        &self,
        label: &str,
        m: &ShaderModule,
        entry: &str,
        ls: &[&BindGroupLayout],
        format: TextureFormat,
        blend: Option<BlendState>,
    ) -> RenderPipeline {
        self.dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&self.pipe_layout(ls)),
            vertex: VertexState {
                module: m,
                entry_point: Some("vs_full"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: m,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format, blend, write_mask: ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    pub fn compute(&self, label: &str, m: &ShaderModule, entry: &str, ls: &[&BindGroupLayout]) -> ComputePipeline {
        self.dev.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&self.pipe_layout(ls)),
            module: m,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    }

    pub fn buffer(&self, label: &str, size: u64, usage: BufferUsages) -> Buffer {
        self.dev.create_buffer(&BufferDescriptor {
            label: Some(label),
            size: size.max(16).next_multiple_of(4),
            usage: usage | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn upload<T: bytemuck::Pod>(&self, label: &str, data: &[T], usage: BufferUsages) -> Buffer {
        let bytes: &[u8] = bytemuck::cast_slice(data);
        // a shader's list holds one item at least
        let b = self.buffer(label, bytes.len().max(size_of::<T>()) as u64, usage);
        if !bytes.is_empty() {
            self.q.write_buffer(&b, 0, bytes);
        }
        b
    }

    pub fn tex(
        &self,
        label: &str,
        size: [u32; 3],
        mips: u32,
        dim: TextureDimension,
        format: TextureFormat,
        usage: TextureUsages,
    ) -> Texture {
        self.dev.create_texture(&TextureDescriptor {
            label: Some(label),
            size: Extent3d { width: size[0].max(1), height: size[1].max(1), depth_or_array_layers: size[2].max(1) },
            mip_level_count: mips,
            sample_count: 1,
            dimension: dim,
            format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    /// Screen-sized render target that later passes can sample.
    pub fn target(&self, label: &str, w: u32, h: u32, format: TextureFormat) -> Tex {
        let t = self.tex(
            label,
            [w, h, 1],
            1,
            TextureDimension::D2,
            format,
            TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC,
        );
        let v = t.create_view(&Default::default());
        Tex { t, v }
    }

    pub fn volume(&self, label: &str, size: [u32; 3]) -> Tex {
        let t = self.tex(
            label,
            size,
            1,
            TextureDimension::D3,
            TextureFormat::Rgba16Float,
            TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING,
        );
        let v = t.create_view(&Default::default());
        Tex { t, v }
    }

    /// Upload 8-bit image data (optionally layered) with a box-filtered mip chain.
    pub fn image(&self, label: &str, w: u32, h: u32, layers: &[&[u8]], format: TextureFormat, mips: bool) -> Texture {
        let ch = (layers[0].len() as u32 / (w * h)).max(1);
        let signed = format == TextureFormat::Rgba8Snorm;
        let levels = if mips { 32 - w.min(h).leading_zeros() } else { 1 };
        let t = self.tex(
            label,
            [w, h, layers.len() as u32],
            levels,
            TextureDimension::D2,
            format,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        );
        for (z, src) in layers.iter().enumerate() {
            let (mut cw, mut chh) = (w, h);
            let mut cur = src.to_vec();
            for level in 0..levels {
                self.q.write_texture(
                    TexelCopyTextureInfo {
                        texture: &t,
                        mip_level: level,
                        origin: Origin3d { x: 0, y: 0, z: z as u32 },
                        aspect: TextureAspect::All,
                    },
                    &cur,
                    TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(cw * ch), rows_per_image: Some(chh) },
                    Extent3d { width: cw, height: chh, depth_or_array_layers: 1 },
                );
                if level + 1 == levels {
                    break;
                }
                let (nw, nh) = ((cw / 2).max(1), (chh / 2).max(1));
                let mut next = vec![0u8; (nw * nh * ch) as usize];
                for y in 0..nh {
                    for x in 0..nw {
                        for c in 0..ch {
                            let at = |xx: u32, yy: u32| {
                                let v = cur[((yy.min(chh - 1) * cw + xx.min(cw - 1)) * ch + c) as usize];
                                if signed { v as i8 as i32 } else { v as i32 }
                            };
                            let s = at(x * 2, y * 2)
                                + at(x * 2 + 1, y * 2)
                                + at(x * 2, y * 2 + 1)
                                + at(x * 2 + 1, y * 2 + 1);
                            let r =
                                if signed { (s as f32 / 4.0).round() as i32 as i8 as u8 } else { ((s + 2) / 4) as u8 };
                            next[((y * nw + x) * ch + c) as usize] = r;
                        }
                    }
                }
                cur = next;
                (cw, chh) = (nw, nh);
            }
        }
        t
    }
}
