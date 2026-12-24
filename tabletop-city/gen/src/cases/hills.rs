//! The hills and what stands on them.

use serde_json::json;

use super::*;
use crate::landmarks::{landmark, Plot};
use crate::places::cableway::cableway;
use crate::places::hills::*;
use crate::places::rows::{row_houses, Rows};
use crate::places::tunnels::tunnels;
use crate::places::{bump, lifted};
use crate::prelude::*;

pub const CASES: &[Case] = &[
    ("hills", hills),
    ("tunnels", tunnel_ends),
    ("rows", rows),
    ("cableway", cable_car),
    ("sights", sights),
    ("slopes", slopes),
];

/// Open country with some hills.
struct Mounds(Facts);
impl Place for Mounds {
    fn facts(&self) -> &Facts {
        &self.0
    }
    fn dens(&self, _: f64, _: f64) -> f64 {
        0.6
    }
    fn hill(&self, x: f64, z: f64, _: f64) -> f64 {
        let near = bump(x, z, [300.0, -200.0], 240.0, 90.0) + bump(x, z, [-500.0, 300.0], 160.0, 45.0);
        let small = near + bump(x, z, [-200.0, -700.0], 90.0, 16.0);
        let far = small + bump(x, z, [900.0, 500.0], 300.0, 120.0) + bump(x, z, [3600.0, 900.0], 300.0, 120.0);
        far + 2.0 * sin(x / 90.0)
    }
}

/// The plan of the place, tuned and drawn at random.
fn hills(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    for (seed, tuned, name) in [(1.0, true, "tuned"), (2.0, false, "free")] {
        let mut r = Rng::new(seed);
        let place = Hills::make(&mut r, tuned);
        let (mut q, mut o) = (Rng::new(5.0), Vec::new());
        let (loops, grids) = (place.loops(), place.grids());
        let g = &grids[0];
        place.lines(city, cx);
        for _ in 0..3000 {
            let (x, z) = (q.range(-5000.0, 5000.0), q.range(-5000.0, 5000.0));
            let (t, d, h, sl) = (q.next(), q.range(0.0, 60.0), q.range(0.0, 120.0), q.range(0.0, 0.3));
            o.extend([place.hill(x, z, 0.0), place.dens(x / 4.0, z / 4.0), place.front(x, z)]);
            o.extend([place.wood(x, z, h, sl, d), place.pine(x, z, h), place.field(x, z, h, sl, d)]);
            o.extend(loops.iter().map(|l| (l.kind)(x, z, t) as u8 as f64));
            o.extend((g.map)(x, z));
            o.push(f64::from((g.inside)(x / 2.0, z / 2.0)));
            o.extend([cx.hway.dist(x / 2.0, z / 2.0), cx.rail.dist(x / 2.0, z / 2.0)]);
        }
        out.put(format!("case/{name}"), &o);
        let avenues =
            [(0..40).map(|i| (g.av_i)(i)).collect::<Vec<_>>(), (0..40).map(|j| (g.av_j)(j)).collect::<Vec<_>>()];
        let ring = |p: &Option<Line>| p.as_ref().map(|p| p.p.clone());
        let f = place.facts();
        let plan = json!({
            "loops": loops.iter().map(|l| &l.pts).collect::<Vec<_>>(), "si": g.si, "sj": g.sj, "a0": g.a0, "b0": g.b0,
            "avenues": avenues, "steep": f.steep, "balloons": f.balloons, "view": f.view, "air": f.air,
            "road": ring(&cx.road), "track": ring(&cx.track), "trains": city.trains, "next": r.next(),
        });
        out.say(format!("case/{name}/plan"), plan);
    }
}

fn tunnel_ends(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    cx.place = Rc::new(Mounds(Facts::default()));
    let road = [
        [-1200.0, 380.0, 12.0],
        [-500.0, 310.0, 14.0],
        [0.0, -100.0, 20.0],
        [300.0, -220.0, 22.0],
        [700.0, 100.0, 20.0],
        [900.0, 480.0, 26.0],
        [1500.0, 900.0, 40.0],
        [4400.0, 950.0, 30.0],
    ];
    let track = [
        [320.0, -200.0],
        [500.0, -500.0],
        [0.0, -800.0],
        [-500.0, -500.0],
        [-600.0, 200.0],
        [-300.0, 400.0],
        [0.0, 100.0],
    ];
    cx.road = Some(Rc::new(lifted(&road, 12.0)));
    cx.track = Some(Rc::new(Path::smooth(&track.map(|p| up(p, 11.0)), true, 12.0)));
    tunnels(city, cx, Way::Road, 27.0, 9.4);
    tunnels(city, cx, Way::Track, 11.6, 8.8);
}

