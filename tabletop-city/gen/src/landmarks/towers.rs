//! Towers that can be seen from everywhere.

use super::*;

const PAINTED: Mat = metal([236.0, 239.0, 241.0], 253.0);

/// A small tree on a roof; r is its random number.
fn roof_tree(city: &mut City, q: P2, y: f64, s: f64, r: f64) {
    city.trees.push(Tree { x: q[0], z: q[1], s, kind: BROADLEAF, r, y: Some(y), gone: false });
}

/// The observation tower: three strands wind round a glass shaft and carry ring-shaped decks.
pub fn tower(city: &mut City, cx: &Ctx, plot: &Plot) {
    step!("L_.tower");
    let c = plot.c;
    park_ground(city, cx, plot.p, 0.8, &[[c[0], c[1], 40.0, 40.0]]);
    let works = Observation { c };
    let b = city.b.at(c[0], c[1]);
    works.shaft(b);
    works.deck(b, 88.0, 22.0, 0.5, 6.0);
    works.deck(b, 128.0, 17.0, 2.6, 5.0);
    works.deck(b, 162.0, 12.6, 4.7, 4.0);
    works.mast(b);
    b.cuboid_top(c, [0.94, 0.34], 34.0, 34.0, 0.4, 8.0, &mat(layer::RIBBON, pal::WHITE[1]).seed(5.0), &GARDEN);
    b.prism(&ngon(c, 12.0, 12.0, 30), 8.0, 12.0, &WHITE.tone(250.0));
    city.beacons.push(up(c, Observation::TOP + 64.0));
    city.view("tower", "Observation tower", up(c, 105.0), 0.55, 0.3, 480.0);
}
/// The observation tower while it is built.
struct Observation {
    c: P2,
}
impl Observation {
    /// height of the strands
    const TOP: f64 = 214.0;
    const GLASS: Mat = plain([92.0, 128.0, 150.0]).kind(kind::GLASSPANE).tone(214.0).seed(1.0);
    const RED: Mat = metal([206.0, 62.0, 48.0], 250.0);

    /// A point of one of the strands, h metres up: they come closer to each other and turn more slowly as they rise.
    fn strand(&self, i: usize, h: f64) -> P3 {
        let turn = 0.4 + 3.5 * pow(h / Self::TOP, 0.82);
        let r = 31.0 * exp(-h / 50.0) + 7.2 - 2.6 * h / Self::TOP;
        on_circle(self.c, turn + i as f64 * TAU / 3.0, r, h)
    }
    fn shaft(&self, b: &mut Builder) {
        const N: usize = 52;
        for i in 0..3 {
            for k in 0..N {
                let [from, to] = [k, k + 1].map(|k| k as f64 / N as f64 * Self::TOP);
                let t = lerp(5.4, 2.2, pow(from / Self::TOP, 0.6));
                b.beam2(self.strand(i, from), self.strand(i, to + 0.5), t, t * 0.8, &PAINTED);
            }
        }
        b.lathe(self.c, &[[3.1, 0.4], [2.7, Self::TOP + 6.0]], 14, &Self::GLASS);
        for k in 1..11 {
            let h = 14.0 + k as f64 * 18.6;
            for i in 0..3 {
                b.beam(self.strand(i, h), up(self.c, h), 0.7, &PAINTED);
            }
        }
    }
    /// A ring-shaped deck of radius r at height h; its middle lies `aside` metres from the shaft in direction a.
    fn deck(&self, b: &mut Builder, h: f64, r: f64, a: f64, aside: f64) {
        let [x, _, z] = on_circle(self.c, a, aside, h);
        let hole = r * 0.62;
        let lamp = plain([255.0, 226.0, 170.0]).flag(flag::HEAD).tone(252.0);
        let rings: [(&[P2], Mat); 6] = [
            (&[[r * 0.94, h], [r, h + 0.9], [r, h + 1.7]], Self::RED),
            (&[[r * 0.97, h + 1.7], [r * 0.97, h + 4.7]], Self::GLASS.flag(flag::WARM)),
            (
                &[[r, h + 4.7], [r * 1.02, h + 5.3], [r * 0.93, h + 6.1], [hole * 1.06, h + 6.1], [hole, h + 5.4]],
                PAINTED,
            ),
            (&[[hole, h + 5.4], [hole, h + 0.8], [hole * 1.05, h]], Self::GLASS),
            (&[[hole * 1.05, h], [r * 0.94, h]], PAINTED),
            (&[[r * 1.005, h + 1.2], [r * 1.005, h + 1.5]], lamp),
        ];
        for (profile, m) in &rings {
            b.lathe([x, z], profile, 40, m);
        }
        for i in 0..6 {
            let spoke = a + i as f64 / 6.0 * TAU;
            b.beam(on_circle([x, z], spoke, hole, h + 3.0), on_circle(self.c, spoke, 2.6, h + 3.0), 1.0, &PAINTED);
        }
    }
    /// The mast, in stripes of red and white.
    fn mast(&self, b: &mut Builder) {
        let y = Self::TOP;
        let foot = [[6.4, y], [7.4, y + 1.0], [7.4, y + 2.0], [3.2, y + 7.0], [1.6, y + 12.0]];
        b.lathe(self.c, &foot, 18, &PAINTED);
        let radii = [1.6, 1.35, 1.15, 0.85, 0.7, 0.5, 0.3];
        for (i, r) in radii.windows(2).enumerate() {
            let h = y + 12.0 + i as f64 * 8.0;
            b.lathe(self.c, &[[r[0], h], [r[1], h + 8.0]], 12, if i % 2 == 0 { &Self::RED } else { &PAINTED });
        }
        b.lathe(self.c, &[[0.3, y + 60.0], [0.05, y + 64.0]], 8, &PAINTED);
    }
}

