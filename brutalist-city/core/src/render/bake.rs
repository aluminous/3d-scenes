//! Textures that are made once, when the scene starts, and the bindings through which the shaders read them.

use super::gpu::{BYTES, Gpu, Holds, LIGHT, Look, all_mips, paint, part, target, wgsl};
use crate::gait::Poses;
use wgpu::*;

/// Sizes of the sheets of foliage and planks, see shaders/bake_leaves.wgsl and shaders/bake.wgsl.
const LEAVES: u32 = 9;
const PLANKS: u32 = 16;

/// Noise that all shaders can read.
pub struct Noise {
    pub white: TextureView,
    pub blue: TextureView,
    pub clouds: TextureView,
}

/// What the surfaces of the city are painted with.
pub struct Surfaces {
    pub layout: BindGroupLayout,
    pub group: BindGroup,
    /// Two of them that others need, too: foliage, and every bone in every part of every movement.
    pub leaves: TextureView,
    pub poses: TextureView,
}

/// `fallen`: the map of what lies below the trees, which the ground needs too. `baked`: the light of baked.rs, if there is any.
pub fn bake(gpu: &Gpu, poses: &Poses, fallen: &TextureView, baked: Option<&TextureView>) -> (Noise, Surfaces) {
    let mut baker = Baker::new(gpu);
    let cast_face = baker.relief("cast_concrete", 3., 0.55);
    let grunge = baker.flat("dirt", 1024);
    let stone = baker.relief("stones", 1.5, 1.4);
    let turf = baker.relief("grass", 1.5, 1.4);
    let tar = baker.relief("road", 1.2, 1.1);
    let clouds = baker.flat("billows", 512);
    let planks = baker.planks();
    let leaves = baker.leaves();
    let [digits, words, glyphs] = lettering().map(|p| baker.picture(&p));
    gpu.submit(baker.encoder);

    let all = |t: &Texture| t.create_view(&Default::default());
    let texels: Vec<[u16; 4]> = poses.texels.iter().map(|t| t.map(half)).collect();
    let size = [poses.width, poses.height];
    let poses = all(&gpu.image("poses", size, LIGHT, 1, bytemuck::cast_slice(&texels)));
    let noise = Noise {
        white: all(&gpu.image("white noise", [512, 512], BYTES, 1, &white_noise(512))),
        blue: all(&gpu.image("blue noise", [64, 64], TextureFormat::R8Unorm, 1, &blue_noise(64, 7))),
        clouds,
    };

    let (repeat, stop) = (AddressMode::Repeat, AddressMode::ClampToEdge);
    let slanted = |label, u, v, anisotropy_clamp| {
        gpu.device.create_sampler(&SamplerDescriptor {
            label: Some(label),
            address_mode_u: u,
            address_mode_v: v,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Linear,
            anisotropy_clamp,
            ..Default::default()
        })
    };
    let samplers = [
        slanted("grain", repeat, repeat, 12),
        slanted("along plank", stop, repeat, 12),
        slanted("cut out", stop, stop, 4),
    ];
    let textures =
        [&cast_face, &grunge, &stone, &turf, &tar, &digits, &words, &glyphs, &planks, &leaves, &poses, fallen];

    let mut kinds: Vec<(u32, Holds)> = (0..3).map(|i| (i, Holds::Sampler)).collect();
    kinds.extend((3..15).map(|i| (i, if i == 11 || i == 12 { Holds::Layers } else { Holds::Texture })));
    kinds.extend(baked.map(|_| (15, Holds::Layers)));
    let layout = gpu.layout("surfaces", ShaderStages::VERTEX_FRAGMENT, &kinds);
    let samplers = samplers.iter().map(BindingResource::Sampler);
    let resources = samplers.chain(textures.into_iter().chain(baked).map(BindingResource::TextureView));
    let group = gpu.bind("surfaces", &layout, &(0..).zip(resources).collect::<Vec<_>>());
    (noise, Surfaces { layout, group, leaves, poses })
}

/// Paints textures with shaders, one layer after another.
struct Baker<'a> {
    gpu: &'a Gpu,
    encoder: CommandEncoder,
    paint: ShaderModule,
    leaves: ShaderModule,
    relief: BindGroupLayout,
    /// Where the heights of one surface after another are painted. One picture for all leaves fewer gaps in the memory.
    heights: Texture,
    shrink: Shrink,
}

