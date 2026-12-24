//! The container port: cranes along the quay, stacks of containers, sheds at the back, and a road round the yard.

use crate::prelude::*;

/// How long the quay is.
const LEN: f64 = 726.0;
/// The yard is as deep as this, or ends where the street behind it begins.
const DEPTH: f64 = 312.0;
/// Paint of the machines.
const BLUE: Mat = metal([24.0, 104.0, 190.0], 236.0).flag(flag::BLUE);
const STEEL: Mat = metal([222.0, 226.0, 228.0], 250.0);

/// Points along the quay, close enough together to keep it straight when the shore is smoothed.
pub fn quay() -> [P2; 7] {
    std::array::from_fn(|i| [676.0 + 16.0 * i as f64, -60.0 + 120.0 * i as f64])
}
/// Axes of the port: a along the quay towards the inner harbour, b inland.
pub fn axes() -> Axes {
    let [end, .., o] = quay();
    Axes::new(o, unit(o, end))
}
/// Whether a spot belongs to the port.
pub fn covers(x: f64, z: f64) -> bool {
    let quay = 676.0 + 96.0 * ((z + 60.0) / 720.0);
    z > -110.0 && z < 740.0 && x > quay - 10.0 && x < quay + 330.0
}

pub fn container_port(city: &mut City) {
    step!("containerPort");
    let f = axes();
    let depth = yard_depth(city, &f);
    yard(city, &f, depth);
    const CRANES: usize = 6;
    for i in 0..CRANES {
        let a = LEN * (i as f64 + 0.5) / CRANES as f64 + city.rng.range(-16.0, 16.0);
        let out = city.rng.pick(&[-8.0, -16.0, -24.0, 14.0]);
        quay_crane(&mut city.b, &f, a, out);
    }
    for column in 0..5 {
        for row in 0..7 {
            stack(city, &f, (column as f64 + 0.5) * LEN / 5.0 - 50.8, 56.0 + row as f64 * 29.0);
        }
    }
    for a in every(30.0, LEN, 122.0) {
        for b in [45.0, 251.5] {
            let p = f.at(a, b);
            city.b.at(p[0], p[1]).beam(up(p, 0.5), up(p, 34.0), 0.8, &STEEL);
            city.b.cuboid(p, f.u, 5.0, 2.4, 33.4, 34.4, &STEEL.flag(flag::HEAD).tint([255.0, 240.0, 205.0]));
        }
    }
    sheds(city, &f, clamp(depth - 270.0, 14.0, 38.0));
    drive(city, &f);
    for (share, bow) in [(0.27, 1.0), (0.73, -1.0)] {
        let q = f.at(LEN * share, -17.5);
        city.moor(boat::CONTAINER_SHIP, q[0], q[1], atan2(bow * f.u[1], bow * f.u[0]), 1.0);
    }
    let c = f.at(LEN / 2.0, 90.0);
    city.view("port", "Container port", [c[0], 14.0, c[1]], atan2(-f.v[0], -f.v[1]) - 0.55, 0.34, 420.0);
}
/// How deep the yard can be before it meets a street.
fn yard_depth(city: &City, f: &Axes) -> f64 {
    let mut depth = DEPTH;
    for s in city.streets.iter().filter(|s| !s.deck && !s.trucks) {
        for w in s.p.windows(2) {
            let [p, q] = [w[0], w[1]].map(|p| [p[0], p[2]]);
            let n = (dist2(p, q) / 5.0).ceil().max(1.0) as usize;
            for k in 0..=n {
                let c = mix2(p, q, k as f64 / n as f64);
                let [a, b] = f.local(c[0], c[1]);
                if b > 250.0 && a > -14.0 - s.w && a < LEN + 14.0 + s.w {
                    depth = depth.min(b - s.w - 1.4);
                }
            }
        }
    }
    depth
}
/// The quay wall, the paving, the rails of the cranes, and bollards.
fn yard(city: &mut City, f: &Axes, depth: f64) {
    let (sea, quay) = (city.sea, city.mats.quay.tone(244.0));
    let c = f.at(LEN / 2.0, depth / 2.0);
    let g = city.g.at(c[0], c[1]);
    g.walls(&f.rect(-14.0, LEN + 14.0, 0.0, depth), sea - 5.0, 0.5, &quay);
    let paving = mat(layer::ASPHALT, [128.0, 130.0, 132.0]).tone(230.0);
    for a in every(-14.0, LEN + 14.0, 74.0) {
        for b in every(0.0, depth, 78.0) {
            g.cap(&f.rect(a, (a + 74.0).min(LEN + 14.0), b, (b + 78.0).min(depth)), 0.5, &paving);
        }
    }
    let mut paint = |a0: f64, a1: f64, b0: f64, b1: f64, tint: Rgb| {
        g.cap(&f.rect(a0, a1, b0, b1), 0.56, &plain(tint).tone(250.0));
    };
    for b in [5.0, 31.0] {
        paint(-8.0, LEN + 8.0, b - 0.4, b + 0.4, [120.0, 126.0, 130.0]);
    }
    paint(-14.0, LEN + 14.0, 0.2, 1.1, [226.0, 186.0, 60.0]);
    for a in every(4.0, LEN, 18.0) {
        let c = f.at(a, 1.8);
        city.b.at(c[0], c[1]).cuboid(c, f.u, 1.2, 0.8, 0.5, 1.2, &STEEL);
    }
}
/// A crane that loads ships: a portal on rails, with a boom over the water and a container on its ropes, `out` metres inland.
fn quay_crane(b: &mut Builder, f: &Axes, a: f64, out: f64) {
    step!("quayCrane");
    /// Height of the portal and of the mast, reach of the boom.
    const H: f64 = 40.0;
    const MAST: f64 = 66.0;
    const REACH: f64 = 52.0;
    let p = |x: f64, b: f64, h: f64| f.up(a + x, b, h);
    let c = f.at(a, 0.0);
    b.at(c[0], c[1]);
    for x in [-9.0, 9.0] {
        for q in [5.0, 31.0] {
            b.beam(p(x, q, 0.4), p(x, q, H), 1.5, &STEEL);
        }
        b.beam(p(x, 5.0, 13.0), p(x, 31.0, 13.0), 1.3, &STEEL);
        b.beam(p(x, 5.0, H - 1.0), p(x, 31.0, H - 1.0), 1.3, &STEEL);
        b.beam(p(x, 5.0, 13.0), p(x, 31.0, H - 1.0), 0.8, &STEEL);
        b.beam(p(x * 0.45, 9.0, H), p(x * 0.2, 9.0, MAST), 1.1, &BLUE);
        b.beam(p(x * 0.2, 9.0, MAST), p(x, 31.0, H), 0.8, &BLUE);
    }
    for q in [5.0, 31.0] {
        b.beam(p(-9.0, q, 2.2), p(9.0, q, 2.2), 1.6, &STEEL);
        b.beam(p(-9.0, q, H - 1.0), p(9.0, q, H - 1.0), 1.4, &STEEL);
    }
    for x in [-3.0, 3.0] {
        b.beam2(p(x, 47.0, H + 2.0), p(x, -REACH, H + 2.0), 1.1, 2.2, &BLUE);
        for q in [4.0 - REACH, -REACH * 0.5, 44.0] {
            b.beam(p(x * 0.6, 9.0, MAST - 1.0), p(x, q, H + 3.0), 0.4, &BLUE);
        }
    }
    for i in 0..10 {
        let q = i as f64 * 11.0 - REACH;
        b.beam(p(-3.0, q, H + 2.0), p(3.0, q, H + 2.0), 0.7, &BLUE);
    }
    b.beam(p(-2.0, 9.0, MAST), p(2.0, 9.0, MAST), 1.4, &BLUE);
    // engine house, trolley, cabin
    let cabin = plain([60.0, 86.0, 108.0]).kind(kind::GLASSPANE).tone(200.0);
    b.cuboid(f.at(a, 38.0), f.u, 8.0, 11.0, H + 3.0, H + 9.0, &plain([232.0, 235.0, 236.0]).tone(250.0));
    b.cuboid(f.at(a, out), f.u, 5.0, 6.0, H - 1.0, H + 1.6, &STEEL);
    b.cuboid(f.at(a + 3.6, out + 2.0), f.u, 2.6, 3.0, H - 4.0, H - 1.2, &cabin);
    for [x, q] in [[-5.0, -1.0], [5.0, -1.0], [-5.0, 1.0], [5.0, 1.0]] {
        b.beam(p(x * 0.4, out + q, H - 1.0), p(x, out + q * 1.1, 25.0), 0.12, &STEEL);
    }
    b.cuboid(f.at(a, out), f.u, 12.2, 2.5, 22.0, 24.8, &plain(BOXES[1]).flag(flag::BLUE).tone(240.0));
    for x in [-9.0, 9.0] {
        b.cuboid(f.at(a + x, 5.0), f.u, 5.0, 2.2, 0.4, 2.0, &STEEL);
    }
    b.beam(p(0.0, 9.0, MAST), p(0.0, 9.0, 70.0), 0.4, &plain([190.0, 60.0, 40.0]).flag(flag::RED).tone(236.0));
}

