//! The water, on the CPU.
//!
//! Two linear wave fields are added together:
//!
//!  1. The tank. Everything that happens inside the block (sloshing when it tilts, the wake,
//!     a finger, a splash) is a sum of standing-wave modes cos(kx x) cos(kz z), which are the
//!     exact solutions for water between four walls. Each mode is one oscillator:
//!     ```text
//!     height'    =  K * potential
//!     potential' = -G * height - pressure
//!     ```
//!     with K = k tanh(k depth) and G = gravity + surface tension * k^2. Written in the right
//!     units that is a plain rotation, so a step is exact for any dt, waves of different length
//!     travel at their true speeds, and reflections off the walls come for free.
//!
//!  2. The sea. Wind waves that travel straight through the block as if it had been cut out of
//!     open water: two bands of sinusoids with a wind-sea spectrum.
//!
//! The graphics chip only turns the coefficients into a surface (see waves.wgsl).

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

use crate::math::{Rng, clamp01, mix};

pub const SIDE: f64 = 10.0; // the block is SIDE x SIDE, centred on the origin
pub const HALF: f64 = SIDE / 2.0;
pub const GRAVITY: f64 = 9.0;
const TENSION: f64 = 0.0025; // surface tension / density; exaggerated a little so that ripples outrun waves

pub const SEA_N: usize = 64; // wavevectors per axis in each band of the sea
pub const SEA_A: f64 = 13.7; // tile of the long band, bigger than the block so that it never repeats
pub const SEA_B: f64 = 2.93; // tile of the short band
const SPLIT: f64 = 9.0; // wavenumber where the short band takes over
const FINEST: f64 = 62.0; // and where that ends
/// Waves per axis, to either side, that the bands really have.
pub const REACH: [usize; 2] = [(SPLIT * SEA_A / TAU) as usize, (FINEST * SEA_B / TAU) as usize];

const LOW: usize = 40; // modes per axis that a floating body can feel (shortest wave: half a unit)
const SEA_LONG: usize = 10; // and the same for the sea, in steps of its tile (shortest wave: 1.4 units)
const BIG: usize = 24; // modes per axis that carry nearly all of the energy
/// Cells per axis of the coarse picture of the surface, see `coarse`.
pub const COARSE: usize = 32;

/// How finely the graphics chip works out the surface.
#[derive(Clone, Copy)]
pub struct Detail {
    /// Standing-wave modes per axis, a multiple of 8.
    pub modes: usize,
    /// Spacing of its grids for the long and the short waves.
    pub long: f64,
    pub short: f64,
}

pub struct Ocean {
    modes: usize,
    dt: f64,
    steps: u64,
    /// Sideways part of gravity, in the frame of the block.
    pub body: [f64; 2],
    /// Sea state from 0 (glassy) to 1 (gale).
    pub sea: f64,
    /// Direction the sea runs towards, radians from +x to +z.
    pub wind: f64,

    // One of each for every mode
    height: Vec<f32>,
    potential: Vec<f32>, // scaled to the units of a height
    pressure: Vec<f32>,  // during this step
    inv_g: Vec<f32>,
    cos: Vec<f32>,
    sin: Vec<f32>,
    damp: Vec<f32>,
    omega: Vec<f32>,
    to_potential: Vec<f32>,
    to_shift: Vec<f32>,
    // One of each for every mode of one axis
    k: Vec<f32>,
    pull: Vec<f32>,   // pressure from a sideways pull
    spline: Vec<f32>, // undoes the blur of the spline that the graphics chip interpolates with

    dent: Vec<f32>, // hydrostatic dent under floating bodies for the lowest modes, see float()
    width: (f64, [f32; LOW]), // the last sigma that float() was asked for, and what `width` makes of it
    felt: Vec<Felt>,
    tables: Tables,
    pub bands: [Band; 2],
    /// Height and height / k of every mode, for the graphics chip.
    pub tank: Vec<[f32; 2]>,
}

/// One row of the modes that a floating body feels: height, vertical speed and potential.
#[derive(Clone, Copy)]
struct Felt {
    height: [f32; LOW],
    rise: [f32; LOW],
    potential: [f32; LOW],
}

