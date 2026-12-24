//! The works round the old town: ramparts with angled bastions, a zigzag moat, and small islands in front of the gates.

use super::bridges::canal_bridge;
use super::mills::windmill;
use super::rings::{paving, quay_wall};
use super::town::*;
use crate::prelude::*;

/// The outlines of the works.
pub struct Fort {
    /// distance of the ramparts from the middle of the town
    pub wall: f64,
    /// banks of the moat, from east to west
    pub inner: Vec<P2>,
    pub outer: Vec<P2>,
    /// the island in front of each gate
    pub ravelins: Vec<[P2; 4]>,
    pub platforms: Vec<Platform>,
}
/// A stretch of rampart between two gates, with a bastion in its middle.
pub struct Platform {
    /// its edge above the moat, and its other edge back to the start
    pub rim: Vec<P2>,
    pub back: Vec<P2>,
    /// angles of its middle and its two ends
    pub mid: f64,
    pub from: f64,
    pub to: f64,
}

impl Fort {
    pub fn new(wall: f64, sectors: usize) -> Self {
        let angle = PI / sectors as f64;
        let mut f = Self { wall, inner: Vec::new(), outer: Vec::new(), ravelins: Vec::new(), platforms: Vec::new() };
        // half the angle of a bastion at its root and at its shoulders, and of the gap for a gate
        let half = angle / 2.0;
        let (root, shoulder, gap) = (half * 0.4, half * 0.477, 9.5 / wall);
        for k in 0..sectors {
            let (mid, a, b) = ((k as f64 + 0.5) * angle, k as f64 * angle, k as f64 * angle + angle);
            let tip = [f.at(mid - shoulder, 40.0), f.at(mid, 108.0), f.at(mid + shoulder, 40.0)];
            let edge =
                |a: f64, b: f64| [f.arc(a, mid - root, 0.0, 6), tip.to_vec(), f.arc(mid + root, b, 0.0, 6)].concat();
            let (inner, rim, back) = (edge(a, b), edge(a + gap, b - gap), f.arc(b - gap, a + gap, -16.0, 14));
            f.inner.extend(inner);
            f.outer.push(if k == 0 { f.at(0.0, 52.0) } else { f.at(mid - 0.565 * half, 94.0) });
            f.outer.push(f.at(mid, 150.0));
            if k < sectors - 1 {
                f.outer.extend([f.at(mid + 0.565 * half, 94.0), f.at(b, 164.0)]);
            } else {
                f.outer.push(f.at(PI, 52.0));
            }
            if k > 0 {
                let side = 0.325 * half;
                f.ravelins.push([f.at(a - side, 46.0), f.at(a, 122.0), f.at(a + side, 46.0), f.at(a, 36.0)]);
            }
            f.platforms.push(Platform { rim, back, mid, from: a + gap, to: b - gap });
        }
        f
    }
    /// The spot `d` metres outside the ramparts at angle a.
    pub fn at(&self, a: f64, d: f64) -> P2 {
        on_arc(self.wall + d, a)
    }
    /// n + 1 points on an arc `d` metres outside the ramparts.
    fn arc(&self, a: f64, b: f64, d: f64, n: usize) -> Vec<P2> {
        (0..=n).map(|i| self.at(lerp(a, b, i as f64 / n as f64), d)).collect()
    }
}

/// Height of the ramparts.
const TOP: f64 = 5.2;
/// Colour of the gravel on top of them.
const GRAVEL: Rgb = [206.0, 190.0, 158.0];

/// Brick of the ramparts.
fn brick() -> Mat {
    mat(layer::STONE, [158.0, 98.0, 78.0]).seed(8.0).tone(236.0)
}

/// Whether a windmill stands on a platform.
pub fn has_mill(platform: usize) -> bool {
    platform % 2 == 1
}

