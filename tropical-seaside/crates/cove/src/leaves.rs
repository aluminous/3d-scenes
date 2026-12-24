//! Sprays of leaves for foliage cards. Each layer is a list of leaves laid out here and painted on the GPU.

use crate::gfx::*;
use crate::noise::Rng;
use crate::wgsl::wgsl;
use glam::{Vec2, vec2};
use std::f32::consts::{PI, TAU};
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Leaf {
    base: [f32; 2],
    angle: f32,
    len: f32,
    half: f32,
    shape: f32,
    bend: f32,
    order: f32,
    tone: f32,
    kind: f32,
    tilt: [f32; 2],
}

/// Which picture is on which layer.
pub mod layer {
    /// Large leaves in a whorl, seen from the front; attach at the centre.
    pub const ROSETTE: u8 = 0;
    /// Leafy twig; attach at the bottom centre, like the rest.
    pub const SPRAY: u8 = 1;
    pub const FINE: u8 = 2;
    pub const BLOSSOM: u8 = 3;
    pub const FERN: u8 = 4;
    pub const DRY: u8 = 5;
    pub const HERB: u8 = 6;
    /// Many leaves on one card, for trees further away; attach at the centre.
    pub const CLUMP: u8 = 7;
    pub const CLUMP_FINE: u8 = 8;
    pub const COUNT: u32 = 9;
}

const ELLIPSE: f32 = 0.0;
const OBOVATE: f32 = 1.0;
const LANCE: f32 = 2.0;
const PETAL: f32 = 3.0;
const HEART: f32 = 4.0;
const STEM: f32 = 5.0;
// colour kinds
const GREEN: f32 = 0.0;
const WHITE: f32 = 1.0;
const GOLD: f32 = 2.0;
const TWIG: f32 = 3.0;
const BROWN: f32 = 4.0;
const SHOOT: f32 = 5.0;

struct Painter {
    out: Vec<Leaf>,
    r: Rng,
}

impl Painter {
    #[allow(clippy::too_many_arguments)]
    fn leaf(&mut self, base: Vec2, angle: f32, len: f32, half: f32, shape: f32, order: f32, tone: f32, kind: f32) {
        let bend = self.r.s() * 0.16;
        let tilt = [self.r.s() * 0.38, self.r.s() * 0.38];
        self.out.push(Leaf { base: base.into(), angle, len, half, shape, bend, order, tone, kind, tilt });
    }

    /// Green with a small chance of an old, yellowing leaf.
    fn green(&mut self, old: f32) -> f32 {
        GREEN + if self.r.chance(old * 0.6) { self.r.range(0.65, 0.92) } else { self.r.range(0.0, 0.5) }
    }

    fn stem(&mut self, a: Vec2, b: Vec2, half: f32, kind: f32, bend: f32) {
        let d = b - a;
        let tone = self.r.f();
        self.out.push(Leaf {
            base: a.into(),
            angle: d.y.atan2(d.x),
            len: d.length(),
            half,
            shape: STEM,
            bend,
            order: -1.0,
            tone,
            kind,
            tilt: [0.0; 2],
        });
    }

    fn rosette(&mut self, c: Vec2, size: f32, n: usize, order: f32, tone: f32) {
        for i in 0..n {
            // outer leaves are older, longer and lie underneath
            let t = i as f32 / n as f32;
            let a = i as f32 * 2.39996 + self.r.s() * 0.25;
            let len = size * (1.0 - 0.52 * t) * self.r.range(0.88, 1.08);
            let k = self.green(0.10 * (1.0 - t));
            let tn = (tone * 0.4 + 0.75 * t + self.r.s() * 0.14).clamp(0.0, 1.0);
            let half = len * self.r.range(0.20, 0.25);
            self.leaf(c - vec2(a.cos(), a.sin()) * size * 0.05, a, len, half, OBOVATE, order + t, tn, k);
        }
        // the bud they unfold from
        for i in 0..3 {
            self.leaf(c, i as f32 * 2.1, size * 0.10, size * 0.035, PETAL, order + 1.1, 0.8, SHOOT);
        }
    }