/// The surface at a point, as a floating body feels it.
#[derive(Clone, Copy, Default, Debug)]
pub struct Surface {
    pub height: f64,
    /// Vertical speed.
    pub rise: f64,
    pub slope: [f64; 2],
    /// Speed of the water along x and z.
    pub flow: [f64; 2],
}

/// cos and sin of m * angle for m = 0, 1, 2, ...
fn harmonics<const N: usize>(angle: f64) -> ([f32; N], [f32; N]) {
    let (s1, c1) = angle.sin_cos();
    let (mut c, mut s) = ([0.0; N], [0.0; N]);
    let (mut a, mut b) = (1.0, 0.0);
    for m in 0..N {
        c[m] = a as f32;
        s[m] = b as f32;
        (a, b) = (a * c1 - b * s1, b * c1 + a * s1);
    }
    (c, s)
}

/// A sum of products, eight at a time so that the compiler can use wide registers.
fn dot<const N: usize>(a: &[f32; N], b: &[f32; N]) -> f32 {
    let mut sum = [0f32; 8];
    for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for k in 0..8 {
            sum[k] += a[k] * b[k];
        }
    }
    sum.iter().sum()
}

/// Strength of the modes 0, 1, 2, ... of one axis for a round bump of width sigma in a corner.
fn width<const N: usize>(sigma: f64) -> [f32; N] {
    std::array::from_fn(|m| {
        let k = m as f64 * PI / SIDE;
        ((if m > 0 { 2.0 } else { 1.0 }) * (-0.5 * sigma * sigma * k * k).exp()) as f32
    })
}
/// The same for one at v.
fn bump<const N: usize>(v: f64, width: &[f32; N]) -> [f32; N] {
    let (c, _) = harmonics::<N>(PI * (v + HALF) / SIDE);
    std::array::from_fn(|m| width[m] * c[m])
}
const MOST: usize = 128; // modes per axis in the finest setting

impl Ocean {
    /// dt: the fixed step. depth: mean depth, which sets how fast long waves travel.
    pub fn new(depth: f64, dt: f64, detail: Detail) -> Self {
        let modes = detail.modes;
        assert!((LOW..=MOST).contains(&modes) && modes.is_multiple_of(8));
        let n = modes * modes;
        let k = |m: usize| m as f64 * PI / SIDE;
        let each = |f: &dyn Fn(usize) -> f64| (0..modes).map(|m| f(m) as f32).collect::<Vec<_>>();
        let pull = |m: usize| if m % 2 == 1 { 4.0 * SIDE / (PI * PI * (m * m) as f64) * (-(m as f64 / 50.0).powi(2)).exp() } else { 0.0 };
        let mut o = Ocean {
            modes,
            dt,
            steps: 0,
            body: [0.0; 2],
            sea: 0.0,
            wind: -0.93,
            height: vec![0.0; n],
            potential: vec![0.0; n],
            pressure: vec![0.0; n],
            inv_g: vec![0.0; n],
            cos: vec![0.0; n],
            sin: vec![0.0; n],
            damp: vec![0.0; n],
            omega: vec![0.0; n],
            to_potential: vec![0.0; n],
            to_shift: vec![0.0; n],
            k: each(&k),
            pull: each(&pull),
            spline: each(&|m| 3.0 / (2.0 + (k(m) * detail.long).cos())),
            dent: vec![0.0; LOW * LOW],
            width: (0.0, width(0.0)),
            felt: vec![Felt { height: [0.0; LOW], rise: [0.0; LOW], potential: [0.0; LOW] }; LOW],
            tables: Tables::new(),
            bands: [Band::new(SEA_A, 0.0..SPLIT, 11, detail.long, depth, dt), Band::new(SEA_B, SPLIT..FINEST, 29, detail.short, depth, dt)],
            tank: vec![[0.0; 2]; n],
        };
        for i in 0..n {
            let k = k(i % modes).hypot(k(i / modes));
            let g = GRAVITY + TENSION * k * k;
            o.inv_g[i] = (1.0 / g) as f32;
            if i == 0 {
                continue; // the mean level never changes: water is conserved
            }
            let stiff = k * (k * depth).tanh();
            let w = (stiff * g).sqrt();
            o.omega[i] = w as f32;
            o.cos[i] = (w * dt).cos() as f32;
            o.sin[i] = (w * dt).sin() as f32;
            // Ripples die within seconds, a slosh takes much longer to settle.
            o.damp[i] = (-dt * (0.17 + 0.0016 * k * k)).exp() as f32;
            o.to_potential[i] = (g / stiff).sqrt() as f32;
            o.to_shift[i] = (1.0 / stiff) as f32;
        }
        o.set_sea(0.3);
        o
    }

