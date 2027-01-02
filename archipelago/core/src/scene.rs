//! The scene itself: builds the world once, then draws a frame at a time.
use crate::gpu::*;
use crate::land::{self, Planting, PN, RN, TP};
use crate::programs::*;
use crate::sky::{light, ss};
use bytemuck::Zeroable;
use std::collections::HashMap;
use std::f64::consts::PI;
use wgpu::*;

const WP: f64 = 38.0; // weather period, km
const N3: u32 = 128;
const SHN: u32 = 768;
const R8: TextureFormat = TextureFormat::R8Unorm;
const R16: TextureFormat = TextureFormat::R16Float;
const RG8: TextureFormat = TextureFormat::Rg8Unorm;
const THIN: [[f64; 2]; 2] = [[1.9, 11.0], [2.3, 4.4]]; // how each planting layer thins with distance

struct Quality { px: f64, cs: f64, steps: u32, brush: f64 }
const Q: [Quality; 4] = [
    Quality { px: 0.6e6, cs: 0.5, steps: 52, brush: 0.7 }, Quality { px: 1.1e6, cs: 0.6, steps: 64, brush: 0.85 },
    Quality { px: 2.1e6, cs: 0.7, steps: 80, brush: 0.95 }, Quality { px: 4.2e6, cs: 0.8, steps: 110, brush: 1.2 },
];

/// What the viewer controls. `course` turns the whole flight to the right, in radians. `pace` is how fast it goes, 1 as by itself. `push` is the pace while
/// time stands still, for as long as a hand pushes on.
#[derive(Clone, Copy)]
pub struct State { pub hour: f64, pub cover: f64, pub squalls: usize, pub seed: u32, pub yaw: f64, pub pitch: f64, pub alt: f64, pub t: f64, pub cx: f64, pub cz: f64, pub course: f64, pub pace: f64, pub push: f64,
    /// From the sea to the base of the clouds, in km. Change it with `raise_clouds`.
    pub base: f64 }
impl Default for State {
    fn default() -> Self { State { hour: 15.8, cover: 0.5, squalls: 0, seed: 7, yaw: 0.0, pitch: -0.62, alt: 5.1, t: 40.0, cx: 0.0, cz: 0.0, course: 0.0, pace: 1.0, push: 0.0, base: State::BASE } }
}

/// One rain cloud: it towers up, rains itself out and fades.
#[derive(Clone, Copy, Default)]
struct Cell { age: f64, life: f64, x: f64, z: f64, r: f64, seed: f64, f: f64, p: f64, u: f64, k: f64, b: f64, ox: f64, oz: f64, lx: f64, lz: f64 }
#[derive(Default)]
struct Meteor { a: [f64; 4], b: [f64; 4], t: f64, p: f64, o: [f64; 5] }
struct Pipes { shadow: Pipe, wx: Pipe, cloud: Pipe, ground: Pipe, treeshade: Pipe, tree: Pipe, resolve: Pipe, paint: Pipe, beam: Pipe, light: Pipe, bolt: Pipe, bird: Pipe }
struct Sized { g: Tex, sh: Tex, c: Tex, d: Tex, h: [Tex; 2], e: [Tex; 2], l: Tex, ds: TextureView, w: u32, he: u32, lw: u32, lh: u32 }

/// The pixels to draw, those of the surface, and whether that is less than the scene has by itself.
#[derive(Debug, PartialEq)]
struct Fit { drawn: [u32; 2], can: [u32; 2], less: bool }
fn fit(budget: f64, [cw, ch, dpr]: [f64; 3], share: f64, native: bool) -> Fit {
    let own = dpr.min(2.0) * (budget / (cw * ch * dpr.min(2.0).powi(2))).sqrt().min(1.0); // pixels to a point
    let k = if native { dpr } else { own };
    let px = |k: f64| [cw, ch].map(|v| round(v * k).max(2.0) as u32);
    // by itself the surface keeps its size, for the sake of stars, lamps and birds. Below a half little of them is left to see, and the brush filter would be most of the work
    let can = if native { (k * share).max(dpr.min(0.75)) } else if share < 0.5 { k * share } else { k.max(0.75) };
    Fit { drawn: px(k * share), can: px(can), less: k * share < own * 0.999 }
}

pub struct Scene {
    /// Draws the clouds, the dearest part, every other frame and moves them along in between. Hard to see from about 30 frames a second.
    pub thrift: bool,
    /// Time stands still, but one can still look around, and fly by hand.
    pub paused: bool,
    /// No lightning, for those who want little motion.
    pub calm: bool,
    pub gpu: Gpu, format: TextureFormat, pub s: State, level: usize, pipes: Pipes, slots: Slots, shadows: [Tex; 2], quarter: Tex, sized: Option<Sized>, groups: HashMap<(usize, usize), Option<BindGroup>>,
    trees: Buffer, lights: Buffer, n_lights: u32, chunks: Vec<land::Chunk>, houses: Vec<[f64; 3]>, land: [Pipe; 6], view: [f64; 3],
    /// How much of the resolution to draw, see `scale`, and whether that is less than the scene has by itself.
    share: (f64, bool), less: bool,
    frame: u32, reset: bool, dice: u64, look: [f64; 6], prev: Option<(Globals, f64, f64)>, sh_front: usize, sh_at: [f32; 2], sh_next: Option<Globals>,
    cells: [Cell; 5], bolt: f64, met: Meteor, flocks: [[f64; 4]; 6],
}