    /// Twig from `a` along `dir` with leaves on alternating sides and one at the tip.
    #[allow(clippy::too_many_arguments)]
    fn twig(&mut self, a: Vec2, dir: f32, len: f32, n: usize, leaf: f32, wide: f32, shape: f32, order: f32, old: f32) {
        let bend = self.r.s() * 0.12;
        let (d, s) = (vec2(dir.cos(), dir.sin()), vec2(-dir.sin(), dir.cos()));
        self.stem(a, a + d * len, 0.0045, TWIG, bend);
        for i in 0..=n {
            let t = 0.10 + 0.90 * i as f32 / n as f32;
            let p = a + d * len * t + s * (bend * len * t * t);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let open = if i == n { self.r.s() * 0.2 } else { side * self.r.range(0.65, 1.15) * (1.15 - 0.5 * t) };
            let l = leaf * self.r.range(0.75, 1.1) * (0.72 + 0.5 * (PI * (0.2 + 0.7 * t)).sin());
            let k = self.green(old);
            let tone = (0.25 + 0.55 * t + self.r.s() * 0.28).clamp(0.0, 1.0);
            let o = order + self.r.f() * 0.6 + 0.4 * t;
            self.leaf(p, dir + bend * 2.0 * t + open, l, l * wide, shape, o, tone, k);
        }
    }

    fn flower(&mut self, c: Vec2, size: f32, petals: usize, order: f32) {
        let a0 = self.r.f() * TAU;
        for i in 0..petals {
            let a = a0 + i as f32 / petals as f32 * TAU + self.r.s() * 0.12;
            let t = self.r.f();
            self.leaf(c, a, size, size * 0.36, PETAL, order + 0.01 * i as f32, t, WHITE);
        }
        for _ in 0..3 {
            let a = self.r.f() * TAU;
            self.leaf(c, a, size * 0.30, size * 0.09, PETAL, order + 0.5, 0.5, GOLD);
        }
    }
}

