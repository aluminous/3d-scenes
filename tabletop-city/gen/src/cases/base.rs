//! The shared base: polygons, curves, noise, shapes.

use super::*;
use crate::earcut::triangulate;
use crate::prelude::*;

pub const CASES: &[Case] = &[("numbers", numbers), ("paths", paths), ("shapes", shapes), ("shore", shore)];

fn numbers(_: &mut City, _: &mut Ctx, out: &mut Dump) {
    let mut r = Rng::new(12345.0);
    let mut o = Vec::new();
    for _ in 0..2000 {
        let (x, y) = (r.range(-3000.0, 3000.0), r.range(-3000.0, 3000.0));
        o.extend([x, hash2(x, y), noise2(x / 99.0, y / 77.0), pnoise(x / 60.0, y / 70.0)]);
        o.extend([rolling(x / 500.0, y / 500.0, 4), ridged(x / 700.0, y / 600.0, 5), r.int(-3, 9) as f64]);
        o.extend([sin(x), cos(y), atan2(x, y), exp(x / 1000.0), hypot(x, y), pow(x.abs(), 1.3), round(x / 10.0)]);
        o.extend([r.pick(&[1.0, 5.0, 9.0]), r.weighted(&[(1.0, 3.0), (2.0, 5.0), (7.0, 0.4)])]);
        o.push(to_half(x / 360.0) as f64);
        o.push(to_half(x * y * 1e-12) as f64);
    }
    out.put("case/numbers", &o);
    let mut polys = Vec::new();
    for i in 0..60 {
        let c = [r.range(-900.0, 900.0), r.range(-900.0, 900.0)];
        let n = 4 + i % 7;
        let (rx, rz) = (r.range(20.0, 90.0), r.range(20.0, 90.0));
        let p = ngon(c, rx, rz, n);
        let q = fit_rect(&p);
        let b = obb(&p);
        polys.push((inset(&p, 6.0), grow(&p, 3.0), scale_poly(&p, 0.8), centroid(&p), poly_area(&p)));
        polys.push((
            chamfer(&p, 0.2),
            rect_poly(q.c, q.u, q.w, q.d),
            rect_poly(b.c, b.u, b.w, b.d),
            [f64::from(inside_poly(&p, c[0] + 15.0, c[1])), f64::from(inside_any(&p, c[0], c[1] + 40.0))],
            q.w,
        ));
        for s in subdivide(&p, 900.0, &mut r) {
            polys.push((tidy(&s, 0.4), clip_half(&s, c, [0.6, 0.8]), Vec::new(), [0.0; 2], 0.0));
        }
    }
    out.say("case/polys", polys);
}

fn paths(_: &mut City, _: &mut Ctx, out: &mut Dump) {
    let mut r = Rng::new(77.0);
    let mut list = Vec::new();
    for k in 0..24 {
        let n = 3 + k % 6;
        let mut p = Vec::new();
        for _ in 0..n {
            p.push([r.range(-900.0, 900.0), r.range(0.0, 60.0), r.range(-900.0, 900.0)]);
        }
        let c = if k < 12 { Path::smooth(&p, k % 2 == 1, 9.0 + k as f64) } else { Path::new(p) };
        let mut o = Vec::new();
        for _ in 0..12 {
            let d = r.range(-50.0, c.len + 50.0);
            o.push((c.at(d), c.dir(d)));
        }
        let near = c.dist(r.range(-900.0, 900.0), r.range(-900.0, 900.0));
        list.push((c.p.clone(), c.s.clone(), c.len, o, near));
    }
    out.say("case/paths", list);
    let mut tri = Vec::new();
    for k in 0..40 {
        let p = blob([10.0 * k as f64, -40.0], [90.0, 60.0], r.range(0.0, 3.0), &mut r, 0.5, 12 + k * 2);
        tri.push((triangulate(&p).into_iter().flatten().collect::<Vec<_>>(), p));
    }
    out.say("case/triangles", tri);
}