impl<'a> Baker<'a> {
    fn new(gpu: &'a Gpu) -> Self {
        Self {
            gpu,
            encoder: gpu.encoder("bake"),
            paint: gpu.module("bake", wgsl!("common" "bake_noise" "bake")),
            leaves: gpu.module("bake leaves", wgsl!("common" "bake_noise" "bake_leaves")),
            relief: gpu.layout("relief", ShaderStages::FRAGMENT, &[(0, Holds::Texture)]),
            heights: gpu.canvas("heights", [1024, 1024, 1], LIGHT, 1),
            shrink: Shrink::new(gpu, BYTES),
        }
    }

    /// Fills in the smaller versions. The graphics card gets each layer by itself and is waited for: every pass holds some
    /// memory until it is done, and with all of them on their way at once that came to about 1 GB on a Mac. (A browser does
    /// not let anybody wait, and needs no waiting.)
    fn finish(&mut self, texture: &Texture, dimension: TextureViewDimension) -> TextureView {
        for layer in 0..texture.depth_or_array_layers() {
            for step in self.shrink.steps(self.gpu, texture, layer) {
                step.run(&self.shrink, &mut self.encoder);
            }
            let layer = std::mem::replace(&mut self.encoder, self.gpu.encoder("bake"));
            self.gpu.submit(layer);
            let _ = self.gpu.device.poll(PollType::wait_indefinitely());
        }
        texture.create_view(&TextureViewDescriptor { dimension: Some(dimension), ..Default::default() })
    }

    fn flat(&mut self, entry: &str, size: u32) -> TextureView {
        let texture = self.gpu.canvas(entry, [size, size, 1], BYTES, all_mips([size; 2]));
        let pipeline = sheet(self.gpu, &self.paint, entry, BYTES, &[], &[]);
        run(&mut self.encoder, &pipeline, None, &part(&texture, 0, 0), 0);
        self.finish(&texture, TextureViewDimension::D2)
    }

    /// Paints heights first and turns them into slopes. `across`: meters that the texture measures.
    fn relief(&mut self, entry: &str, across: f64, steepest: f64) -> TextureView {
        let texture = self.gpu.canvas(entry, [1024, 1024, 1], BYTES, all_mips([1024; 2]));
        let constants = [("ACROSS", across), ("UP", across), ("STEEPEST", steepest)];
        self.sloped(entry, &self.heights.clone(), &constants, &texture);
        self.finish(&texture, TextureViewDimension::D2)
    }

    fn planks(&mut self) -> TextureView {
        let texture = self.gpu.canvas("planks", [128, 1024, PLANKS], BYTES, all_mips([128, 1024]));
        let heights = self.gpu.canvas("heights", [128, 1024, 1], LIGHT, 1);
        let constants = [("ACROSS", 0.14), ("UP", 3.), ("STEEPEST", 0.6), ("ENDS", 1.)];
        self.sloped("plank", &heights, &constants, &texture);
        self.finish(&texture, TextureViewDimension::D2Array)
    }

    /// Every layer of `texture`, by way of `heights`.
    fn sloped(&mut self, entry: &str, heights: &Texture, constants: &[(&str, f64)], texture: &Texture) {
        let heights = part(heights, 0, 0);
        let first = sheet(self.gpu, &self.paint, entry, LIGHT, &[], &[]);
        let second = sheet(self.gpu, &self.paint, "to_slope", BYTES, &[&self.relief], constants);
        let group = self.gpu.bind("relief", &self.relief, &[(0, BindingResource::TextureView(&heights))]);
        for layer in 0..texture.depth_or_array_layers() {
            run(&mut self.encoder, &first, None, &heights, layer);
            run(&mut self.encoder, &second, Some(&group), &part(texture, layer, 0), layer);
        }
    }

