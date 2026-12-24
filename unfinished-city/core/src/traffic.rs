//! Everything that moves: trains keep to the rail lines, skiffs thread the canyon, airships cross above it, birds turn on the
//! updraughts and vents let off steam. All of it follows from the time alone.
use crate::{
    builder::*,
    city::{Rail, Site, Vent},
    math::*,
    plan::*,
    sheets::Camera,
};
use bytemuck::{Pod, Zeroable};
use Skin::*;

/// The kinds of vehicle, in the order of their models.
#[derive(Clone, Copy)]
enum Craft {
    Nose,
    Coach,
    Skiff,
    Freighter,
    Airship,
}
pub const MODELS: usize = 5;
/// The most puffs of steam and wing strokes at a time.
pub const PUFFS: usize = 24;
pub const WINGS: usize = 9 * 26 * 2;
/// Trains farther away than this are left out.
const FAR: f64 = 3000.0;

/// Where one of them is: relative to the eye, with its scale, and turned by yaw and pitch given as (cos, sin, sin, cos).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Place {
    pub p: [f32; 3],
    pub scale: f32,
    pub turn: [f32; 4],
}
/// What moves, as it is at one moment.
#[derive(Default)]
pub struct Moment {
    pub places: [Vec<Place>; MODELS],
    /// Centres and sizes of the puffs, and how thick they are.
    pub puffs: Vec<([f32; 4], f32)>,
    /// Birds are two strokes each.
    pub wings: Vec<Stroke>,
}

struct Line {
    path: Vec<V3>,
    /// How far along the line each point is.
    run: Vec<f64>,
    len: f64,
    gauge: f64,
}
struct Train {
    line: usize,
    way: f64,
    from: f64,
    speed: f64,
    cars: usize,
}
/// Light craft weave through the canyon; heavier ones hold their height.
struct Weaver {
    craft: Craft,
    z: f64,
    side: f64,
    up: f64,
    way: f64,
    speed: f64,
    ph: f64,
}
struct Cruiser {
    craft: Craft,
    p: V3,
    yaw: f64,
    speed: f64,
    scale: f64,
}
struct Bird {
    ph: f64,
    out: f64,
    up: f64,
    luck: f64,
    beat: f64,
}
struct Flock {
    p: V3,
    r: f64,
    birds: Vec<Bird>,
    turn: f64,
    ph: f64,
}

pub struct Traffic {
    lines: Vec<Line>,
    trains: Vec<Train>,
    weavers: Vec<Weaver>,
    cruisers: Vec<Cruiser>,
    flocks: Vec<Flock>,
    vents: Vec<Vent>,
}

/// The way from the eye to the nearest copy of something, along one axis.
fn near(d: f64) -> f64 {
    wrap(d + P / 2.0, P) - P / 2.0
}