const BOXES: [Rgb; 8] = [
    [176.0, 62.0, 44.0],
    [40.0, 98.0, 150.0],
    [214.0, 158.0, 52.0],
    [92.0, 126.0, 96.0],
    [208.0, 208.0, 204.0],
    [150.0, 74.0, 40.0],
    [34.0, 60.0, 92.0],
    [226.0, 112.0, 48.0],
];
/// Colour of a container, from a random number. The two blues stay blue in the paper look.
pub fn box_paint(r: f64) -> Mat {
    step!("boxPaint", plain([128.0; 3]));
    let i = (r * 997.0) as usize % BOXES.len();
    let flag = if i == 1 || i == 6 { flag::BLUE } else { flag::NONE };
    plain(BOXES[i]).flag(flag).tone(246.0)
}
/// Containers piled up to five high, eight along the quay and six deep, from a0 and b0 on. Now and then a place is empty.
fn stack(city: &mut City, f: &Axes, a0: f64, b0: f64) {
    const LONG: usize = 8;
    const DEEP: usize = 6;
    let rng = &mut city.rng;
    let base = rng.range(1.2, 4.6);
    if rng.chance(0.07) {
        return;
    }
    // how many lie on each spot, with a rim of empty spots
    let mut count = [[0usize; DEEP + 2]; LONG + 2];
    for (i, line) in count[1..=LONG].iter_mut().enumerate() {
        for n in &mut line[1..=DEEP] {
            let middle = if (2..6).contains(&i) { 0.5 } else { -0.4 };
            *n = clamp(round(base + rng.range(-1.7, 1.5) + middle), 0.0, 5.0) as usize;
        }
    }
    // some stacks belong to one company
    let company = if rng.chance(0.3) { Some(rng.next()) } else { None };
    let c = f.at(a0 + 50.0, b0);
    city.b.at(c[0], c[1]);
    for i in 1..=LONG {
        for j in 1..=DEEP {
            let n = count[i][j];
            let around = count[i - 1][j].min(count[i + 1][j]).min(count[i][j - 1]).min(count[i][j + 1]);
            let c = f.at(a0 + (i as f64 - 0.5) * 12.7, b0 + (j as f64 - 0.5) * 2.62);
            let p = rect_poly(c, f.u, 12.2, 2.44);
            // boxes that others hide are left out
            for k in (0..n).filter(|&k| k + 1 == n || around <= k) {
                let r = match company {
                    Some(r) if city.rng.chance(0.8) => r,
                    _ => city.rng.next(),
                };
                let (m, y) = (box_paint(r), 0.5 + k as f64 * 2.6);
                city.b.walls(&p, y, y + 2.55, &m);
                if k + 1 == n {
                    city.b.cap(&p, y + 2.55, &m);
                }
            }
        }
    }
    if city.rng.chance(0.5) {
        yard_crane(city, f, a0, b0);
    }
}
/// A crane on wheels that stands astride a stack.
fn yard_crane(city: &mut City, f: &Axes, a0: f64, b0: f64) {
    let a = a0 + city.rng.range(20.0, 80.0);
    let m = if city.rng.chance(0.5) { BLUE } else { STEEL };
    let (near, far, b) = (b0 - 3.4, b0 + 19.2, &mut city.b);
    for q in [near, far] {
        for e in [-5.0, 5.0] {
            b.beam(f.up(a + e, q, 1.6), f.up(a + e, q, 21.0), 0.9, &m);
        }
        b.beam(f.up(a - 5.0, q, 2.0), f.up(a + 5.0, q, 2.0), 1.3, &m);
    }
    for e in [-5.0, 5.0] {
        b.beam2(f.up(a + e, near, 21.0), f.up(a + e, far, 21.0), 1.3, 1.7, &m);
    }
    b.cuboid(f.at(a, b0 + city.rng.range(2.0, 14.0)), f.u, 8.0, 3.4, 20.0, 22.6, &STEEL);
}
/// Sheds of depth d along the back of the yard.
fn sheds(city: &mut City, f: &Axes, d: f64) {
    let roofs = [pal::CONCRETE[2], pal::COPPER[1], [196.0, 204.0, 208.0], [150.0, 90.0, 66.0]];
    let mut a = 6.0;
    while a < LEN - 50.0 {
        let rng = &mut city.rng;
        let w = rng.range(46.0, 92.0);
        let wall = mat(layer::LOUVER, rng.pick(pal::CONCRETE)).seed(rng.int(0, 255) as f64).tone(246.0);
        let roof = mat(layer::SEAM, rng.pick(&roofs)).tone(250.0);
        if a + w > LEN - 4.0 {
            break;
        }
        let c = f.at(a + w / 2.0, 267.0 + d / 2.0);
        let b = city.b.at(c[0], c[1]);
        b.cuboid(c, f.u, w, d, 0.5, 11.0, &wall);
        b.gable(c, f.u, w, d, f.u, 11.0, &wall, &roof);
        city.top(rect_poly(c, f.u, w, d), 16.0);
        a += w + 12.0;
    }
}
/// The road for lorries: a rectangle with round corners.
fn drive(city: &mut City, f: &Axes) {
    let mut bends = Vec::new();
    for (a, b, quarter) in [(LEN - 24.0, 54.0, -1.0), (LEN - 24.0, 243.0, 0.0), (24.0, 243.0, 1.0), (24.0, 54.0, 2.0)] {
        for i in 0..=5 {
            let t = (quarter + i as f64 / 5.0) * PI / 2.0;
            bends.push([a + cos(t) * 16.0, b + sin(t) * 16.0]);
        }
    }
    // more points keep the long sides straight
    let mut line = Vec::new();
    for (i, &p) in bends.iter().enumerate() {
        let q = bends[(i + 1) % bends.len()];
        let n = round(dist2(p, q) / 30.0).max(1.0) as usize;
        line.extend((0..n).map(|k| mix2(p, q, k as f64 / n as f64)).map(|q| f.up(q[0], q[1], 0.62)));
    }
    let road = Path::smooth(&line, true, 9.0);
    city.street(road.p, 6.0, Street { closed: true, trucks: true, ..Street::default() });
}
