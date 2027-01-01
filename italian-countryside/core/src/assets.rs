//! The scanned pictures: which a shell has to load, and how they become texture arrays.

use crate::gfx::*;
use crate::wgsl::wgsl;
use wgpu::*;

/// Surfaces in the order of their layers; the shaders have the same numbers.
pub const GROUND: [&str; 16] = [
    "gravel", "stones", "moss", "soil", "thatch", "schist", "lichen", "bark", "wood", "wall", "tiles", "clods", "face", "crag", "boulder",
    "sward",
];
/// Sheets of plants.
pub const PLANTS: usize = 2;

/// Texels along each side of the pictures of surfaces and of plants.
const GROUND_SIZE: u32 = 1024;
const PLANTS_SIZE: u32 = 2048;

/// The files that make up all pictures, as they are called in `assets/`. The order does not matter.
pub fn files() -> Vec<String> {
    let ground = GROUND.iter().map(|n| format!("ground/{n}"));
    let plants = (0..PLANTS).map(|k| format!("plants{k}"));
    ground.chain(plants).flat_map(|n| ["c", "n", "m"].map(|k| format!("{n}_{k}.jpg"))).collect()
}

/// Where the pictures come from.
#[allow(async_fn_in_trait)] // nobody needs it on another thread
pub trait Pictures {
    /// Draws one of [`files`] onto a texture of its size.
    async fn put(&self, file: &str, queue: &Queue, to: &Texture);

    /// Whether they are half as large as those in `assets/`, along each side.
    fn halved(&self) -> bool {
        false
    }
}

/// Colours and normals of a set of pictures.
pub struct Set {
    pub c: Tex,
    pub n: Tex,
}

pub struct Loader {
    layout: BindGroupLayout,
    join: ComputePipeline,
}

impl Loader {
    pub fn new(g: &Gfx) -> Self {
        let f = TextureFormat::Rgba8Unorm;
        let layout = g.layout(CS, &[B::Tex, B::Tex, B::Tex, B::OutArr(f), B::OutArr(f), B::Uni]);
        let m = g.shader("join", &[wgsl!("join")]);
        let join = g.compute("join pictures", &[&layout], &m, "main");
        Self { layout, join }
    }

    /// Makes an array of the pictures `names`, `size` texels wide, a layer after each `tick`.
    async fn set(
        &self,
        g: &Gfx,
        mips: &MipGen,
        from: &impl Pictures,
        names: &[String],
        full: u32,
        size: u32,
        mut tick: impl AsyncFnMut(f32),
    ) -> Set {
        let f = TextureFormat::Rgba8Unorm;
        let all = Extent3d { width: size, height: size, depth_or_array_layers: names.len() as u32 };
        let arr = |label| g.tex_full(label, all, size.ilog2() + 1, f, STORE, TextureDimension::D2);
        let set = Set { c: arr("colours"), n: arr("normals") };
        // browsers draw pictures onto textures that can be rendered to
        let stage = [0, 1, 2].map(|_| g.tex("picture", full, full, f, RT | TextureUsages::COPY_DST));
        let layer = g.buffer("layer", 16, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let bind = g.bind(
            "join",
            &self.layout,
            &[R::V(&stage[0].v), R::V(&stage[1].v), R::V(&stage[2].v), R::V(&set.c.mip_arr(0)), R::V(&set.n.mip_arr(0)), R::B(&layer)],
        );
        for (i, name) in names.iter().enumerate() {
            for (k, t) in ["c", "n", "m"].iter().zip(&stage) {
                from.put(&format!("{name}_{k}.jpg"), &g.queue, &t.t).await;
            }
            g.queue.write_buffer(&layer, 0, bytemuck::bytes_of(&[i as u32, 0, 0, 0]));
            g.once(|enc| {
                let mut pass = g.compute_pass(enc, "join pictures");
                pass.set_pipeline(&self.join);
                pass.set_bind_group(0, &bind, &[]);
                pass.dispatch_workgroups(size / 8, size / 8, 1);
            });
            tick((i + 1) as f32 / names.len() as f32).await;
        }
        for (t, root) in [(&set.c, true), (&set.n, false)] {
            let steps = mips.prepare(g, t);
            g.once(|enc| mips.run_as(&mut g.compute_pass(enc, "mips"), f, root, &steps));
        }
        stage.iter().for_each(|t| t.t.destroy());
        set
    }

    /// `less`: how often to halve the pictures.
    pub async fn ground(&self, g: &Gfx, mips: &MipGen, from: &impl Pictures, less: u32, tick: impl AsyncFnMut(f32)) -> Set {
        let names: Vec<_> = GROUND.iter().map(|n| format!("ground/{n}")).collect();
        let full = GROUND_SIZE >> u32::from(from.halved());
        self.set(g, mips, from, &names, full, full.min(GROUND_SIZE >> less), tick).await
    }

    pub async fn plants(&self, g: &Gfx, mips: &MipGen, from: &impl Pictures, less: u32, tick: impl AsyncFnMut(f32)) -> Set {
        let names: Vec<_> = (0..PLANTS).map(|k| format!("plants{k}")).collect();
        let full = PLANTS_SIZE >> u32::from(from.halved());
        self.set(g, mips, from, &names, full, full.min(PLANTS_SIZE >> less), tick).await
    }
}
