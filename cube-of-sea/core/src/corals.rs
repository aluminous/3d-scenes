//! Corals, sponges, anemones, starfish and palms. Each model is about one unit in radius and stands on y = 0.
//!
//! Their colours are only mixed when they are planted: the red of a corner says how far it is from the colour of the
//! body (0) to that of the tips (1), and the green how much light and dark the model has by itself. The four numbers
//! for the rig are: how far it sways, its phase, the pattern of its skin and how fine that is.

use std::f64::consts::{PI, TAU};

use crate::math::{M3, Rng, V3, mix, mix3, smooth, v3};
use crate::shape::{Model, Rig, Shape};
use crate::terrain::{noise, paint};
use crate::work::pause;

/// The numbers are known to things.wgsl.
#[derive(Clone, Copy)]
enum Pattern {
    Knobs = 0,
    Maze = 1,
    Stars = 2,
    Ribs = 3,
    Smooth = 4,
    Leaf = 5,
    Wood = 6,
}
use Pattern::*;

/// The rig of what stands still.
fn stiff(pattern: Pattern, fine: f64) -> Rig {
    [0.0, 0.0, pattern as u8 as f64, fine]
}
/// The rig of what sways.
fn soft(pattern: Pattern, sway: f64, phase: f64) -> Rig {
    [sway, phase, pattern as u8 as f64, 1.0]
}

/// Turns a direction by an angle away from itself, to a side given by another angle.
fn veer(d: V3, tilt: f64, round: f64) -> V3 {
    let x = if d.y.abs() > 0.9 { V3::X } else { V3::Y }.cross(d).normalize_or_zero();
    let side = x * round.cos() + d.cross(x) * round.sin();
    (d * tilt.cos() + side * tilt.sin()).normalize_or_zero()
}

// ---------------------------------------------------------------- branching corals

/// How a staghorn or a bush grows.
struct Horns {
    stems: u32,
    /// How often a stem divides.
    forks: u32,
    thick: f64,
    long: f64,
    /// How far the stems lean out, and how far the branches part.
    lean: f64,
    tight: f64,
}

/// A branching coral while it grows.
struct Growth {
    m: Shape,
    r: Rng,
    fine: Fine,
}

/// A thicket of tapering horns with pale tips.
fn thicket(seed: u32, fine: Fine, how: &Horns) -> Model {
    let mut g = Growth { m: Shape::default(), r: Rng(seed), fine };
    for i in 0..how.stems {
        let (s, c) = (i as f64 / how.stems as f64 * TAU + g.r.next()).sin_cos();
        let (out, lean) = if i == 0 { (0.0, 0.2 * how.lean) } else { (0.16 + 0.16 * g.r.next(), how.lean) };
        let long = how.long * (0.9 + 0.3 * g.r.next());
        let level = if fine < Fine::Rich { (i % 2).min(how.forks) } else { 0 };
        g.horn(how, v3(out * c, -0.08, out * s), v3(c * lean, 1.0, s * lean).normalize_or_zero(), long, how.thick, level);
    }
    g.m.pack()
}

/// Sea fan: a lace of branches in one plane.
fn fan(seed: u32, fine: Fine) -> Model {
    let mut g = Growth { m: Shape::default(), r: Rng(seed), fine };
    g.twig(seed as f64, v3(0.0, -0.05, 0.0), 0.0, 0.30, 0.038, 0);
    g.m.pack()
}