    // ---------------------------------------------------------------- the tank

    /// Adds a round bump of the given volume to a field of modes. Its mirror images in the walls are included.
    fn bump(field: &mut [f32], modes: usize, x: f64, z: f64, sigma: f64, volume: f64) {
        let lim = modes.min((3.4 * SIDE / (PI * sigma)).ceil() as usize);
        let width = width::<MOST>(sigma);
        let (across, along) = (bump(x, &width), bump(z, &width));
        let scale = (volume / (SIDE * SIDE)) as f32;
        for j in 0..lim {
            let end = lim.min(((lim * lim - j * j) as f64).sqrt().ceil() as usize);
            let w = along[j] * scale;
            for (f, a) in field[j * modes..][..end].iter_mut().zip(&across) {
                *f += w * a;
            }
        }
        field[0] = 0.0;
    }

    /// Pushes down on the water with a force (per unit density) spread over a round patch, for this step only.
    pub fn push(&mut self, x: f64, z: f64, sigma: f64, force: f64) {
        Self::bump(&mut self.pressure, self.modes, x, z, sigma, force);
    }

    /// The push of a floating body. Water at rest under a hull is held down by exactly the hull's
    /// weight, and a wide smooth patch would show that as a dent around the boat that real water
    /// does not have. `resting` is the slowly varying part of the force; its dent is added back
    /// to the surface, so that only the waves the body makes remain.
    pub fn float(&mut self, x: f64, z: f64, sigma: f64, force: f64, resting: f64) {
        if self.width.0 != sigma {
            self.width = (sigma, width(sigma));
        }
        let (across, along) = (bump(x, &self.width.1), bump(z, &self.width.1));
        let (force, resting) = (force as f32, resting as f32);
        for (j, along) in along.iter().enumerate() {
            let w = along / (SIDE * SIDE) as f32;
            let row = j * self.modes..j * self.modes + LOW;
            let (pressure, inv_g, dent) = (&mut self.pressure[row.clone()], &self.inv_g[row], &mut self.dent[j * LOW..][..LOW]);
            for m in 0..LOW {
                let f = w * across[m];
                pressure[m] += f * force;
                dent[m] += f * resting * inv_g[m];
            }
        }
        self.dent[0] = 0.0;
    }

    /// Moves the surface itself: a crater with a raised rim, which holds as much water as was pushed out.
    pub fn drop(&mut self, x: f64, z: f64, sigma: f64, depth: f64) {
        let volume = depth * TAU * sigma * sigma;
        Self::bump(&mut self.height, self.modes, x, z, sigma, -volume);
        Self::bump(&mut self.height, self.modes, x, z, sigma * 1.7, volume);
    }

    /// Forgets the pushes of the last step.
    pub fn begin(&mut self) {
        self.pressure.fill(0.0);
        self.dent.fill(0.0);
    }

    /// Starts out with floating bodies already settled in, instead of letting them drop.
    pub fn settle(&mut self) {
        for j in 0..LOW {
            for m in 0..LOW {
                self.height[j * self.modes + m] -= self.dent[j * LOW + m];
            }
        }
    }

    /// Advances everything by one fixed step under the pressure collected since begin().
    pub fn step(&mut self) {
        // A sideways pull is a pressure that falls linearly across the tank: only odd modes along one axis.
        let n = self.modes;
        let [gx, gz] = self.body.map(|g| g as f32);
        for m in (1..n).step_by(2) {
            self.pressure[m] += gx * self.pull[m];
            self.pressure[m * n] += gz * self.pull[m];
        }
        let all = 1..n * n;
        let (height, potential) = (&mut self.height[all.clone()], &mut self.potential[all.clone()]);
        let (pressure, inv_g) = (&self.pressure[all.clone()], &self.inv_g[all.clone()]);
        let (cos, sin, damp) = (&self.cos[all.clone()], &self.sin[all.clone()], &self.damp[all]);
        for i in 0..height.len() {
            let rest = pressure[i] * inv_g[i];
            let (a, b) = (height[i] + rest, potential[i]);
            height[i] = (a * cos[i] + b * sin[i]) * damp[i] - rest;
            potential[i] = (b * cos[i] - a * sin[i]) * damp[i];
        }
        self.steps += 1;
        if self.steps.is_multiple_of(256) {
            // Left alone, ripples fade to numbers so tiny that many processors take a hundred times as long over them
            for v in self.height.iter_mut().chain(&mut self.potential).filter(|v| v.abs() < 1e-20) {
                *v = 0.0;
            }
        }
        for b in &mut self.bands {
            b.step(self.steps, self.dt);
        }
    }