fn shapes(city: &mut City, _: &mut Ctx, _: &mut Dump) {
    let mut r = Rng::new(3.0);
    for i in 0..40 {
        let c = [r.range(-1200.0, 1200.0), r.range(-1200.0, 1200.0)];
        let (rx, rz) = (r.range(12.0, 40.0), r.range(12.0, 40.0));
        let p = ngon_turned(c, rx, rz, 3 + i % 8, 0.3 * i as f64);
        let tint = jitter(&mut r, [180.0, 160.0, 140.0], 14.0);
        let l = [layer::GLASS, layer::STONE, layer::SHOP, layer::BRICK][i % 4];
        let m = mat(l, tint).seed(r.int(0, 255) as f64).tone(240.0);
        let q = m.layer(layer::STONE).tone(250.0);
        let b = &mut city.b;
        b.at(c[0], c[1]);
        if i % 5 == 0 {
            b.level(r.range(1.0, 30.0));
        }
        let h = r.range(9.0, 60.0);
        b.walls(&p, 0.0, h, &m);
        b.walls_in(&grow(&p, -2.0), h, h + 1.2, &q);
        b.cap(&p, h, &q);
        b.ring(&p, &grow(&p, -2.0), h + 1.2, &q);
        b.under(&p, 0.2, &q);
        b.prism(&grow(&p, -4.0), h, h + 5.0, &m);
        b.prism_top(&grow(&p, -7.0), h + 5.0, h + 9.0, &m, &q);
        b.roof(&grow(&p, 3.0), h + 12.0, &m, &q);
        b.roof_with(&grow(&p, 6.0), h + 14.0, &m, &q, 2.2, 0.7);
        b.loft(&p, &grow(&p, -5.0), h + 20.0, h + 40.0, &m);
        b.cuboid(c, [0.6, 0.8], 10.0, 6.0, h + 40.0, h + 48.0, &m);
        b.cuboid_top(c, [0.8, -0.6], 9.0, 5.0, h + 48.0, h + 52.0, &m, &q);
        b.beam(up(c, h + 50.0), up([c[0] + 9.0, c[1] - 4.0], h + 60.0), 0.7, &q);
        b.beam2(up(c, h + 50.0), up(c, h + 70.0), 1.7, 0.4, &q);
        b.lathe(c, &[[6.0, h + 70.0], [7.0, h + 74.0], [2.0, h + 80.0], [0.1, h + 90.0]], 14, &m);
        b.lathe_with(c, &[[6.0, h + 90.0], [4.0, h + 99.0]], 9, &q, 1.4, 0.7, 0.4);
        b.shop_base(&p, &m, 5.6);
        b.ledge(&p, h * 0.5, 0.8, 0.4, &q);
        b.gable(c, [0.6, 0.8], 12.0, 18.0, [0.8, -0.6], h * 0.7, &m, &q);
        let concave = blob(c, [60.0, 40.0], 0.5, &mut r, 0.5, 20);
        b.cap_any(&concave, h + 100.0, &q, 0.25);
        b.level(0.0);
        let path = Path::smooth(
            &[up(c, 9.0), [c[0] + 160.0, 14.0, c[1] + 40.0], [c[0] + 260.0, 10.0, c[1] - 90.0]],
            false,
            12.0,
        );
        b.sweep(&path, &[[-3.0, 0.0], [3.0, 0.0], [3.0, 1.2], [-3.0, 1.2]], &q);
        b.ribbon(&path, 7.0, 0.3, &m);
        b.chunked(&path, &[[-3.0, 4.0], [3.0, 4.0], [0.0, 6.2]], &q, 6);
        b.chunk_ribbon(&path, 5.0, 2.3, &m);
    }
}

fn shore(_: &mut City, _: &mut Ctx, out: &mut Dump) {
    let mut r = Rng::new(5.0);
    let a = blob([300.0, -200.0], [900.0, 700.0], 0.4, &mut r, 0.3, 40);
    let b = blob([-1700.0, 900.0], [400.0, 300.0], 1.4, &mut r, 0.2, 30);
    let loops = [
        Loop::new(a, |x, z, t| {
            if x > 700.0 {
                Coast::Beach
            } else if z < -500.0 && t > 0.2 {
                Coast::Cliff
            } else {
                Coast::Low
            }
        }),
        Loop::new(b, |_, _, _| Coast::Beach),
    ];
    let (d, t, shores) = make_shore(&loops, crate::lay::WIDE);
    out.put("case/d", &d.a);
    out.put("case/t", &t.a);
    let mut o = Vec::new();
    for s in &shores {
        o.push((s.p.clone(), (0..s.n as i32).step_by(7).map(|i| s.at(i - 30, 24.0)).collect::<Vec<_>>()));
    }
    out.say("case/shores", o);
    let mut cut = Vec::new();
    for i in 0..60 {
        let c = shores[0].at(i * 5, 30.0);
        let p = rect_poly(c, [0.6, 0.8], 90.0, 60.0);
        let far = shores[0].at(i * 5, -60.0);
        let x = shore_cross(shores[0].at(i * 5, 90.0), far, &d, 12.0);
        cut.push((cut_to_shore(p, &d, 20.0), x, d.at(c[0], c[1]), d.near(c[0], c[1]), d.grad(c[0], c[1])));
    }
    out.say("case/cuts", cut);
}
