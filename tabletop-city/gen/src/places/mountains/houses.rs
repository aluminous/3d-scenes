//! Timber houses, the restaurant on the summit and the covered bridge.

use super::*;

/// A timber chalet under a wide roof, on a stone base that takes up the slope. Its ridge runs in direction `angle`; `k`
/// is its size.
pub fn chalet(city: &mut City, cx: &Ctx, c: P2, angle: f64, k: f64, gf: Slope) {
    step!("chalet");
    const TIMBER: [Rgb; 4] = [[128.0, 84.0, 54.0], [152.0, 104.0, 66.0], [104.0, 70.0, 48.0], [172.0, 126.0, 84.0]];
    const ROOFS: [Rgb; 4] = [[96.0, 84.0, 76.0], [128.0, 74.0, 56.0], [110.0, 112.0, 116.0], [84.0, 72.0, 62.0]];
    const EAVES: f64 = 1.7;
    let (rng, u) = (&mut city.rng, [cos(angle), sin(angle)]);
    let (w, d) = (rng.range(10.5, 14.0) * k, rng.range(9.0, 11.5) * k);
    let wood = mat(layer::STUCCO, rng.pick(&TIMBER)).seed(rng.int(0, 255) as f64).tone(238.0);
    let tiles = if rng.chance(0.6) { layer::TILES } else { layer::SEAM };
    let roof = mat(tiles, rng.pick(&ROOFS)).tone(246.0);
    let (slat, base) = (wood.layer(layer::STONE), mat(layer::STONE, pal::WHITE[1]).tone(250.0));

    let (f, r) = (Axes::new(c, u), rect_poly(c, u, w, d));
    let ground = r.iter().map(|q| gf(q[0], q[1]));
    let (low, high) = ground.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(y), b.max(y)));
    let y = high + 0.3;
    let (eaves, ridge) = (y + 5.9, y + 5.9 + d * 0.36);
    let b = city.b.at(c[0], c[1]);
    b.walls(&r, low - 1.0, y + 0.4, &base);
    b.walls(&r, y + 0.4, eaves, &wood);
    for s in [-1.0, 1.0] {
        let (end, edge, yl) = (w / 2.0 + EAVES, s * (d / 2.0 + EAVES), eaves - EAVES * 0.72);
        let slope = [f.up(-end, edge, yl), f.up(end, edge, yl), f.up(end, 0.0, ridge), f.up(-end, 0.0, ridge)];
        b.face_uv(&slope, [0.0, 1.0, 0.0], &roof, [0.0, 0.0, w / 2.0, d / 5.0]);
        b.face(&slope.map(|q| [q[0], q[1] - 0.35, q[2]]), [0.0, -1.0, 0.0], &slat);
        let x = s * w / 2.0;
        let gable = [f.up(x, -d / 2.0, eaves), f.up(x, d / 2.0, eaves), f.up(x, 0.0, ridge)];
        b.face(&gable, [u[0] * s, 0.0, u[1] * s], &slat);
        let balcony = f.at(s * (w / 2.0 + 0.6), 0.0);
        b.cuboid(balcony, f.v, d * 0.9, 1.3, y + 2.9, y + 3.9, &slat);
    }
    b.cuboid(f.at(w * 0.2, d * 0.16), u, 1.1, 1.1, eaves, ridge + 1.2, &base);
    city.top(r, y + 7.0);
    cx.keep(c[0], c[1], 13.0);
}

/// A block of gardens: one chalet to a plot, all facing down the slope.
pub fn chalet_block(city: &mut City, cx: &Ctx, inner: &[P2], gf: Slope) {
    step!("chaletBlock");
    let around = obb(inner);
    let area = city.rng.range(430.0, 640.0);
    let lots = subdivide(inner, area, &mut city.rng);
    let fall = rise(gf, around.c, 6.0);
    let angle = if hypot(fall[0], fall[1]) > 0.5 {
        atan2(fall[1], fall[0])
    } else {
        atan2(around.u[1], around.u[0]) + if city.rng.chance(0.5) { PI / 2.0 } else { 0.0 }
    };
    for lot in lots {
        if poly_area(&lot) < 210.0 || cx.blocked(&lot, 3.0) {
            continue;
        }
        let (rng, c) = (&mut city.rng, centroid(&lot));
        let c = [c[0] + rng.range(-1.5, 1.5), c[1] + rng.range(-1.5, 1.5)];
        let angle = angle + rng.range(-0.08, 0.08);
        chalet(city, cx, c, angle, 0.94, gf);
        for [x, z] in scale_poly(&lot, 0.9) {
            if city.rng.chance(0.5) {
                let size = city.rng.range(0.45, 0.85);
                let kind = if city.rng.chance(0.4) { CONIFER } else { BROADLEAF };
                city.tree_at(x, z, size, kind, gf(x, z));
            }
        }
    }
}
/// How much the ground rises along x and z from `e` metres before a spot to `e` metres behind it.
fn rise(gf: Slope, [x, z]: P2, e: f64) -> P2 {
    [gf(x + e, z) - gf(x - e, z), gf(x, z + e) - gf(x, z - e)]
}

