//! Great flocks of birds that go their rounds through the city, one in sight of every sheet. The graphics card works out where each
//! bird is, in flock.wgsl; here is only where the flocks are, and which of them can be seen.
use crate::{builder::*, gather::copy_of, gpu::*, lens::*, math::*, plan::*, veil::Veil};
use bytemuck::{Pod, Zeroable};
use wgpu::*;

/// As many birds as a flock may have. Each is two strokes, and each stroke two rows of the city's table.
const BIRDS: usize = 2048;
const STROKES: usize = BIRDS * 2;
const COUNT: usize = 9;
/// Rows in the table that they need, all together.
pub const ROWS: usize = COUNT * STROKES * 2;
/// Metres a second.
const SPEED: f64 = 17.0;
/// Half the span of a bird.
const SPAN: f64 = 1.35;
/// How far away they fade out, and where they are gone.
const FADES: P2 = [800.0, 1100.0];

/// Where a flock goes round and round.
pub struct Round {
    pub middle: V3,
    pub yaw: f64,
    /// How far across, up and along, how often to and fro in each direction, and where that begins.
    pub reach: V3,
    pub turns: V3,
    pub phase: V3,
    /// Metres that the flock spreads to the side, and that half of it takes up along the way.
    pub wide: f64,
    pub long: f64,
}
impl Round {
    /// To and fro on both sides of its middle, like an eight.
    fn eight(middle: V3, yaw: f64, reach: V3, wide: f64, long: f64) -> Self {
        Round { middle, yaw, reach, turns: [1.0, 2.0, 2.0], phase: [0.0, 1.0, 0.0], wide, long }
    }
    /// Upright: one way below, and back above.
    fn wheel(middle: V3, yaw: f64, reach: V3, wide: f64, long: f64) -> Self {
        Round { middle, yaw, reach, turns: [2.0, 1.0, 1.0], phase: [0.0, -PI / 2.0, 0.0], wide, long }
    }
    /// One for every sheet, in the open and mostly in sight.
    pub fn all() -> [Self; COUNT] {
        [
            Self::eight([1708.0, 1294.0, 2735.0], -0.55, [140.0, 35.0, 70.0], 42.0, 220.0),
            Self::eight([2129.0, 339.0, 1411.0], -0.03, [56.0, 17.0, 103.0], 34.0, 210.0),
            Self::eight([2782.0, 632.0, 3925.0], 0.91, [60.0, 26.0, 90.0], 36.0, 150.0),
            Self::wheel([1834.0, 488.0, 3357.0], 1.97, [98.0, 25.0, 42.0], 32.0, 170.0),
            Self::eight([1956.0, 156.0, 3365.0], 1.8, [98.0, 37.0, 21.0], 30.0, 160.0),
            Self::wheel([1840.0, 357.0, 2616.0], 1.73, [72.0, 18.0, 62.0], 32.0, 140.0),
            Self::wheel([1746.0, 545.0, 2911.0], 0.85, [27.0, 108.0, 25.0], 22.0, 150.0),
            Self::eight([2096.0, 1764.0, 1682.0], 0.82, [57.0, 15.0, 120.0], 50.0, 240.0),
            Self::eight([2100.0, 372.0, 802.0], 1.15, [136.0, 21.0, 29.0], 46.0, 220.0),
        ]
    }
    /// Where it leads: `a` runs from 0 to 2π. As in flock.wgsl.
    pub fn at(&self, a: f64) -> V3 {
        let p: V3 = std::array::from_fn(|x| self.reach[x] * (self.turns[x] * a + self.phase[x]).sin());
        let (s, c) = self.yaw.sin_cos();
        add(self.middle, [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s])
    }
    /// How many birds: enough to be a crowd, too few for a blot.
    fn birds(&self) -> usize {
        ((self.wide * self.long * 0.19) as usize).min(BIRDS).next_multiple_of(64)
    }
    /// About how many metres it is around.
    fn around(&self) -> f64 {
        TAU * hypot(self.reach) / 2.0_f64.sqrt()
    }
}

/// As in flock.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Told {
    middle: [f32; 3],
    gone: f32,
    eye: [f32; 3],
    long: f32,
    reach: [f32; 3],
    wide: f32,
    turns: [f32; 3],
    span: f32,
    phase: [f32; 3],
    first: u32,
    way: [f32; 2],
    marks: [[u8; 4]; 2],
}