    /// Linear waves never break, so a hard shake could pile them up without end. Beyond a limit this
    /// takes energy out the way breaking does, measured from the level the water is trying to reach.
    pub fn tame(&mut self) {
        const LIMIT: f64 = 0.40;
        let n = self.modes;
        let slope = |m: usize, g: f64| if m % 2 == 1 { -g * 4.0 * SIDE / (PI * PI * (m * m) as f64) * self.inv_g[m] as f64 } else { 0.0 };
        let [gx, gz] = self.body;
        let rest = |j: usize, m: usize| (if j == 0 { slope(m, gx) } else { 0.0 }) + if m == 0 { slope(j, gz) } else { 0.0 };
        let mut energy = 0.0;
        for j in 0..BIG {
            for m in 0..BIG {
                let (a, b) = (self.height[j * n + m] as f64 - rest(j, m), self.potential[j * n + m] as f64);
                energy += (a * a + b * b) * if j > 0 && m > 0 { 0.125 } else { 0.25 };
            }
        }
        let rms = energy.sqrt();
        if rms <= LIMIT {
            return;
        }
        let f = (LIMIT / rms).powf(0.12) as f32;
        // Everything shrinks towards the level at rest, which only the first row and column have
        let edges: Vec<_> = (1..n).flat_map(|m| [(m, slope(m, gx) as f32), (m * n, slope(m, gz) as f32)]).collect();
        for a in &mut self.height {
            *a *= f;
        }
        for b in &mut self.potential {
            *b *= f;
        }
        for (i, r) in edges {
            self.height[i] += r * (1.0 - f);
        }
    }

    pub fn calm(&mut self) {
        self.height.fill(0.0);
        self.potential.fill(0.0);
    }

    // ---------------------------------------------------------------- the sea

    pub fn set_sea(&mut self, s: f64) {
        self.sea = s;
        let height = mix(0.03, 0.9, s.powf(1.5)); // significant wave height
        let peak = TAU / mix(2.1, 5.0, s);
        let tail = mix(0.0006, 0.0046, s.powf(0.8));
        let wind = self.wind;
        let steer = |b: &Band, o: usize| {
            // Long waves follow the wind, short ones run every way.
            let [kx, kz, k] = b.k[o].map(f64::from);
            let p = mix(9.0, 1.1, clamp01((k / peak - 1.0) / 2.5));
            let c = ((kz.atan2(kx) - wind) / 2.0).cos();
            (c * c).powf(p) * 0.3 * p.sqrt() * (TAU / b.size).powi(2)
        };
        let shape_tail = |k: f64| tail * k.powi(-4) * (-1.25 * (peak / k).powi(2)).exp();
        let shape_peak = |k: f64| k.powi(-4) * (-0.5 * ((k / peak).ln() / 0.3).powi(2)).exp();

        let [a, b] = &mut self.bands;
        let live: Vec<_> = (0..SEA_N * SEA_N).filter(|&o| a.k[o][2] > 0.0).map(|o| (o, a.k[o][2] as f64, steer(a, o))).collect();
        let (mut in_tail, mut in_peak) = (0.0, 0.0);
        for &(_, k, d) in &live {
            in_tail += shape_tail(k) * d;
            in_peak += shape_peak(k) * d;
        }
        let gain = (((height / 4.0).powi(2) - in_tail) / in_peak).max(0.0);
        let mut energy = 0.0;
        for &(o, k, d) in &live {
            let amp = (2.0 * (shape_tail(k) + gain * shape_peak(k)) * d).sqrt();
            a.amp[o] = amp as f32;
            energy += 0.5 * amp * amp * b2(a.start[o]);
        }
        // Few long waves fit in the tile, so the dice matter: scale to the height that was asked for
        let fit = (height / 4.0 / energy.sqrt()) as f32;
        for amp in &mut a.amp {
            *amp *= fit;
        }
        for o in 0..SEA_N * SEA_N {
            let [kx, kz, k] = b.k[o].map(f64::from);
            if k > 0.0 {
                let c = (kz.atan2(kx) - wind).cos();
                b.amp[o] = (2.0 * tail * k.powi(-4) * (TAU / b.size).powi(2) * (0.1 + 0.18 * (0.5 + 0.5 * c)) * (-(k / 52.0).powi(4)).exp()).sqrt() as f32;
            }
        }
    }