fn paint(l: u32) -> Vec<Leaf> {
    let mut p = Painter { out: vec![], r: Rng::new(300 + l as u64) };
    let foot = vec2(0.5, 0.01);
    match l as u8 {
        layer::ROSETTE => {
            // one full whorl in the middle, two partial ones peeping out from behind
            p.rosette(vec2(0.27, 0.70), 0.25, 9, 0.0, 0.1);
            p.rosette(vec2(0.74, 0.28), 0.25, 9, 0.0, 0.2);
            p.rosette(vec2(0.76, 0.76), 0.22, 8, 0.3, 0.3);
            p.rosette(vec2(0.24, 0.25), 0.22, 8, 0.3, 0.2);
            p.rosette(vec2(0.50, 0.50), 0.42, 15, 1.5, 0.5);
        }
        layer::SPRAY => {
            p.twig(foot, PI * 0.5, 0.80, 11, 0.21, 0.24, ELLIPSE, 0.6, 0.06);
            for (y, a, len) in [(0.16, 0.92, 0.48), (0.26, -0.88, 0.50), (0.42, 0.72, 0.44), (0.52, -0.70, 0.40), (0.66, 0.45, 0.28)] {
                p.twig(vec2(0.5, y), PI * 0.5 - a, len, 7, 0.18, 0.25, ELLIPSE, y, 0.08);
            }
        }
        layer::FINE => {
            p.stem(foot, vec2(0.5, 0.93), 0.006, TWIG, 0.03);
            for i in 0..15 {
                let t = 0.08 + 0.86 * i as f32 / 14.0;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let len = 0.40 * (PI * (0.15 + 0.80 * t)).sin() + 0.08;
                let open = side * p.r.range(0.75, 1.1);
                p.twig(vec2(0.5, t * 0.92), PI * 0.5 - open, len, 9, 0.075, 0.24, ELLIPSE, t, 0.05);
            }
        }
        layer::BLOSSOM => {
            p.rosette(vec2(0.50, 0.42), 0.36, 13, 0.4, 0.5);
            p.rosette(vec2(0.24, 0.62), 0.25, 9, 0.0, 0.4);
            p.rosette(vec2(0.77, 0.60), 0.25, 9, 0.0, 0.4);
            p.stem(foot, vec2(0.5, 0.42), 0.009, TWIG, 0.0);
            for i in 0..11 {
                let a = i as f32 * 2.4;
                let d = 0.065 * (i as f32).sqrt();
                let c = vec2(0.50 + a.cos() * d * 1.25, 0.60 + a.sin() * d);
                let size = p.r.range(0.050, 0.068);
                p.flower(c, size, 5, 3.0 + i as f32 * 0.05);
            }
            for c in [vec2(0.22, 0.74), vec2(0.28, 0.68), vec2(0.78, 0.72), vec2(0.72, 0.67), vec2(0.83, 0.66)] {
                p.flower(c, 0.052, 5, 3.0);
            }
        }
        layer::FERN => {
            p.stem(foot, vec2(0.5, 0.98), 0.0075, SHOOT, 0.0);
            let n = 30;
            for i in 0..n {
                let t = 0.06 + 0.92 * i as f32 / n as f32;
                let len = 0.44 * (1.0 - t).powf(0.62) * (0.35 + 1.0 * (t * 6.0).min(1.0) * 0.65) + 0.012;
                for side in [-1.0, 1.0] {
                    let a = PI * 0.5 - side * (1.30 - 0.45 * t + p.r.s() * 0.06);
                    let k = p.green(0.03);
                    let tone = 0.35 + 0.5 * t + p.r.s() * 0.12;
                    p.leaf(vec2(0.5, t * 0.97), a, len, 0.0165 + 0.004 * (1.0 - t), LANCE, t, tone, k);
                }
            }
        }
        layer::DRY => {
            for i in 0..5 {
                let a = PI * 0.5 + (i as f32 - 2.0) * 0.42;
                let len = p.r.range(0.5, 0.8);
                let d = vec2(a.cos(), a.sin());
                p.stem(foot, foot + d * len, 0.004, TWIG, 0.05);
                for k in 0..7 {
                    let t = 0.3 + 0.7 * k as f32 / 6.0;
                    let l = p.r.range(0.11, 0.19);
                    let (ang, o, tone) = (a + p.r.s() * 1.2, p.r.f(), p.r.f());
                    p.leaf(foot + d * len * t, ang, l, l * 0.27, ELLIPSE, o, tone, BROWN);
                }
            }
        }
        layer::CLUMP => clump(&mut p, 31, 0.078, 0.25, OBOVATE),
        layer::CLUMP_FINE => clump(&mut p, 37, 0.066, 0.27, ELLIPSE),
        _ => {
            // low herbs: round leaves on short stalks, crowded
            for i in 0..34 {
                let x = 0.5 + 0.43 * p.r.s();
                let y = 0.12 + 0.72 * p.r.f() * (1.0 - (x - 0.5).abs() * 0.9);
                p.stem(vec2(0.5 + (x - 0.5) * 0.35, 0.01), vec2(x, y), 0.0035, SHOOT, 0.04);
                let l = p.r.range(0.12, 0.20);
                let (a, k, tone) = (PI * 0.5 + p.r.s() * 1.3, p.green(0.08), p.r.range(0.15, 0.95));
                p.leaf(vec2(x, y), a, l, l * 0.44, HEART, y + i as f32 * 0.002, tone, k);
            }
        }
    }
    // shrink towards the attachment point until everything fits on the tile
    let foot = match l as u8 {
        layer::ROSETTE | layer::CLUMP | layer::CLUMP_FINE => vec2(0.5, 0.5),
        _ => foot,
    };
    let mut k = 1.0f32;
    for f in &p.out {
        let b = Vec2::from(f.base);
        let (d, s) = (vec2(f.angle.cos(), f.angle.sin()), vec2(-f.angle.sin(), f.angle.cos()));
        for t in [0.35, 0.7, 1.0] {
            for side in [-1.0, 1.0] {
                let wide = if t < 1.0 { f.half * side } else { 0.0 };
                let q = b + d * f.len * t + s * (f.bend * f.len * t * t + wide) - foot;
                for (x, room) in [(q.x.abs(), 0.485), (q.y, 0.985 - foot.y), (-q.y, foot.y - 0.004)] {
                    if x > 1e-3 {
                        k = k.min(room.max(0.02) / x);
                    }
                }
            }
        }
    }
    for f in &mut p.out {
        f.base = (foot + (Vec2::from(f.base) - foot) * k).into();
        f.len *= k;
        f.half *= k;
    }
    p.out
}