    fn leaves(&mut self) -> TextureView {
        let texture = self.gpu.canvas("leaves", [512, 512, LEAVES], BYTES, all_mips([512; 2]));
        let pipeline = sheet(self.gpu, &self.leaves, "foliage", BYTES, &[], &[]);
        for layer in 0..LEAVES {
            run(&mut self.encoder, &pipeline, None, &part(&texture, layer, 0), layer);
        }
        self.finish(&texture, TextureViewDimension::D2Array)
    }

    fn picture(&mut self, p: &Picture) -> TextureView {
        let bytes: Vec<u8> = p.shades.iter().flat_map(|&s| [s, s, s, 255]).collect();
        let texture = self.gpu.image("lettering", p.size, BYTES, all_mips(p.size), &bytes);
        self.finish(&texture, TextureViewDimension::D2)
    }
}

/// A pipeline that covers one layer of a texture.
fn sheet(
    gpu: &Gpu,
    module: &ShaderModule,
    entry: &str,
    format: TextureFormat,
    layouts: &[&BindGroupLayout],
    constants: &[(&str, f64)],
) -> RenderPipeline {
    let targets = &[target(format, None)];
    gpu.pipeline(&Look { layouts, constants, targets, ..Look::new(entry, module, "sheet", Some(entry)) })
}

fn run(
    encoder: &mut CommandEncoder,
    pipeline: &RenderPipeline,
    group: Option<&BindGroup>,
    to: &TextureView,
    layer: u32,
) {
    let color_attachments = &[paint(to, false)];
    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor { color_attachments, ..Default::default() });
    pass.set_pipeline(pipeline);
    if let Some(group) = group {
        pass.set_bind_group(0, group, &[]);
    }
    pass.draw(0..3, layer..layer + 1);
}

/// Makes the smaller versions of a texture, each from the one before, or one of any size.
pub struct Shrink {
    pipeline: RenderPipeline,
    layout: BindGroupLayout,
    sampler: Sampler,
}

/// One size, made from another one.
pub struct ShrinkStep(BindGroup, TextureView);

impl Shrink {
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Self {
        let kinds = [(0, Holds::Texture), (1, Holds::Sampler)];
        let layout = gpu.layout("shrink", ShaderStages::FRAGMENT, &kinds);
        let module = gpu.module("shrink", wgsl!("common" "bake_noise" "shrink"));
        let sampler = gpu.device.create_sampler(&SamplerDescriptor {
            label: Some("shrink"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        Self { pipeline: sheet(gpu, &module, "shrink", format, &[&layout], &[]), layout, sampler }
    }

    pub fn steps(&self, gpu: &Gpu, texture: &Texture, layer: u32) -> Vec<ShrinkStep> {
        let step = |level| self.step(gpu, &part(texture, layer, level - 1), part(texture, layer, level));
        (1..texture.mip_level_count()).map(step).collect()
    }

    pub fn step(&self, gpu: &Gpu, from: &TextureView, to: TextureView) -> ShrinkStep {
        let resources = [(0, BindingResource::TextureView(from)), (1, BindingResource::Sampler(&self.sampler))];
        ShrinkStep(gpu.bind("shrink", &self.layout, &resources), to)
    }
}

impl ShrinkStep {
    pub fn run(&self, shrink: &Shrink, encoder: &mut CommandEncoder) {
        run(encoder, &shrink.pipeline, Some(&self.0), &self.1, 0);
    }
}

/// Four random values to a texel: the source of everything larger than half a meter.
fn white_noise(size: usize) -> Vec<u8> {
    let mut s = 0x9e37_79b9_u32;
    let next = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s >> 11) as u8
    };
    std::iter::repeat_with(next).take(size * size * 4).collect()
}

/// Every texel has a rank of its own, given out so that close ranks are never close together ("void and cluster").
fn blue_noise(size: usize, seed: u32) -> Vec<u8> {
    let mut field = Field::new(size);
    let all = size * size;
    let mut s = seed;
    let mut count = 0;
    while count * 10 < all {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let i = (s >> 12) as usize % all;
        if !field.on[i] {
            field.put(i, true);
            count += 1;
        }
    }
    for _ in 0..all {
        let crowded = field.pick(true);
        field.put(crowded, false);
        let empty = field.pick(false);
        field.put(empty, true);
        if crowded == empty {
            break;
        }
    }
    let mut rank = vec![0; all];
    let mut less = field.clone();
    for r in (0..count).rev() {
        let i = less.pick(true);
        less.put(i, false);
        rank[i] = r;
    }
    for r in count..all {
        let i = field.pick(false);
        field.put(i, true);
        rank[i] = r;
    }
    rank.iter().map(|r| (r * 256 / all) as u8).collect()
}

/// Texels that are on or off, and how crowded it is round each.
#[derive(Clone)]
struct Field {
    size: usize,
    on: Vec<bool>,
    crowd: Vec<f32>,
}

impl Field {
    /// How far away a texel still counts.
    const REACH: usize = 6;

