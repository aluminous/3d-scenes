//! Rows of narrow houses round the edge of a block, on the level or stepping up a slope.

use crate::prelude::*;

/// How a row of houses looks.
#[derive(Clone, Copy, Debug)]
pub struct Rows {
    /// from … to: width, depth and height of a house
    pub w: P2,
    pub d: P2,
    pub h: P2,
    /// with bay windows, steps, gables and chimneys
    pub fine: bool,
    /// with stepped and curved gables
    pub dutch: bool,
    /// no flat roofs
    pub pitch: bool,
    /// chance of a gap between two houses
    pub gap: f64,
    /// colours of walls and roofs, where they differ from the usual ones
    pub pal: Option<&'static [Rgb]>,
    pub roofs: Option<&'static [Rgb]>,
}
impl Default for Rows {
    fn default() -> Self {
        Self {
            w: [6.0, 8.6],
            d: [10.0, 12.5],
            h: [9.0, 13.5],
            fine: true,
            dutch: false,
            pitch: false,
            gap: 0.0,
            pal: None,
            roofs: None,
        }
    }
}

const PASTEL: &[Rgb] = &[
    [236.0, 214.0, 190.0],
    [214.0, 226.0, 218.0],
    [222.0, 200.0, 206.0],
    [200.0, 214.0, 228.0],
    [240.0, 228.0, 186.0],
    [228.0, 186.0, 160.0],
    [206.0, 218.0, 196.0],
    [238.0, 236.0, 230.0],
    [190.0, 200.0, 214.0],
];
const DUTCH: &[Rgb] = &[
    [134.0, 72.0, 54.0],
    [112.0, 60.0, 48.0],
    [158.0, 88.0, 64.0],
    [92.0, 60.0, 52.0],
    [176.0, 120.0, 88.0],
    [222.0, 208.0, 184.0],
    [70.0, 62.0, 60.0],
    [146.0, 92.0, 70.0],
    [204.0, 176.0, 146.0],
];
/// Height of a floor.
const FLOOR: f64 = 3.3;

/// Rows of narrow houses along the edges of a block; `concave` tells that its outline is. Returns their number.
pub fn row_houses(city: &mut City, cx: &Ctx, p: &[P2], concave: bool, gf: Slope, o: Rows) -> usize {
    step!("rowHouses", 0);
    let inside = if concave { inside_any } else { inside_poly };
    let ([w0, w1], [d0, d1]) = (o.w, o.d);
    let mut done: Vec<Vec<P2>> = Vec::new();
    for (i, a) in p.iter().enumerate() {
        let b = p[(i + 1) % p.len()];
        let l = dist2(b, *a);
        if l < w0 + 1.0 {
            continue;
        }
        let f = Axes::new(*a, unit(*a, b));
        let mut t = 0.3;
        while t < l - w0 * 0.8 {
            let (mut w, d) = (city.rng.range(w0, w1), city.rng.range(d0, d1));
            if l - t - w < w0 * 0.8 {
                w = (w1 * 1.2).min(l - t - 0.3);
            }
            let c = f.at(t + w / 2.0, d / 2.0 + 0.2);
            let (plan, core) = (rect_poly(c, f.u, w * 0.985, d), rect_poly(c, f.u, w * 0.93, d * 0.94));
            let free = core.iter().all(|q| inside(p, q[0], q[1]))
                && done.iter().all(|q| apart(q, &core))
                && !cx.blocked(&plan, 1.0);
            if !free || (o.gap > 0.0 && city.rng.chance(o.gap)) {
                t += w * 0.5;
                continue;
            }
            t += w;
            city.b.at(c[0], c[1]);
            let street = Axes::new(f.at(t - w / 2.0, 0.0), f.u);
            let house = House::draw(city, plan, street, [w, d], gf, &o);
            house.build(city, &o);
            done.push(house.plan);
        }
    }
    done.len()
}