fn f<const N: usize>(v: [f64; N]) -> [f32; N] { v.map(|x| x as f32) }
fn round(v: f64) -> f64 { (v + 0.5).floor() }
fn halton(mut i: u32, b: u32) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 { f /= b as f64; r += f * (i % b) as f64; i /= b; }
    r - 0.5
}
/// What clouds and ground are put together in: with room for what is brighter than white, if the screen can show that.
fn put_together(screen: TextureFormat) -> TextureFormat { if screen == HF { HF } else { B8 } }
fn cloud_pipe(gpu: &Gpu, level: usize) -> Pipe { gpu.pipe(&format!("cloud{}", Q[level].steps), &[HF, R16], Opt::default()) }

impl Scene {
    /// Bakes the noise, builds the world and compiles everything. `format` is the screen's (not an sRGB one).
    pub async fn new(mut gpu: Gpu, s: State, level: usize, format: TextureFormat, dice: u32) -> Self {
        let level = level.min(Q.len() - 1);
        let g0 = Globals::zeroed();
        let none: Slots = Default::default();
        let clouds = gpu.tex(N3, N3, N3, B8, Wrap::TileMips);
        let p = gpu.pipe("bake3", &[B8], Opt::default());
        for batch in (0..N3).collect::<Vec<_>>().chunks(16) {
            let mut e = gpu.encoder();
            let v = gpu.level(&clouds, 0);
            for &z in batch {
                let at = gpu.globals(&Globals { uZ: (z as f32 + 0.5) / N3 as f32, ..g0 });
                let mut r = gpu.pass(&mut e, &[&v], true, Some(z), None);
                gpu.bind(&mut r, &p, at, 0, &None);
                r.draw(0..3, 0..1);
            }
            gpu.submit(e);
        }
        gpu.mips(&clouds);
        let mut bake = |name, n, format, wrap| {
            let t = gpu.tex(n, n, 1, format, wrap);
            let (p, v, mut e) = (gpu.pipe(name, &[format], Opt::default()), gpu.level(&t, 0), gpu.encoder());
            gpu.full(&mut e, &p, &[&v], &g0, &none);
            gpu.submit(e);
            gpu.mips(&t);
            t
        };
        let mut slots: Slots = Default::default();
        slots[t3] = Some(clouds);
        slots[tN] = Some(bake("bake2", 512, B8, Wrap::TileMips));
        slots[tW0] = Some(bake("bakeW", 1024, HF, Wrap::Tile));
        slots[tW] = Some(gpu.tex(1024, 1024, 1, HF, Wrap::Tile));
        slots[tT] = Some(gpu.tex(2048, 2048, 1, HF, Wrap::TileMips));
        slots[tX] = Some(gpu.tex(64, 64, 1, HF, Wrap::TileNear));
        slots[tL] = Some(gpu.tex(2048, 2048, 1, R16, Wrap::TileMips));
        let add = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Add };
        let land = [gpu.pipe("bakeT", &[HF], Opt::default()), gpu.pipe("enc", &[B8], Opt::default()), gpu.pipe("carve", &[HF], Opt::default()), gpu.pipe("max", &[HF], Opt::default()),
            gpu.pipe("plant", &[B8], Opt::default()), gpu.pipe("splat", &[R16], Opt { blend: Some(BlendState { color: add, alpha: add }), per_instance: true, strip: true, depth: None })];

