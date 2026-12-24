//! Tileable surface detail for sand, rock, bark and cloth, painted on the GPU at start-up.

use crate::gfx::*;
use crate::wgsl::wgsl;
use wgpu::*;

/// One for each name in `detail.wgsl`.
const LAYERS: u32 = 9;

pub fn build(g: &Gfx, mips: &MipGen, n: u32) -> Tex {
    let f8 = TextureFormat::Rgba8Unorm;
    let rg32 = TextureFormat::Rg32Float;
    let size = Extent3d { width: n, height: n, depth_or_array_layers: LAYERS };
    let height = g.tex_full("surface height", size, 1, rg32, STORE, TextureDimension::D2);
    let out = g.tex_full("surface detail", size, n.ilog2() + 1, f8, STORE, TextureDimension::D2);
    let m = g.shader("materials", &[wgsl!("detail"), wgsl!("materials")]);
    let lh = g.layout(CS, &[B::OutArr(rg32)]);
    let lp = g.layout(CS, &[B::TexNfArr, B::OutArr(f8)]);
    let ph = g.compute("surface height", &[&lh], &m, "cs_height");
    let pp = g.compute("surface pack", &[&lp], &m, "cs_pack");
    let bh = g.bind("surface height", &lh, &[R::V(&height.array())]);
    let bp = g.bind("surface pack", &lp, &[R::V(&height.array()), R::V(&out.mip_arr(0))]);
    let steps = mips.prepare(g, &out);
    g.once(|enc| {
        let mut pass = compute_pass(enc, "surface detail");
        pass.set_pipeline(&ph);
        pass.set_bind_group(0, &bh, &[]);
        pass.dispatch_workgroups(n / 8, n / 8, LAYERS);
        pass.set_pipeline(&pp);
        pass.set_bind_group(0, &bp, &[]);
        pass.dispatch_workgroups(n / 8, n / 8, LAYERS);
        mips.run(&mut pass, f8, &steps);
    });
    height.t.destroy();
    out
}
