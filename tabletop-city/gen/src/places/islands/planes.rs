//! Planes: their shape, where they stand, and the round that some of them fly.

use super::airport::{LEN, RUNWAY};
use crate::draw::Placed;
use crate::prelude::*;

/// A plane that stands at the terminal or in front of a hangar.
#[derive(Clone, Copy, Debug)]
pub struct Parked {
    pub p: P2,
    pub dir: P2,
    pub kind: usize,
}
/// The planes: those that stand still, and the round that the others fly.
#[derive(Clone, Debug)]
pub struct Airport {
    pub parked: Vec<Parked>,
    path: Path,
    /// when a plane passes each point of the path
    time: Vec<f64>,
}
impl Airport {
    /// The round begins on the runway; from there it leads out over the sea and back.
    pub fn new(f: &Axes, parked: Vec<Parked>) -> Self {
        let (l, r) = (LEN, RUNWAY);
        let round = [
            [-l + 90.0, r, 0.6],
            [-l + 260.0, r, 0.55],
            [0.0, r, 0.55],
            [l - 260.0, r, 0.55],
            [l - 110.0, r, 0.9],
            [l + 130.0, r, 17.0],
            [l + 640.0, r - 10.0, 92.0],
            [l + 1250.0, r - 190.0, 172.0],
            [l + 1620.0, r - 760.0, 214.0],
            [l + 1250.0, r - 1400.0, 234.0],
            [0.0, r - 1650.0, 240.0],
            [-l - 1000.0, r - 1500.0, 232.0],
            [-l - 1850.0, r - 900.0, 200.0],
            [-l - 1900.0, r - 260.0, 166.0],
            [-l - 1350.0, r - 10.0, 118.0],
            [-l - 700.0, r, 58.0],
            [-l - 230.0, r, 17.0],
            [-l - 10.0, r, 4.0],
        ];
        let path = Path::smooth(&round.map(|[a, b, h]| f.up(a, b, h)), true, 14.0);
        let [x, z] = f.at(l - 110.0, r);
        let start = along(&path, x, z);
        // on the runway it slows down and speeds up again
        let speed = |s: f64| {
            let slow = if s < start { pow(sin(PI * clamp(s / start, 0.0, 1.0)), 1.4) } else { 0.0 };
            62.0 * (1.0 - 0.76 * slow)
        };
        let mut t = 0.0;
        let legs = path.s.windows(2).map(|s| {
            t += (s[1] - s[0]) / speed((s[1] + s[0]) / 2.0);
            t
        });
        let time = std::iter::once(0.0).chain(legs).collect();
        Self { parked, path, time }
    }
    /// Seconds for one round.
    fn whole(&self) -> f64 {
        self.time.last().map_or(1.0, |t| *t)
    }
    /// How far a plane has come after t seconds.
    fn way(&self, t: f64) -> f64 {
        let (time, s, whole) = (&self.time, &self.path.s, self.whole());
        let t = (t % whole + whole) % whole;
        let i = time.partition_point(|v| *v <= t).clamp(1, time.len() - 1);
        lerp(s[i - 1], s[i], (t - time[i - 1]) / or1(time[i] - time[i - 1]))
    }
    /// How many planes of a kind there are.
    pub fn count(&self, kind: usize) -> usize {
        self.standing(kind).count() + FLYING / 2
    }
    /// All planes of a kind after t seconds, the ones that stand still first.
    pub fn planes(&self, kind: usize, t: f64) -> impl Iterator<Item = Placed> + '_ {
        self.standing(kind).chain((kind..FLYING).step_by(2).map(move |i| self.flying(i, t)))
    }
    fn standing(&self, kind: usize) -> impl Iterator<Item = Placed> + '_ {
        let here = self.parked.iter().filter(move |p| p.kind == kind);
        here.map(|p| Placed::along(up(p.p, 0.5), [p.dir[0], 0.0, p.dir[1]], 1.0, 0.0))
    }
    /// One of the planes under way.
    fn flying(&self, i: usize, t: f64) -> Placed {
        let s = self.way(t + 4.0 + i as f64 * self.whole() / FLYING as f64);
        let (p, mut d) = (self.path.at(s), self.path.dir(s));
        if p[1] > 1.0 && p[1] < 60.0 {
            d[1] += 0.05; // nose up close to the ground
        }
        let (a, b) = (self.path.dir(s - 70.0), self.path.dir(s + 70.0));
        Placed::along(p, d, 1.0, clamp((a[0] * b[2] - a[2] * b[0]) * 1.5, -0.5, 0.5))
    }
}
/// Planes under way; their two kinds take turns.
const FLYING: usize = 4;