/// The end of a bough seen from outside: many small tufts with a ragged outline and gaps of sky between
/// them, each lit on its crest and dark in its creases. Crowns built from these look finely divided from
/// afar; a few big tufts would each read as the lobe of one giant leaf.
fn clump(p: &mut Painter, tufts: usize, leaf: f32, wide: f32, shape: f32) {
    let wave: [f32; 3] = [0, 1, 2].map(|_| p.r.f() * TAU);
    for i in 0..tufts {
        let depth = i as f32 / (tufts - 1) as f32;
        // spread evenly over an uneven patch; which tuft lies on top has nothing to do with where it is
        let k = (i * 7) % tufts;
        let a = k as f32 * 2.39996 + 0.5 * p.r.s();
        let reach = 0.42 * (1.0 + 0.08 * (2.0 * a + wave[0]).sin() + 0.07 * (3.0 * a + wave[1]).sin() + 0.06 * (7.0 * a + wave[2]).sin());
        let d = reach * ((k as f32 + 0.4) / tufts as f32).sqrt();
        let c = vec2(0.5 + a.cos() * d, 0.5 + a.sin() * d);
        let size = p.r.range(0.034, 0.060);
        let whorls = 3 + p.r.below(2);
        for w in 0..whorls {
            // from the rim to the crest
            let t = w as f32 / (whorls - 1) as f32;
            let b = w as f32 * 2.39996 + a;
            let o = vec2(b.cos(), b.sin()) * (1.0 - t).sqrt();
            let q = c + o * size;
            let n = 5 + p.r.below(3);
            let spin = p.r.f() * TAU;
            for j in 0..n {
                let v = spin + j as f32 / n as f32 * TAU + p.r.s() * 0.35;
                let l = leaf * p.r.range(0.68, 1.22);
                let tone = (0.02 + 0.50 * t + 0.26 * depth + 0.20 * p.r.s()).clamp(0.0, 1.0);
                let kind = p.green(0.05);
                let order = depth * 1.35 + t * 0.85 + 0.12 * p.r.f();
                p.leaf(q - vec2(v.cos(), v.sin()) * leaf * 0.12, v, l, l * wide, shape, order, tone, kind);
                let f = p.out.last_mut().unwrap();
                f.tilt[0] += o.x * 0.75 + (c.x - 0.5) * 0.5;
                f.tilt[1] += o.y * 0.75 + (c.y - 0.5) * 0.5;
            }
        }
    }
}

/// Texels along each side of a layer: about as many as a fern covers in the picture at arm's length.
const SIZE: u32 = 512;
const BINS: u32 = 16;

/// The painted atlas: colour with coverage, normals with translucency and gloss.
pub fn build(g: &Gfx, mips: &MipGen) -> [Tex; 2] {
    let f8 = TextureFormat::Rgba8Unorm;
    // each tile is cut into cells that list the leaves touching them
    let mut all: Vec<Leaf> = vec![];
    let mut cells: Vec<Vec<u32>> = vec![vec![]; (layer::COUNT * BINS * BINS) as usize];
    for l in 0..layer::COUNT {
        for f in paint(l) {
            let id = all.len() as u32;
            let (a, d) = (Vec2::from(f.base), vec2(f.angle.cos(), f.angle.sin()) * f.len);
            let b = a + d + vec2(-d.y, d.x) * f.bend;
            // wide enough for the shade a leaf casts
            let pad = f.half + f.bend.abs() * f.len * 0.5 + 0.034;
            let cell = |v: f32| (v * BINS as f32).floor().clamp(0.0, BINS as f32 - 1.0) as u32;
            let (lo, hi) = (a.min(b) - pad, a.max(b) + pad);
            for y in cell(lo.y)..=cell(hi.y) {
                for x in cell(lo.x)..=cell(hi.x) {
                    cells[(((l * BINS) + y) * BINS + x) as usize].push(id);
                }
            }
            all.push(f);
        }
    }
    let mut bins: Vec<u32> = vec![];
    let mut at = cells.len() as u32 * 2;
    for c in &cells {
        bins.extend([at, c.len() as u32]);
        at += c.len() as u32;
    }
    bins.extend(cells.iter().flatten());
    let size = Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: layer::COUNT };
    // stop before neighbouring leaves blur into one another completely
    let levels = SIZE.ilog2() - 1;
    let tex =
        ["leaf colour", "leaf normal"].map(|l| g.tex_full(l, size, levels, f8, STORE | TextureUsages::COPY_SRC, TextureDimension::D2));
    let l = g.layout(CS, &[B::Buf, B::Buf, B::OutArr(f8), B::OutArr(f8)]);
    let consts = format!("const BINS = {BINS}u; const CLUMPS = {}u;", layer::CLUMP);
    let m = g.shader("leaves", &[&consts, wgsl!("leaves")]);
    let p = g.compute("leaves", &[&l], &m, "main");
    let lists = [g.buffer_init("leaf list", &all, BufferUsages::STORAGE), g.buffer_init("leaf cells", &bins, BufferUsages::STORAGE)];
    let to = [tex[0].mip_arr(0), tex[1].mip_arr(0)];
    let b = g.bind("leaves", &l, &[R::B(&lists[0]), R::B(&lists[1]), R::V(&to[0]), R::V(&to[1])]);
    let steps = [mips.prepare(g, &tex[0]), mips.prepare(g, &tex[1])];
    g.once(|enc| {
        let mut pass = compute_pass(enc, "leaves");
        pass.set_pipeline(&p);
        pass.set_bind_group(0, &b, &[]);
        pass.dispatch_workgroups(SIZE / 8, SIZE / 8, layer::COUNT);
        for s in &steps {
            mips.run(&mut pass, f8, s);
        }
    });
    lists.iter().for_each(Buffer::destroy);
    tex
}