impl Traffic {
    pub fn new(rails: &[Rail], vents: Vec<Vent>) -> Self {
        let r = Rng::new(99);
        let measure = |t: &Rail| {
            let mut run = vec![0.0];
            for w in t.path.windows(2) {
                run.push(run[run.len() - 1] + dist(w[1], w[0]));
            }
            Line { path: t.path.clone(), len: run[run.len() - 1], run, gauge: t.gauge }
        };
        let lines: Vec<Line> = rails.iter().map(measure).collect();
        let mut trains = vec![];
        for (line, l) in lines.iter().enumerate() {
            let (ways, n): (&[f64], _) = if l.gauge > 0.0 { (&[1.0, -1.0], 4) } else { (&[1.0], 3) };
            for &way in ways {
                let mut pace = None; // the same for all of them, or they would run into each other
                for k in 0..n {
                    let from = (k as f64 + r.next() * 0.5) / n as f64 * l.len;
                    let speed = r.range(24.0, 36.0);
                    trains.push(Train { line, way, from, speed: *pace.get_or_insert(speed), cars: r.int(6, 9) as usize });
                }
            }
        }
        let weaver = |_| Weaver {
            craft: if r.chance(0.86) { Craft::Skiff } else { Craft::Freighter },
            z: r.next() * P,
            side: r.range(-0.6, 0.6),
            up: if r.chance(0.7) { r.range(70.0, 260.0) } else { r.range(-130.0, -70.0) },
            way: r.sign(),
            speed: r.range(30.0, 70.0),
            ph: r.next() * 9.0,
        };
        let weavers = (0..64).map(weaver).collect();
        let cruiser = |_| {
            let (x, z, y) = (r.next() * P, r.next() * P, r.range(620.0, 1120.0));
            let yaw = round(r.next() * 4.0) * PI / 2.0 + r.range(-0.12, 0.12);
            let speed = r.range(26.0, 60.0);
            let craft = if r.chance(0.62) { Craft::Skiff } else { Craft::Freighter };
            Cruiser { craft, p: [x, y, z], yaw, speed, scale: r.range(1.2, 2.0) }
        };
        let mut cruisers: Vec<Cruiser> = (0..40).map(cruiser).collect();
        for [x, z, y, yaw] in [[0.32, 0.5, 610.0, 0.2], [0.62, 0.2, 760.0, 2.9], [0.45, 0.8, 890.0, 0.5], [0.9, 0.55, 1020.0, 4.0]] {
            cruisers.push(Cruiser { craft: Craft::Airship, p: [x * P, y, z * P], yaw, speed: 7.0, scale: 1.0 });
        }
        let flock = |i| {
            let z = (i as f64 + r.next() * 0.6) / 9.0 * P;
            let p = [gx(z) + r.range(-0.5, 0.5) * gw(z), way_y(z) + r.range(-20.0, 110.0), z];
            let radius = r.range(26.0, 60.0);
            let bird = |_| Bird {
                ph: r.next() * 1.6,
                out: r.range(-9.0, 9.0),
                up: r.range(-9.0, 9.0),
                luck: r.next() * 6.0,
                beat: r.range(7.0, 10.0),
            };
            let birds = (0..r.int(12, 26)).map(bird).collect();
            Flock { p, r: radius, birds, turn: r.range(0.1, 0.18) * r.sign(), ph: r.next() * 9.0 }
        };
        let flocks = (0..9).map(flock).collect();
        Traffic { lines, trains, weavers, cruisers, flocks, vents }
    }

