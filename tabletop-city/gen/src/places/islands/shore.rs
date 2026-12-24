//! What stands by warm water: huts on stilts, parasols and sunbeds.

use crate::prelude::*;

/// A boardwalk over the water with thatched huts on stilts along both sides.
pub fn lagoon_huts(city: &mut City, cx: &Ctx, course: &[P2]) {
    step!("lagoonHuts");
    /// distance between huts, and how far from the shore the first ones stand
    const GAP: f64 = 21.0;
    const FIRST: f64 = 34.0;
    let (sea, y) = (city.sea, city.sea + 1.7);
    let mut line = curve2(course, false, 6.0).p;
    for p in &mut line {
        p[1] = y;
    }
    let path = Path::new(line);
    city.b.chunked(&path, &[[-1.3, -0.35], [1.3, -0.35], [1.3, 0.0], [-1.3, 0.0]], &WOOD, 20);
    for s in every(4.0, path.len, 9.0) {
        let [x, _, z] = path.at(s);
        city.b.at(x, z).beam([x, sea - 2.5, z], [x, y - 0.3, z], 0.4, &WOOD);
    }
    for s in every(FIRST, path.len - 6.0, GAP) {
        let (p, d) = (path.at(s), path.dir(s));
        let f = Axes::new([p[0], p[2]], unit([0.0; 2], [d[0], d[2]]));
        for side in [-1.0, 1.0] {
            let c = f.at(0.0, side * 12.0);
            if cx.d.at(c[0], c[1]) <= -4.0 {
                let b = city.b.at(c[0], c[1]);
                b.cuboid(f.at(0.0, side * 5.0), f.v, 9.0, 1.4, y - 0.3, y, &WOOD);
                hut(city, &Axes::new(c, [f.v[0] * side, f.v[1] * side]), y);
            }
        }
    }
}
const WOOD: Mat = plain([176.0, 142.0, 98.0]).tone(244.0);
/// A hut on a deck at height y; its door looks along the first axis.
fn hut(city: &mut City, g: &Axes, y: f64) {
    const WALL: Mat = mat(layer::STONE, [214.0, 184.0, 140.0]).seed(2.0).tone(248.0);
    const STRAW: Mat = mat(layer::TILES, [190.0, 154.0, 100.0]).tone(247.0);
    const PANE: Mat = plain([44.0, 60.0, 72.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(160.0);
    let (b, sea) = (&mut city.b, city.sea);
    b.cuboid(g.o, g.u, 11.4, 9.0, y - 0.3, y + 0.1, &WOOD);
    for s in [-4.6, 4.6] {
        for t in [-3.6, 3.6] {
            b.beam(g.up(s, t, sea - 2.5), g.up(s, t, y - 0.3), 0.45, &WOOD);
        }
    }
    b.cuboid(g.at(-0.8, 0.0), g.u, 6.8, 6.0, y + 0.1, y + 2.7, &WALL);
    b.cuboid(g.at(2.65, 0.0), g.u, 0.2, 3.4, y + 0.3, y + 2.3, &PANE);
    let r = rect_poly(g.at(-0.4, 0.0), g.u, 9.8, 8.4);
    b.loft(&r, &scale_poly(&r, 0.42), y + 2.5, y + 5.2, &STRAW);
    b.loft(&scale_poly(&r, 0.46), &scale_poly(&r, 0.03), y + 5.0, y + 7.0, &STRAW);
    if city.rng.chance(0.5) {
        // a boat
        b.cuboid(g.at(7.4, 2.4), g.u, 3.4, 1.6, sea + 0.5, sea + 0.8, &WOOD);
    }
    city.top(r, y + 5.0);
}

const LINEN: Mat = plain([246.0, 246.0, 242.0]).tone(254.0);
/// Colours of parasols.
const HUES: [Mat; 4] = [
    plain([28.0, 116.0, 200.0]).flag(flag::BLUE).tone(240.0),
    plain([232.0, 88.0, 60.0]).tone(250.0),
    plain([246.0, 196.0, 62.0]).tone(250.0),
    LINEN,
];

/// Parasols and sunbeds along a beach, where `ok`, about `gap` metres apart (11 as a rule).
pub fn beach_life(city: &mut City, cx: &Ctx, shore: &Shore, ok: &dyn Fn(f64, f64) -> bool, gap: f64) {
    step!("beachLife");
    // parasols come in groups of one colour, some with a gap before the next one
    let (mut left, mut hue) = (0, HUES[0]);
    let mut next = 0;
    while next < shore.n as i32 {
        let i = next;
        next += 1;
        let p = shore.at(i, 0.0);
        if shore.kind[i as usize] != Coast::Beach || !ok(p[0], p[1]) {
            continue;
        }
        left -= 1;
        if left < 0 {
            left = city.rng.int(4, 11);
            hue = city.rng.pick(&HUES);
            if city.rng.chance(0.22) {
                next += 5;
                continue;
            }
        }
        rows(city, cx, shore, i, gap, &hue);
    }
}
/// Two rows of parasols between point i of a shore and the next one.
fn rows(city: &mut City, cx: &Ctx, shore: &Shore, i: i32, gap: f64, hue: &Mat) {
    /// distance between the points of a shore
    const SPAN: f64 = 16.0;
    for (d, shift) in [(11.0, 0.0), (19.0, 0.5)] {
        for k in 0..(SPAN / gap).ceil() as usize {
            let a = shore.at(i, d + city.rng.range(-1.0, 1.0));
            let [x, z] = mix2(a, shore.at(i + 1, d), (k as f64 + shift) * gap / SPAN);
            let taken = cx.on_quay(x, z, 50.0) || cx.hway.dist(x, z) < 20.0 || cx.rail.dist(x, z) < 12.0;
            if taken || city.rng.chance(0.12) {
                continue;
            }
            let shade = if city.rng.chance(0.8) { hue } else { &LINEN };
            parasol(city.b.at(x, z), up([x, z], cx.ground(x, z)), shore.normal(i), shade);
        }
    }
}
/// A parasol between two sunbeds that lie along n.
fn parasol(b: &mut Builder, [x, y, z]: P3, n: P2, shade: &Mat) {
    b.beam([x, y - 0.3, z], [x, y + 2.3, z], 0.14, &LINEN);
    b.lathe([x, z], &[[1.85, y + 1.95], [0.95, y + 2.5], [0.05, y + 2.75]], 9, shade);
    for s in [-1.0, 1.0] {
        let bed = [x - n[1] * s * 1.1, z + n[0] * s * 1.1];
        b.cuboid(bed, n, 2.0, 0.7, y - 0.2, y + 0.45, &LINEN);
    }
}