        let face = StencilFaceState { compare: CompareFunction::Equal, fail_op: StencilOperation::Keep, depth_fail_op: StencilOperation::Keep, pass_op: StencilOperation::IncrementClamp };
        let depth = |write, compare, once: bool| Some(DepthStencilState { format: DS, depth_write_enabled: Some(write), depth_compare: Some(compare), bias: Default::default(),
            stencil: if once { StencilState { front: face, back: face, read_mask: 255, write_mask: 255 } } else { Default::default() } });
        let mix = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: BlendOperation::Add };
        let both = |a, b| Some(BlendState { color: mix(a, b), alpha: mix(a, b) });
        // it never gets beyond white, unless there is room there: then what shines is added up
        let glow = both(BlendFactor::One, if format == HF { BlendFactor::One } else { BlendFactor::OneMinusSrc });
        let darken = Some(BlendState { color: mix(BlendFactor::Zero, BlendFactor::Src), alpha: mix(BlendFactor::Zero, BlendFactor::One) });
        let plain = |n: &str, t: &[TextureFormat]| gpu.pipe(n, t, Opt::default());
        let pipes = Pipes {
            shadow: plain("shadow", &[HF]), wx: plain("wx", &[HF]), cloud: cloud_pipe(&gpu, level),
            ground: gpu.pipe("ground", &[HF, RG8], Opt { depth: depth(true, CompareFunction::Always, false), ..Default::default() }),
            treeshade: gpu.pipe("treeshade", &[HF], Opt { blend: darken, depth: depth(false, CompareFunction::LessEqual, true), per_instance: true, strip: false }),
            tree: gpu.pipe("tree", &[HF], Opt { depth: depth(true, CompareFunction::LessEqual, false), per_instance: true, ..Default::default() }),
            resolve: plain("resolve", &[HF, HF, put_together(format)]), paint: plain("paint", &[format]),
            beam: gpu.pipe("beam", &[format], Opt { blend: glow, ..Default::default() }), light: gpu.pipe("light", &[format], Opt { blend: glow, per_instance: true, strip: true, depth: None }),
            bolt: gpu.pipe("bolt", &[format], Opt { blend: glow, ..Default::default() }), bird: gpu.pipe("bird", &[format], Opt { blend: both(BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha), ..Default::default() }),
        };
        let empty = || gpu.device.create_buffer(&BufferDescriptor { label: None, size: 16, usage: BufferUsages::VERTEX, mapped_at_creation: false });
        let mut me = Scene {
            thrift: false, share: (1.0, false), less: false, paused: false, calm: false,
            shadows: [0; 2].map(|_| gpu.tex(SHN, SHN, 1, HF, Wrap::Clamp)), quarter: gpu.tex(SHN, SHN / 4, 1, HF, Wrap::Clamp), trees: empty(), lights: empty(), format, s, level, pipes, slots, sized: None, groups: HashMap::new(),
            n_lights: 0, chunks: vec![], houses: vec![], land, view: [0.0; 3], frame: 0, reset: true, dice: (dice as u64 % 2147483647).max(1), look: [s.yaw, s.pitch, s.alt, s.course, s.pace, s.base], prev: None, sh_front: 0, sh_at: [0.0; 2], sh_next: None,
            cells: Default::default(), bolt: 6.0, met: Meteor { a: [0.0, 0.0, 1.0, 0.0], b: [0.0, 0.0, 1.0, 0.0], t: 7.0, ..Default::default() },
            flocks: std::array::from_fn(|i| { let i = i as f64; [(i * 2.63) % 5.0 - 2.5, -1.5 - (i * 1.71) % 4.5, -1.0 - (i * 0.37) % 1.1, i * 1.3 + 0.4] }), gpu,
        };
        me.build_land().await;
        me
    }

    /// Raises a new archipelago from the seed.
    pub async fn build_land(&mut self) {
        let gpu = &mut self.gpu;
        let seed = self.s.seed;
        gpu.queue.write_buffer(&gpu.islands, 0, bytemuck::bytes_of(&land::islands(seed)));
        let g0 = Globals { uN: 40, uS: (seed % 997) as i32, ..Globals::zeroed() };
        let raw = gpu.tex(2048, 2048, 1, HF, Wrap::TileNear); // this and the river map are only needed here
        let mut from: Slots = Default::default();
        from[tT] = Some(raw.clone());
        let enc = gpu.tex(RN as u32, RN as u32, 1, B8, Wrap::TileNear);
        let mut e = gpu.encoder();
        gpu.full(&mut e, &self.land[0], &[&raw.view], &g0, &Default::default());
        gpu.full(&mut e, &self.land[1], &[&enc.view], &g0, &from);
        gpu.submit(e);
        let height = gpu.read(&enc.tex).await;
        let river = gpu.tex(2048, 2048, 1, R8, Wrap::Tile);
        gpu.queue.write_texture(river.tex.as_image_copy(), &land::rivers(&height), TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(2048), rows_per_image: None }, river.tex.size());
        from[tR] = Some(river);
        let ground = self.slots[tT].clone().unwrap();
        let (mut e, v) = (gpu.encoder(), gpu.level(&ground, 0));
        gpu.full(&mut e, &self.land[2], &[&v], &g0, &from);
        gpu.submit(e);
        gpu.mips(&ground);
        let (mut e, max) = (gpu.encoder(), self.slots[tX].clone().unwrap());
        gpu.full(&mut e, &self.land[3], &[&max.view], &g0, &self.slots);
        gpu.submit(e);
        // trees, houses and rocks: planted by a shader, then sorted into squares for culling
        let mut maps = [vec![], vec![]];
        let to = gpu.tex(PN as u32, PN as u32, 1, B8, Wrap::TileNear);
        for (k, m) in maps.iter_mut().enumerate() {
            let mut e = gpu.encoder();
            gpu.full(&mut e, &self.land[4], &[&to.view], &Globals { uLy: k as i32, ..g0 }, &self.slots);
            gpu.submit(e);
            *m = gpu.read(&to.tex).await;
        }
        let Planting { trees, lights, chunks, houses } = land::plant(maps, &height);
        let load = |v: &[[f32; 4]]| {
            let b = gpu.device.create_buffer(&BufferDescriptor { label: Some("planting"), size: (v.len().max(1) * 16) as u64, usage: BufferUsages::VERTEX | BufferUsages::COPY_DST, mapped_at_creation: false });
            gpu.queue.write_buffer(&b, 0, bytemuck::cast_slice(v));
            b
        };
        self.trees = load(&trees);
        self.lights = load(&lights);
        self.n_lights = lights.len() as u32;
        self.chunks = chunks;
        self.houses = houses;
        let lamps = self.slots[tL].clone().unwrap();
        let (mut e, v) = (gpu.encoder(), gpu.level(&lamps, 0));
        {
            let mut r = gpu.pass(&mut e, &[&v], true, None, None);
            gpu.bind(&mut r, &self.land[5], 0, 0, &None);
            r.set_vertex_buffer(0, self.lights.slice(..));
            r.draw(0..4, 0..self.n_lights);
        }
        gpu.submit(e);
        gpu.mips(&lamps);
        self.reset = true;
    }

    /// 0 low to 3 ultra. Call `resize` afterwards: the level decides the drawing sizes too.
    pub fn set_level(&mut self, level: usize) {
        let level = level.min(Q.len() - 1);
        if level != self.level { self.level = level; self.pipes.cloud = cloud_pipe(&self.gpu, level); }
    }
    pub fn reset(&mut self) { self.reset = true; }
    /// Goes back to the starting island. Positions and time lose precision over days of flying, so a wallpaper does this now and then while out of sight.
    pub fn restart(&mut self) {
        let d = State::default();
        (self.s.t, self.s.cx, self.s.cz) = (d.t, d.cx, d.cz);
        self.cells = Default::default();
        self.prev = None;
        self.sh_next = None;
        self.reset = true;
    }

    /// Fits the drawing sizes to a view of w x h points, at the share last given to `scale`. Returns the size the screen surface should have, in pixels.
    pub fn resize(&mut self, cw: f64, ch: f64, dpr: f64) -> [u32; 2] {
        self.view = [cw, ch, dpr];
        self.fit()
    }
    /// From now on draws at this share, along an edge, of the resolution it has by itself, or of all the pixels of the view if `native`. With fewer than
    /// it has by itself it also draws the clouds every other frame. Returns the size of the surface, as `resize` does.
    pub fn scale(&mut self, share: f64, native: bool) -> [u32; 2] {
        self.share = (share, native);
        self.fit()
    }
    fn fit(&mut self) -> [u32; 2] {
        let (q, [cw, ch, dpr], (share, native)) = (&Q[self.level], self.view, self.share);
        let Fit { drawn: [w, h], can, less } = fit(q.px, [cw, ch, dpr], share, native);
        self.less = less;
        let (lw, lh) = ((w as f64 * q.cs).ceil() as u32, (h as f64 * q.cs).ceil() as u32);
        if self.sized.as_ref().is_some_and(|z| (z.w, z.he, z.lw, z.lh) == (w, h, lw, lh)) { return can; }
        self.sized = None; // lets go of the old set, everywhere, before making the new one
        self.groups.clear();
        for i in [tC, tD, tE, tG, tH, tSh] { self.slots[i] = None; }
        let gpu = &self.gpu;
        let t = |w, h, f, wrap| gpu.tex(w, h, 1, f, wrap);
        self.sized = Some(Sized {
            g: t(w, h, HF, Wrap::Clamp), sh: t(w, h, RG8, Wrap::ClampNear), c: t(lw, lh, HF, Wrap::ClampNear), d: t(lw, lh, R16, Wrap::Clamp), h: [0; 2].map(|_| t(w, h, HF, Wrap::Clamp)), e: [0; 2].map(|_| t(w, h, HF, Wrap::Clamp)),
            l: t(w, h, put_together(self.format), Wrap::Clamp), ds: t(w, h, DS, Wrap::Clamp).view, w, he: h, lw, lh,
        });
        self.reset = true;
        can
    }

    fn rand(&mut self) -> f64 { self.dice = self.dice * 16807 % 2147483647; self.dice as f64 / 2147483647.0 }

    /// Shooting stars: a short streak every quarter minute or so.
    fn meteor(&mut self, dt: f64, yaw: f64, night: f64) {
        if self.met.p == 0.0 {
            self.met.a[3] = 0.0;
            self.met.t -= dt;
            if self.met.t > 0.0 || night < 0.7 { return; }
            let (az, el) = (yaw + (self.rand() - 0.5) * 1.1, 0.22 + self.rand() * 0.6);
            let d = if self.rand() < 0.5 { -1.0 } else { 1.0 };
            let sl = -0.25 - self.rand() * 0.5;
            self.met.p = 1e-3;
            self.met.t = 9.0 + self.rand() * 14.0;
            self.met.o = [az, el, d * sl.cos(), sl.sin(), 0.6 + self.rand() * 0.4];
        }
        let m = &mut self.met;
        m.p += dt / 0.8;
        if m.p >= 1.0 { m.p = 0.0; m.a[3] = 0.0; return; }
        let [az, el, vx, vy, b] = m.o;
        let at = |q: f64, w: f64| { let (a, e) = (az + vx * q, el + vy * q); [a.sin() * e.cos(), e.sin(), -a.cos() * e.cos(), w] };
        let h = m.p * 0.42;
        m.a = at(h, b * (PI * m.p).sin());
        m.b = at((h - 0.26).max(0.0), 0.0);
    }

    /// Up to five squalls, drifting with the clouds. `tx`: half the width of the view at distance 1, so they form inside
    /// the picture on any screen. Fills in g and returns the brightest lightning flash.
    fn squalls(&mut self, dt: f64, yaw: f64, cam: [f64; 3], wx: f64, wz: f64, tx: f64, lift: f64, g: &mut Globals) -> f64 {
        let (mut any, mut fl) = (0.0f64, 0.0f64);
        let want = [0, 3, 5][self.s.squalls.min(2)];
        let fresh = self.cells.iter().all(|c| c.life == 0.0);
        let (fx, fz) = (yaw.sin(), -yaw.cos());
        let near = (1.2 * (cam[1] - lift) / (-self.s.pitch).max(0.2).tan()).max(4.8).min(13.0);
        let at = |c: &Cell| { let (x, z) = (c.x + wx - cam[0], c.z + wz - cam[2]); [x * fx + z * fz, z * fx - x * fz] }; // how far ahead, how far to the right
        for i in 0..5 {
            let mut c = self.cells[i];
            if c.life > 0.0 {
                c.age += dt;
                let [a, b] = at(&c);
                let out = a < 2.2 || a > 26.0 || b.abs() > a * tx + 1.6;
                c.u = if out { c.u + dt } else { 0.0 };
                c.k = (c.k + if c.u > 1.5 { -dt / 4.0 } else { dt / 4.0 }).clamp(0.0, 1.0); // left behind or out of sight: make way for one that can be seen
                if i >= want { c.age = c.age.max(c.life - 9.0); }
                if c.age >= c.life || (c.u > 1.5 && c.k <= 0.0) { c.life = 0.0; }
                self.cells[i] = c;
            }
            if c.life == 0.0 && i < want {
                let d = near + if i % 2 == 1 { 3.5 + self.rand() * 4.5 } else { self.rand() * 2.6 };
                let others: Vec<f64> = self.cells.iter().enumerate().filter(|(j, q)| *j != i && q.life > 0.0).map(|(_, q)| { let [a, b] = at(q); b / a.max(1.0) }).collect();
                let (mut o, mut best) = (0.0, -1.0);
                for _ in 0..8 { // keep them side by side rather than one behind another
                    let v = (self.rand() * 2.0 - 1.0) * tx * 0.74;
                    let gap = others.iter().fold(9.0f64, |m, q| m.min((q - v).abs()));
                    if gap > best { best = gap; o = v * d; }
                }
                let (k, m, bl) = (0.42 + self.rand() * 0.22, (self.rand() - 0.5) * 1.1, d.hypot(o)); // rain slants towards us, so the curtain stays in sight
                let (px, pz) = (fx * d - fz * o, fz * d + fx * o);
                c = Cell {
                    ox: 0.62 * px / bl, oz: 0.62 * pz / bl, lx: k * (m.cos() * px - m.sin() * pz) / bl, lz: k * (m.cos() * pz + m.sin() * px) / bl, x: cam[0] + px - wx, z: cam[2] + pz - wz,
                    r: 0.72 + self.rand() * 0.42, age: if fresh { 4.0 } else { 0.0 }, life: 80.0 + self.rand() * 60.0, seed: self.rand() * 7.0, k: 1.0, b: c.b, ..Default::default()
                };
            }
            let on = c.life > 0.0;
            let (a, life) = (c.age, c.life);
            let cl = if on { ss(0.0, 10.0, a) * (1.0 - ss(life - 11.0, life, a)) * c.k } else { 0.0 };
            let rain = if on { ss(4.0, 11.0, a) * (1.0 - ss(life - 18.0, life - 8.0, a)) * c.k } else { 0.0 };
            c.f *= (-dt * 7.0).exp();
            if c.p > 0.0 { c.p -= dt; if c.p <= 0.0 { c.f = 0.8; } }
            fl = fl.max(c.f);
            any = any.max(cl);
            let r = if c.r == 0.0 { 1.0 } else { c.r };
            let reach = r * 0.72 + 0.36;
            g.uSq[i] = f([c.x + wx, c.z + wz, r, rain]);
            g.uSl[i] = f([c.lx, c.lz, c.ox * reach, c.oz * reach]);
            g.uSr[i] = f([reach, cl, c.f, c.seed]);
            self.cells[i] = c;
        }
        if dt > 0.0 && !self.calm {
            self.bolt -= dt;
            if self.bolt < 0.0 { // one soft double flash, seconds apart
                self.bolt = if self.s.squalls > 1 { 4.0 } else { 8.0 } + self.rand() * 8.0;
                let k: Vec<usize> = (0..5).filter(|&i| g.uSq[i][3] > 0.7).collect();
                if !k.is_empty() { let i = k[(self.rand() * k.len() as f64) as usize]; let b = self.rand() * 9.0; let c = &mut self.cells[i]; c.f = 1.0; c.p = 0.34; c.b = b; }
            }
        }
        g.uSquall = any as f32;
        g.uFlash = fl as f32;
        fl
    }

    /// The bind group for a pipe; `variant` tells apart the textures that swap from frame to frame.
    fn group(&mut self, pipe: fn(&Pipes) -> &Pipe, variant: usize) -> Option<BindGroup> {
        let p = pipe(&self.pipes);
        self.groups.entry((p.prog, variant)).or_insert_with(|| self.gpu.group(p, &self.slots)).clone()
    }
    fn full(&mut self, e: &mut CommandEncoder, pipe: fn(&Pipes) -> &Pipe, variant: usize, views: &[&TextureView], g: &Globals) {
        let (b, at) = (self.group(pipe, variant), self.gpu.globals(g));
        let mut r = self.gpu.pass(e, views, true, None, None);
        self.gpu.bind(&mut r, pipe(&self.pipes), at, 0, &b);
        r.draw(0..3, 0..1);
    }

    /// Moves time on by dt seconds, unless paused, and draws the result.
    pub fn render(&mut self, target: &TextureView, dt: f64) {
        let (since, dt) = (dt, if self.paused { 0.0 } else { dt });
        let z = self.sized.take().expect("call resize before render");
        let t = self.s.t;
        let look_h = |t: f64| 0.35 * (t * 0.011).sin(); // slow, wandering heading
        let (s, ease) = (&mut self.s, 1.0 - (-since * 6.0).exp());
        s.t += dt;
        for (a, b) in self.look.iter_mut().zip([s.yaw, s.pitch, s.alt, s.course, if self.paused { s.push } else { s.pace }, s.base]) { *a += (b - *a) * ease; }
        let (heading, way) = (look_h(s.t) + self.look[3], since * 0.085 * self.look[4]);
        s.cz -= way * heading.cos();
        s.cx += way * heading.sin();
        let s = self.s;
        let (yaw, pit, roll) = (self.look[0] + heading, self.look[1] + 0.015 * (t * 0.09).sin(), 0.018 * (t * 0.061).sin());
        let fw = [yaw.sin() * pit.cos(), pit.sin(), -yaw.cos() * pit.cos()];
        let r0 = [yaw.cos(), 0.0, yaw.sin()];
        let u0 = [r0[1] * fw[2] - r0[2] * fw[1], r0[2] * fw[0] - r0[0] * fw[2], r0[0] * fw[1] - r0[1] * fw[0]];
        let (cr, sr) = (roll.cos(), roll.sin());
        let ur: [f64; 3] = std::array::from_fn(|i| r0[i] * cr + u0[i] * sr);
        let uu: [f64; 3] = std::array::from_fn(|i| u0[i] * cr - r0[i] * sr);
        let aspect = self.view[0] / self.view[1];
        let ty = if aspect > 1.0 { 0.50 } else { (0.50 / aspect.sqrt()).min(0.72) };
        let tan = [ty * aspect, ty];
        let cam = [s.cx, self.look[2] + 0.08 * (t * 0.05).sin(), s.cz];
        let l = light(s.hour);
        let lift = self.look[5] - State::BASE;
        let (wx, wz, hn) = (t * 0.021, t * 0.009, (s.hour + 12.0) % 24.0);
        let late = ss(9.5, 13.2, hn) * (1.0 - ss(16.0, 17.4, hn));
        self.meteor(dt, yaw, l.dark);
        let mut v = Globals::zeroed();
        let flash = self.squalls(dt, yaw, cam, wx, wz, tan[0], lift, &mut v);
        let (w, h, can) = (z.w, z.he, target.texture()); // a picture to keep may be larger than the surface
        let res = |w: u32, h: u32| [w as f32, h as f32];
        v = Globals {
            uCam: f(cam), uR: f(ur), uU: f(uu), uF: f(fw), uMoon: f(l.moon), uSid: (s.hour / 24.0 * 2.0 * PI) as f32, uDark: l.dark as f32, uMa: f(self.met.a), uMb: f(self.met.b), uTan: f(tan), uL: f(l.l), uSunD: f(l.l), uSun: f(l.sun), uLit: f(l.lit),
            uShade: f(l.shade), uBase: f(l.base), uHaze: f(l.haze), uZen: f(l.zen), uHor: f(l.hor), uGlow: l.glow as f32, uNight: l.night as f32, uW1: f([wx % WP, wz % WP]), uW2: f([wx * 0.93, wz * 0.93]), uT: t as f32,
            uCover: ((s.cover - 0.5) * if s.cover < 0.5 { 0.62 } else { 0.3 }) as f32, uFrame: (self.frame % 1024) as f32, uShC: self.sh_at, uCan: res(can.width(), can.height()), uLate: late as f32, uLamp: (ss(0.08, 0.55, l.night) * (1.0 - 0.35 * late)) as f32,
            uRes: res(w, h), uBrush: Q[self.level].brush as f32, uLift: lift as f32, ..v
        };

        // the first frame after a while out of sight: the sun has moved, so the shadows cannot wait their turn
        let moved = since == 0.0 && self.prev.is_some_and(|p| (p.0.uSid - v.uSid).abs() > 0.01);
        let (mut enc, full, step) = (self.gpu.encoder(), self.reset || moved, self.frame % 4);
        let e = &mut enc;
        // weather and cloud shadows: a quarter of the shadow map each frame, swapped in when whole
        if full || step == 0 {
            let tx = 48.0 / SHN as f64;
            let slant = |i: usize| 0.5 * lift * l.l[i] / l.l[1].max(0.2); // where the light that meets the clouds, when they are higher, would reach the sea
            self.sh_next = Some(Globals { uShC: [cam[0] + yaw.sin() * 15.0 - slant(0), cam[2] - yaw.cos() * 15.0 - slant(2)].map(|v| (round(v / tx) * tx) as f32), ..v });
            let to = self.slots[tW].clone().unwrap();
            self.full(e, |p| &p.wx, 0, &[&to.view], &v);
        }
        if let Some(g) = self.sh_next {
            let back = 1 - self.sh_front;
            if full {
                let to = self.shadows[back].view.clone();
                self.full(e, |p| &p.shadow, 0, &[&to], &g);
            } else { // drawn on its own and copied over, so that the other quarters stay out of the GPU's working memory
                let to = self.quarter.clone();
                self.full(e, |p| &p.shadow, 0, &[&to.view], &Globals { uShC: [g.uShC[0], g.uShC[1] + step as f32 * 12.0], ..g });
                e.copy_texture_to_texture(to.tex.as_image_copy(), TexelCopyTextureInfo { origin: Origin3d { x: 0, y: step * SHN / 4, z: 0 }, ..self.shadows[back].tex.as_image_copy() }, to.tex.size());
            }
            if full || step == 3 { self.sh_front = back; self.sh_at = g.uShC; if full { self.sh_next = None; } }
        }
        v.uShC = self.sh_at;
        let front = self.sh_front;
        self.slots[tS] = Some(self.shadows[front].clone());
        let jitter = |i: u32| f([halton(i % 16 + 1, 2), halton(i % 16 + 1, 3)]);
        let thrift = self.thrift || self.less;
        let keep = thrift && !full && self.frame % 2 == 1;
        let (jit, jit_c) = (jitter(self.frame), jitter(if thrift { self.frame / 2 } else { self.frame }));
        if !keep { self.full(e, |p| &p.cloud, front, &[&z.c.view, &z.d.view], &Globals { uRes: res(z.lw, z.lh), uJit: jit_c, ..v }); }

        self.slots[tC] = Some(z.c.clone());
        self.slots[tSh] = Some(z.sh.clone());
        let ground = Globals { uJit: jit, uLow: res(z.lw, z.lh), ..v };
        {
            let (b, at) = (self.group(|p| &p.ground, front), self.gpu.globals(&ground));
            let mut r = self.gpu.pass(e, &[&z.g.view, &z.sh.view], true, None, Some((&z.ds, true)));
            self.gpu.bind(&mut r, &self.pipes.ground, at, 0, &b);
            r.draw(0..3, 0..1);
        }
        self.draw_trees(e, &z, &ground, cam, fw, ur, uu, tan);

        let a = (self.frame & 1) as usize;
        let (p, pwx, pwz) = self.prev.unwrap_or((v, wx, wz));
        let reuse = Globals { pCam: p.uCam, pR: p.uR, pU: p.uU, pF: p.uF, pTan: p.uTan, uLow: res(z.lw, z.lh), uJit: jit, uJitC: jit_c, uKeep: keep as i32 as f32, uMove: f([wx - pwx, wz - pwz]), uReset: self.reset as i32 as f32, ..v };
        self.slots[tD] = Some(z.d.clone());
        self.slots[tH] = Some(z.h[1 - a].clone());
        self.slots[tG] = Some(z.g.clone());
        self.slots[tE] = Some(z.e[1 - a].clone());
        self.full(e, |p| &p.resolve, a, &[&z.h[a].view, &z.e[a].view, &z.l.view], &reuse); // sharpens the clouds and the ground, and puts them together
        self.slots[tC] = Some(z.h[a].clone());
        self.slots[tE] = Some(z.e[a].clone());
        self.slots[tG] = Some(z.l.clone());

        // everything from here on goes straight to the screen, in one pass
        let mut lamps = 0;
        let mut top = v;
        if l.night > 0.05 { // the nearest lighthouse beams
            let mut near: Vec<[f64; 4]> = self.houses.iter().filter_map(|h| {
                let (x, y) = (h[0] + TP * round((cam[0] - h[0]) / TP), h[1] + TP * round((cam[2] - h[1]) / TP));
                ((x - cam[0]) * fw[0] + (y - cam[2]) * fw[2] > -3.0).then(|| [x, y, h[2] % 6.2831853, (x - cam[0]).hypot(y - cam[2])])
            }).collect();
            near.sort_by(|a, b| a[3].total_cmp(&b[3]));
            lamps = near.len().min(8);
            for (o, h) in top.uLh.iter_mut().zip(&near) { *o = f([h[0], h[1], h[2], 1.0]); }
        }
        if flash > 0.03 {
            let i = (0..5).fold(0, |m, k| if self.cells[k].f > self.cells[m].f { k } else { m });
            let (c, q) = (self.cells[i], top.uSq[i]);
            top.uB = f([q[0] as f64 - c.lx * 0.8, q[1] as f64 - c.lz * 0.8, c.f, if c.b == 0.0 { 1.0 } else { c.b }]);
        }
        let wrap = |v: f64, c: f64, r: f64| c + ((v - c + r) % (2.0 * r) + 2.0 * r) % (2.0 * r) - r;
        for (i, b) in self.flocks.iter_mut().enumerate() { // birds: six loose flocks gliding between the camera and the clouds
            let an = b[3] + (t * 0.05 + i as f64).sin() * 0.6;
            b[0] += an.sin() * dt * 0.05;
            b[1] += an.cos() * dt * 0.05;
            top.uK[i] = f([wrap(b[0], cam[0] + yaw.sin() * 2.6, 3.0), cam[1] + b[2], wrap(b[1], cam[2] - yaw.cos() * 2.6, 3.0), 0.015]);
            top.uKd[i] = f([an.sin(), an.cos(), 0.0, 0.0]);
        }
        let groups = [self.group(|p| &p.paint, 0), self.group(|p| &p.beam, a), self.group(|p| &p.light, a), self.group(|p| &p.bolt, a), self.group(|p| &p.bird, a)];
        let (at, p) = (self.gpu.globals(&top), &self.pipes);
        {
            let mut r = self.gpu.pass(e, &[target], true, None, None);
            self.gpu.bind(&mut r, &p.paint, at, 0, &groups[0]);
            r.draw(0..3, 0..1);
            if lamps > 0 { self.gpu.bind(&mut r, &p.beam, at, 0, &groups[1]); r.draw(0..6, 0..lamps as u32 * 2); }
            if l.night > 0.05 { self.gpu.bind(&mut r, &p.light, at, 0, &groups[2]); r.set_vertex_buffer(0, self.lights.slice(..)); r.draw(0..4, 0..self.n_lights); }
            if flash > 0.03 { self.gpu.bind(&mut r, &p.bolt, at, 0, &groups[3]); r.draw(0..156, 0..3); }
            self.gpu.bind(&mut r, &p.bird, at, 0, &groups[4]);
            r.draw(0..18, 0..54);
        }
        self.gpu.submit(enc);
        self.prev = Some((v, wx, wz));
        self.reset = false;
        self.frame += 1;
        self.sized = Some(z);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_trees(&mut self, e: &mut CommandEncoder, z: &Sized, g: &Globals, cam: [f64; 3], fw: [f64; 3], ur: [f64; 3], uu: [f64; 3], tan: [f64; 2]) {
        struct Seen { at: u32, layer: usize, n: u32, d: f64, u: PerDraw }
        let mut seen: Vec<Seen> = vec![];
        for c in &self.chunks {
            let (x, y) = (c.x + TP * round((cam[0] - c.x) / TP), c.z + TP * round((cam[2] - c.z) / TP));
            let (dx, dz, r, [near, far]) = (x - cam[0], y - cam[2], c.r + 0.4, THIN[c.layer]);
            let d = (dx.hypot(dz) - r).max(0.0).hypot(cam[1] - 0.6);
            let on = |a: [f64; 3]| dx * a[0] - cam[1] * a[1] + dz * a[2];
            let (front, side, up) = (on(fw), on(ur).abs(), on(uu).abs());
            let keep = near - d / far;
            if keep <= 0.0 || front < -r || side > front.max(0.0) * tan[0] + r * 1f64.hypot(tan[0]) || up > front.max(0.0) * tan[1] + r * 1f64.hypot(tan[1]) { continue; }
            let u = PerDraw { uOff: f([x - c.x, y - c.z]), uCnt: c.n as f32, uRng: f(THIN[c.layer]), uSeg: if d > 9.5 { 4 } else { 6 }, ..PerDraw::zeroed() };
            seen.push(Seen { at: c.at, layer: c.layer, n: (c.n as f64 * (keep + 0.12).min(1.0)).ceil() as u32, d, u });
        }
        seen.sort_by(|a, b| a.d.total_cmp(&b.d));
        let groups = [self.group(|p| &p.treeshade, 0), self.group(|p| &p.tree, 0)];
        let at = self.gpu.globals(g);
        let offs: Vec<u32> = seen.iter().map(|c| self.gpu.per_draw(&c.u)).collect();
        let mut r = self.gpu.pass(e, &[&z.g.view], false, None, Some((&z.ds, false)));
        for cast in [true, false] { // cast shadows first, each pixel darkened once, then the crowns
            let (p, b) = if cast { (&self.pipes.treeshade, &groups[0]) } else { (&self.pipes.tree, &groups[1]) };
            self.gpu.bind(&mut r, p, at, 0, b);
            for (c, &o) in seen.iter().zip(&offs) {
                if cast && (c.d > 11.0 || c.layer == 1) { continue; }
                r.set_bind_group(0, &self.gpu.ugroup, &[at, o]);
                r.set_vertex_buffer(0, self.trees.slice(c.at as u64 * 16..)); // plants are numbered from the start of their square
                r.draw(0..if !cast && c.layer == 0 && c.d < 6.6 { 108 } else { c.u.uSeg as u32 * 9 }, 0..c.n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PHONE: [f64; 3] = [1080.0 / 2.625, 2400.0 / 2.625, 2.625];

    #[test]
    fn a_whole_share_is_what_it_has_by_itself() {
        // drawn and surface for low, medium, high and ultra, as before there were shares
        let sizes = [([520, 1155], [520, 1155]), ([704, 1563], [704, 1563]), ([823, 1829], [823, 1829]), ([823, 1829], [823, 1829])];
        for (q, (drawn, can)) in Q.iter().zip(sizes) { assert_eq!(fit(q.px, PHONE, 1.0, false), Fit { drawn, can, less: false }); }
    }
    #[test]
    fn a_smaller_share_draws_fewer_pixels() {
        let whole = fit(1.1e6, PHONE, 1.0, false);
        let mut last = whole.drawn;
        for share in [0.9, 0.7, 0.5, 0.4, 0.2] {
            let f = fit(1.1e6, PHONE, share, false);
            assert!(f.less && f.drawn[0] < last[0] && f.drawn[1] < last[1], "{share}: {f:?}");
            assert_eq!(f.can, if share < 0.5 { f.drawn } else { whole.can });
            last = f.drawn;
        }
    }
    #[test]
    fn native_is_a_share_of_the_window() {
        for q in &Q { assert_eq!(fit(q.px, PHONE, 1.0, true), Fit { drawn: [1080, 2400], can: [1080, 2400], less: false }); }
        assert_eq!(fit(1.1e6, PHONE, 0.75, true), Fit { drawn: [810, 1800], can: [810, 1800], less: false });
        assert_eq!(fit(1.1e6, PHONE, 0.4, true), Fit { drawn: [432, 960], can: [432, 960], less: true });
    }
}