    /// Where everything is `time` seconds in, seen from here.
    pub fn at(&self, time: f64, from: &Camera, now: &mut Moment) {
        let eye = from.p;
        // of far things the copy nearest to a point ahead is shown, so that they change sides out of sight
        let ahead = [from.yaw.sin(), from.yaw.cos()].map(|x| x * from.pitch.cos() * 1500.0);
        let far = |x: f64, z: f64| {
            let around = |d: f64, a: f64| near(d - a) + a;
            [around(x - eye[0], ahead[0]), around(z - eye[2], ahead[1])]
        };
        self.steam(time, eye, &mut now.puffs);
        for places in &mut now.places {
            places.clear();
        }
        let mut put = |craft: Craft, p: V3, d: V3, scale: f64| {
            let or_one = |x: f64| if x == 0.0 { 1.0 } else { x };
            let h = or_one(hypot([d[0], d[2]]));
            let l = or_one(hypot([h, d[1]]));
            let turn = [d[2] / h, d[0] / h, -d[1] / l, h / l].map(|x| x as f32);
            now.places[craft as usize].push(Place { p: p.map(|x| x as f32), scale: scale as f32, turn });
        };

        for t in &self.trains {
            let line = &self.lines[t.line];
            let (lead, off) = (t.from + t.way * t.speed * time, line.gauge * t.way);
            for i in 0..t.cars {
                let s = lead - t.way * i as f64 * 27.0;
                let p = line.at(s, off);
                let [x, z] = far(p[0], p[2]);
                if x * x + z * z > FAR * FAR {
                    continue;
                }
                // both ends of a train have a nose
                let (a, b, end) = (line.at(s - 8.0, off), line.at(s + 8.0, off), i == 0 || i == t.cars - 1);
                let k = if i == t.cars - 1 { -t.way } else { t.way };
                let d = mul([near(b[0] - a[0]), b[1] - a[1], near(b[2] - a[2])], k);
                put(if end { Craft::Nose } else { Craft::Coach }, [x, p[1] - eye[1] + 0.1, z], d, 1.0);
            }
        }
        for c in &self.weavers {
            let at = |q: f64| {
                let z = c.z + c.way * c.speed * q;
                let x = gx(z) + (c.side + 0.12 * (q * 0.21 + c.ph).sin()) * gw(z);
                [x, way_y(z) + c.up + 9.0 * (q * 0.33 + c.ph * 2.0).sin(), z]
            };
            let (p, q) = (at(time), at(time + 0.4));
            let (x, z) = (near(p[0] - eye[0]), near(p[2] - eye[2]));
            if x * x + z * z < 1800.0 * 1800.0 {
                put(c.craft, [x, p[1] - eye[1], z], sub(q, p), 1.0);
            }
        }
        for c in &self.cruisers {
            let (s, k) = c.yaw.sin_cos();
            let [x, z] = far(c.p[0] + s * c.speed * time, c.p[2] + k * c.speed * time);
            let sway = if let Craft::Airship = c.craft { 6.0 * (time * 0.05 + c.yaw).sin() } else { 0.0 };
            put(c.craft, [x, c.p[1] + sway - eye[1], z], [s, 0.0, k], c.scale);
        }

        now.wings.clear();
        for f in &self.flocks {
            let (bx, bz) = (near(f.p[0] - eye[0]), near(f.p[2] - eye[2]));
            if bx * bx + bz * bz > 1100.0 * 1100.0 {
                continue;
            }
            for b in &f.birds {
                let ((s, c), g) = ((f.ph + time * f.turn + b.ph).sin_cos(), f.turn.signum());
                let y = f.p[1] - eye[1] + b.up + 5.0 * (time * 0.2 + b.luck).sin();
                let (x, z) = (bx + c * (f.r + b.out), bz + s * (f.r + b.out));
                let glides = (time * 0.6 + b.luck).sin() <= -0.3;
                let flap = (time * b.beat + b.luck).sin() * if glides { 0.12 } else { 0.62 } + 0.12;
                let k = 1.15;
                for e in [-1.0, 1.0] {
                    // wings reach across the line of flight
                    let tip = [x + e * c * k - s * g * 0.25, y + flap * k, z + e * s * k + c * g * 0.25];
                    let m = [230, (now.wings.len() * 53 % 255) as u8, size_code(3.0), line::POLY];
                    let [a, b] = [[x, y, z], tip].map(|p| p.map(|x| x as f32));
                    now.wings.push(Stroke { a, b, m });
                }
            }
        }
    }

    /// The nearest vents, each a few puffs climbing and thinning.
    fn steam(&self, time: f64, eye: V3, puffs: &mut Vec<([f32; 4], f32)>) {
        let from_eye = |v: &Vent| [near(v.p[0] - eye[0]), v.p[1] - eye[1], near(v.p[2] - eye[2])];
        let mut close: Vec<(f64, &Vent, V3)> = vec![];
        for v in &self.vents {
            let p = from_eye(v);
            let d = hypot(p);
            if d < 1500.0 {
                close.push((d / (v.r + 6.0), v, p));
            }
        }
        close.sort_by(|a, b| a.0.total_cmp(&b.0));
        puffs.clear();
        for (_, v, [x, y, z]) in close {
            let mut add = |x: f64, y: f64, z: f64, r: f64, a: f64| puffs.push(([x, y, z, r].map(|x| x as f32), a as f32));
            if v.still {
                add(x, y, z, v.r, v.a);
            } else {
                for i in 0..4 {
                    let t = (time * 0.055 + v.ph + i as f64 / 4.0) % 1.0;
                    let a = v.a * (PI * (t * 1.25 + 0.06).min(1.0)).sin() * (1.0 - t * 0.5);
                    add(x + t * t * 22.0, y + t * v.r * 6.5, z + t * 9.0, v.r * (0.45 + 1.7 * t), a);
                }
            }
            if puffs.len() >= PUFFS {
                puffs.truncate(PUFFS);
                break;
            }
        }
    }
}