impl Growth {
    fn horn(&mut self, how: &Horns, from: V3, dir: V3, long: f64, wide: f64, level: u32) {
        let (mut points, mut d, r) = ([from; 3], dir, &mut self.r);
        for i in 0..2 {
            let stray = v3(0.34 * (r.next() - 0.5), 0.2 * (r.next() - 0.5), 0.34 * (r.next() - 0.5));
            d = (d.lerp(V3::Y, 0.20) + stray).normalize_or_zero();
            points[i + 1] = points[i] + d * (long / 2.0);
        }
        let last = level == how.forks;
        let tip = |t: f64| if last { smooth(0.45, 1.0, t) } else { 0.10 * level as f64 * t };
        let paint = |t: f64, p: V3| [tip(t), 0.75 + 0.25 * t, 0.0, smooth(-0.1, 0.62, (p.x * 0.75).hypot(p.y))];
        self.m.tube(&self.fine.bends(points), |t| wide * mix(1.0, if last { 0.42 } else { 0.74 }, t), self.fine.of([3, 4, 5]), true, paint, |_, _| stiff(Knobs, 1.0));
        if last {
            return;
        }
        let n = if level == 0 || r.next() < 0.35 { 3 } else { 2 };
        let turn = r.next() * TAU;
        for i in 0..n {
            let d = veer(d, how.tight * (0.65 + 0.7 * self.r.next()), turn + i as f64 / n as f64 * TAU + 0.5 * self.r.next());
            let long = long * (0.72 + 0.22 * self.r.next());
            self.horn(how, points[2], d, long, wide * 0.72, level + 1);
        }
        if self.fine == Fine::Rich && level < 2 {
            let d = veer(dir, 0.9, self.r.next() * TAU);
            self.horn(how, points[1], d, long * 0.6, wide * 0.6, (level + 1).max(how.forks - 1));
        }
    }

    /// a: which way it grows in the plane of the fan
    fn twig(&mut self, seed: f64, from: V3, mut a: f64, long: f64, wide: f64, level: u32) {
        let mut points = [from; 3];
        for i in 0..2 {
            let p = points[i];
            a += 0.22 * (self.r.next() - 0.5);
            points[i + 1] = v3(p.x + a.sin() * long * 0.5, p.y + a.cos() * long * 0.5, 0.10 * noise(p.x * 1.4 + seed, p.y * 1.4));
        }
        let levels = self.fine.of([4, 4, 5]);
        let paint = |t: f64, _| [(level as f64 + t) / (levels + 1) as f64, 0.95, 0.0];
        self.m.tube(&self.fine.bends(points), |t| wide * mix(1.0, 0.72, t), 3, level == levels, paint, |_, p| soft(Smooth, 0.42 * p.y.max(0.0).powf(1.5), seed * 0.37));
        if level == levels {
            return;
        }
        for side in if level < 2 { &[-0.62, 0.0, 0.62][..] } else { &[-0.37, 0.37] } {
            let a = a + side + 0.12 * (self.r.next() - 0.5);
            let long = long * (0.80 + 0.12 * self.r.next());
            self.twig(seed, points[2], a, long, (wide * 0.70).max(0.0085), level + 1);
        }
    }
}

/// Fingers: thick upright columns with round ends.
fn fingers(seed: u32, fine: Fine) -> Model {
    let (mut m, mut r) = (Shape::default(), Rng(seed));
    for i in 0..15 {
        let i = i as f64;
        let ((s, c), out) = ((i * 2.4 + 0.5 * r.next()).sin_cos(), 0.72 * ((i + 0.3) / 15.0).sqrt());
        let tall = 0.95 * (1.05 - 0.55 * out) * (0.75 + 0.4 * r.next());
        let wide = 0.125 * (0.85 + 0.35 * r.next());
        let along: &[f64] = if fine == Fine::Rough { &[0.0, 0.5, 1.0] } else { &[0.0, 0.3, 0.6, 0.85, 1.0] };
        let points: Vec<_> = along.iter().map(|t| v3(c, 0.0, s) * (out + 0.45 * out * t * t * tall) + V3::Y * (tall * t - 0.1)).collect();
        let radius = |t: f64| wide * (0.85 + 0.22 * (t * 2.6 + i).sin()) * if t > 0.86 { (1.0 - ((t - 0.86) / 0.165).powi(2)).max(0.05).sqrt() } else { 1.0 };
        m.tube(&points, radius, fine.of([4, 5, 7]), true, |t, p| [smooth(0.55, 1.0, t), 0.7 + 0.3 * t, 0.0, smooth(-0.1, 0.55, p.y)], |_, _| stiff(Knobs, 1.5));
    }
    m.pack()
}

