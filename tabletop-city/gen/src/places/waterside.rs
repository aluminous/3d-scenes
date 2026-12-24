//! What stands in the water: piers with halls, jetties with yachts, breakwaters, lighthouses.

use crate::prelude::*;

/// Piers with a hall on each, at the points `at` of a shore.
pub fn finger_piers(city: &mut City, shore: &Shore, at: &[i32], len: f64, wide: f64) {
    step!("fingerPiers");
    for &i in at {
        let n = shore.normal(i);
        finger_pier(city, Axes::new(shore.at(i, 0.0), [-n[0], -n[1]]), len, wide);
    }
}
/// A long hall on piles, with ferries alongside; a runs out to sea.
fn finger_pier(city: &mut City, f: Axes, len: f64, wide: f64) {
    let (sea, con) = (city.sea, concrete());
    city.at(f.at(len / 2.0, 0.0));
    let p = f.rect(-3.0, len, -wide / 2.0, wide / 2.0);
    city.b.walls(&p, -1.4, 0.7, &con);
    city.g.cap(&p, 0.7, &city.mats.walk);
    for x in every(6.0, len, 11.0) {
        for b in [-0.42, 0.0, 0.42] {
            city.b.cuboid(f.at(x, b * wide), f.u, 1.4, 1.4, sea - 3.0, -1.2, &con);
        }
    }
    let rng = &mut city.rng;
    let wall = mat(layer::ARCH, rng.pick(pal::STONE)).seed(rng.int(0, 255) as f64).tone(248.0);
    let roof = mat(layer::SEAM, rng.pick(&[pal::COPPER[0], pal::COPPER[1], pal::CONCRETE[2]])).tone(250.0);
    let (c, w, d) = (f.at(len * 0.5, 0.0), len * 0.82, wide * 0.62);
    city.b.cuboid(c, f.u, w, d, 0.7, 9.0, &wall);
    city.b.gable(c, f.u, w, d, f.u, 9.0, &wall, &roof);
    city.b.cuboid(f.at(3.0, 0.0), f.u, 7.0, d + 4.0, 0.7, 13.0, &wall.layer(layer::STONE));
    city.top(rect_poly(c, f.u, w, d), 12.0);
    let angle = atan2(f.u[1], f.u[0]);
    if city.rng.chance(0.75) {
        let q = f.at(len * 0.5, wide / 2.0 + 7.5);
        city.moor(boat::FERRY, q[0], q[1], angle, 1.1);
    }
    if city.rng.chance(0.55) {
        let kind = city.rng.pick(&[boat::FERRY, boat::TUG, boat::TUG]);
        let q = f.at(len * city.rng.range(0.35, 0.7), -wide / 2.0 - 7.5);
        city.moor(kind, q[0], q[1], angle + PI, 1.1);
    }
}

/// Jetties with yachts: n of them, `gap` metres apart (62 as a rule), at most `max` long (250).
pub fn marina(city: &mut City, cx: &Ctx, c: P2, to_shore: P2, n: usize, gap: f64, max: f64) {
    step!("marina");
    const FAR: f64 = 702.0;
    let f = Axes::new(c, to_shore);
    let inland = |a: f64, b: f64| {
        let q = f.at(a, b);
        cx.d.at(q[0], q[1])
    };
    let shore = |b: f64| every(0.0, FAR, 3.0).find(|&a| inland(a, b) >= -1.0);
    for k in 0..n {
        let b = (k as f64 - (n as f64 - 1.0) / 2.0) * gap;
        let Some(a) = shore(b) else { continue };
        let mid = f.at(a - max / 2.0, b);
        city.b.at(mid[0], mid[1]);
        // as long as it may be, but neither up to the opposite shore nor out into deep water
        let mut end = a;
        while end > a - max && inland(end - 12.0, b) < 2.0 && inland(end, b) > -260.0 {
            end -= 6.0;
        }
        jetty(city, cx, &f, b, end, a);
    }
    let c = f.at(shore(0.0).unwrap_or(FAR) - max * 0.55, 0.0);
    let az = atan2(-to_shore[0], -to_shore[1]) + 0.5;
    city.view("marina", "Marina", [c[0], 0.0, c[1]], az, 0.36, 300.0);
}
/// A floating jetty from `end` in the water to the shore at a, with yachts on both sides.
fn jetty(city: &mut City, cx: &Ctx, f: &Axes, b: f64, end: f64, a: f64) {
    let (sea, wood) = (city.sea, plain([186.0, 158.0, 118.0]).tone(246.0));
    city.b.prism(&f.rect(end - 1.2, a + 2.0, b - 1.7, b + 1.7), sea + 0.35, sea + 0.95, &wood);
    city.b.cuboid(f.at(a + 1.0, b), f.u, 9.0, 3.6, sea + 0.9, 1.35, &wood);
    // its head, just clear of the last yachts
    city.b.cuboid(f.at(end - 3.7, b), f.u, 5.0, 16.0, sea + 0.35, sea + 0.95, &wood);
    let mut x = a - 34.0;
    while x > end + 4.0 {
        for s in [-1.0, 1.0] {
            city.b.cuboid(f.at(x, b + s * 7.4), f.u, 0.9, 11.6, sea + 0.45, sea + 0.85, &wood);
            for d in [-3.4, 3.4] {
                if city.rng.chance(0.82) {
                    moor_yacht(city, cx, f.at(x + d, b + s * 8.4), f.v);
                }
            }
        }
        x -= 13.4;
    }
}
/// A yacht or a motor boat along u, if the shore is not too close.
fn moor_yacht(city: &mut City, cx: &Ctx, q: P2, u: P2) {
    let rng = &mut city.rng;
    let sail = rng.chance(0.66);
    if cx.d.at(q[0], q[1]) > -9.0 {
        return;
    }
    let turn = if rng.chance(0.5) { PI } else { 0.0 };
    let angle = atan2(u[1], u[0]) + turn + rng.range(-0.03, 0.03);
    let (kind, scale) = if sail { (boat::YACHT, rng.range(0.82, 1.06)) } else { (boat::LAUNCH, rng.range(0.62, 0.8)) };
    city.moor(kind, q[0], q[1], angle, scale);
}

