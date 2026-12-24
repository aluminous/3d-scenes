//! Cars, vans, buses and lorries: their shapes, and which are drawn where.
//!
//! In a shape x points ahead, y up and z to the right.

use crate::draw::*;
use crate::prelude::*;
use crate::roads::{RoadNet, Track};
use crate::traffic::Traffic;

/// Kinds of vehicle. The first four are those of `Traffic::kind`; some of its cars are drawn as estate cars.
pub const SALOON: usize = 0;
pub const VAN: usize = 1;
pub const BUS: usize = 2;
pub const LORRY: usize = 3;
pub const ESTATE: usize = 4;
/// How many there are.
pub const KINDS: usize = 5;

/// Everything in the model is a little larger than life.
const SCALE: f64 = 1.18;
const SIDES: [f64; 2] = [-1.0, 1.0];

/// Seed 1 stands for the colour of the single vehicle.
const PAINT: Mat = metal([255.0; 3], 238.0).seed(1.0);
const GLASS: Mat = plain([38.0, 48.0, 58.0]).kind(kind::GLASSPANE).tone(150.0);
const DARK: Mat = plain([34.0, 35.0, 38.0]).tone(176.0);
const TYRE: Mat = plain([26.0, 26.0, 28.0]).tone(168.0);
const RIM: Mat = metal([176.0, 180.0, 184.0], 226.0);
const WHITE: Mat = plain([232.0, 233.0, 231.0]).tone(249.0);
const LOAD: Mat = plain([232.0, 232.0, 228.0]).tone(249.0);
const PLATE: Mat = plain([236.0, 236.0, 230.0]).tone(250.0);
const HEAD: Mat = plain([255.0, 244.0, 220.0]).flag(flag::HEAD).tone(250.0);
const TAIL: Mat = plain([176.0, 26.0, 22.0]).flag(flag::TAIL).tone(214.0);
const INDICATOR: Mat = plain([226.0, 130.0, 36.0]).tone(226.0);
const TAXI_SIGN: Mat = plain([252.0, 240.0, 190.0]).flag(flag::TAXI).tone(250.0);
/// Lit rooms behind the windows of a bus, and the board above its windscreen.
const CABIN: Mat = plain([44.0, 56.0, 68.0]).flag(flag::WARM).tone(150.0);
const BOARD: Mat = plain([255.0, 176.0, 60.0]).flag(flag::COLOUR).tone(200.0);

/// Shape of a vehicle; `fine` for close by.
pub fn vehicle(kind: usize, fine: bool) -> Buf {
    step!("vehicleGeometry", Buf::default());
    let mut buf = single(|b| {
        let mut s = Shape { b, fine };
        match kind {
            VAN => s.van(),
            BUS => s.bus(),
            LORRY => s.lorry(),
            _ => s.car(kind == ESTATE),
        }
    });
    for v in &mut buf.v {
        v.pos = v.pos.map(|p| (p as f64 * SCALE) as f32);
    }
    buf
}

/// A vehicle under construction.
struct Shape<'a> {
    b: &'a mut Builder,
    fine: bool,
}

/// A rectangle of the plan from x0 to x1, z to either side.
fn deck(x0: f64, x1: f64, z: f64) -> [P2; 4] {
    [[x0, -z], [x1, -z], [x1, z], [x0, z]]
}