// ---------------------------------------------------------------- solid corals

/// A closed skin round a dome, down to an angle from its top. shape(direction) gives how far out it is.
fn dome(down: f64, shape: impl Fn(V3) -> f64) -> impl Fn(f64, f64) -> V3 {
    move |u, v| {
        let ((s, c), (out, up)) = ((u * TAU).sin_cos(), (v * down).sin_cos());
        let d = v3(out * c, up, out * s);
        d * shape(d)
    }
}
/// How open to the sky a dome is at a height. room: above which nothing shades it
fn open(y: f64, room: f64) -> f64 {
    0.35 + 0.65 * smooth(-0.15, room, y)
}

/// Brain and star corals: low domes. The pattern is drawn by the skin.
fn brain(seed: u32, fine: Fine, pattern: Pattern, grain: f64) -> Model {
    let mut m = Shape::default();
    let shape = |d: V3| (0.94 + 0.13 * noise(d.x * 1.5 + seed as f64, d.z * 1.5 + d.y)) * (1.0 - 0.24 * d.y * d.y);
    let (nu, nv) = fine.of([(10, 5), (14, 6), (22, 10)]);
    m.sheet(dome(1.95, shape), nu, nv, |_, _, p| [0.0, 1.0, 0.0, open(p.y, 0.35)], |_, _, _| stiff(pattern, grain));
    m.pack()
}

/// n balls grown together: boulders with a few big lobes, or cauliflowers with many small ones.
/// out: how far out their middles are
fn lobes(seed: u32, fine: Fine, n: usize, size: f64, out: f64, grain: f64) -> Model {
    let (mut m, mut r, many) = (Shape::default(), Rng(seed), n > 12);
    let ball = |i| {
        let y = 1.0 - 1.15 * (i as f64 + 0.5) / n as f64;
        let ((s, c), flat) = ((i as f64 * 2.39996 + 0.7 * r.next()).sin_cos(), (1.0 - y * y).max(0.0).sqrt());
        (v3(flat * c, y * 0.85, flat * s) * out, size * (0.8 + 0.4 * r.next()))
    };
    let balls: Vec<_> = (0..n).map(ball).collect();
    let shape = |d: V3| {
        balls.iter().fold(out * 0.80, |far: f64, (at, r)| {
            let b = d.dot(*at);
            let k = b * b - at.length_squared() + r * r;
            if b > 0.0 && k > 0.0 { far.max(b + k.sqrt()) } else { far }
        })
    };
    let tip = |p: V3| if many { smooth(out * 0.86, out + size * 0.9, p.length()) } else { 0.25 * smooth(0.2, 1.0, p.y) };
    let (nu, nv) = fine.of(if many { [(17, 8), (23, 11), (36, 17)] } else { [(12, 5), (15, 7), (24, 11)] });
    m.sheet(dome(1.95, shape), nu, nv, |_, _, p| [tip(p), 1.0, 0.0, open(p.y, 0.45)], |_, _, _| stiff(Knobs, grain));
    m.pack()
}

