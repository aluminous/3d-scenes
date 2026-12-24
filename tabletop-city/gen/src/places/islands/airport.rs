//! The airport on its own island: runway, terminal, hangars and car park.

use super::planes::{Airport, Parked};
use super::LOT;
use crate::lay::ROAD_D;
use crate::prelude::*;

/// Middle of the island, direction of the runway, half the length and half the width of the island.
const MIDDLE: P2 = [-1390.0, -560.0];
const ANGLE: f64 = -1.15;
pub const HALF_LEN: f64 = 770.0;
pub const HALF_WIDE: f64 = 262.0;

/// Half the length and half the width of the grounds behind the quays.
pub const LEN: f64 = HALF_LEN - 45.0;
const WIDE: f64 = HALF_WIDE - 45.0;
/// How far things lie from the middle of the island, counted towards the terminal.
pub const RUNWAY: f64 = -WIDE + 72.0;
const TAXIWAY: f64 = RUNWAY + 92.0;
const AIRSIDE: f64 = WIDE - 128.0;
const LANDSIDE: f64 = WIDE - 76.0;
const FORECOURT: f64 = WIDE - 57.0;
/// The multi-storey car park at the end of the expressway: it reaches 40 m back from here and 17 m on.
pub const CAR_PARK: P2 = [-250.0, HALF_WIDE - 78.0];
/// Half the length of the marked runway and of the terminal.
const MARKED: f64 = LEN - 26.0;
const HALL: f64 = 268.0;