/// A stepped stone skyscraper: turrets on its shoulders, a cage of ribs, a copper bell on top.
pub fn crown(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.crown");
    let r = fit_rect(plot.p);
    let w = r.w.min(r.d * 1.5) * 0.94;
    let works = Crown { f: Axes::new(r.c, r.u), w, d: (r.d * 0.94).min(w), turn: atan2(r.u[1], r.u[0]) };
    city.b.at(plot.c[0], plot.c[1]);
    // share of the plot along and across it, corners cut off, foot and top, ribs on each long side
    for (size, corner, from, to, ribs) in [
        ([1.0, 1.0], 0.08, 0.0, 30.0, 0),
        ([0.86, 0.86], 0.12, 30.0, 68.0, 0),
        ([0.7, 0.72], 0.17, 68.0, 108.0, 0),
        ([0.56, 0.58], 0.23, 108.0, 216.0, 4),
        ([0.47, 0.49], 0.25, 216.0, 241.0, 3),
        ([0.37, 0.39], 0.28, 241.0, 262.0, 3),
    ] {
        let p = chamfer(&rect_poly(r.c, r.u, works.w * size[0], works.d * size[1]), corner);
        works.tier(city, &p, from, to);
        if ribs > 0 {
            works.ribs(&mut city.b, &p, from, to, ribs);
        }
    }
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            let (w, d) = (works.w, works.d);
            works.turret(city, works.f.at(x * w * 0.375, z * d * 0.375), w * 0.066, 30.0, 86.0);
            works.turret(city, works.f.at(x * w * 0.29, z * d * 0.298), w * 0.055, 68.0, 128.0);
        }
    }
    works.bell(&mut city.b);
    city.beacons.push(up(r.c, 346.0));
    city.view("downtown", "Downtown", up(r.c, 95.0), -0.5, 0.33, 620.0);
}
/// The stone skyscraper while it is built.
struct Crown {
    f: Axes,
    /// its size, and its direction as an angle
    w: f64,
    d: f64,
    turn: f64,
}
impl Crown {
    const WALL: Mat = mat(layer::PIERS, [214.0, 202.0, 180.0]).seed(21.0).tone(252.0);
    const STONE: Mat = Self::WALL.layer(layer::STONE);
    const COPPER: Mat = mat(layer::SEAM, pal::COPPER[1]).tone(250.0).ur(0.5);