impl Line {
    /// The point so far along, and to one side.
    fn at(&self, d: f64, off: f64) -> V3 {
        let d = wrap(d, self.len);
        let b = self.run.partition_point(|s| *s <= d).clamp(1, self.run.len() - 1);
        let (p, q) = (self.path[b - 1], self.path[b]);
        let m = mix(p, q, (d - self.run[b - 1]) / (self.run[b] - self.run[b - 1]));
        let t = sub(q, p);
        let h = hypot([t[0], t[2]]);
        [m[0] + t[2] / h * off, m[1], m[2] - t[0] / h * off]
    }
}

/* ---------------- the vehicles ---------------- */

/// One mesh for each kind of vehicle, larger parts first.
pub fn models() -> [Plot; MODELS] {
    let solo = |seed: u32, build: fn(&mut Builder, &Frame)| {
        let mut b = Builder::new(1e9, 1, seed);
        build(&mut b, &Frame::new([0.0; 3], 0.0));
        let mut k = b.plots.remove(0);
        k.parts.sort_by(|a, b| b.size.total_cmp(&a.size));
        k.index = k.parts.iter().flat_map(|p| &k.index[p.from..p.to]).copied().collect();
        k.strokes.sort_by_key(|s| std::cmp::Reverse(s.m[2]));
        k
    };
    [solo(5, |b, f| coach(b, f, true)), solo(6, |b, f| coach(b, f, false)), solo(8, skiff), solo(9, freighter), solo(10, airship)]
}

/// A coach, 27 m long, with or without a nose. Its section runs sill, side, roof.
fn coach(b: &mut Builder, f: &Frame, nose: bool) {
    let half: [P2; 7] = [[2.1, 0.5], [2.75, 0.95], [2.88, 2.2], [2.82, 3.6], [2.45, 4.75], [1.55, 5.4], [0.0, 5.65]];
    let len = 27.0;
    let (a, e) = (-len / 2.0 + 0.35, len / 2.0 - if nose { 0.0 } else { 0.35 });
    let mut zs = vec![a, 0.0, e];
    if nose {
        zs = vec![a, a + 8.0, a + 15.0];
        zs.extend((1..=9).map(|i| a + 15.0 + (e - a - 15.0) * i as f64 / 9.0));
    }
    let (front, n) = ([0.0, 0.0, 1.0], zs.len());
    for s in [-1.0, 1.0] {
        let mut p = vec![];
        for &z in &zs {
            let t = if nose { clamp((z - (a + 15.0)) / (e - a - 15.0), 0.0, 1.0) } else { 0.0 };
            let (sx, sy, lift) = (1.0 - 0.66 * t.powf(2.3), 1.0 - 0.52 * t.powi(2), 0.7 * t.powi(3));
            p.extend(half.iter().map(|q| [s * q[0] * sx, 0.5 + lift + (q[1] - 0.5) * sy, z]));
        }
        let line_k = |k| match k {
            0 => ink(0.85, 30.0),
            5 => ink(0.4, 5.0),
            _ => None,
        };
        let line_i = |i| if i == 0 || (!nose && i == n - 1) { ink(0.8, 14.0) } else { None };
        let look = Look { skin: Train, tone: 112.0, edge: true, smooth_k: Some(ALL), size: 30.0, ..USUAL };
        b.grid(&p, n, half.len(), Look { line_k: Some(&line_k), line_i: Some(&line_i), ..look });
        // bulkheads
        b.open(&Look { skin: Dark, tone: 170.0, ..USUAL }, 8.0);
        for z in [a, e].into_iter().take(if nose { 1 } else { 2 }) {
            let c = b.vx([0.0, 0.5, z], 0.0, 0.0, front);
            for q in half {
                b.vx([s * q[0], q[1], z], q[0], q[1], front);
            }
            for i in 1..half.len() as u32 {
                b.tri(c, c + i, c + i + 1);
            }
        }
        b.shut();
        if nose {
            b.open(&Look { tone: 130.0, ..USUAL }, 6.0);
            let c = b.vx([0.0, 1.4, e], 0.0, 0.0, front);
            for q in &p[(n - 1) * half.len()..] {
                b.vx(*q, 0.0, 0.0, front);
            }
            for i in 1..half.len() as u32 {
                b.tri(c, c + i, c + i + 1);
            }
            b.shut();
        }
    }
    let dark = Look { skin: Dark, lw: 0.0, ..USUAL };
    b.block(f, [-1.9, 1.9], [0.0, 0.9], [a + 1.0, a + 11.0], dark);
    if !nose {
        b.block(f, [-1.9, 1.9], [0.0, 0.9], [2.0, e - 1.0], dark);
    }
    for [z, w, l] in [[-9.5, 2.2, 4.0], [-3.4, 1.7, 3.0], [1.6, 2.2, 2.4]] {
        let look = Look { skin: Louvre, tone: 120.0, lw: 0.5, ..USUAL };
        b.block(f, [-w / 2.0, w / 2.0], [5.4, 6.05], [z - l / 2.0, z + l / 2.0], look);
    }
    b.line([0.0, 5.67, a], [0.0, 5.67, a + 13.0], 0.3, 3.0, line::POLY);
}