impl Town {
    /// Builds ramparts, gates, moat and the ring road, and the green between them.
    pub fn ramparts(&self, city: &mut City) {
        step!("ramparts");
        self.inner_green(city);
        for (k, p) in self.fort.platforms.iter().enumerate() {
            self.platform(city, p, has_mill(k));
        }
        for (k, isle) in self.fort.ravelins.iter().enumerate() {
            let a = (k + 1) as f64 * self.angle;
            let c = self.fort.at(a, 0.0);
            let f = Axes::new(c, [cos(a), -sin(a)]);
            self.ravelin(city, &f, isle);
            gatehouse(city, &f);
        }
        self.outer_bank(city);
        self.ring_road(city);
    }
    /// A green strip with trees between the last street and the ramparts.
    fn inner_green(&self, city: &mut City) {
        let fort = &self.fort;
        for i in 0..90 {
            let (a, b) = (i as f64 / 90.0 * PI, (i + 1) as f64 / 90.0 * PI);
            let (m, edge, grass) = ((a + b) / 2.0, self.end - self.wall - 3.0, city.mats.grass);
            let c = fort.at(m, -20.0);
            let strip = orient(vec![fort.at(a, edge), fort.at(b, edge), fort.at(b, -28.0), fort.at(a, -28.0)]);
            city.g.at(c[0], c[1]).cap(&strip, 0.02, &grass);
            if self.off_main(m) * self.wall <= 13.0 {
                continue;
            }
            for d in [-39.0, -33.0] {
                if city.rng.chance(0.8) {
                    let p = fort.at(m + city.rng.range(-3.0, 3.0) / self.wall, d);
                    let size = city.rng.range(0.8, 1.3);
                    city.tree_at(p[0], p[1], size, BROADLEAF, 0.0);
                }
            }
        }
    }
    /// A stretch of rampart with its bastion.
    fn platform(&self, city: &mut City, p: &Platform, mill: bool) {
        let (fort, grass) = (&self.fort, city.mats.grass);
        let outline = orient([p.rim.clone(), p.back.clone()].concat());
        city.at(fort.at(p.mid, 20.0));
        city.b.walls(&outline, city.sea - 3.0, TOP, &brick());
        city.g.cap_any(&outline, TOP, &grass, 0.25);
        for w in p.rim.windows(2) {
            parapet(city, w[0], w[1]);
        }
        self.town_slope(city, p);
        self.bastion(city, p.mid, mill);
    }
    /// The grass slope from a rampart down to the town, and trees along the top of it.
    fn town_slope(&self, city: &mut City, p: &Platform) {
        let (fort, grass) = (&self.fort, city.mats.grass);
        for i in 0..14 {
            let [a, b] = [i, i + 1].map(|i| lerp(p.from, p.to, i as f64 / 14.0));
            let m = (a + b) / 2.0;
            let slope = [
                up(fort.at(a, -16.0), TOP),
                up(fort.at(b, -16.0), TOP),
                up(fort.at(b, -30.0), 0.0),
                up(fort.at(a, -30.0), 0.0),
            ];
            city.g.face(&slope, [-cos(m) * 0.36, 0.93, sin(m) * 0.36], &grass);
            if city.rng.chance(0.75) {
                let (q, size) = (fort.at(m, -9.0), city.rng.range(0.8, 1.15));
                city.tree_at(q[0], q[1], size, BROADLEAF, TOP);
            }
        }
        for (a, s) in [(p.from, 1.0), (p.to, -1.0)] {
            let side = [up(fort.at(a, -16.0), TOP), up(fort.at(a, -30.0), 0.0), up(fort.at(a, -16.0), 0.0)];
            city.b.face(&side, [sin(a) * s, 0.0, cos(a) * s], &brick());
        }
    }
    /// What stands on the bastion at angle a: a windmill, or a small round tower among trees.
    fn bastion(&self, city: &mut City, a: f64, mill: bool) {
        let c = self.fort.at(a, 30.0);
        let path = [self.fort.at(a, -8.0), self.fort.at(a, 12.0), c].map(|q| up(q, TOP));
        let gravel = city.mats.walk.tint(GRAVEL);
        let paving = mat(layer::PAVERS, GRAVEL).kind(kind::PATH).tone(246.0);
        city.g.ribbon(&Path::new(path.to_vec()), 4.0, 0.06, &paving);
        city.g.cap(&ngon(c, 11.0, 11.0, 20), TOP + 0.05, &gravel);
        if mill {
            return windmill(city, c, TOP, self.wind, 1.3);
        }
        let tower = [[4.4, TOP], [4.4, TOP + 3.4], [5.0, TOP + 3.4], [0.2, TOP + 7.0]];
        city.b.lathe(c, &tower, 8, &mat(layer::STONE, pal::WHITE[1]).tone(250.0));
        for i in 0..9 {
            let (a, size) = (i as f64 / 9.0 * TAU, city.rng.range(0.8, 1.1));
            city.tree_at(c[0] + cos(a) * 17.0, c[1] + sin(a) * 17.0, size, BROADLEAF, TOP);
        }
    }
    /// The island in front of a gate, the road across it, and its bridges. `f` stands in the gate and looks outwards.
    fn ravelin(&self, city: &mut City, f: &Axes, isle: &[P2; 4]) {
        let (outline, grass) = (orient(isle.to_vec()), city.mats.grass);
        city.at(f.at(80.0, 0.0));
        city.b.walls(&outline, city.sea - 3.0, 0.35, &brick());
        city.g.cap(&outline, 0.35, &grass);
        for (a, b, w, y) in
            [(-46.0, -0.5, 9.0, 0.05), (39.0, 119.0, 6.6, 0.42), (165.0, self.ring - self.wall + 10.0, 6.0, 0.12)]
        {
            let c = f.at(a, 0.0);
            city.g.at(c[0], c[1]).cap(&f.rect(a, b, -w, w), y, &paving());
        }
        canal_bridge(city, f.at(-1.0, 0.0), f.at(40.0, 0.0), 13.0, false);
        canal_bridge(city, f.at(118.0, 0.0), f.at(166.0, 0.0), 13.0, false);
        // earthworks along both of its outer sides
        for a in [isle[0], isle[2]] {
            let (u, len) = (unit(a, isle[1]), dist2(isle[1], a));
            let inside = (CENTRE[0] - a[0]) * u[1] - (CENTRE[1] - a[1]) * u[0] > 0.0;
            let n = if inside { [u[1], -u[0]] } else { [-u[1], u[0]] };
            let m = [a[0] + u[0] * len * 0.42 + n[0] * 3.4, a[1] + u[1] * len * 0.42 + n[1] * 3.4];
            city.b.cuboid_top(m, u, len * 0.8, 6.0, 0.3, 3.2, &brick(), &grass);
            for d in every(10.0, len * 0.76, 13.0) {
                let size = city.rng.range(0.7, 1.0);
                let p = [a[0] + u[0] * d + n[0] * 11.0, a[1] + u[1] * d + n[1] * 11.0];
                city.tree_at(p[0], p[1], size, BROADLEAF, 0.3);
            }
        }
    }
    /// The bank beyond the moat, and grass from there to the ring road.
    fn outer_bank(&self, city: &mut City) {
        let (low, grass) = (mat(layer::STONE, pal::STONE[1]).seed(3.0).tone(240.0), city.mats.grass);
        let x = |s: f64, d: f64| CENTRE[0] + s * d;
        let edge = self.ring + 26.0;
        let far = |p: P2| {
            let (x, z) = (p[0] - CENTRE[0], p[1] - CENTRE[1]);
            let l = hypot(x, z);
            if z > 0.0 {
                [CENTRE[0] + sign(x) * edge, p[1]]
            } else {
                [CENTRE[0] + x / l * edge, CENTRE[1] + z / l * edge]
            }
        };
        let mut line = vec![[x(1.0, self.wall + 52.0), FRONT]];
        line.extend(&self.fort.outer);
        line.push([x(-1.0, self.wall + 52.0), FRONT]);
        for w in line.windows(2) {
            let (n, u) = (round(dist2(w[1], w[0]) / 14.0).max(1.0), unit(w[0], w[1]));
            for i in 0..n as usize {
                let [a, b] = [i, i + 1].map(|i| mix2(w[0], w[1], i as f64 / n));
                let m = mid(a, b);
                let m = [m[0] - CENTRE[0], m[1] - CENTRE[1]];
                let out = if u[1] * m[0] - u[0] * m[1] > 0.0 { [-u[1], u[0]] } else { [u[1], -u[0]] };
                quay_wall(city, a, b, out, 0.3, &low);
                city.g.cap(&orient(vec![a, b, far(b), far(a)]), 0.05, &grass);
                if city.rng.chance(0.5) {
                    let size = city.rng.range(0.7, 1.2);
                    city.tree_at(a[0] - out[0] * 5.0, a[1] - out[1] * 5.0, size, BROADLEAF, 0.1);
                }
            }
        }
        for s in [-1.0, 1.0] {
            let at = |i: usize| [x(s, lerp(self.wall + 52.0, self.ring + 40.0, i as f64 / 9.0)), FRONT];
            for i in 0..9 {
                quay_wall(city, at(i), at(i + 1), [0.0, 1.0], 0.3, &low);
            }
        }
    }
    /// The road round the works, with a turning place at either end and trees on both sides.
    fn ring_road(&self, city: &mut City) {
        let asphalt = mat(layer::ASPHALT, tint::ASPHALT).seed(5.0).tone(222.0);
        let r = self.ring + 13.0;
        let line = |from: f64, y: f64| -> Vec<P3> {
            let at =
                |i: usize| up(self.fort.at(lerp(from, PI - from, i as f64 / 90.0), self.ring - self.wall + 13.0), y);
            (0..=90).map(at).collect()
        };
        let way = Path::new(line(11.0 / r, 0.1));
        for i in (0..90).step_by(15) {
            let p = way.p[i];
            city.g.at(p[0], p[2]).ribbon_part(&way, 9.0, 0.08, &asphalt.kind(kind::STREET), 0.0, i, i + 15);
        }
        city.street(line(11.0 / r, 0.18), 4.5, Street::default());
        for d in [12.0, PI * r - 12.0] {
            let c = on_arc(r, d / r);
            city.turn_circle(c[0], 0.18, c[1], 10.0, &asphalt);
        }
        for d in every(0.0, Path::new(line(0.0, 0.1)).len, 14.0) {
            let a = d / r;
            if self.off_main(a) * self.ring > 12.0 {
                for side in [6.0, 21.0] {
                    let (p, size) = (self.fort.at(a, self.ring - self.wall + side), city.rng.range(0.9, 1.3));
                    city.tree_at(p[0], p[1], size, BROADLEAF, 0.0);
                }
            }
        }
    }
}
/// A low wall along the outer edge of a rampart from a to b, with trees behind it where the edge is long.
fn parapet(city: &mut City, a: P2, b: P2) {
    let (u, len, m) = (unit(a, b), dist2(b, a), mid(a, b));
    let outward = (m[0] - CENTRE[0]) * u[1] - (m[1] - CENTRE[1]) * u[0] > 0.0;
    let n = if outward { [-u[1], u[0]] } else { [u[1], -u[0]] };
    let cope = mat(layer::STONE, pal::STONE[2]).tone(253.0);
    city.b.cuboid([m[0] + n[0] * 0.7, m[1] + n[1] * 0.7], u, len + 0.6, 1.4, TOP, TOP + 1.2, &cope);
    if len <= 30.0 {
        return;
    }
    for d in every(8.0, len - 6.0, 12.0) {
        let size = city.rng.range(0.6, 0.85);
        let q = [a[0] + u[0] * d + n[0] * 7.0, a[1] + u[1] * d + n[1] * 7.0];
        city.tree_at(q[0], q[1], size, BROADLEAF, TOP);
    }
}
/// Two round towers with a house between them, over the road.
fn gatehouse(city: &mut City, f: &Axes) {
    let wall = mat(layer::MASONRY, [186.0, 122.0, 96.0]).seed(14.0).tone(244.0);
    let roof = mat(layer::SEAM, [92.0, 98.0, 108.0]).tone(238.0);
    let light = plain([250.0, 244.0, 226.0]).flag(flag::HEAD).tone(252.0);
    let c = f.at(-8.0, 0.0);
    let b = city.b.at(c[0], c[1]);
    for s in [-1.0, 1.0] {
        let c = f.at(-8.0, s * 13.4);
        b.prism(&ngon(c, 5.0, 5.0, 12), 0.0, 17.0, &wall.round(1.0));
        b.lathe(c, &[[5.5, 16.4], [5.5, 17.6], [0.1, 28.0]], 12, &roof);
    }
    b.cuboid(c, f.u, 9.0, 21.0, 8.0, 14.0, &wall);
    for s in [-1.0, 1.0] {
        let eave = -8.0 + s * 5.0;
        let slope = [f.up(eave, -10.5, 14.0), f.up(eave, 10.5, 14.0), f.up(-8.0, 10.5, 19.0), f.up(-8.0, -10.5, 19.0)];
        b.face(&slope, [f.u[0] * s, 1.0, f.u[1] * s], &roof);
    }
    for s in [-1.0, 1.0] {
        b.cuboid(f.at(-8.0 + s * 4.6, 0.0), f.u, 0.5, 3.4, 9.4, 12.6, &light);
    }
    city.top(f.rect(-13.0, -3.0, -18.0, 18.0), 16.0);
}