    /// One step of the tower.
    fn tier(&self, city: &mut City, p: &[P2], from: f64, to: f64) {
        let b = &mut city.b;
        if from == 0.0 {
            b.shop_base(p, &Self::WALL, 8.0);
            b.walls(p, 8.0, to, &Self::WALL);
        } else {
            b.walls(p, from, to, &Self::WALL);
        }
        b.ledge(p, to - 1.2, 1.2, 0.7, &Self::STONE);
        b.roof_with(p, to, &Self::WALL, &mat(layer::GRAVEL, pal::ROOF[2]).tone(246.0), 1.2, 0.7);
        city.top(p.to_vec(), to);
    }
    /// Ribs up the walls that end in small spires, higher ones at the corners.
    fn ribs(&self, b: &mut Builder, p: &[P2], from: f64, to: f64, n: usize) {
        let g = grow(p, 0.35);
        for (i, s) in g.iter().enumerate() {
            let e = g[(i + 1) % g.len()];
            let n = if dist2(*s, e) > self.w * 0.2 { n } else { 1 };
            for j in 0..n {
                let q = mix2(*s, e, j as f64 / n as f64);
                let (height, thick, r, spire) = if j > 0 { (4.0, 1.1, 0.8, 2.6) } else { (8.5, 1.7, 1.2, 4.4) };
                let top = to + height;
                b.beam(up(q, from), up(q, top), thick, &Self::STONE);
                b.lathe(q, &[[r, top], [0.05, top + spire]], 4, &Self::STONE);
            }
        }
    }
    fn turret(&self, city: &mut City, c: P2, r: f64, from: f64, to: f64) {
        let p = ngon_turned(c, r, r, 8, self.turn + TAU / 16.0);
        city.b.walls(&p, from, to, &Self::WALL);
        city.b.ledge(&p, to - 1.0, 1.0, 0.7, &Self::STONE);
        let cap = [[r * 1.05, 0.0], [r, 2.4], [r * 0.62, 6.0], [r * 0.2, 8.6], [0.3, 10.0], [0.06, 15.0]];
        city.b.lathe(c, &cap.map(|[r, y]| [r, to + y]), 16, &Self::COPPER);
        city.top(p, to);
    }
    /// The drum on the highest step, held by eight buttresses, and the bell with its lantern and spire.
    fn bell(&self, b: &mut Builder) {
        let (c, copper) = (self.f.o, &Self::COPPER);
        let r = (self.w * 0.37).min(self.d * 0.39) * 0.42;
        let drum = ngon_turned(c, r, r, 16, self.turn);
        b.walls(&drum, 262.0, 278.0, &Self::WALL.layer(layer::ARCH).seed(23.0));
        b.ledge(&drum, 277.0, 1.2, 0.9, &Self::STONE);
        let angles: [f64; 8] = std::array::from_fn(|i| self.turn + (i as f64 + 0.5) / 8.0 * TAU);
        for a in angles {
            let at = |k: f64, y: f64| on_circle(c, a, r * k, y);
            b.beam(at(1.95, 262.0), at(1.95, 269.0), 1.3, &Self::STONE);
            b.beam(at(1.95, 268.6), at(1.02, 276.5), 0.9, &Self::STONE);
        }
        let bell =
            [[1.04, 278.2], [1.06, 281.0], [0.99, 286.0], [0.82, 292.0], [0.58, 297.5], [0.4, 300.5], [0.34, 301.4]];
        b.lathe(c, &bell.map(|[k, y]| [r * k, y]), 24, copper);
        let ribs = [[1.06, 278.4], [1.09, 281.0], [1.02, 286.0], [0.85, 292.0], [0.61, 297.5], [0.4, 301.0]];
        for a in angles {
            let at = |[k, y]: P2| [c[0] + cos(a) * k * r, y, c[1] + sin(a) * k * r];
            for s in ribs.windows(2) {
                b.beam(at(s[0]), at(s[1]), 0.6, &copper.tint(pal::COPPER[0]));
            }
        }
        let lantern = window_glass([255.0, 226.0, 170.0], 238.0);
        b.lathe(c, &[[r * 0.34, 301.0], [r * 0.32, 309.0]], 8, &lantern);
        let spire = [[r * 0.46, 309.0], [r * 0.44, 310.4], [r * 0.2, 314.5], [0.7, 318.0], [0.5, 330.0], [0.12, 346.0]];
        b.lathe(c, &spire, 12, copper);
    }
}