/// Up to `n` chalets in loose groups on gentle slopes outside the town, wherever `ok`.
pub fn hamlets(city: &mut City, cx: &Ctx, n: usize, ok: impl Fn(f64, f64) -> bool) {
    step!("hamlets");
    let gf = |x: f64, z: f64| cx.ground(x, z);
    let seed = city.rng.next() * 50.0;
    let mut left = n;
    for _ in 0..9000 {
        if left == 0 {
            break;
        }
        let (x, z) = (city.rng.range(-1900.0, 1900.0), city.rng.range(-1500.0, 1700.0));
        if noise2(x / 190.0 + seed, z / 190.0) < 0.56
            || cx.d.at(x, z) < 60.0
            || cx.built.near(x, z) > 0.0
            || cx.hway.dist(x, z) < 40.0
            || cx.rail.dist(x, z) < 30.0
            || !ok(x, z)
        {
            continue;
        }
        let up = rise(&gf, [x, z], 8.0);
        let steep = hypot(up[0], up[1]) / 16.0;
        let taken = || cx.keep.borrow().iter().any(|k| hypot(k.x - x, k.z - z) < k.r + 15.0);
        if steep > 0.42 || gf(x, z) > 260.0 || taken() {
            continue;
        }
        let angle =
            if steep > 0.05 { atan2(up[1], up[0]) + city.rng.range(-0.2, 0.2) } else { city.rng.range(0.0, 3.0) };
        chalet(city, cx, [x, z], angle, 1.0, &gf);
        left -= 1;
    }
}

/// A round glass restaurant on a summit, with a walkway out over the edge in direction `angle`.
pub fn lookout(city: &mut City, cx: &Ctx, c: P2, angle: f64) {
    step!("lookout");
    const WALK: f64 = 46.0;
    let white = metal([240.0, 242.0, 243.0], 254.0);
    let stone = mat(layer::STONE, pal::WHITE[0]).tone(252.0);
    let glass = plain([104.0, 140.0, 158.0]).kind(kind::GLASSPANE).flag(flag::WARM).tone(216.0).seed(1.0);
    let timber = plain([176.0, 128.0, 82.0]).tone(240.0);
    let highest = ngon(c, 16.0, 16.0, 8).iter().map(|p| cx.ground(p[0], p[1])).fold(f64::NEG_INFINITY, f64::max);
    let (y, u) = (highest + 1.2, [cos(angle), sin(angle)]);
    let f = Axes::new(c, u);
    let b = city.b.at(c[0], c[1]);
    let bowl = [[11.0, y - 26.0], [11.6, y - 2.0], [19.0, y + 0.6], [19.6, y + 1.4], [19.6, y + 2.0]];
    b.lathe(c, &bowl, 32, &stone);
    b.lathe(c, &[[17.0, y + 2.0], [17.8, y + 7.0]], 40, &glass);
    for i in 0..20 {
        let a = i as f64 / 20.0 * TAU;
        let rim = |r: f64, y: f64| [c[0] + cos(a) * r, y, c[1] + sin(a) * r];
        b.beam(rim(17.2, y + 2.0), rim(18.0, y + 7.0), 0.4, &white);
    }
    let roof = [
        [18.0, y + 6.8],
        [22.0, y + 7.6],
        [22.2, y + 8.2],
        [13.0, y + 9.6],
        [6.0, y + 10.0],
        [5.6, y + 13.0],
        [6.4, y + 13.4],
        [0.1, y + 15.0],
    ];
    b.lathe(c, &roof, 40, &white);

    let (floor, rail) = (y + 1.6, y + 2.9);
    let deck = Path::new(vec![f.up(15.0, 0.0, floor), f.up(WALK, 0.0, floor)]);
    b.sweep(&deck, &[[-2.0, -0.9], [2.0, -0.9], [2.2, 0.0], [-2.2, 0.0]], &timber);
    for s in [-1.0, 1.0] {
        b.beam(f.up(17.0, s * 2.1, rail), f.up(WALK, s * 2.1, rail), 0.16, &white);
        for i in 0..9 {
            let a = 18.0 + i as f64 * 3.4;
            b.beam(f.up(a, s * 2.1, floor), f.up(a, s * 2.1, rail), 0.14, &white);
        }
        b.beam(f.up(11.0, s * 1.6, y - 14.0), f.up(WALK * 0.74, s * 1.6, y + 0.9), 0.8, &white);
    }
    // a round balcony at its end, open towards the walkway
    b.lathe(f.at(WALK + 2.0, 0.0), &[[4.6, y + 0.9], [4.8, floor], [0.1, floor]], 20, &timber);
    for i in 0..14 {
        let a = i as f64 / 14.0 * TAU;
        if cos(a) < -0.85 {
            continue;
        }
        let post = |a: f64, y: f64| f.up(WALK + 2.0 + cos(a) * 4.5, sin(a) * 4.5, y);
        b.beam(post(a, floor), post(a, rail), 0.14, &white);
        b.beam(post(a, rail), post(a + TAU / 14.0, rail), 0.16, &white);
    }
    cx.keep(c[0], c[1], 34.0);
    city.top(ngon(c, 19.0, 19.0, 14), y + 9.0);
    city.view("lookout", "Summit lookout", up(c, y + 3.0), atan2(u[0], u[1]) + 2.55, 0.3, 270.0);
}