/// Shape of a plane, round the origin, with its nose towards +x; kind 0 has a blue tail, kind 1 a red one.
pub fn plane(kind: usize) -> Buf {
    step!("planeGeometry", Buf::default());
    let blue = metal([20.0, 96.0, 184.0], 236.0).flag(flag::BLUE);
    let tail = if kind == 0 { blue } else { metal([214.0, 74.0, 44.0], 248.0) };
    let hull = metal([242.0, 244.0, 246.0], 253.0);
    let grey = metal([150.0, 158.0, 166.0], 236.0);
    let panes = plain([30.0, 40.0, 52.0]).flag(flag::WARM).tone(120.0);
    let body = [
        [-19.6, 5.3, 0.15],
        [-17.0, 4.9, 0.85],
        [-13.0, 4.2, 1.6],
        [-8.0, 3.75, 2.05],
        [12.0, 3.7, 2.05],
        [15.0, 3.6, 1.85],
        [17.2, 3.4, 1.35],
        [18.6, 3.2, 0.7],
        [19.1, 3.1, 0.1],
    ];
    single(|b| {
        tube(b.buf(), &body, 0.0, 14, &hull);
        for s in [-1.0, 1.0] {
            let wing = [[5.2, 2.9, s * 1.2], [-3.6, 4.0, s * 17.6], [-5.6, 4.0, s * 17.6], [-3.4, 2.9, s * 1.2]];
            let tip = [[-3.7, 5.4, s * 17.7], [-4.9, 5.6, s * 18.1], [-6.0, 5.6, s * 18.1], [-5.6, 4.0, s * 17.6]];
            let small = [[-14.4, 5.1, s * 0.7], [-18.0, 5.6, s * 6.4], [-19.4, 5.6, s * 6.4], [-18.0, 5.1, s * 0.7]];
            slab(b, wing, 0.4, &hull, &grey);
            slab(b, tip, 0.2, &tail, &tail);
            slab(b, small, 0.25, &hull, &grey);
            engine(b.buf(), s * 5.7, &hull);
            b.beam([2.4, 2.7, s * 5.7], [0.6, 3.1, s * 5.7], 0.4, &grey);
            for i in 0..15 {
                b.cuboid([-9.0 + i as f64 * 1.45, s * 2.03], [1.0, 0.0], 0.8, 0.1, 4.0, 4.65, &panes);
            }
            b.cuboid([16.9, s * 0.72], [1.0, 0.0], 1.0, 0.9, 3.95, 4.5, &panes);
        }
        fin(b, &tail);
        b.beam([13.6, 0.1, 0.0], [13.6, 2.0, 0.0], 0.4, &grey);
        for s in [-1.0, 1.0] {
            b.beam([-1.6, 0.1, s * 3.0], [-1.6, 2.6, s * 3.0], 0.6, &grey);
        }
    })
}
/// A tube along x through rings of x, y and radius, z metres beside the middle.
fn tube(b: &mut Buf, rings: &[P3], z: f64, n: u32, m: &Mat) {
    let i0 = b.n();
    for [x, y, r] in rings {
        for i in 0..=n {
            let a = i as f64 / n as f64 * TAU;
            let (co, si) = (cos(a), sin(a));
            b.v([*x, y + co * r, z + si * r], [0.0, co, si], [0.0; 2], m);
        }
    }
    for j in 0..rings.len() as u32 - 1 {
        for i in 0..n {
            let a = i0 + j * (n + 1) + i;
            let c = a + n + 1;
            b.t(a, a + 1, c);
            b.t(a + 1, c + 1, c);
        }
    }
}
/// An engine with its dark inlet.
fn engine(b: &mut Buf, z: f64, m: &Mat) {
    const INLET: Mat = plain([30.0, 32.0, 36.0]).tone(110.0);
    let forward = [1.0, 0.0, 0.0];
    tube(b, &[[0.6, 1.95, 0.7], [2.0, 1.95, 1.05], [4.6, 1.95, 1.12], [5.3, 1.95, 1.0]], z, 10, m);
    let i0 = b.v([5.2, 1.95, z], forward, [0.0; 2], &INLET);
    for i in 0..=10 {
        let a = i as f64 / 10.0 * TAU;
        b.v([5.2, 1.95 + cos(a), z + sin(a)], forward, [0.0; 2], &INLET);
    }
    for i in 0..10 {
        b.t(i0, i0 + 1 + i, i0 + 2 + i);
    }
}
/// A flat wing, t thick, with its underside in another colour.
fn slab(b: &mut Builder, p: [P3; 4], t: f64, m: &Mat, below: &Mat) {
    let low = p.map(|p| [p[0], p[1] - t, p[2]]);
    b.face(&p, [0.0, 1.0, 0.0], m);
    b.face(&low, [0.0, -1.0, 0.0], below);
    let c = [(p[0][0] + p[2][0]) / 2.0, (p[0][2] + p[2][2]) / 2.0];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let out = [(p[i][0] + p[j][0]) / 2.0 - c[0], 0.0, (p[i][2] + p[j][2]) / 2.0 - c[1]];
        b.face(&[p[i], p[j], low[j], low[i]], out, below);
    }
}
fn fin(b: &mut Builder, m: &Mat) {
    let side = |z: f64| [[-13.0, 5.6, z], [-17.6, 12.4, z], [-20.0, 12.4, z], [-18.6, 5.4, z]];
    let (l, r) = (side(-0.16), side(0.16));
    b.face(&l, [0.0, 0.0, -1.0], m);
    b.face(&r, [0.0, 0.0, 1.0], m);
    b.face(&[l[0], r[0], r[1], l[1]], [1.0, 1.0, 0.0], m);
    b.face(&[l[1], r[1], r[2], l[2]], [0.0, 1.0, 0.0], m);
}
