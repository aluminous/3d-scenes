//! The sea: a shallow-water solver in the cove, wind waves everywhere, foam, caustics and marks in the sand.

use crate::frame::{Frame, LAP, SWELLS};
use crate::gfx::*;
use crate::noise::{Rng, smooth};
use crate::shared::Shared;
use crate::terrain::*;
use crate::wgsl::wgsl;
use glam::{Vec2, vec2, vec4};
use wgpu::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterQuality {
    /// Solver cells along each side.
    pub sim: u32,
    pub fft: u32,
    pub caustic: u32,
}

const SLOTS: u64 = 16;
/// The window of sand that takes marks: cells across and along, and cells to a metre.
const MARKS: (u32, u32, u32) = (3072, 1280, 48);
/// Marks fade a slice at a time, one a frame.
const SLICES: u32 = 32;
/// The larger patches of wind waves hold long waves only: this many lines on either side of the first are not zero.
const LINES: u32 = 13;

/// The same window for the shaders that press into it and draw it.
pub fn marks_consts() -> String {
    let (w, h, per_m) = MARKS;
    format!("const MARK_W = {w}u; const MARK_H = {h}u; const MARK_PER_M = {per_m}.0; const MARK_MIN = vec2f(-32.0, -2.6);")
}
const TILES: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
struct Step {
    t: f32,
    dt: f32,
    brush: [f32; 2],
    pos: [f32; 2],
    vel: [f32; 2],
}

/// Something pushing the water about.
#[derive(Clone, Copy, Default, Debug)]
pub struct Brush {
    pub amount: f32,
    pub radius: f32,
    pub pos: Vec2,
    pub vel: Vec2,
}

/// A dent in the sand.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub pos: Vec2,
    pub dir: Vec2,
    /// 0 for a bare foot.
    pub radius: f32,
    pub depth: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
struct PressData {
    pos: [f32; 2],
    dir: [f32; 2],
    depth: f32,
    radius: f32,
    row: u32,
    pad: u32,
}

pub struct Water {
    q: WaterQuality,
    pub surf: Tex,
    pub slope: Tex,
    pub foam: [Tex; 2],
    pub drift: [Tex; 2],
    pub disp: Tex,
    pub wave: Tex,
    pub caustic: Tex,
    pub marks: Buffer,
    bins: Buffer,
    steps: Buffer,
    presses: Buffer,
    p_start: ComputePipeline,
    p_momentum: ComputePipeline,
    p_continuity: ComputePipeline,
    p_surface: ComputePipeline,
    p_foam: ComputePipeline,
    p_init: ComputePipeline,
    p_time: ComputePipeline,
    p_fft: ComputePipeline,
    p_out: ComputePipeline,
    p_splat: ComputePipeline,
    p_resolve: ComputePipeline,
    p_press: ComputePipeline,
    p_fade: ComputePipeline,
    b_ab: BindGroup,
    b_ba: BindGroup,
    b_surface: BindGroup,
    b_foam: [BindGroup; 2],
    b_fft: BindGroup,
    b_out: BindGroup,
    b_splat: BindGroup,
    b_resolve: BindGroup,
    b_sand: BindGroup,
    m_disp: Vec<(BindGroup, [u32; 3])>,
    m_wave: Vec<(BindGroup, [u32; 3])>,
    m_caustic: Vec<(BindGroup, [u32; 3])>,
    /// Which foam texture was written last.
    pub now: usize,
    clock: f64,
    started: bool,
    /// Whether there have been marks in the sand yet.
    marked: bool,
    /// Wind that the waves were last raised for.
    wind: f32,
    slot: u64,
    pub brush: Brush,
    pub pending: Vec<Press>,
    frame: u32,
}

impl Water {
    /// The longest time one step of the solver may cover.
    fn stride(&self) -> f32 {
        if self.q.sim > 400 { 1.0 / 120.0 } else { 1.0 / 60.0 }
    }

    /// The longest frame the solver can keep up with.
    pub fn longest(&self) -> f32 {
        self.stride() * 4.0
    }