fn skiff(b: &mut Builder, f: &Frame) {
    let (n, m) = (11, 10);
    let mut p = vec![];
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let z = -8.0 + 17.0 * t;
        let w = 3.1 * (PI * (0.16 + t * 0.84).min(1.0)).sin().max(0.0).powf(0.7) + 0.05;
        let h = 1.5 * (PI * (0.12 + t * 0.88).min(1.0)).sin().max(0.0).powf(0.8) + 0.05;
        for k in 0..=m {
            let (s, c) = (k as f64 / m as f64 * TAU).sin_cos();
            p.push([c * w, s * h * if s > 0.0 { 1.15 } else { 0.7 }, z]);
        }
    }
    let hull = Look { skin: Hull, tone: 118.0, edge: true, closed_k: true, smooth_k: Some(ALL), size: 16.0, ..USUAL };
    b.grid(&p, n + 1, m + 1, hull);
    let on = |x, y, z| Frame { o: [x, y, z], ..*f };
    b.lathe(&on(0.0, 1.05, 1.6), &[[1.5, 0.0], [1.25, 0.7], [0.0, 1.0]], [0.0, TAU], 10, Look { skin: Dark, lw: 0.5, ..USUAL });
    for s in [-1.0, 1.0] {
        let fin = [[-3.0, -0.15], [2.4, -0.15], [0.6, 0.2], [-3.0, 0.25]];
        b.extrude(&on(s * 4.4, 0.0, -3.0), &fin, -2.0, 2.0, Look { tone: 126.0, lw: 0.75, ..USUAL });
        let pod = [[s * 6.0, -0.2, -5.2], [s * 6.0, -0.2, -0.6]];
        b.pipe(&pod, 0.8, 8, false, Look { skin: Pipe, tone: 150.0, size: 5.0, ..USUAL });
    }
    let tail = [[-2.8, 0.0], [1.6, 0.0], [-1.8, 2.8], [-3.0, 2.8]];
    b.extrude(&on(0.0, 1.0, -5.4), &tail, -0.14, 0.14, Look { lw: 0.75, ..USUAL });
}

