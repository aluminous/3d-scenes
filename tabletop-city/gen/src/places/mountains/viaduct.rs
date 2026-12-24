//! The stone viaduct of the railway.

use super::*;

/// Half the width of the viaduct, and half the thickness of its piers.
const HALF: f64 = 4.9;
const PIER: f64 = 2.2;
/// How far below the rails the arches end.
const CROWN: f64 = 3.4;

/// A spot o metres beside a line and y above it, s metres from its start.
fn beside_line(path: &Path, s: f64, o: f64, y: f64) -> P3 {
    let (p, d) = (path.at(s), path.dir(s));
    let l = hypot(d[0], d[2]);
    [p[0] - d[2] / l * o, p[1] + y, p[2] + d[0] / l * o]
}
/// Axes on the plan at a point of a line.
fn axes_at(path: &Path, s: f64) -> Axes {
    let (p, d) = (path.at(s), path.dir(s));
    Axes::new([p[0], p[2]], unit([0.0; 2], [d[0], d[2]]))
}

/// A stone viaduct under a stretch of railway: tall tapering piers with round arches between them.
pub fn stone_arches(city: &mut City, cx: &Ctx, path: &Path, s0: f64, s1: f64) {
    step!("stoneArches");
    let stone = mat(layer::STONE, [208.0, 196.0, 172.0]).seed(7.0).tone(246.0);
    let piers = place_piers(city, path, s0, s1);
    let spans: Vec<Bay> = piers.windows(2).map(|w| Bay::new(city, path, w[0], w[1])).collect();
    for (i, &s) in piers.iter().enumerate() {
        let next = spans.get(i);
        // the lower of the two spans that meet here decides where the pier ends
        let before = i.checked_sub(1).map(|i| &spans[i]);
        let foot = [before, next].into_iter().flatten().map(Bay::foot).fold(1e9, f64::min);
        pier(city, cx, path, s, foot, &stone);
        match next {
            Some(span) if span.girder => girders(&mut city.b, path, span),
            Some(span) => arch(&mut city.b, path, span, &stone),
            None => {}
        }
    }
}
/// Where the piers of a viaduct stand along its line: beside the streets that pass below, and beside footpaths where
/// that is possible. The spans stay as even as this allows.
fn place_piers(city: &City, path: &Path, s0: f64, s1: f64) -> Vec<f64> {
    const GAP: f64 = 31.0;
    let n = round(s1 - s0).max(1.0) as usize;
    let at = |k: usize| s0 + (s1 - s0) * k as f64 / n as f64;
    // cheapest way to have a pier at each metre, and the pier before it
    let mut best = vec![(1e18, 0); n + 1];
    best[0].0 = 0.0;
    for k in 1..=n {
        let price = if k < n { pier_price(city, path, at(k)) } else { 0.0 };
        for gap in k.min(15)..=k.min(72) {
            let uneven = gap as f64 - GAP;
            let v = best[k - gap].0 + uneven * uneven + price;
            if v < best[k].0 {
                best[k] = (v, k - gap);
            }
        }
    }
    let mut piers = Vec::new();
    let mut k = n;
    while k > 0 {
        piers.push(at(k));
        k = best[k].1;
    }
    piers.push(s0);
    piers.reverse();
    piers
}
/// What it costs to have a pier here: most in the middle of a street, less close to one or on a footpath.
fn pier_price(city: &City, path: &Path, s: f64) -> f64 {
    let (streets, walks) = (city.on_streets(), city.on_walks());
    let (f, top) = (axes_at(path, s), path.at(s)[1] - 3.0);
    let mut price = 0.0;
    for a in [-3.1, 0.0, 3.1] {
        for b in [-6.6f64, -5.3, -2.6, 0.0, 2.6, 5.3, 6.6] {
            let [x, z] = f.at(a, b);
            if b.abs() < 6.0 && streets.hit(x, z, 0.3, top) {
                return 5e3;
            }
            if price < 900.0 && streets.hit(x, z, 2.6, top) {
                price = 900.0;
            }
            if price == 0.0 && walks.hit(x, z, 0.3, top) {
                price = 260.0;
            }
        }
    }
    price
}

/// What spans the gap between two piers.
struct Bay {
    from: f64,
    to: f64,
    /// Steel girders in place of an arch. A round arch needs room at its foot, and here a street is in its way.
    girder: bool,
}
impl Bay {
    fn new(city: &City, path: &Path, from: f64, to: f64) -> Self {
        let mut bay = Self { from, to, girder: false };
        let (r, mid, streets) = (bay.radius(), from + (to - from) / 2.0, city.on_streets());
        let mut s = from + PIER;
        while s <= to - PIER && !bay.girder {
            let y = path.at(s)[1];
            let arch = y - CROWN - r + (r * r - (s - mid) * (s - mid)).max(0.0).sqrt();
            bay.girder = [-HALF, 0.0, HALF].iter().any(|&o| {
                let q = beside_line(path, s, o, 0.0);
                streets.hit(q[0], q[2], 0.7, y - 3.0) && !streets.hit(q[0], q[2], 0.7, arch - 3.8)
            });
            s += 1.2;
        }
        bay
    }
    /// Radius of its arch.
    fn radius(&self) -> f64 {
        (self.to - self.from) / 2.0 - PIER
    }
    /// Height at which it rests on its piers, seen from the rails.
    fn foot(&self) -> f64 {
        -CROWN - if self.girder { 0.0 } else { self.radius() }
    }
}