/// Three rounded towers of unequal height, tied together by glazed bridges.
pub fn trio(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.trio");
    let r = fit_rect(plot.p);
    let (f, size) = (Axes::new(r.c, r.u), r.w.min(r.d * 1.2));
    city.b.at(plot.c[0], plot.c[1]);
    let hall = chamfer(&rect_poly(r.c, r.u, r.w * 0.94, r.d * 0.94), 0.2);
    city.b.shop_base(&hall, &WHITE, 8.0);
    city.b.walls(&hall, 8.0, 15.0, &WHITE.layer(layer::RIBBON).seed(12.0));
    city.b.ledge(&hall, 14.2, 0.9, 0.8, &WHITE);
    city.b.roof_with(&hall, 15.0, &WHITE, &GARDEN, 1.1, 0.7);
    city.top(hall, 15.0);
    for i in 0..9 {
        let a = i as f64 / 9.0 * TAU;
        roof_tree(city, f.at(cos(a) * r.w * 0.38, sin(a) * r.d * 0.4), 15.0, 0.55, (i as f64 * 0.37) % 1.0);
    }

    let radius = size * 0.168;
    let turn = atan2(r.u[1], r.u[0]);
    let towers = [
        (f.at(-0.235 * size, 0.155 * size), 322.0, 0.5, [158.0, 194.0, 212.0]),
        (f.at(0.235 * size, 0.13 * size), 264.0, 2.7, [146.0, 184.0, 204.0]),
        (f.at(0.02 * size, -0.245 * size), 212.0, 4.5, [170.0, 200.0, 210.0]),
    ];
    for (i, (c, height, slope, tint)) in towers.into_iter().enumerate() {
        let glass = mat(layer::GLASS, tint).seed((20 + i) as f64).tone(249.0).round(1.0);
        let p = ngon_turned(c, radius * 1.12, radius * 0.92, 24, turn + slope);
        let roof = Slant { c, height, u: [cos(slope), sin(slope)] };
        slanted_tower(&mut city.b, &p, &roof, radius * 1.3, &glass);
        let highest = p.iter().map(|q| up(*q, roof.at(*q) + 1.6)).max_by(|a, b| a[1].total_cmp(&b[1]));
        city.beacons.extend(highest);
        city.top(p, height - 6.0);
    }
    let spots = towers.map(|t| t.0);
    for (i, j, levels) in [(0, 1, &[74.0, 134.0, 194.0][..]), (1, 2, &[54.0, 114.0, 168.0]), (2, 0, &[94.0, 154.0])] {
        for y in levels {
            glazed_bridge(&mut city.b, spots[i], spots[j], radius * 1.2, *y);
        }
    }
    city.view("downtown", "Downtown", up(r.c, 95.0), -0.5, 0.33, 620.0);
}
/// A roof that slopes: its height at the centre c, and the direction in which it rises.
struct Slant {
    c: P2,
    height: f64,
    u: P2,
}
impl Slant {
    /// how steep it is
    const RISE: f64 = 0.95;
    fn at(&self, q: P2) -> f64 {
        self.height + ((q[0] - self.c[0]) * self.u[0] + (q[1] - self.c[1]) * self.u[1]) * Self::RISE
    }
}
/// A glass tower with a slanted roof. Its walls are level up to `cut` metres below the middle of the roof.
fn slanted_tower(b: &mut Builder, p: &[P2], roof: &Slant, cut: f64, glass: &Mat) {
    let fin = metal([232.0, 236.0, 238.0], 253.0);
    let n = p.len();
    let sides = || (0..n).map(|i| (p[i], p[(i + 1) % n]));
    let top = |q: P2, more: f64| up(q, roof.at(q) + more);
    let y = roof.height - cut;
    b.walls(p, 15.0, y, glass);
    let floors = cut / FLOOR[layer::GLASS as usize];
    for (q, w) in sides() {
        let l = or1(dist2(q, w));
        let out = [(w[1] - q[1]) / l, 0.0, -(w[0] - q[0]) / l];
        b.quad_n([up(w, y), up(q, y), top(q, 0.0), top(w, 0.0)], glass, [0.0, 0.0, 1.0, floors], out);
    }
    slanted_roof(b.buf(), p, roof);
    for q in p.iter().step_by(2) {
        b.beam(up(*q, 15.0), top(*q, 1.6), 0.62, &fin);
    }
    for (q, w) in sides() {
        b.beam(top(q, 0.4), top(w, 0.4), 0.8, &fin);
    }
    for y in every(62.0, y, 56.0) {
        b.ledge(p, y, 1.0, 0.9, &WHITE);
    }
}
fn slanted_roof(b: &mut Buf, p: &[P2], roof: &Slant) {
    let sheet = mat(layer::SEAM, [206.0, 214.0, 218.0]).tone(252.0);
    let l = hypot(Slant::RISE, 1.0);
    let normal = [-Slant::RISE * roof.u[0] / l, 1.0 / l, -Slant::RISE * roof.u[1] / l];
    let i0 = b.n();
    for q in p {
        b.v(up(*q, roof.at(*q) - 0.6), normal, [q[0] * 0.25, q[1] * 0.25], &sheet);
    }
    b.fan(i0, p.len());
}
/// A bridge between two towers, `less` metres shorter than the way between their middles.
fn glazed_bridge(b: &mut Builder, from: P2, to: P2, less: f64, y: f64) {
    let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
    let q = rect_poly(middle, unit(from, to), dist2(from, to) - less, 5.6);
    let glass = window_glass([120.0, 156.0, 176.0], 226.0);
    b.under(&q, y, &WHITE);
    b.walls(&q, y, y + 0.9, &WHITE);
    b.walls(&q, y + 0.9, y + 5.0, &glass);
    b.prism_top(&grow(&q, 0.3), y + 5.0, y + 5.7, &WHITE, &GARDEN);
}