    fn new(size: usize) -> Self {
        Self { size, on: vec![false; size * size], crowd: vec![0.; size * size] }
    }

    fn put(&mut self, i: usize, on: bool) {
        self.on[i] = on;
        let n = self.size;
        let (x, y) = (i % n, i / n);
        for b in 0..=2 * Self::REACH {
            for a in 0..=2 * Self::REACH {
                let (dx, dy) = (a as f64 - Self::REACH as f64, b as f64 - Self::REACH as f64);
                let weight = (-(dx * dx + dy * dy) / 5.8).exp();
                let j = (y + b + n - Self::REACH) % n * n + (x + a + n - Self::REACH) % n;
                self.crowd[j] = (f64::from(self.crowd[j]) + if on { weight } else { -weight }) as f32;
            }
        }
    }

    /// Of those that are on the one where it is most crowded, or of those that are off the loneliest.
    fn pick(&self, on: bool) -> usize {
        let mut best = (0, f32::INFINITY);
        for (i, (&is, &crowd)) in self.on.iter().zip(&self.crowd).enumerate() {
            let key = if on { -crowd } else { crowd };
            if is == on && key < best.1 {
                best = (i, key);
            }
        }
        best.0
    }
}

struct Picture {
    size: [u32; 2],
    shades: Vec<u8>,
}

/// Stencil figures, shop names, and letters for plates and signs. tools/lettering.mjs draws and packs them, and says how.
fn lettering() -> [Picture; 3] {
    let mut bytes = include_bytes!("../assets/lettering.bin").iter().copied();
    let mut next = || u32::from(bytes.next().unwrap_or(0));
    std::array::from_fn(|_| {
        let size = [next() + next() * 256, next() + next() * 256];
        let all = (size[0] * size[1]) as usize;
        let mut shades = Vec::with_capacity(all);
        while shades.len() < all {
            let byte = next();
            let more = if byte & 15 == 15 { next() } else { 0 };
            let count = ((byte & 15) + 1 + more) as usize;
            shades.extend(std::iter::repeat_n((byte >> 4) as u8 * 17, count.min(all - shades.len())));
        }
        Picture { size, shades }
    })
}

/// A number with 16 bits. Too large ones become infinite.
pub fn half(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = (bits >> 16) as u16 & 0x8000;
    let size = f32::from_bits(bits & 0x7fff_ffff);
    if size >= 65520. {
        return sign | 0x7c00;
    }
    if size < 6.103_515_6e-5 {
        return sign | (size * 16_777_216.).round_ties_even() as u16;
    }
    let bits = size.to_bits() - (112 << 23);
    let (kept, lost) = ((bits >> 13) as u16, bits & 0x1fff);
    sign | (kept + u16::from(lost > 0x1000 || (lost == 0x1000 && kept & 1 == 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves() {
        let pairs =
            [(0., 0), (1., 0x3c00), (-2., 0xc000), (65504., 0x7bff), (1e9, 0x7c00), (5.960_464_5e-8, 1), (0.1, 0x2e66)];
        for (v, bits) in pairs {
            assert_eq!(half(v), bits, "{v}");
        }
    }

    #[test]
    fn ranks_are_spread_evenly() {
        let noise = blue_noise(64, 7);
        let mut count = [0; 256];
        noise.iter().for_each(|&v| count[usize::from(v)] += 1);
        assert_eq!(count, [16; 256]);
    }

    #[test]
    fn lettering_unpacks() {
        assert_eq!(lettering().map(|p| p.size), [[1280, 256], [1024, 1024], [1776, 72]]);
    }
}