fn freighter(b: &mut Builder, f: &Frame) {
    b.block(f, [-2.4, 2.4], [0.0, 3.2], [-34.0, 26.0], Look { skin: Panels, tone: 134.0, lw: 0.75, ..USUAL });
    let bow = [[26.0, -3.0], [37.0, -1.6], [39.0, 1.4], [33.0, 6.5], [26.0, 7.0]];
    b.extrude(f, &bow, -6.0, 6.0, Look { skin: Panels, tone: 118.0, lw: 0.85, ..USUAL });
    b.block(f, [-5.0, 5.0], [2.6, 4.2], [33.6, 37.0], Look { skin: Dark, lw: 0.4, ..USUAL });
    for i in 0..5 {
        for s in [-1, 1] {
            let x = if s > 0 { [2.7, 9.4] } else { [-9.4, -2.7] };
            let (y, z) = (-5.4 + (i % 2) as f64 * 0.6, i as f64 * 11.6);
            let skin = if i % 3 > 0 { Ribs } else { Panels };
            let tone = 114.0 + ((i * 37 + s * 11) % 40) as f64;
            b.block(f, x, [y, 3.0], [-33.0 + z, -23.4 + z], Look { skin, tone, lw: 0.7, ..USUAL });
        }
    }
    for s in [-1.0, 1.0] {
        for z in [-37.0, 18.0] {
            let pod = [[s * 12.5, 1.0, z - 5.0], [s * 12.5, 1.0, z + 5.0]];
            b.pipe(&pod, 2.6, 12, true, Look { skin: Pipe, tone: 142.0, size: 12.0, ..USUAL });
            b.beam([s * 9.0, 1.4, z], [s * 12.0, 1.2, z], 1.6, 1.0, Look { lw: 0.5, ..USUAL });
        }
    }
}

fn airship(b: &mut Builder, f: &Frame) {
    let (n, m, len) = (26, 20, 210.0);
    let mut p = vec![];
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let z = (t - 0.5) * len;
        let blunt = (t - 0.56_f64).abs() / if t < 0.56 { 0.565 } else { 0.445 };
        let q = 25.0 * (1.0 - blunt.powf(2.4)).max(0.0).powf(0.62) + 0.02;
        for k in 0..=m {
            let (s, c) = (k as f64 / m as f64 * TAU + PI / 2.0).sin_cos();
            p.push([c * q, s * q * 0.94, z]);
        }
    }
    let line_i = |i| if i % 2 > 0 { None } else { ink(0.55, 34.0) };
    let line_k = |k| if k % 2 > 0 { None } else { ink(0.45, 26.0) };
    let hull = Look { skin: Hull, tone: 116.0, edge: true, closed_k: true, smooth_k: Some(ALL), size: 200.0, ..USUAL };
    b.grid(&p, n + 1, m + 1, Look { line_i: Some(&line_i), line_k: Some(&line_k), ..hull });
    let cabin = [[-6.0, -30.0], [34.0, -30.0], [42.0, -25.5], [38.0, -21.5], [-12.0, -21.5]];
    b.extrude(f, &cabin, -4.6, 4.6, Look { skin: Windows, tone: 122.0, lw: 0.8, ..USUAL });
    let fin = Look { skin: Ribs, lw: 0.8, ..USUAL };
    let on = |x, y, z| Frame { o: [x, y, z], ..*f };
    b.extrude(&on(0.0, 20.0, -84.0), &[[-24.0, -8.0], [14.0, -4.0], [-8.0, 18.0], [-26.0, 20.0]], -0.7, 0.7, fin);
    b.extrude(&on(0.0, -34.0, -84.0), &[[-24.0, 22.0], [14.0, 18.0], [-8.0, 2.0], [-26.0, 0.0]], -0.7, 0.7, fin);
    for s in [-1.0, 1.0] {
        let wing = [[-s * 10.0, -22.0], [-s * 10.0, 16.0], [s * 14.0, -6.0], [s * 15.0, -25.0]];
        b.prism(&on(s * 24.0, 0.0, -84.0), &wing, -0.7, 0.7, fin);
        let pod = [[s * 21.0, -19.0, 20.0], [s * 21.0, -19.0, 34.0]];
        b.pipe(&pod, 2.6, 10, false, Look { skin: Pipe, tone: 150.0, size: 12.0, ..USUAL });
        b.beam([s * 14.0, -17.0, 27.0], [s * 20.0, -19.0, 27.0], 1.4, 0.8, Look { lw: 0.5, ..USUAL });
    }
}

impl Site {
    /// What moves through this city.
    pub fn traffic(&mut self) -> Traffic {
        Traffic::new(&self.rails, std::mem::take(&mut self.vents))
    }
}