/// One pier, `foot` metres above the rails at its top.
fn pier(city: &mut City, cx: &Ctx, path: &Path, s: f64, foot: f64, stone: &Mat) {
    let (rail, Axes { o: c, u, .. }) = (path.at(s)[1], axes_at(path, s));
    let block = |w: f64, d: f64| rect_poly(c, u, w, d);
    let wet = cx.over_water(c[0], c[1], 2.0);
    let low = if wet {
        city.sea - 4.0
    } else {
        block(9.0, 16.0).iter().map(|q| cx.ground(q[0], q[1])).fold(f64::INFINITY, f64::min) - 2.0
    };
    let top = rail + foot;
    let h = top - low;
    let b = city.b.at(c[0], c[1]);
    if h > 2.0 {
        let wide = block(2.0 * PIER + 0.6 + h * 0.05, 2.0 * HALF + h * 0.075);
        b.loft(&wide, &block(2.0 * PIER, 2.0 * HALF), low, top, stone);
        if wet {
            b.prism(&chamfer(&block(11.0, 20.0), 0.3), city.sea - 4.0, city.sea + 1.6, stone);
        }
    }
    b.cuboid(c, u, 2.0 * PIER + 1.4, 2.0 * HALF + 1.4, top - 0.9, top + 0.1, &stone.tone(253.0));
    b.cuboid(c, u, 2.0 * PIER, 2.0 * HALF, top, rail - 1.2, stone);
}
/// Two steel girders with ribs, and beams between them.
fn girders(b: &mut Builder, path: &Path, bay: &Bay) {
    let steel = metal([74.0, 104.0, 118.0], 238.0).flag(flag::BLUE);
    let u = axes_at(path, bay.from).u;
    let clear = bay.to - bay.from - 2.0 * PIER;
    let parts = round(clear / 5.0).max(2.0) as usize;
    let at = |j: f64| bay.from + PIER - 0.2 + (clear + 0.4) * j / parts as f64;
    let line = Path::new((0..=parts).map(|j| beside_line(path, at(j as f64), 0.0, 0.0)).collect());
    for side in [-1.0, 1.0] {
        let e = side * (HALF - 0.1);
        b.sweep(&line, &[[e - 0.22, -3.3], [e + 0.22, -3.3], [e + 0.22, -0.9], [e - 0.22, -0.9]], &steel);
        for y in [-3.4, -1.1] {
            b.sweep(&line, &[[e - 0.55, y], [e + 0.55, y], [e + 0.55, y + 0.2], [e - 0.55, y + 0.2]], &steel);
        }
        for j in 0..=2 * parts {
            let q = beside_line(path, at(j as f64 / 2.0), e + side * 0.36, 0.0);
            b.cuboid([q[0], q[2]], u, 0.18, 0.3, q[1] - 3.2, q[1] - 1.0, &steel);
        }
    }
    for j in 0..=parts {
        let q = beside_line(path, at(j as f64), 0.0, 0.0);
        b.cuboid([q[0], q[2]], u, 0.4, 2.0 * HALF - 0.6, q[1] - 2.7, q[1] - 1.2, &steel);
    }
}
/// A round arch: walls on both sides that reach up to the track, a rim round the opening, and its underside.
fn arch(b: &mut Builder, path: &Path, bay: &Bay, stone: &Mat) {
    const PARTS: usize = 12;
    let (u, r) = (axes_at(path, bay.from).u, bay.radius());
    let mid = bay.from + (bay.to - bay.from) / 2.0;
    let curve = |j: usize| {
        let a = PI * j as f64 / PARTS as f64;
        (mid - cos(a) * r, -CROWN - r + sin(a) * r)
    };
    for j in 0..PARTS {
        let ((s0, y0), (s1, y1)) = (curve(j), curve(j + 1));
        let at = |s: f64, o: f64, y: f64| beside_line(path, s, o, y);
        for side in [-1.0, 1.0] {
            let out = [-u[1] * side, 0.0, u[0] * side];
            let o = side * HALF;
            let wall = [at(s0, o, y0), at(s1, o, y1), at(s1, o, -1.2), at(s0, o, -1.2)];
            b.face_uv(&wall, out, stone, [s0 / 4.0, 0.0, s1 / 4.0, 1.0]);
            let o = side * (HALF + 0.25);
            let rim = [at(s0, o, y0), at(s1, o, y1), at(s1, o, y1 + 1.3), at(s0, o, y0 + 1.3)];
            b.face(&rim, out, &stone.tone(254.0));
        }
        let a = cos(PI * (j as f64 + 0.5) / PARTS as f64);
        let below = [at(s0, -HALF, y0), at(s1, -HALF, y1), at(s1, HALF, y1), at(s0, HALF, y0)];
        b.face(&below, [a * u[0], -1.0, a * u[1]], &stone.tone(226.0));
    }
}