/// Table coral: a wide thin plate on a foot, open to the light.
fn table(seed: u32, fine: Fine) -> Model {
    let (mut m, (nu, rings), q) = (Shape::default(), fine.of([(20, [3, 2]), (26, [6, 4]), (44, [6, 4])]), seed as f64 * 1.7);
    let rim = |a: f64| 0.93 + 0.10 * (2.0 * a + q).sin() + 0.06 * (5.0 * a + 2.0 * q).sin() + 0.030 * (11.0 * a + 3.0 * q).sin() + 0.018 * (23.0 * a).sin();
    let top = |u: f64, v: f64| {
        let ((s, c), l) = ((u * TAU).sin_cos(), v.max(0.012) * rim(u * TAU));
        v3(l * c, 0.46 + 0.13 * l * l + 0.05 * noise(l * c * 1.7 + q, l * s * 1.7), l * s)
    };
    let under = |u: f64, v: f64| {
        let v = 1.004 * v;
        top(u, v) - V3::Y * (0.034 + 0.30 * (1.0 - v).powi(4) + 0.03 * (1.0 - v))
    };
    // Leaves, because their rims do not quite meet
    m.leaf(top, nu, rings[0], |_, v, _| [smooth(0.70, 1.0, v), 0.86 + 0.14 * v, 0.0], |_, _, _| stiff(Knobs, 2.2));
    m.leaf(under, nu, rings[1], |_, v, _| [smooth(0.85, 1.0, v), 0.6, 0.0, 0.30 + 0.4 * v], |_, _, _| stiff(Ribs, 1.0));
    let foot = [v3(0.0, -0.15, 0.0), v3(0.02, 0.1, 0.0), v3(0.0, 0.26, 0.01), v3(0.0, 0.40, 0.0)];
    m.tube(&foot, |t| 0.15 + 0.12 * (1.0 - t).powi(2) + 0.10 * t.powi(4), fine.of([5, 7, 7]), false, |_, _| [0.0, 0.5, 0.0, 0.35], |_, _| stiff(Knobs, 1.0));
    m.pack()
}

/// Lettuce coral: thin curled plates, one behind the other.
pub fn lettuce(seed: u32, fine: Fine) -> Model {
    let (mut m, mut r) = (Shape::default(), Rng(seed));
    let (n, nu, nv) = fine.of([(5, 6, 2), (5, 9, 3), (8, 16, 5)]);
    for i in 0..n {
        let behind = i as f64 / n as f64;
        let (a, wide, q) = (i as f64 * 2.4 + 0.5 * r.next(), 1.0 + 0.5 * r.next(), r.next() * 9.0);
        let plate = |u: f64, v: f64| {
            let (s, c) = (a + (u - 0.5) * 2.0 * wide).sin_cos();
            let out = 0.08 + (0.62 + 0.42 * behind) * v * (1.0 - 0.28 * (2.0 * u - 1.0).powi(4)) * (1.0 + 0.05 * (u * 21.0 + q).sin());
            let up = (0.86 - 0.42 * behind) * v.powf(1.35) * (1.0 + 0.10 * (u * 9.0 + q).sin()) + 0.055 * v * v * (u * 23.0 + q).sin();
            v3(out * c, up - 0.05, out * s)
        };
        m.leaf(plate, nu, nv, |_, v, _| [smooth(0.55, 1.0, v), 0.62 + 0.38 * v, 0.0, 0.35 + 0.65 * v], |_, _, _| stiff(Ribs, 1.2));
    }
    m.pack()
}

// ---------------------------------------------------------------- soft things

/// Anemone: a carpet of swaying tentacles.
fn anemone(seed: u32, fine: Fine) -> Model {
    let (mut m, mut r, n) = (Shape::default(), Rng(seed), fine.of([56, 56, 150]));
    m.sheet(dome(1.8, |d| 0.56 * (1.0 - 0.45 * d.y)), 12, 4, |_, _, p| [0.0, 1.0, 0.0, open(p.y, 0.35)], |_, _, _| stiff(Smooth, 1.0));
    for i in 0..n {
        let ((s, c), l) = ((i as f64 * 2.39996).sin_cos(), ((i as f64 + 0.5) / n as f64).sqrt());
        let tall = 0.50 * (1.05 - 0.25 * l) * (0.8 + 0.4 * r.next());
        let (out, phase) = (0.10 + 0.95 * l + 0.5 * (r.next() - 0.5), r.next());
        let foot = v3(0.56 * l * c, 0.29 * (1.0 - l * l) - 0.02, 0.56 * l * s);
        let points = [0.0, 0.4, 0.75, 1.0].map(|t| foot + (v3(c, 0.0, s) * (out * (1.0 - 0.25 * t)) + V3::Y * (1.0 - 0.55 * l * t)) * (tall * t));
        let radius = |t: f64| 0.044 * (1.0 - 0.30 * t) + if t > 0.7 { 0.014 } else { 0.0 };
        let paint = |t: f64, _| [smooth(0.72, 1.0, t), 0.72 + 0.28 * t, 0.0, 0.45 + 0.55 * t];
        m.tube(&points, radius, fine.of([3, 3, 4]), true, paint, |t, _| soft(Smooth, 0.75 * t * t, phase));
    }
    m.pack()
}

