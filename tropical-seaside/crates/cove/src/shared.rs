//! Group 0: what every pipeline sees.

use crate::frame::Frame;
use crate::gfx::*;
use wgpu::*;
use crate::wgsl::wgsl;

pub struct Shared {
    pub layout: BindGroupLayout,
    pub bind: BindGroup,
    pub frame: Buffer,
    pub noise: Tex,
    pub white: Tex,
}

impl Shared {
    pub fn new(g: &Gfx, mips: &MipGen) -> Self {
        let layout = g.layout(
            ShaderStages::VERTEX_FRAGMENT | ShaderStages::COMPUTE,
            &[B::Uni, B::Samp, B::Samp, B::Samp, B::SampCmp, B::Tex],
        );
        let frame = g.buffer(
            "frame",
            std::mem::size_of::<Frame>() as u64,
            BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        );
        let samp = |mode, aniso| {
            g.device.create_sampler(&SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                address_mode_w: mode,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: MipmapFilterMode::Linear,
                anisotropy_clamp: aniso,
                ..Default::default()
            })
        };
        let rep = samp(AddressMode::Repeat, 1);
        let clamp = samp(AddressMode::ClampToEdge, 1);
        let aniso = samp(AddressMode::Repeat, 4);
        let cmp = g.device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            compare: Some(CompareFunction::GreaterEqual),
            ..Default::default()
        });
        let f8 = TextureFormat::Rgba8Unorm;
        let noise = g.tex_full(
            "noise",
            Extent3d { width: 512, height: 512, depth_or_array_layers: 1 },
            10,
            f8,
            STORE,
            TextureDimension::D2,
        );
        let white = g.tex("white", 1, 1, f8, TEX | TextureUsages::COPY_DST);
        g.upload(&white.t, &[255u8; 4], 4);

        let l = g.layout(CS, &[B::OutArr(f8)]);
        let m = g.shader("noise", &[wgsl!("noise_gen")]);
        let p = g.compute("noise", &[&l], &m, "cs_2d");
        let b = g.bind("noise", &l, &[R::V(&noise.mip_arr(0))]);
        let steps = mips.prepare(g, &noise);
        g.once(|enc| {
            let mut pass = compute_pass(enc, "noise");
            pass.set_pipeline(&p);
            pass.set_bind_group(0, &b, &[]);
            pass.dispatch_workgroups(64, 64, 1);
            mips.run(&mut pass, f8, &steps);
        });

        let bind = g.bind(
            "shared",
            &layout,
            &[R::B(&frame), R::S(&rep), R::S(&clamp), R::S(&aniso), R::S(&cmp), R::V(&noise.v)],
        );
        Self { layout, bind, frame, noise, white }
    }
}