fn rows(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(4.0);
    let usual = Rows::default();
    let looks = [
        usual,
        Rows { h: [8.5, 13.5], fine: false, ..usual },
        Rows { dutch: true, w: [5.8, 8.2], d: [10.5, 13.0], h: [10.5, 17.0], ..usual },
        Rows { dutch: true, w: [7.5, 11.0], d: [9.0, 11.0], h: [6.0, 8.5], gap: 0.3, ..usual },
        Rows {
            h: [11.0, 18.0],
            w: [7.0, 10.4],
            d: [10.5, 13.5],
            pitch: true,
            pal: Some(pal::STUCCO),
            roofs: Some(pal::COPPER),
            ..usual
        },
    ];
    for i in 0..30 {
        let c = [r.range(-900.0, 900.0), r.range(-900.0, 900.0)];
        let concave = i % 4 == 3;
        let p = if concave {
            blob(c, [60.0, 45.0], 0.4, &mut r, 0.4, 14)
        } else {
            let (rx, rz) = (r.range(36.0, 70.0), r.range(30.0, 60.0));
            ngon_turned(c, rx, rz, 3 + i % 4, r.range(0.0, 3.0))
        };
        let (gx, gz) = (r.range(-0.2, 0.2), r.range(-0.2, 0.2));
        let slope = |x: f64, z: f64| 20.0 + (x - c[0]) * gx + (z - c[1]) * gz;
        let gf: Slope = if i % 2 == 1 { &slope } else { &|_, _| 0.0 };
        row_houses(city, cx, &p, concave, gf, looks[i % 5]);
    }
}

fn cable_car(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    cx.place = Rc::new(Mounds(Facts::default()));
    for (z, h) in [(-240.0, 20.0), (-120.0, 4.0), (60.0, 2.0)] {
        city.street(vec![[-900.0, h, z], [0.0, h, z + 10.0], [900.0, h, z]], 8.0, Street::default());
    }
    let over = [[-300.0, 400.0, 11.0], [-150.0, 100.0, 36.0], [100.0, -120.0, 30.0], [300.0, -260.0, 11.0]];
    let low = [[-800.0, -100.0, 11.0], [-560.0, 310.0, 8.0], [-300.0, 330.0, 8.0], [240.0, -100.0, 11.0]];
    cableway(city, cx, &over, 10);
    cableway(city, cx, &low, 7);
    let loops: Vec<_> = city.cables.iter().map(|c| &c.path.p[..c.path.p.len() - 1]).collect();
    out.say("case/loops", loops);
    out.say("case/keep", cx.keep.borrow().iter().map(|k| [k.x, k.z, k.r]).collect::<Vec<_>>());
}

/// Castle, observatory and water garden on blocks of several sizes, on slopes in all directions.
fn sights(city: &mut City, cx: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(9.0);
    for kind in ["castle", "observatory", "cascade"] {
        for i in 0..6 {
            let c = [r.range(-1500.0, 1500.0), r.range(-1500.0, 1500.0)];
            let (a, w, d) = (r.range(0.0, TAU), r.range(44.0, 190.0), r.range(44.0, 190.0));
            let mut p = rect_poly(c, [cos(a), sin(a)], w, d);
            for q in &mut p {
                q[0] += r.range(-9.0, 9.0);
                q[1] += r.range(-9.0, 9.0);
            }
            if i % 3 == 2 {
                p = blob(c, [w / 2.0, d / 2.0], a, &mut r, 0.1, 12);
            }
            let (gx, gz) = (r.range(-0.3, 0.3), r.range(-0.3, 0.3));
            let slope = |x: f64, z: f64| 30.0 + (x - c[0]) * gx + (z - c[1]) * gz;
            city.at(c);
            landmark(city, cx, kind, &Plot { p: &p, c, site: None, gf: Some(&slope) });
        }
    }
}

/// Sloping blocks round the town, some of them beside the expressway and the railway.
fn slopes(city: &mut City, cx: &mut Ctx, out: &mut Dump) {
    let place = Hills::make(&mut city.rng, true);
    place.lines(city, cx);
    cx.place = Rc::new(place);
    let (mut r, mut done) = (Rng::new(3.0), Vec::new());
    for _ in 0..60 {
        let c = [r.range(-1500.0, 1500.0), r.range(-1300.0, 1500.0)];
        let (n, rx, rz) = (r.int(3, 6), r.range(18.0, 70.0), r.range(18.0, 60.0));
        let p = ngon_turned(c, rx, rz, n as usize, r.range(0.0, 3.0));
        let (gx, gz) = (r.range(-0.25, 0.25), r.range(-0.25, 0.25));
        let gf = |x: f64, z: f64| 30.0 + (x - c[0]) * gx + (z - c[1]) * gz;
        city.at(c);
        let place = cx.place.clone();
        done.push(place.slope(city, cx, &p, &inset(&p, 3.4), &gf, c, hypot(c[0], c[1])));
    }
    out.say("case/done", done);
}