/// Up the outside of a sponge, over its lip and down again inside: height, radius, how light it is.
const WALL: [[f64; 3]; 9] = [
    [0.0, 0.62, 0.55], [0.12, 0.80, 0.7], [0.45, 0.92, 0.85], [0.82, 1.02, 0.95], [0.97, 1.08, 1.0], [1.0, 0.98, 1.0], [0.97, 0.80, 0.55], [0.80, 0.68, 0.16], [0.55, 0.60, 0.04],
];
/// Tube sponges: open pipes with thick lips.
fn pipes(seed: u32, fine: Fine) -> Model {
    const N: f64 = WALL.len() as f64 - 1.0;
    let (mut m, mut r) = (Shape::default(), Rng(seed));
    for i in 0..4 {
        let ((s, c), out) = ((i as f64 * 2.2 + r.next()).sin_cos(), 0.30 + 0.14 * r.next());
        let (tall, wide, lean) = (1.15 * (0.62 + 0.5 * r.next()), 0.20 * (0.8 + 0.4 * r.next()), 0.30 * r.next());
        let wall = |u: f64, v: f64| {
            let (k, b) = ((v * N).min(N - 1.0) as usize, (1.0 - u) * TAU);
            let [y, far, _] = mix3(WALL[k], WALL[k + 1], v * N - k as f64);
            let far = wide * far * (1.0 + 0.05 * (2.0 * b + i as f64).sin());
            v3(c, 0.0, s) * (out + lean * y * y * tall) + v3(far * b.cos(), y * tall - 0.06, far * b.sin())
        };
        let paint = |_, v: f64, _| {
            let k = (v * N).round() as usize;
            [if (4..7).contains(&k) { 0.8 } else { 0.15 }, WALL[k][2], 0.0, WALL[k][2]]
        };
        m.sheet(wall, fine.of([6, 7, 11]), N as u32, paint, |_, _, _| stiff(Ribs, 1.6));
    }
    m.pack()
}

fn starfish(fine: Fine) -> Model {
    let mut m = Shape::default();
    let star = |u: f64, v: f64| {
        let ((s, c), arm) = ((u * TAU).sin_cos(), (2.5 * u * TAU).cos().abs().powf(1.7));
        let out = v * (0.26 + 0.74 * arm);
        v3(out * c, 0.015 + 0.17 * (1.0 - v.powf(2.4)) * (1.0 - 0.55 * v * arm), out * s)
    };
    let (nu, nv) = fine.of([(20, 3), (30, 4), (50, 6)]);
    m.sheet(star, nu, nv, |_, v, _| [smooth(0.6, 1.0, v), 1.0, 0.0], |_, _, _| stiff(Knobs, 1.8));
    m.pack()
}