impl Shape<'_> {
    /// A box with sides [ahead, across] round a point of the plan.
    fn block(&mut self, at: P2, size: P2, y: P2, m: &Mat) {
        self.b.cuboid(at, [1.0, 0.0], size[0], size[1], y[0], y[1], m);
    }
    /// An upright panel across the vehicle. It faces ahead if it goes from right to left, else back.
    fn across(&mut self, x: f64, y: P2, z: P2, m: &Mat) {
        self.b.quad([[x, y[0], z[0]], [x, y[0], z[1]], [x, y[1], z[1]], [x, y[1], z[0]]], m);
    }
    /// A panel in the right flank, from the rear to the front, or its mirror image in the left one.
    fn flank(&mut self, side: f64, q: [P3; 4], m: &Mat) {
        let [a, b, c, d] = q;
        self.b.quad(if side > 0.0 { [a, b, c, d] } else { [b, a, d, c] }, m);
    }
    /// A convex panel in one of the flanks with n corners.
    fn fan(&mut self, side: f64, n: usize, corner: impl Fn(usize) -> P3, m: &Mat) {
        for i in 1..n - 1 {
            let (a, b, c) = (corner(0), corner(i), corner(i + 1));
            self.b.quad(if side > 0.0 { [a, b, c, c] } else { [a, c, b, b] }, m);
        }
    }
    /// The painted hull. `line` is its side view from the rear to the front: how far ahead, how high, half the width.
    /// The flanks begin at y0 and bulge out to a belt line.
    fn hull(&mut self, line: &[P3], y0: f64, belt: f64, bulge: f64) {
        for side in SIDES {
            for w in line.windows(2) {
                let (a, b) = (w[0], w[1]);
                let foot = |p: P3| [p[0], y0, side * p[2]];
                let waist = |p: P3| [p[0], belt.min(p[1]), side * (p[2] + bulge)];
                let shoulder = |p: P3| [p[0], p[1], side * p[2]];
                self.flank(side, [foot(a), foot(b), waist(b), waist(a)], &PAINT);
                if a[1].max(b[1]) > belt + 0.02 {
                    self.flank(side, [waist(a), waist(b), shoulder(b), shoulder(a)], &PAINT);
                }
            }
        }
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            self.b.quad([a, b, [b[0], b[1], -b[2]], [a[0], a[1], -a[2]]], &PAINT);
        }
        let (rear, front) = (line[0], line[line.len() - 1]);
        self.across(rear[0], [y0, rear[1]], [-rear[2], rear[2]], &PAINT);
        self.across(front[0], [y0, front[1]], [front[2], -front[2]], &PAINT);
    }
    /// A window in a four-sided face. It covers the shares `u` and `v` of the face's length and height, and stands out
    /// from it by `out`.
    fn window(&mut self, face: [P3; 4], u: P2, v: P2, out: f64) {
        let mix = |a: P3, b: P3, t: f64| -> P3 { std::array::from_fn(|k| lerp(a[k], b[k], t)) };
        let at = |u: f64, v: f64| mix(mix(face[0], face[1], u), mix(face[3], face[2], u), v);
        let q = [at(u[0], v[0]), at(u[1], v[0]), at(u[1], v[1]), at(u[0], v[1])];
        let edge = |to: P3| -> P3 { std::array::from_fn(|k| to[k] - q[0][k]) };
        let n = cross3(edge(q[1]), edge(q[3]));
        let l = hypot3(n[0], n[1], n[2]) / out;
        self.b.quad(q.map(|p| std::array::from_fn(|k| p[k] + n[k] / l)), &GLASS);
    }
    /// A wheel of radius r and width w that stands on the road. Its outer side lies at z.
    fn wheel(&mut self, x: f64, z: f64, r: f64, w: f64, n: usize) {
        let side = sign(z);
        let corner = |i: usize, n: usize, r1: f64, out: f64| {
            let a = i as f64 / n as f64 * TAU;
            [x + cos(a) * r1, r + sin(a) * r1, z + side * out]
        };
        for i in 0..n {
            let (a, b) = (corner(i, n, r, 0.0), corner(i + 1, n, r, 0.0));
            let (c, d) = (corner(i + 1, n, r, -w), corner(i, n, r, -w));
            self.b.quad(if side > 0.0 { [a, d, c, b] } else { [a, b, c, d] }, &TYRE);
        }
        self.fan(side, n, |i| corner(i, n, r, 0.0), &TYRE);
        self.fan(side, 7, |i| corner(i, 7, r * 0.6, 0.012), &RIM);
    }
    /// The dark arch above a wheel.
    fn arch(&mut self, x: f64, z: f64, r: f64) {
        let corner = |i: usize| {
            let a = i as f64 / 7.0 * PI;
            [x + cos(a) * r, 0.36 + sin(a) * (r - 0.02), z]
        };
        self.fan(sign(z), 8, corner, &DARK);
    }
    /// Head and tail lamps, `z` off the middle, with the indicators beside them. `front` and `rear` tell how far ahead
    /// and how high they are.
    fn lamps(&mut self, front: P2, rear: P2, z: f64, size: P2) {
        let (w, h) = (size[0], size[1]);
        let ([xf, yf], [xr, yr]) = (front, rear);
        let (yf, yr) = ([yf - h / 2.0, yf + h / 2.0], [yr - h / 2.0, yr + h / 2.0]);
        for side in SIDES {
            let (a, b) = (side * z - w / 2.0, side * z + w / 2.0);
            self.across(xf, yf, [b, a], &HEAD);
            self.across(xr, yr, [a, b], &TAIL);
            if self.fine {
                let m = INDICATOR.flag(if side > 0.0 { flag::RIGHT } else { flag::LEFT });
                let o = side * (z - w / 2.0 - 0.08);
                self.across(xf, yf, [o + 0.07, o - 0.07], &m);
                self.across(xr, yr, [o - 0.07, o + 0.07], &m);
            }
        }
    }

    fn car(&mut self, estate: bool) {
        // height of the roof, its rear end, and the foot of the rear window
        let (roof, r0, c0) = if estate { (1.6, -1.78, -2.12) } else { (1.46, -1.02, -1.72) };
        if !self.fine {
            self.b.prism(&deck(-2.3, 2.28, 0.9), 0.26, 0.97, &PAINT);
            self.b.loft(&deck(c0, 1.04, 0.83), &deck(r0, 0.3, 0.68), 0.97, roof, &GLASS);
            self.b.cap(&deck(r0, 0.3, 0.68), roof, &PAINT);
            return self.lamps([2.292, 0.66], [-2.312, 0.66], 0.62, [0.34, 0.16]);
        }
        let line: &[P3] = if estate {
            &[[-2.26, 0.98, 0.84], [-2.1, 1.0, 0.85], [1.05, 0.98, 0.85], [1.98, 0.86, 0.82], [2.28, 0.7, 0.78]]
        } else {
            &[
                [-2.3, 0.86, 0.82],
                [-2.16, 0.98, 0.84],
                [-1.7, 1.0, 0.85],
                [1.02, 0.95, 0.85],
                [1.95, 0.82, 0.82],
                [2.28, 0.66, 0.78],
            ]
        };
        self.hull(line, 0.34, 0.66, 0.05);
        self.b.walls(&deck(-2.1, 2.1, 0.74), 0.16, 0.36, &DARK);
        self.cabin(deck(c0, 1.04, 0.83), deck(r0, 0.3, 0.67), roof, estate);
        for x in [-1.42, 1.42] {
            for side in SIDES {
                self.arch(x, side * 0.915, 0.44);
                self.wheel(x, side * 0.925, 0.335, 0.2, 10);
            }
        }
        let rear = if estate { -2.272 } else { -2.312 };
        self.lamps([2.292, 0.64], [rear, 0.76], 0.6, [0.3, 0.13]);
        self.across(2.3, [0.42, 0.52], [0.22, -0.22], &PLATE);
        self.across(if estate { -2.28 } else { -2.32 }, [0.42, 0.52], [-0.22, 0.22], &PLATE);
        for z in [-0.94, 0.94] {
            self.block([0.78, z], [0.14, 0.2], [0.96, 1.08], &PAINT);
        }
        self.block([-0.35, 0.0], [0.26, 0.86], [roof + 0.02, roof + 0.2], &TAXI_SIGN);
    }
    /// Pillars, roof and windows of a car, between two outlines.
    fn cabin(&mut self, foot: [P2; 4], top: [P2; 4], roof: f64, estate: bool) {
        let (lo, hi) = (foot.map(|p| up(p, 0.965)), top.map(|p| up(p, roof)));
        let face = |i: usize| [lo[(i + 1) % 4], lo[i], hi[i], hi[(i + 1) % 4]];
        let [left, front, right, rear] = [face(0), face(1), face(2), face(3)];
        for f in [left, front, right, rear] {
            self.b.quad(f, &PAINT);
        }
        self.b.quad([hi[3], hi[2], hi[1], hi[0]], &PAINT);
        self.window(front, [0.06, 0.94], [0.1, 0.94], 0.012);
        self.window(rear, [0.08, 0.92], [0.14, 0.9], 0.012);
        let mut pane = |face, u| self.window(face, u, [0.12, 0.88], 0.012);
        if estate {
            pane(left, [0.05, 0.38]);
            pane(left, [0.41, 0.7]);
            pane(right, [0.62, 0.95]);
            pane(right, [0.3, 0.59]);
            pane(left, [0.73, 0.96]);
            pane(right, [0.04, 0.27]);
        } else {
            pane(left, [0.05, 0.46]);
            pane(left, [0.5, 0.93]);
            pane(right, [0.54, 0.95]);
            pane(right, [0.07, 0.5]);
        }
    }

    fn van(&mut self) {
        if !self.fine {
            self.b.prism(&deck(-2.7, 1.5, 0.95), 0.26, 2.08, &PAINT);
            self.b.prism(&deck(1.5, 2.7, 0.9), 0.26, 1.02, &PAINT);
            self.b.loft(&deck(1.5, 2.4, 0.9), &deck(1.3, 1.6, 0.88), 1.02, 2.06, &GLASS);
            return self.lamps([2.712, 0.72], [-2.712, 0.96], 0.66, [0.3, 0.2]);
        }
        let line = [[-2.7, 2.06, 0.92], [1.2, 2.1, 0.92], [1.6, 1.94, 0.9], [2.36, 1.14, 0.88], [2.7, 0.9, 0.84]];
        self.hull(&line, 0.36, 1.1, 0.05);
        self.b.walls(&deck(-2.5, 2.5, 0.8), 0.18, 0.38, &DARK);
        let front = [[2.36, 1.14, 0.88], [2.36, 1.14, -0.88], [1.6, 1.94, -0.9], [1.6, 1.94, 0.9]];
        self.window(front, [0.06, 0.94], [0.06, 0.96], 0.014);
        for side in SIDES {
            let (z0, z1) = (side * 0.965, side * 0.94);
            let door = [[1.0, 1.2, z0], [2.16, 1.2, z0], [1.62, 1.82, z1], [1.0, 1.82, z1]];
            self.flank(side, door, &GLASS);
            self.across(-2.712, [1.3, 1.82], [side * 0.45 - 0.36, side * 0.45 + 0.36], &GLASS);
            for x in [-1.7, 1.72] {
                self.arch(x, side * 0.976, 0.46);
                self.wheel(x, side * 0.985, 0.35, 0.22, 10);
            }
            self.block([1.9, side * 1.06], [0.14, 0.2], [1.2, 1.44], &DARK);
        }
        self.lamps([2.712, 0.72], [-2.712, 0.96], 0.66, [0.26, 0.2]);
    }

    fn bus(&mut self) {
        self.b.prism(&deck(-5.6, 5.55, 1.27), 0.34, 3.05, &PAINT);
        self.block([-0.3, 0.0], [9.6, 2.1], [3.05, 3.2], &WHITE);
        if !self.fine {
            self.b.walls(&deck(-5.62, 5.57, 1.285), 1.45, 2.66, &CABIN);
            self.block([-2.6, 0.0], [2.2, 1.7], [3.2, 3.5], &WHITE);
            return self.lamps([5.58, 0.74], [-5.63, 1.1], 0.92, [0.4, 0.26]);
        }
        for side in SIDES {
            self.bus_flank(side);
            for x in [-3.2, 3.35] {
                self.arch(x, side * 1.29, 0.6);
                self.wheel(x, side * 1.3, 0.48, 0.3, 12);
            }
            self.block([5.72, side * 1.36], [0.2, 0.12], [1.7, 2.4], &DARK);
        }
        self.across(5.565, [1.15, 2.5], [1.16, -1.16], &GLASS);
        self.across(5.565, [2.6, 2.94], [0.95, -0.95], &BOARD);
        self.across(-5.615, [1.6, 2.5], [-1.0, 1.0], &GLASS);
        self.block([-2.6, 0.0], [2.2, 1.7], [3.2, 3.5], &WHITE);
        self.block([2.2, 0.0], [1.8, 1.6], [3.2, 3.44], &DARK);
        self.b.walls(&deck(-5.4, 5.4, 1.15), 0.16, 0.36, &DARK);
        self.lamps([5.57, 0.72], [-5.62, 1.1], 0.92, [0.34, 0.2]);
    }
    /// Seven windows with a white band above them; on the right two of them are doors.
    fn bus_flank(&mut self, side: f64) {
        let z = side * 1.285;
        let mut pane = |x: P2, y: P2, m: &Mat| {
            self.flank(side, [[x[0], y[0], z], [x[1], y[0], z], [x[1], y[1], z], [x[0], y[1], z]], m);
        };
        for i in 0..7 {
            let x = -5.3 + i as f64 * 1.52;
            if side > 0.0 && (i == 6 || i == 3) {
                pane([x + 0.06, x + 1.36], [0.5, 2.72], &GLASS);
            } else {
                pane([x, x + 1.4], [1.5, 2.66], &CABIN);
            }
        }
        pane([-5.5, 5.4], [2.74, 2.98], &WHITE);
    }

    fn lorry(&mut self) {
        self.b.prism(&deck(-4.25, 2.0, 1.25), 0.92, 3.75, &LOAD);
        if self.fine {
            self.block([-4.27, 0.0], [0.04, 2.2], [1.05, 3.6], &WHITE);
            self.b.walls(&deck(-4.2, 2.02, 1.26), 0.86, 1.0, &DARK);
            self.hull(
                &[[2.15, 2.75, 1.08], [3.55, 2.72, 1.08], [4.12, 1.75, 1.12], [4.25, 1.2, 1.12]],
                0.42,
                1.2,
                0.04,
            );
            let front = [[4.12, 1.75, 1.12], [4.12, 1.75, -1.12], [3.55, 2.72, -1.08], [3.55, 2.72, 1.08]];
            self.window(front, [0.05, 0.95], [0.06, 0.94], 0.014);
            for side in SIDES {
                let (z0, z1) = (side * 1.17, side * 1.13);
                let door = [[2.75, 1.75, z0], [3.98, 1.75, z0], [3.56, 2.5, z1], [2.75, 2.5, z1]];
                self.flank(side, door, &GLASS);
                self.block([4.05, side * 1.3], [0.16, 0.16], [1.75, 2.3], &DARK);
                for x in [-3.0, -1.95, 3.1] {
                    self.wheel(x, side * 1.2, 0.47, 0.3, 10);
                }
                self.block([0.5, side * 1.05], [2.6, 0.2], [0.42, 0.8], &DARK);
            }
            self.b.walls(&deck(-4.1, 4.1, 0.55), 0.45, 0.95, &DARK);
        } else {
            self.b.walls(&deck(-4.1, 4.1, 1.0), 0.3, 0.92, &DARK);
            self.b.prism(&deck(2.15, 4.25, 1.14), 0.4, 1.75, &PAINT);
            self.b.loft(&deck(2.15, 4.2, 1.12), &deck(2.15, 3.55, 1.06), 1.75, 2.72, &GLASS);
            self.b.cap(&deck(2.15, 3.55, 1.06), 2.72, &PAINT);
        }
        self.lamps([4.262, 0.72], [-4.29, 0.9], 0.86, [0.36, 0.2]);
    }
}

