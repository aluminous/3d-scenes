//! The surface of the water, and the hills on the horizon of the river city.

use crate::prelude::*;
use crate::river::River;

/// The shader draws the water; it needs no texture.
const WATER: Mat = plain([235.0, 235.0, 235.0]);
const UP: P3 = [0.0, 1.0, 0.0];

/// The surface of the sea or the river, and of the ponds. The first texture coordinate is the distance to the bank.
pub fn water(city: &City, cx: &Ctx) -> Buf {
    step!("waterMesh", Buf::default());
    let mut b = Buf::default();
    match &cx.river {
        Some(grid) => river(&mut b, &grid.river),
        None => sea(&mut b, city.sea),
    }
    for pond in &city.ponds {
        let (c, y, n) = (centroid(&pond.p), pond.y(), pond.p.len() as u32);
        let mid = b.v(up(c, y), UP, [30.0, 0.0], &WATER);
        for q in &pond.p {
            b.v(up(*q, y), UP, [0.1, 0.0], &WATER);
        }
        for i in 0..n {
            b.t(mid, mid + 1 + (i + 1) % n, mid + 1 + i);
        }
    }
    b
}
fn sea(b: &mut Buf, y: f64) {
    const N: u32 = 13;
    const STEP: f64 = 2300.0;
    let at = |i: u32| (f64::from(i) - 6.0) * STEP;
    for j in 0..N {
        for i in 0..N {
            let a = b.v([at(i), y, at(j) - 400.0], UP, [1000.0, 0.0], &WATER);
            if i > 0 && j > 0 {
                b.t(a - N - 1, a - 1, a);
                b.t(a - N - 1, a, a - N);
            }
        }
    }
}
fn river(b: &mut Buf, river: &River) {
    const ACROSS: u32 = 10;
    const END: f64 = 9000.0;
    let city = -3000.0..=2400.0;
    let mut rows = Vec::new();
    let mut z = END;
    while z > -END {
        rows.push(z);
        z -= if city.contains(&z) { 24.0 } else { 200.0 };
    }
    rows.push(-END);
    for &z in &rows {
        let (f, df, hw) = (river.f(z, 0.0), river.df(z, 0.0), river.hw(z));
        let w = (hw + 3.4) * (1.0 + df * df).sqrt();
        for i in 0..=ACROSS {
            let t = f64::from(i) / f64::from(ACROSS) * 2.0 - 1.0;
            let s = sign(t) * (1.0 - pow(1.0 - t.abs(), 1.5));
            b.v([f + s * w, -5.0, z], UP, [(1.0 - s.abs()) * hw, 0.0], &WATER);
        }
    }
    for j in 0..rows.len() as u32 - 1 {
        for i in 0..ACROSS {
            let a = j * (ACROSS + 1) + i;
            b.t(a, a + 1, a + ACROSS + 1);
            b.t(a + 1, a + ACROSS + 2, a + ACROSS + 1);
        }
    }
}

/// Hazy hills that close off the horizon of the river city.
pub fn horizon(city: &City, cx: &Ctx) -> Buf {
    step!("hillMesh", Buf::default());
    const N: u32 = 200;
    const RINGS: [f64; 6] = [5600.0, 6100.0, 6700.0, 7300.0, 8000.0, 8900.0];
    const GREEN: Mat = mat(layer::GRASS, [104.0, 128.0, 92.0]).tone(236.0);
    let mut b = Buf::default();
    let Some(grid) = &cx.river else { return b };
    let height = |a: f64, r: f64| {
        let (x, z) = (cos(a) * r, sin(a) * r);
        let h =
            noise2(x / 1500.0 + 20.0, z / 1500.0 + city.seed) * 760.0 + noise2(x / 520.0, z / 520.0) * 210.0 - 210.0;
        // the river runs out between them
        let beside = smooth(0.02, 0.25, (x - grid.river.f(z, 0.0)).abs() / 7000.0);
        (h * (smooth(5700.0, 7800.0, r) * beside)).max(-30.0)
    };
    for r in RINGS {
        for i in 0..=N {
            let (a, turn) = (f64::from(i) / f64::from(N) * TAU, 0.02);
            let h = height(a, r);
            let (out, round) = ((height(a, r + 60.0) - h) / 60.0, (height(a + turn, r) - h) / (r * turn));
            let n = unit3([-(out * cos(a) - round * sin(a)), 1.0, -(out * sin(a) + round * cos(a))]);
            b.v([cos(a) * r, h, sin(a) * r], n, [f64::from(i), r / 100.0], &GREEN);
        }
    }
    for j in 0..RINGS.len() as u32 - 1 {
        for i in 0..N {
            let a = j * (N + 1) + i;
            let c = a + N + 1;
            b.t(a, a + 1, c);
            b.t(a + 1, c + 1, c);
        }
    }
    b
}