/// A glass tower that turns as it rises.
pub fn twist(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.twist");
    const FLOORS: usize = 64;
    const FOOT: f64 = 14.0;
    const HEIGHT: f64 = 292.0;
    let r = fit_rect(plot.p);
    let size = r.w.min(r.d) * 0.66;
    // its outline at a share t of its height
    let outline = |t: f64| {
        let (a, s) = (t * 1.9, size * (1.0 - 0.34 * t * t) * (1.0 + 0.05 * sin(t * 9.0)));
        chamfer(&rect_poly(r.c, [cos(a), sin(a)], s, s), 0.17)
    };
    let glass = mat(layer::GLASS, [150.0, 190.0, 206.0]).seed(33.0).tone(246.0);
    let fin = metal([232.0, 236.0, 238.0], 252.0);

    let b = city.b.at(plot.c[0], plot.c[1]);
    let shops = mat(layer::SHOP, pal::WHITE[0]).seed(2.0).tone(250.0);
    b.cuboid_top(r.c, r.u, r.w * 0.96, r.d * 0.96, 0.4, FOOT, &shops, &GARDEN);
    for i in 0..FLOORS {
        let [p, q] = [i, i + 1].map(|i| outline(i as f64 / FLOORS as f64));
        let [y0, y1] = [i, i + 1].map(|i| FOOT + (HEIGHT - FOOT) * i as f64 / FLOORS as f64);
        b.loft(&p, &q, y0, y1, &glass.v0(i as f64));
        let edge = grow(&p, 0.5);
        b.walls(&edge, y0, y0 + 0.45, &fin);
        b.ring(&edge, &p, y0 + 0.45, &fin);
    }
    let top = outline(1.0);
    b.cap(&top, HEIGHT, &fin);
    for p in &top {
        b.beam(up(*p, HEIGHT), up(mix2(*p, r.c, 0.5), HEIGHT + 20.0), 0.7, &fin);
    }
    city.roof_lights(&top, HEIGHT);
    city.top(outline(0.0), HEIGHT);
}

/// A tower with gardens on its steps and a cone of floating rings on top.
pub fn halo(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.halo");
    let r = fit_rect(plot.p);
    let radius = r.w.min(r.d) * 0.86 * 0.5;
    let turn = atan2(r.u[1], r.u[0]);
    let outline = |k: f64, a: f64| ngon_turned(r.c, radius * k, radius * k, 10, a + turn);
    let wall = mat(layer::PIERS, [206.0, 208.0, 208.0]).seed(40.0).tone(252.0);

    city.b.at(plot.c[0], plot.c[1]).shop_base(&outline(1.06, 0.0), &wall, 8.0);
    let mut foot = 8.0;
    for (i, (k, top)) in [(1.06, 34.0), (0.86, 92.0), (0.74, 158.0), (0.62, 214.0)].into_iter().enumerate() {
        let a = i as f64 * 0.16;
        let p = outline(k, a);
        city.b.walls(&p, foot, top, &wall);
        city.b.ledge(&p, top - 1.2, 1.2, 1.1, &wall.layer(layer::STONE));
        city.b.roof_with(&p, top, &wall, &GARDEN, 1.2, 0.7);
        if i < 3 {
            for (n, q) in outline(k * 0.9, a).into_iter().enumerate() {
                roof_tree(city, q, top + 0.2, 0.32, (n as f64 * 0.31) % 1.0);
            }
        }
        city.top(p, top);
        foot = top;
    }
    floating_rings(&mut city.b, r.c, radius);
    city.beacons.push(up(r.c, 330.0));
}
/// Rings that get smaller as they rise, and the ribs that hold them on a needle.
fn floating_rings(b: &mut Builder, c: P2, radius: f64) {
    const RINGS: [[f64; 2]; 6] =
        [[222.0, 0.98], [237.0, 0.84], [251.0, 0.68], [264.0, 0.52], [276.0, 0.36], [287.0, 0.21]];
    const T: f64 = 1.5;
    let white = metal([234.0, 238.0, 240.0], 253.0);
    for [h, k] in RINGS {
        let q = radius * k;
        let (low, high, top) = (h + T * 0.5, h + T * 1.1, h + T * 1.5);
        let (middle, inner) = (q - T, q - T * 2.0);
        let profile = [[middle, h], [q, low], [q, high], [middle, top], [inner, high], [inner, low], [middle, h]];
        b.lathe(c, &profile, 44, &white);
    }
    let needle = [[radius * 0.16, 214.0], [radius * 0.13, 262.0], [radius * 0.05, 292.0], [0.5, 316.0], [0.06, 330.0]];
    b.lathe(c, &needle, 14, &metal([222.0, 228.0, 231.0], 252.0));
    for i in 0..9 {
        let a = i as f64 / 9.0 * TAU;
        let at = |h: f64, k: f64| [c[0] + cos(a) * radius * k, h, c[1] + sin(a) * radius * k];
        let mut last = at(214.0, 0.62);
        for [h, k] in RINGS {
            let p = at(h + 1.0, k - 0.06);
            b.beam(last, p, 0.55, &white);
            b.beam(p, at(h + 1.0, 0.1), 0.34, &white);
            last = p;
        }
    }
}