    // ---------------------------------------------------------------- output

    /// Works out the coefficients for the graphics chip: `tank` and `out` of both bands.
    /// `ahead` is how long after the last step the picture is shown. Screens refresh at their own pace,
    /// and without it the motion would stutter.
    pub fn pack(&mut self, ahead: f64) {
        let (n, ahead) = (self.modes, ahead as f32);
        for j in 0..n {
            for m in 0..n {
                let i = j * n + m;
                let dent = if j < LOW && m < LOW { self.dent[j * LOW + m] } else { 0.0 };
                let h = (self.height[i] + self.potential[i] * self.omega[i] * ahead + dent) * self.spline[m] * self.spline[j];
                self.tank[i] = [h, h * self.to_shift[i]];
            }
        }
        for b in &mut self.bands {
            b.pack(ahead);
        }
    }

    /// Gathers what `sample` needs. Call it whenever the water has changed.
    pub fn listen(&mut self) {
        for (j, felt) in self.felt.iter_mut().enumerate() {
            // The rest would be too short to feel
            for m in 0..((LOW * LOW - j * j) as f64).sqrt().ceil() as usize {
                let i = j * self.modes + m;
                felt.height[m] = self.height[i] + self.dent[j * LOW + m];
                felt.rise[m] = self.potential[i] * self.omega[i];
                felt.potential[m] = self.potential[i] * self.to_potential[i];
            }
        }
    }

    /// The surface at a point, as it was at the last call of `listen`.
    pub fn sample(&self, x: f64, z: f64) -> Surface {
        let k: &[f32; LOW] = self.k.first_chunk().unwrap();
        let (cx, mut sx) = harmonics::<LOW>(PI * (x + HALF) / SIDE);
        let (cz, mut sz) = harmonics::<LOW>(PI * (z + HALF) / SIDE);
        for m in 0..LOW {
            sx[m] *= k[m];
            sz[m] *= k[m];
        }
        // Along z first, a whole row at a time, which suits wide registers; then along x
        let [mut height, mut height_z, mut rise, mut potential, mut potential_z] = [[0f32; LOW]; 5];
        for (f, (c, s)) in self.felt.iter().zip(cz.iter().zip(&sz)) {
            for m in 0..LOW {
                height[m] += f.height[m] * c;
                height_z[m] += f.height[m] * s;
                rise[m] += f.rise[m] * c;
                potential[m] += f.potential[m] * c;
                potential_z[m] += f.potential[m] * s;
            }
        }
        let (mut h, mut hx, mut hz) = (dot(&height, &cx), -dot(&height, &sx), -dot(&height_z, &cx));
        let (mut w, mut ux, mut uz) = (dot(&rise, &cx), -dot(&potential, &sx), -dot(&potential_z, &cx));
        // Sea waves longer than about 1.3 units
        const R: isize = SEA_LONG as isize;
        let b = &self.bands[0];
        let (cx, sx) = harmonics::<{ SEA_LONG + 1 }>(TAU / b.size * x);
        let (cz, sz) = harmonics::<{ SEA_LONG + 1 }>(TAU / b.size * z);
        let turn = |c: &[f32], s: &[f32], i: isize| (c[i.unsigned_abs()], if i < 0 { -s[i.unsigned_abs()] } else { s[i.unsigned_abs()] });
        for j in -R..=R {
            let (zc, zs) = turn(&cz, &sz, j);
            for i in -R..=R {
                let o = Band::at(i, j);
                let amp = b.amp[o];
                if i * i + j * j > R * R || amp < 2e-4 {
                    continue;
                }
                let (xc, xs) = turn(&cx, &sx, i);
                let (er, ei) = (xc * zc - xs * zs, xs * zc + xc * zs);
                let [pr, pi] = b.phase[o];
                let (re, im) = (amp * (pr * er - pi * ei), amp * (pr * ei + pi * er));
                let [kx, kz, k] = b.k[o];
                let speed = b.omega[o] * re / k;
                h += re;
                hx -= kx * im;
                hz -= kz * im;
                w += b.omega[o] * im;
                ux += speed * kx;
                uz += speed * kz;
            }
        }
        Surface { height: h.into(), rise: w.into(), slope: [hx.into(), hz.into()], flow: [ux.into(), uz.into()] }
    }