/// A coconut palm.
pub fn palm(seed: u32, few: bool) -> Model {
    let (mut m, mut r) = (Shape::default(), Rng(seed));
    let (bend, (s, c)) = (0.24 + 0.18 * r.next(), (r.next() * 6.0).sin_cos());
    let trunk: [V3; 9] = std::array::from_fn(|i| {
        let t = i as f64 / 8.0;
        v3(bend * t * t * c, t - 0.05, bend * t * t * s)
    });
    let radius = |t: f64| 0.040 * (1.0 - 0.42 * t) + 0.024 * (1.0 - t).powi(6);
    m.tube(&trunk, radius, if few { 6 } else { 8 }, false, |_, _| [0.0, 0.9, 0.0], |t, _| soft(Wood, 0.05 * t * t, seed as f64));
    let (fronds, leaves) = if few { (9, 9) } else { (13, 16) };
    for i in 0..fronds {
        let (s, c) = (i as f64 * 2.4 + 0.3 * r.next()).sin_cos();
        let rise = mix(0.95, -0.25, i as f64 / fronds as f64) + 0.15 * r.next();
        let (long, sag) = (0.60 + 0.12 * r.next(), 0.62 + 0.3 * r.next());
        // A rib that arches over, with a row of leaflets hanging from either side
        let rib = |t: f64| trunk[8] + (v3(c, 0.0, s) * (1.0 - 0.18 * t) + V3::Y * (rise - sag * t)) * (long * t);
        let swing = |t: f64| soft(Leaf, 0.05 + 0.13 * t * t, (seed + i) as f64);
        m.tube(&[0.0, 0.25, 0.5, 0.75, 1.0].map(rib), |t| 0.0085 * (1.0 - 0.8 * t), 3, false, |_, _| [1.0, 1.0, 0.0], |t, _| swing(t));
        for side in [-1.0, 1.0] {
            for j in 0..leaves {
                let t = 0.12 + 0.86 * (j as f64 + 0.5) / leaves as f64;
                let (p, l) = (rib(t), 0.21 * (PI * (0.16 + 0.84 * t).min(0.985)).sin().powf(0.7) + 0.015);
                let along = (rib((t + 0.02).min(1.0)) - p).normalize_or_zero();
                let out = (v3(-s, 0.0, c) * side + along * 0.65 - V3::Y * (0.42 + 0.25 * r.next())).normalize_or_zero();
                let n = out.cross(along).normalize_or_zero();
                let n = if n.y < 0.0 { -n } else { n };
                let paint = [0.80 + 0.20 * r.next(), 0.86 + 0.14 * r.next(), 0.0, 0.75];
                let (w, mid, tip) = (along * 0.0145, p + out * (l * 0.55), p + out * l - V3::Y * (0.175 * l));
                let [a, b, c, d, e] = [p - w, p + w, mid + w, mid - w, tip].map(|q| m.add(q, n, paint, swing(t)));
                m.faces(&[a, b, c, a, c, d, d, c, e]);
            }
        }
    }
    m.pack()
}

// ---------------------------------------------------------------- all of them

/// What grows on the reef.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Coral {
    Staghorn,
    Bush,
    Fingers,
    Fan,
    Maze,
    Stars,
    Boulder,
    Cauliflower,
    Table,
    Lettuce,
    Anemone,
    Pipes,
    Starfish,
}

/// How finely a model is made.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fine {
    /// For low quality.
    Rough,
    Plain,
    Rich,
}
impl Fine {
    /// The one of three that is meant for it.
    fn of<T: Copy>(self, each: [T; 3]) -> T {
        each[self as usize]
    }
    /// The points along a branch: a rough one is straight.
    fn bends(self, [a, b, c]: [V3; 3]) -> Vec<V3> {
        if self == Fine::Rough { vec![a, c] } else { vec![a, b, c] }
    }
}