const TARMAC: Mat = mat(layer::ASPHALT, [96.0, 99.0, 105.0]).tone(212.0);
const APRON: Mat = mat(layer::ASPHALT, [158.0, 157.0, 153.0]).tone(228.0);
const WHITE: Mat = plain([240.0, 240.0, 236.0]).tone(252.0);
const YELLOW: Mat = plain([232.0, 186.0, 52.0]).tone(250.0);
const LAMP: Mat = plain([255.0, 236.0, 190.0]).flag(flag::HEAD).tone(252.0);
const BLUE_LAMP: Mat = plain([90.0, 150.0, 255.0]).flag(flag::COLOUR).tone(236.0);
const GLASS: Mat = plain([112.0, 150.0, 168.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(222.0).seed(1.0);
const FRAME: Mat = metal([238.0, 241.0, 243.0], 254.0);
const STONE: Mat = mat(layer::STONE, pal::WHITE[0]).tone(250.0);

/// a runs along the runway, b towards the terminal.
pub fn axes() -> Axes {
    Axes::new(MIDDLE, [cos(ANGLE), sin(ANGLE)])
}
/// Whether a spot lies on the island or within m metres of it.
pub fn near(x: f64, z: f64, m: f64) -> bool {
    let (u, dx, dz) = (axes().u, x - MIDDLE[0], z - MIDDLE[1]);
    (dx * u[0] + dz * u[1]).abs() < HALF_LEN + m && (-dx * u[1] + dz * u[0]).abs() < HALF_WIDE + m
}
/// The island: a rectangle without its corners.
pub fn outline() -> Vec<P2> {
    let (f, c, l, w) = (axes(), 56.0, HALF_LEN, HALF_WIDE);
    let corners =
        [[-l + c, -w], [l - c, -w], [l, -w + c], [l, w - c], [l - c, w], [-l + c, w], [-l, w - c], [-l, -w + c]];
    let mut out = Vec::new();
    for (i, &p) in corners.iter().enumerate() {
        let q = corners[(i + 1) % 8];
        let n = round(dist2(q, p) / 48.0).max(1.0) as usize;
        out.extend((0..n).map(|k| mix2(p, q, k as f64 / n as f64)).map(|p| f.at(p[0], p[1])));
    }
    out
}

/// Builds the airport, puts its planes into `city.airport` and adds a view of it.
pub fn airport(city: &mut City, cx: &Ctx, f: &Axes) {
    step!("airport");
    ground(city, f);
    runway_marks(&mut city.g, f);
    taxiway_marks(&mut city.g, f);
    lights(city, cx, f);
    terminal(city, f);
    let mut parked = stands(city, f);
    parked.extend(hangars(city, f));
    tanks(city, f);
    control_tower(city, f);
    parking(city, f);
    forecourt(city, f);
    city.airport = Some(Airport::new(f, parked));
    let c = f.at(20.0, AIRSIDE - 40.0);
    city.view("airport", "Airport", up(c, 6.0), atan2(-f.v[0], -f.v[1]) + 0.62, 0.4, 520.0);
}

/// A flat strip: from a[0] to a[1] along the runway and from b[0] to b[1] across it.
fn strip(g: &mut Builder, f: &Axes, a: P2, b: P2, y: f64, m: &Mat) {
    let p = f.rect(a[0], a[1], b[0], b[1]);
    g.at(p[0][0], p[0][1]).cap(&p, y, m);
}
/// A large strip in tiles, so that each square of the plan gets its part.
fn tiles(g: &mut Builder, f: &Axes, a: P2, b: P2, y: f64, m: &Mat) {
    const SIDE: f64 = 110.0;
    for s in every(a[0], a[1] - 0.01, SIDE) {
        for t in every(b[0], b[1] - 0.01, SIDE) {
            strip(g, f, [s, a[1].min(s + SIDE)], [t, b[1].min(t + SIDE)], y, m);
        }
    }
}
/// A painted strip, whichever way round its ends are given.
fn paint(g: &mut Builder, f: &Axes, a: P2, b: P2, m: &Mat) {
    let sorted = |p: P2| [p[0].min(p[1]), p[0].max(p[1])];
    strip(g, f, sorted(a), sorted(b), 0.66, m);
}

/// Grass, runway, taxiway with its links, aprons and the road.
fn ground(city: &mut City, f: &Axes) {
    let (g, grass) = (&mut city.g, city.mats.grass);
    tiles(g, f, [-LEN, LEN], [-WIDE, WIDE], 0.3, &grass);
    tiles(g, f, [-LEN + 20.0, LEN - 20.0], [RUNWAY - 24.0, RUNWAY + 24.0], 0.5, &TARMAC);
    tiles(g, f, [-LEN + 40.0, LEN - 40.0], [TAXIWAY - 9.0, TAXIWAY + 9.0], 0.5, &TARMAC);
    tiles(g, f, [-330.0, 330.0], [TAXIWAY + 9.0, WIDE - 78.0], 0.48, &APRON);
    tiles(g, f, [-LEN + 26.0, -350.0], [TAXIWAY + 30.0, WIDE - 78.0], 0.48, &APRON);
    tiles(g, f, [-LEN + 26.0, LEN - 26.0], [WIDE - 66.0, WIDE - 48.0], 0.48, &TARMAC);
    for a in [-LEN + 49.0, LEN - 49.0] {
        tiles(g, f, [a - 9.0, a + 9.0], [RUNWAY + 24.0, TAXIWAY - 9.0], 0.5, &TARMAC);
    }
    // quick ways off the runway
    for (a, slant) in [(-170.0, 58.0), (170.0, -58.0)] {
        let (b0, b1) = (RUNWAY + 23.0, TAXIWAY - 8.0);
        let p = [[a - 9.0, b0], [a + 11.0, b0], [a + 11.0 + slant, b1], [a - 9.0 + slant, b1]];
        let p = orient(p.iter().map(|p| f.at(p[0], p[1])).collect());
        g.at(p[0][0], p[0][1]).cap(&p, 0.5, &TARMAC);
    }
}
/// What is painted on the runway: side lines, stripes at its ends, marks for landing, a dashed middle line, its heading.
fn runway_marks(g: &mut Builder, f: &Axes) {
    for s in [-1.0, 1.0] {
        let edge = RUNWAY + s * 21.4;
        paint(g, f, [-MARKED, MARKED], [edge - 0.5, edge + 0.5], &WHITE);
        for i in 0..10 {
            let side = if i < 5 { -1.0 } else { 1.0 };
            let b = RUNWAY + side * (3.2 + (i % 5) as f64 * 3.6);
            paint(g, f, [s * (MARKED - 4.0), s * (MARKED - 32.0)], [b - 0.9, b + 0.9], &WHITE);
        }
        for side in [-1.0, 1.0] {
            let b = RUNWAY + side * 8.0;
            paint(g, f, [s * (MARKED - 190.0), s * (MARKED - 232.0)], [b - 2.6, b + 2.6], &WHITE);
            for (d, bars) in [(128.0, 3), (290.0, 2), (350.0, 1)] {
                for i in 0..bars {
                    let b = RUNWAY + side * (7.0 + i as f64 * 3.0);
                    paint(g, f, [s * (MARKED - d), s * (MARKED - d - 22.0)], [b - 0.9, b + 0.9], &WHITE);
                }
            }
        }
    }
    for a in every(-MARKED + 96.0, MARKED - 100.0, 50.0) {
        paint(g, f, [a, a + 30.0], [RUNWAY - 0.45, RUNWAY + 0.45], &WHITE);
    }
    for s in [-1.0, 1.0] {
        let degrees = (atan2(-f.u[0] * s, f.u[1] * s) * 180.0 / PI + 360.0) % 360.0;
        let tens = match round(degrees / 10.0) as usize {
            0 => 36,
            n => n,
        };
        digit(g, f, tens / 10, s, -10.0);
        digit(g, f, tens % 10, s, 2.0);
    }
}
fn taxiway_marks(g: &mut Builder, f: &Axes) {
    paint(g, f, [-LEN + 49.0, LEN - 49.0], [TAXIWAY - 0.35, TAXIWAY + 0.35], &YELLOW);
    for a in [-LEN + 49.0, LEN - 49.0] {
        paint(g, f, [a - 0.35, a + 0.35], [RUNWAY, TAXIWAY], &YELLOW);
    }
}
/// A digit at one end of the runway for the planes that land there, `side` metres to the right of its middle. It is made
/// of seven bars like those of a clock.
fn digit(g: &mut Builder, f: &Axes, n: usize, end: f64, side: f64) {
    const H: f64 = 18.0;
    const W: f64 = 8.0;
    const T: f64 = 1.8;
    const BARS: [[f64; 4]; 7] = [
        [0.0, W, 0.0, T],
        [0.0, T, 0.0, H / 2.0],
        [W - T, W, 0.0, H / 2.0],
        [0.0, W, H / 2.0 - T / 2.0, H / 2.0 + T / 2.0],
        [0.0, T, H / 2.0, H],
        [W - T, W, H / 2.0, H],
        [0.0, W, H - T, H],
    ];
    // the bars of each digit, the first one leftmost
    const DIGITS: [u8; 10] =
        [0b1110111, 0b0010010, 0b1011101, 0b1011011, 0b0111010, 0b1101011, 0b1101111, 0b1010010, 0b1111111, 0b1111011];
    let foot = end * (MARKED - 44.0);
    for (i, [x0, x1, y0, y1]) in BARS.into_iter().enumerate() {
        if DIGITS[n % 10] >> (6 - i) & 1 == 1 {
            let a = [foot - end * (H - y0), foot - end * (H - y1)];
            paint(g, f, a, [RUNWAY - end * (side + x0), RUNWAY - end * (side + x1)], &WHITE);
        }
    }
}
/// Lamps along the runway and the taxiway, and on posts in the water before both ends of the runway.
fn lights(city: &mut City, cx: &Ctx, f: &Axes) {
    let (b, sea) = (&mut city.b, city.sea);
    for a in every(-MARKED, MARKED, 60.0) {
        for s in [-1.0, 1.0] {
            let p = f.at(a, RUNWAY + s * 25.5);
            b.at(p[0], p[1]).cuboid(p, f.u, 0.8, 0.8, 0.4, 1.1, &LAMP);
        }
    }
    for a in every(-LEN + 60.0, LEN - 50.0, 45.0) {
        for s in [-1.0, 1.0] {
            let p = f.at(a, TAXIWAY + s * 10.5);
            b.at(p[0], p[1]).cuboid(p, f.u, 0.6, 0.6, 0.4, 0.9, &BLUE_LAMP);
        }
    }
    for s in [-1.0, 1.0] {
        for i in 1..=9 {
            let a = s * (HALF_LEN + 14.0 + i as f64 * 27.0);
            let p = f.at(a, RUNWAY);
            if cx.d.at(p[0], p[1]) > -4.0 {
                continue;
            }
            let (wide, lamps): (f64, &[f64]) =
                if i % 3 == 0 { (16.0, &[-7.0, -4.6, -2.4, 0.0, 2.4, 4.6, 7.0]) } else { (7.0, &[-2.4, 0.0, 2.4]) };
            b.at(p[0], p[1]).beam(up(p, sea - 3.0), up(p, 2.4), 0.7, &concrete());
            b.cuboid(p, f.u, 1.0, wide, 2.4, 3.0, &concrete());
            for k in lamps {
                b.cuboid(f.at(a, RUNWAY + k), f.u, 0.8, 0.8, 3.0, 3.6, &LAMP);
            }
        }
    }
}

/// How far across the terminal's roof lies: v runs from 0 at the planes to 1 at the road.
fn across(v: f64) -> f64 {
    lerp(AIRSIDE - 9.0, LANDSIDE + 7.0, v)
}
/// Height of that roof, which ripples along the hall.
fn ripple(a: f64, v: f64) -> f64 {
    13.5 + 7.5 * sin(PI * (0.12 + 0.8 * v)) + 2.8 * cos(a / 38.3 * PI) * (1.0 - v * 0.6)
}
/// The hall is built in this many bays.
const BAYS: usize = 56;

/// A long glass hall under a rippling roof.
fn terminal(city: &mut City, f: &Axes) {
    for i in 0..BAYS {
        bay(&mut city.b, f, i);
    }
    for s in [-1.0, 1.0] {
        gable(&mut city.b, f, s);
    }
    city.top(f.rect(-HALL, HALL, AIRSIDE, LANDSIDE), 19.0);
}
/// One bay of the hall: its strip of the roof with both edges, glass towards the planes and the road, and a leaning
/// post in front of every other one.
fn bay(b: &mut Builder, f: &Axes, i: usize) {
    const ROOF: Mat = mat(layer::SEAM, [226.0, 232.0, 236.0]).tone(254.0);
    let (to_planes, to_road) = ([-f.v[0], 0.0, -f.v[1]], [f.v[0], 0.0, f.v[1]]);
    let n = BAYS as f64;
    let roof = |i: usize, v: f64| {
        let a = -HALL - 7.0 + i as f64 / n * (2.0 * HALL + 14.0);
        f.up(a, across(v), ripple(a, v))
    };
    let a = -HALL + i as f64 / n * 2.0 * HALL;
    let a2 = a + 2.0 * HALL / n;
    let c = f.at(a, AIRSIDE);
    b.at(c[0], c[1]);
    for j in 0..7 {
        let (v, w) = (j as f64 / 7.0, (j + 1) as f64 / 7.0);
        let q = [roof(i, v), roof(i + 1, v), roof(i + 1, w), roof(i, w)];
        b.face_uv(&q, [0.0, 1.0, 0.0], &ROOF, [0.0, 0.0, 2.4, 2.2]);
    }
    for (v, out) in [(0.0, to_planes), (1.0, to_road)] {
        let (p, q) = (roof(i, v), roof(i + 1, v));
        let below = |p: P3| [p[0], p[1] - 1.1, p[2]];
        b.face(&[p, q, below(q), below(p)], out, &FRAME);
    }
    let mut wall = |side: f64, y0: f64, y1: f64, out: P3, m: &Mat, floors: f64| {
        let q = [f.up(a, side, y0), f.up(a2, side, y0), f.up(a2, side, y1), f.up(a, side, y1)];
        b.face_uv(&q, out, m, [0.0, 0.0, 2.0, floors]);
    };
    let eave = |v: f64| ripple(a, v).min(ripple(a2, v));
    wall(AIRSIDE, 5.4, eave(0.13), to_planes, &GLASS, 2.0);
    wall(AIRSIDE, 0.4, 5.4, to_planes, &STONE, 1.0);
    wall(LANDSIDE, 0.4, eave(0.9), to_road, &GLASS, 3.0);
    if i.is_multiple_of(2) {
        let head = f.up(a, AIRSIDE - 1.0, ripple(a, 0.08) - 0.4);
        b.beam(f.up(a, AIRSIDE - 6.5, 0.4), head, 0.7, &FRAME);
    }
}
/// Glass at one end of the hall (s: -1 or 1), up to the roof.
fn gable(b: &mut Builder, f: &Axes, s: f64) {
    let a = s * HALL;
    for j in 0..7 {
        let v = 0.13 + j as f64 * 0.11;
        let w = v + 0.11;
        let q = [
            f.up(a, across(v), 0.4),
            f.up(a, across(w), 0.4),
            f.up(a, across(w), ripple(a, w) - 0.2),
            f.up(a, across(v), ripple(a, v) - 0.2),
        ];
        b.face_uv(&q, [f.u[0] * s, 0.0, f.u[1] * s], &GLASS, [0.0, 0.0, 1.0, 3.0]);
    }
}
/// Nine stands with a passenger bridge each; two of them are free.
fn stands(city: &mut City, f: &Axes) -> Vec<Parked> {
    const PANES: Mat = plain([44.0, 60.0, 76.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(170.0);
    let mut parked = Vec::new();
    for i in 0..9 {
        let a = (i as f64 - 4.0) * 58.0;
        let free = i == 2 || i == 7;
        paint(&mut city.g, f, [a - 0.3, a + 0.3], [TAXIWAY, AIRSIDE - 24.0], &YELLOW);
        for side in [a - 25.0, a + 25.0] {
            paint(&mut city.g, f, [side - 0.3, side + 0.3], [AIRSIDE - 66.0, AIRSIDE - 8.0], &WHITE);
        }
        if !free {
            parked.push(Parked { p: f.at(a, AIRSIDE - 42.0), dir: f.v, kind: usize::from(i % 3 == 1) });
        }
        let (c, e) = (f.at(a + 18.0, AIRSIDE - 1.0), f.at(a + 3.4, AIRSIDE - 29.0));
        let (u, l) = (unit(c, e), dist2(e, c) - if free { 12.0 } else { 0.0 });
        let mid = [c[0] + u[0] * l / 2.0, c[1] + u[1] * l / 2.0];
        let b = city.b.at(c[0], c[1]);
        b.cuboid(mid, u, l, 3.2, 3.6, 6.6, &FRAME);
        b.cuboid(mid, u, l - 1.0, 3.3, 4.6, 5.8, &PANES);
        b.cuboid([c[0] + u[0] * l * 0.72, c[1] + u[1] * l * 0.72], u, 1.4, 2.4, 0.4, 3.6, &STONE);
    }
    parked
}
/// Three hangars under round roofs, two of them with a plane before the door.
fn hangars(city: &mut City, f: &Axes) -> Vec<Parked> {
    const R: f64 = 31.0;
    const DEEP: f64 = 30.0;
    const SIDES: usize = 12;
    const DOOR: Mat = plain([54.0, 62.0, 72.0]).tone(176.0);
    let mut parked = Vec::new();
    for i in 0..3 {
        let o = f.at(-LEN + 72.0 + i as f64 * 78.0, WIDE - 112.0);
        let h = Axes::new(o, f.u);
        let roof = mat(layer::SEAM, if i == 1 { [58.0, 112.0, 172.0] } else { [214.0, 220.0, 224.0] }).tone(252.0);
        let angle = |j: f64| PI * j / SIDES as f64;
        let rim = |s: f64, j: usize| {
            let a = angle(j as f64);
            h.up(cos(a) * R, s * DEEP, 0.4 + sin(a) * 21.0)
        };
        let b = city.b.at(o[0], o[1]);
        for j in 0..SIDES {
            let a = angle(j as f64 + 0.5);
            let q = [rim(-1.0, j), rim(1.0, j), rim(1.0, j + 1), rim(-1.0, j + 1)];
            b.face_uv(&q, [f.u[0] * cos(a), sin(a), f.u[1] * cos(a)], &roof, [0.0, 0.0, 6.0, 1.4]);
            for s in [-1.0, 1.0] {
                let q = [rim(s, j), rim(s, j + 1), h.up(0.0, s * DEEP, 0.4)];
                b.face(&q, [f.v[0] * s, 0.0, f.v[1] * s], &STONE);
            }
        }
        b.cuboid(h.at(0.0, -DEEP - 0.2), f.u, 44.0, 0.8, 0.4, 12.4, &DOOR);
        for e in [-11.0, 0.0, 11.0] {
            b.cuboid(h.at(e, -DEEP - 0.7), f.u, 0.5, 0.4, 0.4, 12.4, &FRAME);
        }
        city.top(rect_poly(o, f.u, 54.0, 58.0), 17.0);
        if i != 1 {
            parked.push(Parked { p: h.at(0.0, -DEEP - 27.0), dir: f.v, kind: usize::from(i > 0) });
        }
    }
    parked
}
/// Six fuel tanks.
fn tanks(city: &mut City, f: &Axes) {
    const BAND: Mat = metal([28.0, 108.0, 186.0], 240.0).flag(flag::BLUE);
    for i in 0..6 {
        let c = f.at(LEN - 60.0 - (i % 3) as f64 * 32.0, WIDE - 92.0 - (i / 3) as f64 * 34.0);
        let b = city.b.at(c[0], c[1]);
        b.lathe(c, &[[13.0, 0.4], [13.0, 11.0], [9.0, 12.6], [0.2, 13.4]], 28, &FRAME.tone(252.0));
        b.lathe(c, &[[13.1, 7.8], [13.1, 9.4]], 28, &BAND);
        city.top(ngon(c, 13.0, 13.0, 10), 13.0);
    }
}
fn control_tower(city: &mut City, f: &Axes) {
    let c = f.at(HALL + 46.0, AIRSIDE + 18.0);
    let b = city.b.at(c[0], c[1]);
    b.lathe(c, &[[6.2, 0.4], [4.4, 14.0], [3.6, 36.0], [4.2, 48.0], [8.4, 54.0]], 20, &STONE);
    b.lathe(c, &[[8.4, 54.0], [8.8, 55.4], [8.0, 55.5]], 20, &FRAME);
    b.lathe(c, &[[7.2, 55.4], [9.2, 60.4]], 20, &GLASS);
    b.lathe(c, &[[9.8, 60.3], [10.0, 61.4], [6.0, 62.6], [5.6, 66.0], [0.3, 67.0]], 20, &FRAME);
    b.beam(up(c, 66.0), up(c, 80.0), 0.5, &FRAME);
    b.cuboid(c, f.u, 26.0, 18.0, 0.4, 7.0, &STONE.layer(layer::RIBBON).seed(3.0));
    city.beacons.push(up(c, 80.0));
    city.top(ngon(c, 8.0, 8.0, 10), 60.0);
}
/// The open car park beside the terminal, and trees along the rest of the quay.
fn parking(city: &mut City, f: &Axes) {
    tiles(&mut city.g, f, [60.0, LEN - 140.0], [WIDE - 44.0, WIDE], 0.48, &TARMAC);
    for a in every(70.0, LEN - 150.0, 3.1) {
        for row in [38.0, 26.0, 20.0, 8.0] {
            if city.rng.chance(0.74) {
                let tint = city.rng.pick(&LOT);
                city.parked_cars.push(ParkedCar { p: f.up(a, WIDE - row, 0.49), u: f.v, tint });
            }
        }
    }
    for a in every(-LEN + 40.0, 40.0, 13.0) {
        if city.rng.chance(0.8) {
            let p = f.at(a, WIDE - 22.0 + city.rng.range(-12.0, 12.0));
            let s = city.rng.range(0.8, 1.3);
            if a > CAR_PARK[0] - 47.0 && a < CAR_PARK[0] + 24.0 {
                city.rng.next(); // no tree here, but the same random numbers
            } else {
                city.tree_at(p[0], p[1], s, BROADLEAF, 0.3);
            }
        }
    }
}
/// The road in front of the terminal, with a ramp at each end down to the road round the island.
fn forecourt(city: &mut City, f: &Axes) {
    const LONG: f64 = LEN - 26.0;
    const PIECE: f64 = 112.0;
    let road = mat(layer::ASPHALT, tint::ASPHALT).seed(9.0).kind(kind::STREET).tone(222.0);
    let end = HALF_LEN - ROAD_D;
    let half = [[LONG, 0.5], [LEN + 3.0, 0.06], [end, 0.06]];
    let other = half.iter().rev().map(|p| [-p[0], p[1]]);
    let p: Vec<P3> = other.chain(half).map(|[a, y]| f.up(a, FORECOURT, y)).collect();
    let path = Path::new(p.clone());
    for i in [1, 3] {
        let ramp = road.kind(kind::NONE);
        city.g.at(p[i][0], p[i][2]).ribbon_part(&path, 18.0, 0.0, &ramp, 0.0, i, i + 1);
    }
    for a in every(-LONG, LONG, PIECE) {
        let (c, d) = (f.up(a, FORECOURT, 0.56), f.up(LONG.min(a + PIECE), FORECOURT, 0.56));
        city.g.at(c[0], c[2]).ribbon(&Path::new(vec![c, d]), 18.0, 0.0, &road);
    }
    city.street(p, 9.0, Street::default());
}