/// A house of a row.
struct House {
    plan: Vec<P2>,
    /// from the middle of its front: along the street, and into the house
    g: Axes,
    w: f64,
    d: f64,
    /// heights of its ground floor and its eaves, and how far its walls go down
    y0: f64,
    y: f64,
    lo: f64,
    floors: f64,
    /// height of its roof
    rise: f64,
    /// a random number that decides on the shape of roof and gable
    style: f64,
    wall: Mat,
    /// the same without windows
    bare: Mat,
    trim: Mat,
    roof: Mat,
}
impl House {
    /// Draws height and colours from the random numbers; `street` starts at the kerb before the middle of the front.
    fn draw(city: &mut City, plan: Vec<P2>, street: Axes, [w, d]: P2, gf: Slope, o: &Rows) -> Self {
        let low = plan.iter().map(|q| gf(q[0], q[1])).fold(f64::INFINITY, f64::min);
        let (y0, lo) = (gf(street.o[0], street.o[1]).max(low) + 0.35, low - 0.6);
        let rng = &mut city.rng;
        let floors = round(rng.range(o.h[0], o.h[1]) / FLOOR).max(2.0);
        let y = y0 + floors * FLOOR;
        city.tops.push(Top { p: plan.clone(), y: y + 1.5, base: Some(lo.max(0.0)) });

        let tint = rng.pick(o.pal.unwrap_or(if o.dutch { DUTCH } else { PASTEL }));
        let tint = jitter(rng, tint, 9.0);
        let face = rng.pick(&if o.dutch {
            [layer::BRICK, layer::STUCCO, layer::MASONRY]
        } else {
            [layer::STUCCO, layer::PANEL, layer::MASONRY]
        });
        let seed = rng.int(0, 255) as f64;
        let wall = mat(face, tint).seed(seed).tone(rng.int(232, 252) as f64);
        let tiled = match (o.roofs, o.dutch) {
            (Some(_), _) => 0.86,
            (None, true) => 0.8,
            (None, false) => 0.5,
        };
        let cover = if rng.chance(tiled) { layer::TILES } else { layer::SEAM };
        let colours = match o.roofs {
            Some(own) => own,
            None if rng.chance(0.62) => pal::TILES,
            None => pal::COPPER,
        };
        let tint = rng.pick(colours);
        let roof = mat(cover, jitter(rng, tint, 14.0)).tone(244.0);
        let bare = wall.layer(layer::STONE);
        Self {
            plan,
            g: Axes::new(street.at(0.0, 0.2), street.u),
            w,
            d,
            y0,
            y,
            lo,
            floors,
            rise: w / 2.0 * if o.dutch { 1.18 } else { 0.86 },
            style: rng.next(),
            wall,
            bare,
            trim: bare.tint([240.0, 238.0, 232.0]).tone(253.0),
            roof,
        }
    }
    fn build(&self, city: &mut City, o: &Rows) {
        let City { b, rng, .. } = city;
        let flat = self.style > 0.66 && !o.pitch && !o.dutch;
        let (y, top) = (self.y, self.y + if flat { 0.8 } else { self.rise });
        self.walls(b);
        if flat {
            let gravel = mat(layer::GRAVEL, rng.pick(pal::ROOF)).tone(246.0);
            b.roof_with(&self.plan, y, &self.wall, &gravel, 0.9, 0.4);
            self.slab(b, [0.0, -0.25], [self.w, 0.9], [y - 0.3, top], &self.trim);
        } else {
            self.gabled(b, if o.dutch { 0.0 } else { 0.45 });
        }
        if !o.fine {
            return;
        }
        if o.dutch {
            self.dutch_gable(b);
            if rng.chance(0.5) {
                let hoist = plain([60.0, 52.0, 46.0]).tone(214.0);
                b.beam(self.g.up(0.0, 0.3, top - 0.6), self.g.up(0.0, -1.3, top - 0.6), 0.28, &hoist);
            }
            let stone = self.bare.tint(pal::STONE[3]);
            for q in 0..3 {
                let (at, to) = (-0.4 - q as f64 * 0.45, self.y0 + 0.9 - q as f64 * 0.4);
                self.slab(b, [-self.w * 0.22, at], [1.6, 0.5], [self.y0 - 0.5, to], &stone);
            }
        } else {
            self.bay_window(b, if rng.chance(0.5) { 1.0 } else { -1.0 });
        }
        if rng.chance(0.55) {
            let brick = self.bare.tint(pal::BRICK[1]);
            self.slab(b, [self.w * 0.3, self.d * 0.7], [0.9, 1.1], [y, top + 1.0], &brick);
        }
    }
    /// A box on the axes of the house: its middle, its size, from which height to which.
    fn slab(&self, b: &mut Builder, c: P2, size: P2, y: P2, m: &Mat) {
        b.cuboid(self.g.at(c[0], c[1]), self.g.u, size[0], size[1], y[0], y[1], m);
    }
    /// Front and back have narrow bays; the walls towards the neighbours are blind.
    fn walls(&self, b: &mut Builder) {
        let (y0, y, lo) = (self.y0, self.y, self.lo);
        let (bays, foot) = (if self.w > 7.4 { 3.0 } else { 2.0 }, self.bare.tint(pal::STONE[1]));
        for k in 0..4 {
            let (p, q) = (self.plan[k], self.plan[(k + 1) % 4]);
            if k % 2 == 0 {
                wall(b, p, q, [y0, y], &self.wall, [bays, self.floors]);
            } else {
                wall(b, p, q, [y0, y], &self.bare, [self.d / 4.0, self.floors * FLOOR / 4.0]);
            }
            if y0 - lo > 0.9 {
                wall(b, p, q, [lo, y0], &foot, [dist2(q, p) / 4.0, (y0 - lo) / 4.0]);
            }
        }
    }
    /// A steep roof whose ridge runs from front to back; it sticks out by e.
    fn gabled(&self, b: &mut Builder, e: f64) {
        let (g, w, d, y) = (&self.g, self.w, self.d, self.y);
        let (half, eave, ridge) = (w * 0.4925, y - e * 0.8, y + self.rise);
        for s in [-1.0, 1.0] {
            let x = s * (half + e);
            let q = [g.up(x, -e, eave), g.up(x, d + e, eave), g.up(0.0, d + e, ridge), g.up(0.0, -e, ridge)];
            if s < 0.0 {
                b.quad_uv(q, &self.roof, [0.0, 0.0, d / 2.0, w / 5.0]);
            } else {
                b.quad_uv([q[3], q[2], q[1], q[0]], &self.roof, [0.0, w / 5.0, d / 2.0, 0.0]);
            }
        }
        for (z, s) in [(0.0, -1.0), (d, 1.0)] {
            let (p, q, peak) = (g.up(-half, z, y), g.up(half, z, y), g.up(0.0, z, ridge));
            let gable = if s < 0.0 { [peak, q, p, p] } else { [p, q, peak, peak] };
            b.quad_n(gable, &self.bare, UNIT_UV, [g.v[0] * s, 0.0, g.v[1] * s]);
        }
    }
    /// The gable that hides the roof from the street: stepped, with a neck, shaped like a bell, or straight.
    fn dutch_gable(&self, b: &mut Builder) {
        let (y, rise, style) = (self.y, self.rise, self.style);
        let (top, half) = (y + rise, self.w * 0.49);
        let mut tier = |k: f64, y0: f64, y1: f64, m: &Mat| {
            self.slab(b, [0.0, 0.05], [half * k * 2.0, 0.7], [y0, y1], m);
        };
        if style < 0.3 {
            let step = (rise + 0.9) / 4.0;
            for q in 0..4 {
                let q = q as f64;
                tier(1.0 - q / 4.0 * 0.9, y - 0.2 + q * step, y - 0.2 + (q + 1.0) * step, &self.bare);
            }
        } else if style < 0.58 {
            tier(1.0, y - 0.2, y + 0.9, &self.bare);
            tier(0.52, y + 0.9, top + 0.2, &self.bare);
            tier(0.62, top + 0.2, top + 0.7, &self.trim);
            tier(0.3, top + 0.7, top + 1.3, &self.trim);
            for s in [-1.0, 1.0] {
                self.slab(b, [s * half * 0.72, 0.02], [half * 0.34, 0.5], [y + 0.9, y + 1.9], &self.trim);
            }
        } else if style < 0.8 {
            for (k, z0, z1) in [(1.0, -0.2, 0.7), (0.86, 0.7, 1.5), (0.66, 1.5, 2.5), (0.42, 2.5, rise + 0.7)] {
                if z1 > z0 {
                    tier(k, y + z0, y + z1, &self.bare);
                }
            }
            tier(0.5, top + 0.7, top + 1.1, &self.trim);
        } else {
            tier(1.0, y - 0.2, y + 1.4, &self.bare);
            tier(1.06, y + 1.4, y + 2.0, &self.trim);
        }
    }
    /// A bay window over all floors on one side of the front, and steps up to the door on the other.
    fn bay_window(&self, b: &mut Builder, side: f64) {
        let (y0, y, w) = (self.y0, self.y, self.w);
        let c = [side * w * 0.2, -0.55];
        let k = rect_poly(self.g.at(c[0], c[1]), self.g.u, w * 0.44, 1.5);
        for (p, q) in [(k[3], k[0]), (k[0], k[1]), (k[1], k[2])] {
            wall(b, p, q, [y0 + 0.5, y - 0.6], &self.wall, [1.0, self.floors]);
        }
        self.slab(b, c, [w * 0.44 + 0.5, 2.0], [y - 0.6, y - 0.1], &self.trim);
        for z in 0..4 {
            let (at, to) = (-0.4 - z as f64 * 0.42, y0 + 0.9 - z as f64 * 0.32);
            self.slab(b, [-side * w * 0.24, at], [1.7, 0.46], [y0 - 1.0, to], &self.trim);
        }
    }
}
/// An upright wall from p to q between two heights, with `uv` texture units along and up.
fn wall(b: &mut Builder, p: P2, q: P2, [y0, y1]: P2, m: &Mat, uv: P2) {
    let l = dist2(q, p);
    let n = [(q[1] - p[1]) / l, 0.0, -(q[0] - p[0]) / l];
    b.quad_n([up(q, y0), up(p, y0), up(p, y1), up(q, y1)], m, [0.0, 0.0, uv[0], uv[1]], n);
}