/// Builds the models of a coral: a few that differ a little.
/// tiny: simpler shapes, for the smallest bushes and cauliflowers
pub async fn models(coral: Coral, fine: Fine, tiny: bool) -> Vec<Model> {
    let (seeds, build): (&[u32], &dyn Fn(u32) -> Model) = match (coral, tiny) {
        (Coral::Staghorn, _) => (&[3, 11, 24], &|s| thicket(s, fine, &Horns { stems: 8, forks: 2, thick: 0.070, long: 0.44, lean: 0.75, tight: 0.55 })),
        (Coral::Bush, true) => (&[7, 19], &|s| thicket(s, fine, &Horns { stems: 9, forks: 0, thick: 0.075, long: 0.95, lean: 1.0, tight: 0.55 })),
        (Coral::Bush, _) => (&[5, 17], &|s| thicket(s, fine, &Horns { stems: 13, forks: 1, thick: 0.062, long: 0.50, lean: 1.0, tight: 0.62 })),
        (Coral::Fingers, _) => (&[2, 9], &|s| fingers(s, fine)),
        (Coral::Fan, _) => (&[1, 4, 7], &|s| fan(s, fine)),
        (Coral::Maze, _) => (&[1, 6], &|s| brain(s, fine, Maze, 1.0)),
        (Coral::Stars, _) => (&[3, 8], &|s| brain(s, fine, Stars, 2.1)),
        (Coral::Boulder, _) => (&[4, 12], &|s| lobes(s, fine, 7, 0.50, 0.52, 1.9)),
        (Coral::Cauliflower, true) => (&[6, 21], &|s| lobes(s, fine, 12, 0.34, 0.66, 1.7)),
        (Coral::Cauliflower, _) => (&[6, 21, 33], &|s| lobes(s, fine, 34, 0.20, 0.80, 1.7)),
        (Coral::Table, _) => (&[1, 5, 8], &|s| table(s, fine)),
        (Coral::Lettuce, _) => (&[2, 13], &|s| lettuce(s, fine)),
        (Coral::Anemone, _) => (&[1], &|s| anemone(s, fine)),
        (Coral::Pipes, _) => (&[3, 10], &|s| pipes(s, fine)),
        (Coral::Starfish, _) => (&[0], &|_| starfish(fine)),
    };
    let mut list = vec![];
    for seed in seeds {
        list.push(build(*seed));
        pause().await;
    }
    list
}

// ---------------------------------------------------------------- planting

/// Colours of the body and of the tips.
pub type Hue = [[f64; 3]; 2];

/// A copy of a model in a garden.
pub struct Plant<'a> {
    pub model: &'a Model,
    /// Its foot, the way it grows, and how it is turned about that.
    pub at: V3,
    pub up: V3,
    pub yaw: f64,
    pub size: f64,
    pub hue: Hue,
    pub light: f64,
}

/// Makes one big mesh of a garden.
pub async fn grow(garden: &[Plant<'_>]) -> Model {
    let sum = |of: fn(&Model) -> usize| garden.iter().map(|p| of(p.model)).sum();
    let (n, index, thin) = (sum(|m| m.position.len()), sum(|m| m.index.len()), sum(|m| m.thin.len()));
    let mut all = Model {
        position: Vec::with_capacity(n),
        normal: Vec::with_capacity(n),
        paint: Vec::with_capacity(n),
        rig: Vec::with_capacity(n),
        index: Vec::with_capacity(index),
        thin: Vec::with_capacity(thin),
    };
    let (wide, single) = (|v: &[f32; 3]| V3::from(v.map(f64::from)), |v: V3| v.as_vec3().to_array());
    let mut busy = 0;
    for &Plant { model: m, at, up, yaw, size, hue: [body, tips], light } in garden {
        let z = v3(yaw.cos(), 0.0, yaw.sin()).cross(up).normalize_or_zero();
        let turn = M3::from_cols(up.cross(z), up, z);
        let first = all.position.len() as u32;
        all.position.extend(m.position.iter().map(|p| single(at + turn * wide(p) * size)));
        all.normal.extend(m.normal.iter().map(|n| single((turn * wide(n)).normalize_or_zero())));
        all.paint.extend(m.paint.iter().map(|&[tip, shade, _, open]| {
            let [tip, shade] = [tip, shade].map(|v| (v as f64 / 255.0).powi(2));
            let [r, g, b] = mix3(body, tips, tip).map(|c| paint(c * shade * light));
            [r, g, b, open]
        }));
        all.rig.extend(m.rig.iter().map(|&[sway, phase, pattern, fine]| [(sway as f64 * size) as f32, (phase as f64 + at.x) as f32, pattern, fine]));
        all.index.extend(m.index.iter().map(|i| first + i));
        all.thin.extend(m.thin.iter().map(|i| first + i));
        busy += m.position.len();
        if busy > 4000 {
            busy = 0;
            pause().await;
        }
    }
    all
}