/// A wall of rocks in the sea with a path on top, and a lighthouse at its end.
pub fn breakwater(city: &mut City, course: &[P2], light: Light) {
    step!("breakwater");
    /// Cross-section: distance to the side, height. The middle two points are the edges of the path.
    const SECTION: [P2; 8] =
        [[-18.0, -8.0], [-12.0, -4.4], [-7.0, -1.4], [-4.6, 1.5], [4.6, 1.5], [7.0, -1.4], [12.0, -4.4], [18.0, -8.0]];
    let rock = mat(layer::STONE, [150.0, 144.0, 134.0]).seed(4.0).tone(232.0);
    let line = curve2(course, false, 6.0).p;
    let last = line.len() - 1;
    let mut rings: Vec<[P3; 8]> = Vec::with_capacity(line.len());
    for (i, q) in line.iter().enumerate() {
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(last)]);
        let u = unit([a[0], a[2]], [b[0], b[2]]);
        // the slopes are steeper near both ends
        let slope = (0.35 + i.min(last - i) as f64 * 0.22).min(1.0);
        rings.push(std::array::from_fn(|k| {
            let ([s, h], path) = (SECTION[k], k == 3 || k == 4);
            let rough = if path || k == 0 || k == 7 { 0.0 } else { 1.7 };
            let mut j = || city.rng.range(-rough, rough);
            let w = s * if path { 1.0 } else { slope } + j();
            [q[0] - u[1] * w + u[0] * j(), h + j() * 0.5, q[2] + u[0] * w + u[1] * j()]
        }));
    }
    for (p, ring) in line.iter().zip(rings.windows(2)) {
        city.b.at(p[0], p[2]);
        for k in 0..7 {
            let m = if k == 3 {
                city.mats.walk.tone(250.0)
            } else {
                rock.tone(city.rng.int(214, 246) as f64).tint(jitter(&mut city.rng, rock.tint, 20.0))
            };
            city.b.quad([ring[0][k], ring[0][k + 1], ring[1][k + 1], ring[1][k]], &m);
        }
    }
    let (first, end) = (rings[0], rings[last]);
    for k in 1..7 {
        city.b.quad([first[k + 1], first[k], first[0], first[0]], &rock);
    }
    for k in 1..7 {
        city.b.quad([end[0], end[k], end[k + 1], end[k + 1]], &rock);
    }
    lighthouse(city, [line[last][0], line[last][2]], 1.4, light);
}

/// A lighthouse, red and white or white; with a name it becomes one of the views.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub h: f64,
    pub red: bool,
    pub name: Option<&'static str>,
}
impl Default for Light {
    fn default() -> Self {
        Self { h: 34.0, red: true, name: None }
    }
}
/// Its base reaches down far enough to stand in the water at the end of a breakwater.
pub fn lighthouse(city: &mut City, c: P2, y: f64, light: Light) {
    step!("lighthouse");
    let white = plain([242.0, 243.0, 240.0]).tone(254.0);
    let band = if light.red { plain([196.0, 44.0, 38.0]).tone(240.0) } else { white };
    let stone = mat(layer::STONE, pal::STONE[2]).tone(248.0);
    let b = city.b.at(c[0], c[1]);
    b.prism(&ngon(c, 9.0, 9.0, 10), y - 8.0, y + 1.2, &stone);
    let rim = |i: usize| {
        let t = i as f64 / 5.0;
        [4.4 - 1.7 * t, y + 1.2 + t * light.h]
    };
    for i in 0..5 {
        b.lathe(c, &[rim(i), rim(i + 1)], 18, if i % 2 == 0 { &white } else { &band });
    }
    // gallery with a railing, lantern, roof
    let t = y + 1.2 + light.h;
    b.lathe(c, &[[2.7, t], [3.9, t + 0.2], [3.9, t + 0.8], [2.2, t + 0.9]], 18, &stone);
    for p in ngon(c, 3.7, 3.7, 10) {
        b.beam(up(p, t + 0.8), up(p, t + 2.0), 0.14, &white);
    }
    let lamp = plain([255.0, 236.0, 180.0]).flag(flag::HEAD).tone(252.0);
    b.lathe(c, &[[1.9, t + 0.8], [1.9, t + 4.0]], 12, &lamp);
    b.lathe(c, &[[2.4, t + 4.0], [2.3, t + 4.6], [1.2, t + 6.0], [0.3, t + 6.6], [0.1, t + 8.4]], 14, &band);
    // the keeper's house
    let tiles = mat(layer::TILES, pal::TILES[0]);
    b.cuboid_top([c[0] + 6.0, c[1] + 1.0], [1.0, 0.0], 6.0, 5.0, y + 1.0, y + 5.0, &white, &tiles);
    if let Some(name) = light.name {
        city.view("lighthouse", name, [c[0], y + 16.0, c[1]], 0.5, 0.2, 190.0);
    }
}