    /// The surface on a coarse grid (cell centres), for drifting foam, landing spray and picking:
    /// current x, current z and vertical speed of the tank, then the height with the long sea waves in it.
    pub fn coarse(&self, out: &mut [[f32; 4]]) {
        const N: usize = COARSE;
        let Tables { cos, sin, sea_cos, sea_sin } = &self.tables;
        // First along x, then along z. The innermost loop runs over the cells of a row, which suits wide registers.
        let mut rows = [[[0f32; N]; 4]; BIG];
        for (j, [p, px, w, h]) in rows.iter_mut().enumerate() {
            for m in 0..BIG {
                let o = j * self.modes + m;
                let (b, c, s) = (self.potential[o], &cos[m], &sin[m]);
                let (flow, rise, height) = (b * self.to_potential[o], b * self.omega[o], self.height[o] + self.dent[j * LOW + m]);
                for i in 0..N {
                    p[i] += flow * c[i];
                    px[i] += flow * s[i];
                    w[i] += rise * c[i];
                    h[i] += height * c[i];
                }
            }
        }
        const L: usize = SEA_LONG * 2 + 1;
        let b = &self.bands[0];
        let mut sea = [[[0f32; N]; 2]; L];
        for (j, [re, im]) in sea.iter_mut().enumerate() {
            for m in 0..L {
                let o = Band::at(m as isize - SEA_LONG as isize, j as isize - SEA_LONG as isize);
                let ([x, y], c, s) = (b.phase[o].map(|p| p * b.amp[o]), &sea_cos[m], &sea_sin[m]);
                for i in 0..N {
                    re[i] += x * c[i] - y * s[i];
                    im[i] += x * s[i] + y * c[i];
                }
            }
        }
        for (j, out) in out.chunks_exact_mut(N).enumerate() {
            let [mut x, mut z, mut up, mut height] = [[0f32; N]; 4];
            for (r, [p, px, w, h]) in rows.iter().enumerate() {
                let (c, s) = (cos[r][j], sin[r][j]);
                for i in 0..N {
                    x[i] -= px[i] * c;
                    z[i] -= p[i] * s;
                    up[i] += w[i] * c;
                    height[i] += h[i] * c;
                }
            }
            for (r, [re, im]) in sea.iter().enumerate() {
                let (c, s) = (sea_cos[r][j], sea_sin[r][j]);
                for i in 0..N {
                    height[i] += re[i] * c - im[i] * s;
                }
            }
            for (i, out) in out.iter_mut().enumerate() {
                *out = [x[i], z[i], up[i], height[i]];
            }
        }
    }
}

/// Each wave at the cells of the coarse grid; the sines of the tank carry a factor k.
struct Tables {
    cos: [[f32; COARSE]; BIG],
    sin: [[f32; COARSE]; BIG],
    sea_cos: [[f32; COARSE]; SEA_LONG * 2 + 1],
    sea_sin: [[f32; COARSE]; SEA_LONG * 2 + 1],
}

impl Tables {
    fn new() -> Self {
        let at = |i: usize| (i as f64 + 0.5) / COARSE as f64 * SIDE;
        let k = |m: usize| m as f64 * PI / SIDE;
        let sea = |i: usize, m: usize| (m as f64 - SEA_LONG as f64) * TAU / SEA_A * (at(i) - HALF);
        use std::array::from_fn;
        Tables {
            cos: from_fn(|m| from_fn(|i| (k(m) * at(i)).cos() as f32)),
            sin: from_fn(|m| from_fn(|i| ((k(m) * at(i)).sin() * k(m)) as f32)),
            sea_cos: from_fn(|m| from_fn(|i| sea(i, m).cos() as f32)),
            sea_sin: from_fn(|m| from_fn(|i| sea(i, m).sin() as f32)),
        }
    }
}