/// A roofed timber footbridge on stone piers from a to b.
pub fn covered_bridge(city: &mut City, cx: &Ctx, a: P2, b: P2) {
    step!("coveredBridge");
    const Y: f64 = 1.4;
    let (u, len) = (unit(a, b), dist2(b, a));
    let f = Axes::new(a, u);
    let (timber, pale) = (plain([132.0, 90.0, 58.0]).tone(232.0), plain([176.0, 128.0, 84.0]).tone(242.0));
    let stone = mat(layer::STONE, pal::STONE[1]).seed(4.0).tone(244.0);
    let tiles = mat(layer::TILES, [138.0, 74.0, 54.0]).tone(244.0);
    let deck = Path::new(vec![f.up(0.0, 0.0, Y), f.up(len, 0.0, Y)]);
    let mid = f.at(len / 2.0, 0.0);
    let to = city.b.at(mid[0], mid[1]);
    to.sweep(&deck, &[[-2.6, -0.8], [2.6, -0.8], [2.6, 0.0], [-2.6, 0.0]], &timber);
    let bays = round(len / 3.4) as usize;
    let post = |i: usize, s: f64, h: f64| f.up(i as f64 / bays as f64 * len, s * 2.5, Y + h);
    for s in [-1.0f64, 1.0] {
        let (lo, hi) = ((s * 2.4).min(s * 2.6), (s * 2.4).max(s * 2.6));
        to.sweep(&deck, &[[lo, 0.0], [hi, 0.0], [hi, 1.2], [lo, 1.2]], &pale);
        let roof = |low: f64, high: f64| {
            let eaves = [f.up(-1.4, s * 4.0, Y + low), f.up(len + 1.4, s * 4.0, Y + low)];
            [eaves[0], eaves[1], f.up(len + 1.4, 0.0, Y + high), f.up(-1.4, 0.0, Y + high)]
        };
        to.face_uv(&roof(3.0, 5.6), [0.0, 1.0, 0.0], &tiles, [0.0, 0.0, len / 2.0, 1.2]);
        to.face(&roof(2.9, 5.4), [0.0, -1.0, 0.0], &timber);
        for i in 0..=bays {
            to.beam(post(i, s, 0.0), post(i, s, 3.7), 0.3, &timber);
            if i < bays {
                to.beam(post(i, s, 1.2), post(i + 1, s, 3.4), 0.16, &timber);
            }
        }
    }
    for i in 1..4 {
        let c = f.at(i as f64 / 4.0 * len, 0.0);
        if cx.d.at(c[0], c[1]) < 4.0 {
            to.prism(&chamfer(&rect_poly(c, u, 4.4, 8.0), 0.4), city.sea - 4.0, Y - 0.8, &stone);
        }
    }
    city.top(f.rect(0.0, len, -3.6, 3.6), Y + 4.0);
}