/// Colours of cars.
pub const CARS: &[Rgb] = &[
    [236.0, 238.0, 240.0],
    [236.0, 238.0, 240.0],
    [214.0, 218.0, 220.0],
    [40.0, 44.0, 50.0],
    [58.0, 64.0, 72.0],
    [150.0, 156.0, 162.0],
    [176.0, 38.0, 34.0],
    [34.0, 78.0, 150.0],
    [98.0, 34.0, 40.0],
    [70.0, 104.0, 92.0],
    [186.0, 178.0, 160.0],
    [28.0, 52.0, 84.0],
];
const VANS: &[Rgb] =
    &[[238.0, 239.0, 238.0], [238.0, 239.0, 238.0], [206.0, 210.0, 212.0], [46.0, 90.0, 140.0], [186.0, 60.0, 40.0]];
const TAXI: Rgb = [240.0, 190.0, 36.0];
/// The buses of a city have two colours.
const LIVERIES: &[[Rgb; 2]] = &[
    [[196.0, 44.0, 40.0], [236.0, 238.0, 240.0]],
    [[36.0, 108.0, 172.0], [236.0, 238.0, 240.0]],
    [[214.0, 220.0, 224.0], [40.0, 128.0, 116.0]],
];

/// What a moving vehicle looks like.
#[derive(Clone, Copy, Debug)]
struct Look {
    kind: u8,
    taxi: bool,
    col: Rgb,
}