    pub fn new(g: &Gfx, s: &Shared, mips: &MipGen, terrain: &Terrain, q: WaterQuality) -> Self {
        let n = q.sim;
        let l0 = &s.layout;
        let f32x4 = TextureFormat::Rgba32Float;
        let bed = g.tex("sea bed", n, n, TextureFormat::Rg32Float, TEX | TextureUsages::COPY_DST);
        g.upload(&bed.t, &bed_map(terrain, n as usize), n * 8);
        let state = [0, 1].map(|_| g.tex("water state", n, n, f32x4, STORE));
        let sim = |label| g.tex(label, n, n, HDR, STORE);
        let surf = sim("water surface");
        let slope = sim("water slope");
        let foam = [sim("foam"), sim("foam")];
        let drift = [sim("drift"), sim("drift")];

        // solver
        let steps = g.buffer("solver steps", 256 * SLOTS, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let l = g.layout(CS, &[B::UniDyn, B::TexNf, B::TexNf, B::Out(f32x4)]);
        let m = g.shader("solver", &[wgsl!("common"), wgsl!("swe")]);
        let pipe = |e| g.compute(e, &[l0, &l], &m, e);
        let (p_start, p_momentum, p_continuity) = (pipe("cs_start"), pipe("cs_momentum"), pipe("cs_continuity"));
        let size = std::mem::size_of::<Step>() as u64;
        let go = |a: &Tex, b: &Tex| g.bind("solver", &l, &[R::Win(&steps, size), R::V(&bed.v), R::V(&a.v), R::V(&b.v)]);
        let (b_ab, b_ba) = (go(&state[0], &state[1]), go(&state[1], &state[0]));

        // surface and foam
        let m = g.shader("surf", &[wgsl!("common"), wgsl!("surf")]);
        let ls = g.layout(CS, &[B::TexNf, B::TexNf, B::Out(HDR)]);
        let lf = g.layout(CS, &[B::TexNf, B::TexNf, B::Tex, B::Tex, B::Tex, B::Out(HDR), B::Out(HDR), B::Out(HDR)]);
        let p_surface = g.compute("water surface", &[l0, &ls], &m, "cs_surface");
        let p_foam = g.compute("foam", &[l0, &lf], &m, "cs_foam");
        let b_surface = g.bind("surface", &ls, &[R::V(&bed.v), R::V(&state[0].v), R::V(&surf.v)]);
        let b_foam = [0, 1].map(|k| {
            g.bind(
                "foam",
                &lf,
                &[
                    R::V(&bed.v),
                    R::V(&state[0].v),
                    R::V(&surf.v),
                    R::V(&foam[1 - k].v),
                    R::V(&drift[1 - k].v),
                    R::V(&slope.v),
                    R::V(&foam[k].v),
                    R::V(&drift[k].v),
                ],
            )
        });

        // wind waves
        let k = q.fft;
        let arr = |label| {
            g.tex_full(
                label,
                Extent3d { width: k, height: k, depth_or_array_layers: TILES },
                k.ilog2() + 1,
                HDR,
                STORE,
                TextureDimension::D2,
            )
        };
        let disp = arr("wave displacement");
        let wave = arr("wave slope");
        let bytes = (k * k * TILES * 16) as u64;
        let h0 = g.buffer("wave spectrum", bytes, BufferUsages::STORAGE);
        let data = g.buffer("wave lines", bytes, BufferUsages::STORAGE);
        let fft_params = g.buffer("wave patches", 256 * 6, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        for i in 0..6 {
            let (_, first) = lines(i, k);
            g.queue.write_buffer(&fft_params, i as u64 * 256, bytemuck::cast_slice(&[i / 2, i % 2, first, 0]));
        }
        let consts = format!("const N = {k}u; const HALF = {}u; const LOG = {}u;", k / 2, k.ilog2());
        let m = g.shader("fft", &[wgsl!("common"), &consts, wgsl!("fft")]);
        let lw = g.layout(CS, &[B::Rw, B::Rw, B::UniDyn]);
        let pipe = |e| g.compute(e, &[l0, &lw], &m, e);
        let (p_init, p_time, p_fft) = (pipe("cs_init"), pipe("cs_time"), pipe("cs_fft"));
        let b_fft = g.bind("waves", &lw, &[R::B(&h0), R::B(&data), R::Win(&fft_params, 16)]);
        let m = g.shader("fft out", &[wgsl!("common"), &consts, wgsl!("fft_out")]);
        let lo = g.layout(CS, &[B::Buf, B::OutArr(HDR), B::OutArr(HDR)]);
        let p_out = g.compute("waves out", &[l0, &lo], &m, "main");
        let b_out = g.bind("waves out", &lo, &[R::B(&data), R::V(&disp.mip_arr(0)), R::V(&wave.mip_arr(0))]);
        let (m_disp, m_wave) = (mips.prepare(g, &disp), mips.prepare(g, &wave));

        // caustics
        let c = q.caustic;
        let caustic =
            g.tex_full("caustics", Extent3d { width: c, height: c, depth_or_array_layers: 1 }, 5, HDR, STORE, TextureDimension::D2);
        let bins = g.buffer("photon bins", (c * c * 4) as u64, BufferUsages::STORAGE | BufferUsages::COPY_DST);
        let consts = format!("const M = {c}u;");
        let m = g.shader("caustics", &[wgsl!("common"), &consts, wgsl!("caustics")]);
        let lc = g.layout(CS, &[B::TexArr, B::Rw]);
        let lr = g.layout(CS, &[B::Buf, B::OutArr(HDR)]);
        let p_splat = g.compute("photons", &[l0, &lc], &m, "cs_splat");
        let p_resolve = g.compute("caustics", &[l0, &lr], &m, "cs_resolve");
        let b_splat = g.bind("photons", &lc, &[R::V(&wave.array()), R::B(&bins)]);
        let b_resolve = g.bind("caustics", &lr, &[R::B(&bins), R::V(&caustic.mip_arr(0))]);
        let m_caustic = mips.prepare(g, &caustic);

        // sand
        let marks = g.buffer("footprints", MARKS.0 as u64 * MARKS.1 as u64 * 4, BufferUsages::STORAGE);
        let presses = g.buffer("presses", 256 * SLOTS, BufferUsages::UNIFORM | BufferUsages::COPY_DST);
        let m = g.shader("sand", &[wgsl!("common"), &marks_consts(), wgsl!("sand")]);
        let lp = g.layout(CS, &[B::UniDyn, B::Rw, B::Tex]);
        let p_press = g.compute("press", &[l0, &lp], &m, "cs_press");
        let p_fade = g.compute("fade marks", &[l0, &lp], &m, "cs_fade");
        let b_sand = g.bind("sand", &lp, &[R::Win(&presses, std::mem::size_of::<PressData>() as u64), R::B(&marks), R::V(&surf.v)]);
        Self {
            q,
            surf,
            slope,
            foam,
            drift,
            disp,
            wave,
            caustic,
            marks,
            bins,
            steps,
            presses,
            p_start,
            p_momentum,
            p_continuity,
            p_surface,
            p_foam,
            p_init,
            p_time,
            p_fft,
            p_out,
            p_splat,
            p_resolve,
            p_press,
            p_fade,
            b_ab,
            b_ba,
            b_surface,
            b_foam,
            b_fft,
            b_out,
            b_splat,
            b_resolve,
            b_sand,
            m_disp,
            m_wave,
            m_caustic,
            now: 0,
            clock: 0.0,
            started: false,
            marked: false,
            wind: -1.0,
            slot: 0,
            brush: Brush::default(),
            pending: vec![],
            frame: 0,
        }
    }

    /// Incoming swell: a few long waves close in period, so they arrive in sets.
    pub fn swell(f: &mut Frame, height: f32) {
        const PERIOD: [f32; SWELLS] = [8.7, 7.8, 7.1, 6.3, 5.6, 4.6];
        // spread over a wide enough fan that crests are short and rise in peaks
        const SHARE: [f32; SWELLS] = [0.50, 1.0, 0.95, 0.62, 0.52, 0.30];
        const ANGLE: [f32; SWELLS] = [2.0, 17.0, -16.0, 31.0, -29.0, 6.0];
        let mut r = Rng::new(4);
        // significant height is four times the standard deviation
        let rms = (SHARE.iter().map(|a| a * a * 0.5).sum::<f32>()).sqrt();
        for i in 0..SWELLS {
            // a whole number of times in a lap of the clock
            let w = std::f32::consts::TAU * (LAP as f32 / PERIOD[i]).round() / LAP as f32;
            let k = w / (9.81 * OFFSHORE).sqrt();
            let a = ANGLE[i].to_radians();
            let d = vec2(a.sin(), a.cos());
            f.swell[i * 2] = vec4(d.x * k, d.y * k, w, SHARE[i] / rms * height * 0.25);
            f.swell[i * 2 + 1] = vec4(r.f() * std::f32::consts::TAU, d.x, d.y, 0.0);
        }
    }

    fn write_step(&mut self, g: &Gfx, dt: f32) -> u32 {
        self.clock += dt as f64;
        let b = self.brush;
        let s = Step { t: self.clock as f32, dt, brush: [b.amount * dt * 60.0, b.radius.max(0.1)], pos: b.pos.into(), vel: b.vel.into() };
        let at = (self.slot % SLOTS) * 256;
        self.slot += 1;
        g.queue.write_buffer(&self.steps, at, bytemuck::bytes_of(&s));
        at as u32
    }

    /// Take `count` steps of `dt` seconds.
    fn solve(&mut self, g: &Gfx, s: &Shared, enc: &mut CommandEncoder, count: u32, dt: f32) {
        let n = self.q.sim.div_ceil(8);
        let at: Vec<u32> = (0..count).map(|_| self.write_step(g, dt)).collect();
        let mut pass = compute_pass(enc, "solver");
        pass.set_bind_group(0, &s.bind, &[]);
        if !self.started {
            self.started = true;
            pass.set_pipeline(&self.p_start);
            pass.set_bind_group(1, &self.b_ba, &[at[0]]);
            pass.dispatch_workgroups(n, n, 1);
        }
        for a in at {
            pass.set_pipeline(&self.p_momentum);
            pass.set_bind_group(1, &self.b_ab, &[a]);
            pass.dispatch_workgroups(n, n, 1);
            pass.set_pipeline(&self.p_continuity);
            pass.set_bind_group(1, &self.b_ba, &[a]);
            pass.dispatch_workgroups(n, n, 1);
        }
    }

    fn surface(&mut self, s: &Shared, enc: &mut CommandEncoder) {
        let n = self.q.sim.div_ceil(8);
        self.now ^= 1;
        let mut pass = compute_pass(enc, "foam");
        pass.set_bind_group(0, &s.bind, &[]);
        pass.set_pipeline(&self.p_surface);
        pass.set_bind_group(1, &self.b_surface, &[]);
        pass.dispatch_workgroups(n, n, 1);
        pass.set_pipeline(&self.p_foam);
        pass.set_bind_group(1, &self.b_foam[self.now], &[]);
        pass.dispatch_workgroups(n, n, 1);
    }

    /// Run the solver alone for a while. Returns after submitting the work.
    pub fn warm(&mut self, g: &Gfx, s: &Shared, f: &mut Frame, seconds: f32) {
        let per = 4;
        let dt = self.stride();
        let rounds = (seconds / (dt * per as f32)).ceil() as u32;
        let keep = f.misc.y;
        f.misc.y = dt * per as f32;
        for _ in 0..rounds {
            f.cam.w = self.clock as f32;
            g.queue.write_buffer(&s.frame, 0, bytemuck::bytes_of(f));
            let mut enc = g.device.create_command_encoder(&Default::default());
            self.solve(g, s, &mut enc, per, dt);
            self.surface(s, &mut enc);
            g.queue.submit([enc.finish()]);
        }
        f.misc.y = keep;
    }

    /// Start the clock over, a lap back.
    pub fn lap(&mut self) {
        self.clock -= LAP;
    }

    /// Time the scene clock should show to agree with the solver.
    pub fn clock(&self) -> f64 {
        self.clock
    }

    pub fn update(&mut self, g: &Gfx, s: &Shared, mips: &MipGen, enc: &mut CommandEncoder, wind: f32, dt: f32) {
        self.frame += 1;
        if dt > 0.0 {
            let count = (dt / (self.stride() * 1.05)).ceil().clamp(1.0, 4.0);
            self.solve(g, s, enc, count as u32, dt / count);
            self.surface(s, enc);
        }
        enc.clear_buffer(&self.bins, 0, None);

        // wind waves
        let k = self.q.fft;
        let mut pass = compute_pass(enc, "waves");
        pass.set_bind_group(0, &s.bind, &[]);
        pass.set_bind_group(1, &self.b_fft, &[0]);
        if self.wind != wind {
            self.wind = wind;
            pass.set_pipeline(&self.p_init);
            pass.dispatch_workgroups(k / 8, k / 8, 1);
        }
        pass.set_pipeline(&self.p_time);
        pass.dispatch_workgroups(k / 8, k / 8, 1);
        pass.set_pipeline(&self.p_fft);
        for i in 0..6 {
            pass.set_bind_group(1, &self.b_fft, &[i * 256]);
            pass.dispatch_workgroups(lines(i, k).0, 1, 1);
        }
        pass.set_pipeline(&self.p_out);
        pass.set_bind_group(1, &self.b_out, &[]);
        pass.dispatch_workgroups(k / 8, k / 8, 1);
        mips.run(&mut pass, HDR, &self.m_disp);
        mips.run(&mut pass, HDR, &self.m_wave);

        // caustics
        let c = self.q.caustic / 8;
        pass.set_bind_group(0, &s.bind, &[]);
        pass.set_pipeline(&self.p_splat);
        pass.set_bind_group(1, &self.b_splat, &[]);
        pass.dispatch_workgroups(c * 2, c * 2, 1);
        pass.set_pipeline(&self.p_resolve);
        pass.set_bind_group(1, &self.b_resolve, &[]);
        pass.dispatch_workgroups(c, c, 1);
        mips.run(&mut pass, HDR, &self.m_caustic);

        // marks in the sand
        self.marked |= !self.pending.is_empty();
        if !self.marked {
            return;
        }
        pass.set_bind_group(0, &s.bind, &[]);
        let fade = PressData { row: self.frame % SLICES * (MARKS.1 / SLICES), ..Default::default() };
        g.queue.write_buffer(&self.presses, 0, bytemuck::bytes_of(&fade));
        pass.set_pipeline(&self.p_fade);
        pass.set_bind_group(1, &self.b_sand, &[0]);
        pass.dispatch_workgroups(MARKS.0 / 8, MARKS.1 / SLICES / 8, 1);
        pass.set_pipeline(&self.p_press);
        let n = self.pending.len().min(SLOTS as usize - 1);
        for (i, p) in self.pending.drain(..n).enumerate() {
            let dir = p.dir.normalize_or(Vec2::Y);
            let d = PressData { pos: p.pos.into(), dir: dir.into(), depth: p.depth, radius: p.radius, ..Default::default() };
            let at = (i as u64 + 1) * 256;
            g.queue.write_buffer(&self.presses, at, bytemuck::bytes_of(&d));
            pass.set_bind_group(1, &self.b_sand, &[at as u32]);
            pass.dispatch_workgroups(4, 4, 1);
        }
    }
}

/// How many lines of `n` the i-th transform has to do, and the first of them. The rows of the larger patches come
/// before their columns, while most of them are still zero.
fn lines(i: u32, n: u32) -> (u32, u32) {
    if i == 2 || i == 4 { (2 * LINES + 1, n - LINES) } else { (n, 0) }
}

/// Bed height for the solver, rocks included, and how strongly the open sea drives each cell.
fn bed_map(t: &Terrain, n: usize) -> Vec<[f32; 2]> {
    let cell = SIM_SIZE / n as f32;
    let mut out = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let q = vec2(i as f32 + 0.5, j as f32 + 0.5) * cell;
            let b = t.at(SIM_MIN + q);
            let edge = q.y.min(q.x).min(SIM_SIZE - q.x);
            out.push([b, smooth(13.0, 0.5, edge) * smooth(-2.5, -4.5, b)]);
        }
    }
    for r in &t.solids {
        let c = (vec2(r.x, r.y) - SIM_MIN) / cell;
        let e = r.z / cell;
        for j in (c.y - e).max(0.0) as usize..((c.y + e) as usize + 1).min(n) {
            for i in (c.x - e).max(0.0) as usize..((c.x + e) as usize + 1).min(n) {
                let d = vec2(i as f32 + 0.5, j as f32 + 0.5).distance(c) / e;
                if d < 1.0 {
                    let b = &mut out[j * n + i][0];
                    let dome = r.w - (1.0 - (1.0 - d * d).sqrt()) * r.z * 0.9;
                    *b = b.max(dome);
                }
            }
        }
    }
    out
}