/// Waves of the sea with wavevectors on a grid, which repeat after one tile.
pub struct Band {
    size: f64,
    /// Wavevector and its length; the length is 0 for those that are left out.
    k: Vec<[f32; 3]>,
    omega: Vec<f32>,
    amp: Vec<f32>,
    start: Vec<[f32; 2]>,
    phase: Vec<[f32; 2]>,
    turn: Vec<[f32; 2]>, // in one step
    spline: Vec<f32>,
    /// Height + i shift x, and shift z + i height, for the graphics chip.
    pub out: Vec<[f32; 4]>,
}

fn b2([re, im]: [f32; 2]) -> f64 {
    (re * re + im * im) as f64
}

impl Band {
    fn new(size: f64, live: std::ops::Range<f64>, seed: u32, grid: f64, depth: f64, dt: f64) -> Self {
        let mut r = Rng(seed);
        let n = SEA_N * SEA_N;
        let k = |i: usize| (i as f64 - (SEA_N / 2) as f64) * TAU / size;
        let mut b = Band {
            size,
            k: Vec::with_capacity(n),
            omega: Vec::with_capacity(n),
            amp: vec![0.0; n],
            start: Vec::with_capacity(n),
            phase: vec![],
            turn: Vec::with_capacity(n),
            spline: (0..SEA_N).map(|i| (3.0 / (2.0 + (k(i) * grid).cos())) as f32).collect(),
            out: vec![[0.0; 4]; n],
        };
        for j in 0..SEA_N {
            for i in 0..SEA_N {
                let (kx, kz) = (k(i), k(j));
                let l = kx.hypot(kz);
                let dice = [r.gaussian(), r.gaussian()];
                let on = i > 0 && j > 0 && l > live.start && l <= live.end;
                let w = if on { ((GRAVITY * l + TENSION * l * l * l) * (l * depth).tanh()).sqrt() } else { 0.0 };
                b.k.push([kx as f32, kz as f32, if on { l as f32 } else { 0.0 }]);
                b.start.push(dice.map(|d| if on { (d * FRAC_1_SQRT_2) as f32 } else { 0.0 }));
                b.omega.push(w as f32);
                b.turn.push([(w * dt).cos() as f32, -(w * dt).sin() as f32]);
            }
        }
        b.phase = b.start.clone();
        b
    }

    /// Where the wave with the wavevector (i, j) is.
    fn at(i: isize, j: isize) -> usize {
        let mid = (SEA_N / 2) as isize;
        ((j + mid) * SEA_N as isize + i + mid) as usize
    }

    fn step(&mut self, steps: u64, dt: f64) {
        for ([re, im], [c, s]) in self.phase.iter_mut().zip(&self.turn) {
            (*re, *im) = (*re * c - *im * s, *im * c + *re * s);
        }
        // Rounding would make some waves grow and others fade over the hours
        if steps.is_multiple_of(8192) {
            for ((p, [re, im]), w) in self.phase.iter_mut().zip(&self.start).zip(&self.omega) {
                let (s, c) = (-(*w as f64) * dt * steps as f64).sin_cos();
                let (re, im) = (*re as f64, *im as f64);
                *p = [(re * c - im * s) as f32, (im * c + re * s) as f32];
            }
        }
    }

    fn pack(&mut self, ahead: f32) {
        const N: usize = SEA_N;
        for j in 1..N {
            for i in 1..N {
                let o = j * N + i;
                let [kx, kz, k] = self.k[o];
                if k == 0.0 {
                    continue;
                }
                let p = (N - j) * N + (N - i); // the opposite wavevector
                let f = 0.5 * self.spline[i] * self.spline[j];
                let t = self.omega[o] * ahead; // a small turn; both wavevectors have the same frequency
                let ([ar, ai], [br, bi]) = (self.phase[o], self.phase[p]);
                let re = f * ((ar + t * ai) * self.amp[o] + (br + t * bi) * self.amp[p]);
                let im = f * ((ai - t * ar) * self.amp[o] - (bi - t * br) * self.amp[p]);
                let (nx, nz) = (kx / k, kz / k);
                // shift = i * (k/|k|) * height, so i * shift x = -(kx/|k|) * height
                self.out[o] = [re - nx * re, im - nx * im, -nz * im - im, nz * re + re];
            }
        }
    }
}