/// Vehicles further away than this have the plain shape; nobody sees those beyond the other distance (squared).
const NEAR: f64 = 290.0;
const FARTHEST: f64 = 3.4e7;
/// Room round the front axle in which all of a vehicle and its shadow lie.
const ROOM: f64 = 26.0;

/// The moving traffic.
pub struct Cars {
    /// for each kind: close by, further away
    pub sets: Vec<Option<Crowd<Thing>>>,
    looks: Vec<Look>,
}
impl Cars {
    /// This many of a kind may be drawn in detail.
    const FINE: usize = 900;

    pub fn new(traffic: &Traffic, seed: f64) -> Self {
        step!("drawTraffic", Self { sets: Vec::new(), looks: Vec::new() });
        let mut rng = Rng::new(seed + 91.0);
        let livery = rng.pick(LIVERIES);
        let looks: Vec<Look> = traffic.vehicles.iter().map(|v| look(&mut rng, v.kind, &livery)).collect();
        let mut total = [0; KINDS];
        looks.iter().for_each(|l| total[l.kind as usize] += 1);
        let set = |kind: usize, fine: bool| {
            let n = if fine { total[kind].min(Self::FINE) } else { total[kind] };
            (n > 0).then(|| Crowd::new(vehicle(kind, fine), n))
        };
        Self { sets: (0..KINDS).flat_map(|k| [set(k, true), set(k, false)]).collect(), looks }
    }
    /// Lists all vehicles in view.
    pub fn update(&mut self, net: &RoadNet, traffic: &Traffic, eye: &Eye) {
        self.sets.iter_mut().flatten().for_each(Crowd::restart);
        for (c, look) in self.looks.iter().enumerate() {
            let car = &traffic.vehicles[c];
            let track = &net.tracks[car.track as usize];
            if far_from_view(net, track, eye) {
                continue;
            }
            let [x, y, z, hx, hz] = traffic.at(net, c, 1.06);
            let (dx, dy, dz) = (x - eye.p[0], y - eye.p[1], z - eye.p[2]);
            let d2 = dx * dx + dy * dy + dz * dz;
            if d2 > FARTHEST || eye.misses([x, y, z], ROOM) {
                continue;
            }
            let k = look.kind as usize * 2;
            let far = d2 > NEAR * NEAR || self.sets[k].as_ref().is_none_or(Crowd::full);
            let Some(set) = &mut self.sets[k + usize::from(far)] else { continue };
            // it stands on its axles, so it tilts on slopes and cuts corners
            let [u, v, w, ..] = traffic.at(net, c, car.length() - 1.06);
            let mut ahead = [x - u, y - v, z - w];
            if ahead[0] * ahead[0] + ahead[2] * ahead[2] < 0.01 {
                ahead = [hx, 0.0, hz];
            }
            let size = grown(track, car.s as f64);
            let lights = i32::from(car.brake)
                + match car.blink {
                    ..=-1 => 2,
                    0 => 0,
                    1.. => 4,
                }
                + if look.taxi { 8 } else { 0 };
            set.put(Thing {
                a: [(x + u) / 2.0, (y + v) / 2.0 + 0.01, (z + w) / 2.0, size].map(|v| v as f32),
                b: [ahead[0] as f32, ahead[1] as f32, ahead[2] as f32, lights as f32],
                col: [look.col[0] as u8, look.col[1] as u8, look.col[2] as u8, (c * 37) as u8],
            });
        }
    }
}
/// Whether a track lies so far out of view that no vehicle on it can be seen. This is quick to tell and true of most.
fn far_from_view(net: &RoadNet, track: &Track, eye: &Eye) -> bool {
    // a vehicle is shown a little behind where it is, perhaps still on the track before this one or on the lane beside
    const BEHIND: f64 = 14.0;
    let start = net.line(track)[0].p.map(f64::from);
    eye.misses(start, track.len as f64 + ROOM + BEHIND)
}
/// Kind and colour of a vehicle.
fn look(rng: &mut Rng, kind: u8, livery: &[Rgb; 2]) -> Look {
    let car = kind as usize == SALOON;
    let estate = car && rng.chance(0.42);
    let taxi = car && rng.chance(0.11);
    let col = if taxi {
        TAXI
    } else {
        rng.pick(match kind as usize {
            BUS => livery,
            VAN => VANS,
            _ => CARS,
        })
    };
    Look { kind: if estate && !taxi { ESTATE as u8 } else { kind }, taxi, col }
}
/// Size of a vehicle s metres along a track: on lanes that begin and end in the haze it grows and shrinks there.
fn grown(track: &Track, s: f64) -> f64 {
    if !track.expressway {
        return 1.0;
    }
    (smooth(0.0, 160.0, s) * smooth(0.0, 160.0, track.len as f64 - s)).max(0.01)
}