/// Six-sided glass columns packed together, climbing in a spiral.
pub fn basalt(city: &mut City, _cx: &Ctx, plot: &Plot) {
    step!("L_.basalt");
    const HEIGHTS: [f64; 7] = [306.0, 262.0, 226.0, 192.0, 158.0, 128.0, 100.0];
    const TINTS: [Rgb; 4] =
        [[176.0, 204.0, 216.0], [120.0, 152.0, 178.0], [160.0, 194.0, 210.0], [140.0, 176.0, 198.0]];
    let r = fit_rect(plot.p);
    let radius = r.w.min(r.d) * 0.172;
    let turn = atan2(r.u[1], r.u[0]);
    let walk = city.mats.walk;
    let hall = chamfer(&rect_poly(r.c, r.u, r.w * 0.94, r.d * 0.94), 0.12);
    city.b.at(plot.c[0], plot.c[1]).shop_base(&hall, &WHITE, 7.0);
    city.b.roof_with(&hall, 7.0, &WHITE, &walk, 0.9, 0.7);
    city.top(hall, 7.0);

    for (i, h) in HEIGHTS.into_iter().enumerate() {
        // the highest column stands in the middle
        let n = i as f64;
        let a = turn + (n - 1.0) * TAU / 6.0 + 0.5;
        let [x, _, z] = on_circle(r.c, a, if i == 0 { 0.0 } else { radius * 1.79 }, h);
        let p = ngon_turned([x, z], radius, radius, 6, turn + 0.5 + PI / 6.0);
        let layer = if i % 3 == 1 { layer::GLASSDARK } else { layer::GLASS };
        glass_column(&mut city.b, &p, h, &mat(layer, TINTS[i % 4]).seed(50.0 + n * 7.0).tone(250.0));
        if i == 0 {
            city.b.cap(&p, h, &WHITE);
            let louver = mat(layer::LOUVER, pal::WHITE[0]).seed(4.0).tone(250.0);
            city.b.prism_top(&scale_poly(&p, 0.5), h, h + 9.0, &louver, &WHITE);
            city.b.beam([x, h + 9.0, z], [x, h + 40.0, z], 0.8, &PAINTED);
            city.beacons.push([x, h + 40.0, z]);
        } else {
            city.b.cap(&p, h, &GARDEN);
            for k in 0..4 {
                let k = k as f64;
                let [x, y, z] = on_circle([x, z], k / 4.0 * TAU + n, radius * 0.5, h);
                roof_tree(city, [x, z], y, 0.36 + 0.05 * k, (k * 0.29 + n * 0.13) % 1.0);
            }
        }
        city.top(p, h);
    }
}
/// Walls of glass with a white frame along all edges.
fn glass_column(b: &mut Builder, p: &[P2], h: f64, glass: &Mat) {
    b.walls(p, 7.0, h, glass);
    for q in p {
        b.beam(up(*q, 7.0), up(*q, h + 2.4), 0.7, &PAINTED);
    }
    for (i, q) in p.iter().enumerate() {
        b.beam(up(*q, h + 2.2), up(p[(i + 1) % p.len()], h + 2.2), 0.7, &PAINTED);
    }
}