struct Flock {
    round: Round,
    /// Where its rows begin in the table.
    first: usize,
    told: Buffer,
    see: BindGroup,
    seen: bool,
}
pub struct Flocks {
    all: [Flock; COUNT],
    fly: ComputePipeline,
    table: BindGroup,
    /// Whether there are any birds at all.
    pub out: bool,
}
impl Flocks {
    /// The last `ROWS` of the table are for them.
    pub fn new(gpu: &Gpu, see_frame: &BindGroupLayout, code: &str, table: &Buffer) -> Self {
        let (fills, one) = (gpu.layout(&[Slot::Fills]), gpu.layout(&[Slot::Uniform]));
        let mut first = table.size() as usize / 16 - ROWS;
        let all = Round::all().map(|round| {
            let told = gpu.buffer(BufferUsages::UNIFORM | BufferUsages::COPY_DST, size_of::<Told>() as u64);
            let see = gpu.bind(&one, vec![told.as_entire_binding()]);
            first += STROKES * 2;
            Flock { round, first: first - STROKES * 2, told, see, seen: false }
        });
        let fly = gpu.compute("flock", code, "fly", [see_frame, &fills, &one]);
        Flocks { all, fly, table: gpu.bind(&fills, vec![table.as_entire_binding()]), out: true }
    }

    /// Finds the flocks that can be seen, and gives the groups that their strokes are in.
    pub fn look(&mut self, gpu: &Gpu, time: f64, view: &View, planes: &[[f64; 4]], veil: Option<&Veil>) -> Vec<u32> {
        let mut groups = vec![];
        for Flock { round: r, first, told, seen, .. } in &mut self.all {
            *seen = false;
            // the copy of the city's tile in which it is nearest
            let tile = [0, 2].map(|x| round((view.eye[x] - r.middle[x]) / P));
            let eye = sub(view.eye, [tile[0] * P, 0.0, tile[1] * P]);
            let ink = 1.0 - ease(FADES[0], FADES[1], dist(r.middle, eye));
            if !self.out || ink <= 0.0 {
                continue;
            }
            // the room that it takes up now, seen from the eye
            let (gone, long) = (time * SPEED / r.around() * TAU % TAU, r.long / r.around() * TAU);
            let places: [V3; 9] = std::array::from_fn(|k| sub(r.at(gone + (k as f64 / 4.0 - 1.0) * 1.15 * long), eye));
            let spread = r.wide * 1.2 + SPAN * 6.0;
            let end = |far: fn(f64, f64) -> f64, by: f64| -> V3 {
                std::array::from_fn(|x| places.iter().map(|p| p[x]).reduce(far).unwrap() + by)
            };
            let (lo, hi) = (end(f64::min, -spread), end(f64::max, spread));
            let inside = |p: &[f64; 4]| (0..3).map(|x| (p[x] * lo[x]).max(p[x] * hi[x])).sum::<f64>() + p[3] >= 0.0;
            let hidden = |v: &Veil| {
                let moved = sub(view.eye, v.view.eye);
                v.hides(add(lo, moved), add(hi, moved))
            };
            if !planes.iter().all(inside) || veil.is_some_and(hidden) {
                continue;
            }
            *seen = true;
            let f = |v: V3| v.map(|x| x as f32);
            let marks = |weight: f64, kind: u8| [round(weight * ink) as u8, 0, size_code(16.0 * SPAN), line::POLY | kind];
            let what = Told {
                middle: f(r.middle),
                gone: gone as f32,
                eye: f(eye),
                long: long as f32,
                reach: f(r.reach),
                wide: r.wide as f32,
                turns: f(r.turns),
                span: SPAN as f32,
                phase: f(r.phase),
                first: *first as u32,
                way: [r.yaw.cos() as f32, r.yaw.sin() as f32],
                marks: [marks(155.0, line::PLAIN), marks(235.0, line::CABLE)],
            };
            gpu.queue.write_buffer(told, 0, bytemuck::bytes_of(&what));
            let copy = copy_of(view.eye, tile);
            groups.extend((0..r.birds() / 32).map(|g| (*first + g * 128) as u32 | copy));
        }
        groups
    }

    /// Has every bird that can be seen fly on.
    pub fn fly(&self, encoder: &mut CommandEncoder, see_frame: &BindGroup) {
        if !self.all.iter().any(|f| f.seen) {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&self.fly);
        pass.set_bind_group(0, see_frame, &[]);
        pass.set_bind_group(1, &self.table, &[]);
        for flock in self.all.iter().filter(|f| f.seen) {
            pass.set_bind_group(2, &flock.see, &[]);
            pass.dispatch_workgroups(flock.round.birds() as u32 / 64, 1, 1);
        }
    }
}
