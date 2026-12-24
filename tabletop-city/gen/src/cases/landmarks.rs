//! Landmarks and parks, bridges, raised lines.

use super::*;
use crate::landmarks::*;
use crate::prelude::*;

pub const CASES: &[Case] =
    &[("parks", parks), ("halls", halls), ("towers", towers), ("bridges", bridges), ("lines", lines)];

/// A block somewhere: four uneven corners, or every third time a rounder outline.
fn block(r: &mut Rng, i: usize, size: f64) -> Vec<P2> {
    let c = [r.range(-1500.0, 1500.0), r.range(-1500.0, 1500.0)];
    let a = r.range(0.0, TAU);
    let (w, d) = (size * r.range(0.8, 1.3), size * r.range(0.8, 1.3));
    if i % 3 == 2 {
        return blob(c, [w / 2.0, d / 2.0], a, r, 0.1, 12);
    }
    let mut p = rect_poly(c, [cos(a), sin(a)], w, d);
    for q in &mut p {
        q[0] += r.range(-0.06, 0.06) * size;
        q[1] += r.range(-0.06, 0.06) * size;
    }
    p
}
fn build(city: &mut City, cx: &Ctx, kinds: &[&str], sizes: &[f64]) {
    for (i, kind) in kinds.iter().enumerate() {
        for (j, size) in sizes.iter().enumerate() {
            let p = block(&mut Rng::new((100 + i * 10 + j) as f64), i + j, *size);
            let c = centroid(&p);
            city.at(c);
            landmark(city, cx, kind, &Plot { p: &p, c, site: None, gf: None });
        }
    }
}

fn parks(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    build(city, cx, &["pocket", "park", "square"], &[70.0, 110.0, 260.0]);
}

fn halls(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    build(city, cx, &["wheel", "stadium", "dome"], &[90.0, 170.0, 260.0]);
}
fn towers(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    build(city, cx, &["tower", "crown", "trio", "twist", "halo", "basalt"], &[60.0, 80.0, 110.0]);
}

/// All kinds of bridges: wide and narrow, long and short.
fn bridges(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(43.0);
    for kind in [Bridge::Suspension, Bridge::Arch, Bridge::Cable, Bridge::Girder] {
        for (w, s, posts, piers) in [(13.5, 1.0, 60, 4), (13.5, 1.6, 90, 6), (7.5, 1.0, 40, 2), (4.4, 1.0, 30, 2)] {
            let a = [r.range(-1500.0, 1500.0), r.range(-1500.0, 1500.0)];
            let u = r.range(0.0, TAU);
            let l = r.range(60.0, 400.0) * s;
            let b = [a[0] + cos(u) * l, a[1] + sin(u) * l];
            let n = r.int(24, 50);
            let point = |i: i32| {
                let t = i as f64 / n as f64;
                let rise = sin(PI * t);
                up(mix2(a, b, t), 0.1 + 8.0 * (rise * rise))
            };
            let deck = Rc::new(Path::new((0..=n).map(point).collect()));
            bridge(city, cx, &BridgePlan { kind, deck, a, b, w, s, posts, piers });
        }
    }
}

/// An expressway and a railway over a river, streets and people.
fn lines(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(41.0);
    cx.d = Field::new(Frame(-2688.0, -3088.0, 16.0, 337, 337), 300.0);
    cx.d.stamp([-400.0, -2400.0], [300.0, 1900.0], 300.0, |_| {});
    cx.d.a.iter_mut().for_each(|v| *v -= 70.0);
    for _ in 0..160 {
        let a = [r.range(-1500.0, 1500.0), 0.0, r.range(-1200.0, 1200.0)];
        let x = a[0] + r.range(-300.0, 300.0);
        let b = [x, r.range(0.0, 12.0), a[2] + r.range(-300.0, 300.0)];
        city.street(vec![a, b], r.range(4.0, 13.0), Street::default());
        let p = vec![[a[0] + 20.0, 0.0, a[2]], [b[0], 0.0, b[2] - 20.0]];
        city.walk(p, r.range(0.5, 2.0), WalkKind::Block, false);
    }
    let p = [[-2600.0, 22.0, -900.0], [-1200.0, 20.0, -100.0], [-200.0, 24.0, 300.0], [900.0, 21.0, -200.0]];
    let p = [&p[..], &[[1500.0, 18.0, -1400.0], [3800.0, 20.0, -2600.0]]].concat();
    let road = Rc::new(Path::smooth(&p, false, 14.0));
    cx.hway = Near::Path(road.clone());
    let mut ring = Vec::new();
    for i in 0..14 {
        let a = i as f64 / 14.0 * TAU;
        let k = 1.0 + r.range(-0.1, 0.1);
        ring.push([cos(a) * 900.0 * k, 12.5, sin(a) * 700.0 * k]);
    }
    let rail = Rc::new(Path::smooth(&ring, true, 12.0));
    cx.rail = Near::Path(rail.clone());
    expressway(city, cx, &road, &|_, d| d > 900.0 && d < 1100.0);
    railway(city, cx, &rail, &|d| d > 500.0 && d < 700.0);
    city.stations = pick_stations(cx, &rail, 4, &|p, _| p[0] < 700.0);
    for d in city.stations.clone() {
        station(city, cx, &rail, d, 170.0, 22);
    }
    station(city, cx, &road, 700.0, 150.0, 20);
}
