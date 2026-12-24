//! A small flybridge motor yacht, built from curves. x points to the bow, y up, z to starboard;
//! the waterline is y = 0. One unit is about 5 metres: the hull is 3 units long.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::math::{V3, clamp01, mix, smooth, v3};

/// What a part is made of. The numbers are known to yacht.wgsl.
mod paint {
    pub const HULL: u32 = 0;
    pub const HOUSE: u32 = 1;
    pub const TEAK: u32 = 2;
    pub const TAN: u32 = 3;
    pub const GLASS: u32 = 4;
    pub const STEEL: u32 = 5;
    pub const DECK: u32 = 6;
    pub const DARK: u32 = 7;
    pub const FLAG: u32 = 8;
    pub const WHITE: u32 = 9;
}
use paint::*;

// ------------------------------------------------------------------ the lines of the hull
// Shared with the physics, which samples the bottom. s runs from 0 at the stern to 1 at the bow.

pub const STERN: f64 = -1.5;
pub const LENGTH: f64 = 3.0;
/// Half width at the deck edge.
pub fn beam(s: f64) -> f64 {
    if s < 0.42 {
        return 0.465 * (1.0 - 0.12 * (1.0 - s / 0.42).powi(2));
    }
    let t = clamp01((s - 0.42) / 0.58);
    0.465 * (1.0 - t.powf(2.35)).max(0.0).powf(0.74)
}
pub fn sheer(s: f64) -> f64 {
    0.315 + 0.045 * s + 0.15 * s.powi(3)
}
pub fn chine_z(s: f64) -> f64 {
    beam(s) * (0.92 - 0.44 * s.powf(2.4))
}
pub fn chine_y(s: f64) -> f64 {
    -0.045 + 0.25 * s.powf(3.4)
}
pub fn keel_y(s: f64) -> f64 {
    -0.185 + 0.22 * smooth(0.62, 1.05, s).powf(1.4)
}
fn sheer_x(s: f64) -> f64 {
    STERN + LENGTH * s
}
fn chine_x(s: f64) -> f64 {
    STERN + (LENGTH - 0.2) * s
}
fn keel_x(s: f64) -> f64 {
    STERN + (LENGTH - 0.5) * s
}

// ------------------------------------------------------------------ mesh building

pub struct Yacht {
    pub position: Vec<[f32; 3]>,
    pub normal: Vec<[f32; 3]>,
    pub paint: Vec<u32>,
    pub index: Vec<u32>,
    /// The triangles that count for the distance field.
    solid: Vec<u32>,
}

// How a part is added
const PLAIN: u8 = 0;
const FLIP: u8 = 1; // turned inside out
const LOOSE: u8 = 2; // does not count as solid
const MIRROR: u8 = 4; // on the other side as well
const CLOSED: u8 = 8; // a bar that ends where it began

#[derive(Default)]
struct Builder {
    p: Vec<V3>,
    n: Vec<V3>,
    paint: Vec<u32>,
    index: Vec<u32>,
    solid: Vec<u32>,
}

fn across(q: V3) -> V3 {
    v3(q.x, q.y, -q.z)
}
/// Turns a point about z.
fn pitched(q: V3, a: f64) -> V3 {
    let (s, c) = a.sin_cos();
    v3(q.x * c - q.y * s, q.x * s + q.y * c, q.z)
}

impl Builder {
    fn corner(&mut self, p: V3, n: V3, paint: u32) {
        self.p.push(p);
        self.n.push(n);
        self.paint.push(paint);
    }
    fn faces(&mut self, corners: &[u32], solid: bool) {
        self.index.extend(corners);
        if solid {
            self.solid.extend(corners);
        }
    }

    /// A sheet (u, v) -> point. Normals come from the sheet itself.
    fn sheet(&mut self, f: impl Fn(f64, f64) -> V3, nu: u32, nv: u32, paint: u32, how: u8) {
        self.half_sheet(&f, nu, nv, paint, how);
        if how & MIRROR > 0 {
            self.half_sheet(&|u, v| across(f(u, v)), nu, nv, paint, how ^ FLIP);
        }
    }
    fn half_sheet(&mut self, f: &impl Fn(f64, f64) -> V3, nu: u32, nv: u32, paint: u32, how: u8) {
        const E: f64 = 1e-3;
        let base = self.p.len() as u32;
        let slope = |u: f64, v: f64, lo: f64, hi: f64| {
            let du = f((u + E).min(hi), v) - f((u - E).max(lo), v);
            let dv = f(u, (v + E).min(hi)) - f(u, (v - E).max(lo));
            du.cross(dv)
        };
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (i as f64 / nu as f64, j as f64 / nv as f64);
                let mut n = slope(u, v, 0.0, 1.0);
                if n.length() < 1e-10 {
                    // A pinched edge: look a little further in
                    n = slope(u.clamp(0.02, 0.98), v.clamp(0.02, 0.98), 0.0, 1.0);
                }
                let n = n.normalize_or_zero();
                self.corner(f(u, v), if how & FLIP > 0 { -n } else { n }, paint);
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let a = base + j * (nu + 1) + i;
                let (b, c, d) = (a + 1, a + nu + 1, a + nu + 2);
                self.faces(&[a, b, c, b, d, c], how & LOOSE == 0);
            }
        }
    }

    /// Box around c with rounded edges, whose half sizes are h. `pitch` turns it about z, `k` sets how finely it is rounded.
    fn cuboid_with(&mut self, c: V3, h: V3, r: f64, paint: u32, pitch: f64, k: u32) {
        let r = r.min(h.min_element());
        let base = self.p.len() as u32;
        let quarter = |a: u32, i: u32| (a as f64 + i as f64 / k as f64) * FRAC_PI_2;
        let rings: Vec<_> = (0..2).flat_map(|a| (0..=k).map(move |i| (quarter(a, i), 1.0 - 2.0 * a as f64))).collect();
        let mut spokes: Vec<_> = (0..4u32).flat_map(|a| (0..=k).map(move |i| (quarter(a, i), if a == 0 || a == 3 { 1.0 } else { -1.0 }, if a < 2 { 1.0 } else { -1.0 }))).collect();
        spokes.push(spokes[0]);
        for &(t, sy) in &rings {
            for &(f, sx, sz) in &spokes {
                let n = v3(t.sin() * f.cos(), t.cos(), t.sin() * f.sin());
                let q = n * r + v3(sx, sy, sz) * (h - V3::splat(r));
                self.corner(c + pitched(q, pitch), pitched(n, pitch), paint);
            }
        }
        let w = spokes.len() as u32;
        for j in 0..rings.len() as u32 - 1 {
            for i in 0..w - 1 {
                let a = base + j * w + i;
                let (b, d, e) = (a + 1, a + w, a + w + 1);
                self.faces(&[a, b, d, b, e, d], true);
            }
        }
        // The first and last rings end in the four corners of the flat top and bottom
        for row in [0, (rings.len() as u32 - 1) * w] {
            let [a, b, d, e] = [0, 1, 2, 3].map(|q| base + row + q * (k + 1));
            self.faces(&[a, b, d, a, d, e], true);
        }
    }
    fn tilted(&mut self, c: V3, h: V3, r: f64, paint: u32, pitch: f64) {
        self.cuboid_with(c, h, r, paint, pitch, 3);
    }
    fn cuboid(&mut self, c: V3, h: V3, r: f64, paint: u32) {
        self.tilted(c, h, r, paint, 0.0);
    }

    /// Round bar along a list of points.
    fn bar(&mut self, points: &[V3], r: f64, paint: u32, sides: u32, how: u8) {
        self.half_bar(points, r, paint, sides, how);
        if how & MIRROR > 0 {
            let other: Vec<_> = points.iter().map(|&q| across(q)).collect();
            self.half_bar(&other, r, paint, sides, how);
        }
    }
    fn half_bar(&mut self, points: &[V3], r: f64, paint: u32, sides: u32, how: u8) {
        let (base, n, closed) = (self.p.len() as u32, points.len(), how & CLOSED > 0);
        let mut side = None;
        for i in 0..n {
            let (a, b) = if closed { ((i + n - 1) % n, (i + 1) % n) } else { (i.saturating_sub(1), (i + 1).min(n - 1)) };
            let t = (points[b] - points[a]).normalize_or_zero();
            let before = side.unwrap_or(if t.y.abs() > 0.9 { V3::X } else { V3::Y });
            let x = before.cross(t).normalize_or_zero();
            let y = t.cross(x);
            side = Some(y);
            for j in 0..=sides {
                let (s, c) = (j as f64 / sides as f64 * TAU).sin_cos();
                let d = x * c + y * s;
                self.corner(points[i] + d * r, d, paint);
            }
        }
        let last = if closed { n } else { n - 1 };
        for i in 0..last as u32 {
            for j in 0..sides {
                let a = base + i * (sides + 1) + j;
                let c = base + ((i + 1) % n as u32) * (sides + 1) + j;
                let (b, d) = (a + 1, c + 1);
                self.faces(&[a, c, b, b, c, d], false);
            }
        }
    }

    /// Winds every triangle the way its normals point.
    fn wind(&self, list: &mut [u32]) {
        for t in list.chunks_exact_mut(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| i as usize);
            let (u, w, n) = (self.p[b] - self.p[a], self.p[c] - self.p[a], self.n[a] + self.n[b] + self.n[c]);
            if u.cross(w).dot(n) < 0.0 {
                t.swap(1, 2);
            }
        }
    }
}

/// The points of a curve for t from a to b.
fn curve(f: impl Fn(f64) -> V3, n: usize, a: f64, b: f64) -> Vec<V3> {
    (0..=n).map(|i| f(mix(a, b, i as f64 / n as f64))).collect()
}

pub fn build() -> Yacht {
    let mut b = Builder::default();
    let at = |x: f64| clamp01((x - STERN) / LENGTH);

    // Hull: bottom, then topsides that flare towards the bow
    b.sheet(|s, v| v3(mix(keel_x(s), chine_x(s), v), mix(keel_y(s), chine_y(s), v) - 0.012 * (v * PI).sin(), chine_z(s) * v), 56, 6, HULL, MIRROR);
    let topside = |s: f64, v: f64| {
        let e = 0.72 + 1.35 * s * s;
        v3(mix(chine_x(s), sheer_x(s), v.powf(1.0 + 0.5 * s)), mix(chine_y(s), sheer(s), v), mix(chine_z(s), beam(s), v.powf(e)))
    };
    b.sheet(topside, 64, 14, HULL, MIRROR);
    let transom = |u: f64, v: f64| {
        let (low, high) = (v / 0.35, (v - 0.35) / 0.65);
        let y = if v < 0.35 { mix(keel_y(0.0), chine_y(0.0), low) } else { mix(chine_y(0.0), sheer(0.0), high) };
        let w = if v < 0.35 { chine_z(0.0) * low } else { mix(chine_z(0.0), beam(0.0), high.powf(0.72)) };
        v3(STERN, y, (u * 2.0 - 1.0) * w)
    };
    b.sheet(transom, 8, 20, HULL, FLIP);

    // Deck edge: a rounded cap, then the inside of the low bulwark
    const CAP: f64 = 0.03;
    const DROP: f64 = 0.045;
    let inner = |s: f64| (beam(s) - CAP).max(0.0);
    b.sheet(|s, v| v3(sheer_x(s), sheer(s) + 0.007 * (v * PI).sin(), mix(beam(s), inner(s), v)), 64, 3, HULL, MIRROR);
    b.sheet(|s, v| v3(sheer_x(s), sheer(s) - DROP * v, inner(s)), 64, 1, HULL, MIRROR);
    b.bar(&curve(|s| v3(sheer_x(s) + 0.004, sheer(s) - 0.035, beam(s) - 0.002 + 0.006 * (1.0 - s)), 56, 0.0, 0.998), 0.009, DARK, 6, MIRROR);

    let deck_y = |x: f64| sheer(at(x)) - DROP;
    // Main deck from the cockpit forward: teak side decks and foredeck
    const FRONT: f64 = -0.6;
    let deck = |u: f64, v: f64| {
        let x = mix(FRONT, 1.485, u);
        v3(x, deck_y(x) + 0.012 * (1.0 - (2.0 * v - 1.0).powi(2)), (1.0 - 2.0 * v) * inner(at(x)))
    };
    b.sheet(deck, 40, 10, TEAK, PLAIN);
    // Cockpit: sunken teak floor, white walls
    const FLOOR: f64 = 0.15;
    let cockpit = |u: f64| mix(-1.46, FRONT, u);
    b.sheet(|u, v| v3(cockpit(u), FLOOR, (1.0 - 2.0 * v) * (inner(at(cockpit(u))) - 0.03)), 8, 4, TEAK, PLAIN);
    b.sheet(|u, v| v3(cockpit(u), mix(FLOOR, sheer(at(cockpit(u))) - 0.005, v), inner(at(cockpit(u))) - 0.03 * (1.0 - v)), 10, 2, DECK, MIRROR);
    b.sheet(|u, v| v3(FRONT, mix(FLOOR, deck_y(FRONT), v), (2.0 * u - 1.0) * inner(at(FRONT))), 4, 1, DECK, PLAIN);
    b.sheet(|u, v| v3(-1.46, mix(FLOOR, sheer(0.0), v), (1.0 - 2.0 * u) * inner(0.0)), 4, 1, DECK, PLAIN);
    b.cuboid(v3(-1.48, sheer(0.0), 0.0), v3(0.022, 0.012, 0.4), 0.01, HULL);
    // Sofa across the stern, table, steps
    b.cuboid(v3(-1.365, FLOOR + 0.045, 0.0), v3(0.075, 0.045, 0.29), 0.015, WHITE);
    for z in [-0.145, 0.145] {
        b.cuboid(v3(-1.365, FLOOR + 0.105, z), v3(0.075, 0.022, 0.14), 0.02, TAN);
        b.tilted(v3(-1.435, FLOOR + 0.165, z), v3(0.02, 0.055, 0.138), 0.018, TAN, 0.16);
    }
    b.cuboid(v3(-1.12, FLOOR + 0.125, 0.0), v3(0.085, 0.009, 0.15), 0.009, TEAK);
    b.bar(&[v3(-1.12, FLOOR, 0.0), v3(-1.12, FLOOR + 0.12, 0.0)], 0.014, STEEL, 6, PLAIN);

    // Swim platform
    b.cuboid(v3(-1.64, 0.062, 0.0), v3(0.16, 0.018, 0.37), 0.016, WHITE);
    b.cuboid(v3(-1.645, 0.0815, 0.0), v3(0.14, 0.0035, 0.345), 0.0035, TEAK);
    for z in [0.12, 0.2] {
        b.bar(&[v3(-1.79, 0.06, z), v3(-1.81, 0.0, z), v3(-1.81, -0.12, z)], 0.006, STEEL, 6, PLAIN);
    }

    // Deckhouse: one loft from the aft doors to the foot of the windscreen
    const HX0: f64 = -0.62;
    const HX1: f64 = 0.8;
    const ROOF: f64 = 0.775;
    let house_top = |x: f64| {
        let k = clamp01((x - 0.14) / (HX1 - 0.14));
        mix(ROOF - 0.012 * k, deck_y(x) + 0.012, k.powf(1.28))
    };
    let house_w = |x: f64| 0.345 * clamp01(1.0 - clamp01((x + 0.1) / (HX1 + 0.105)).powf(3.2)).powf(0.55);
    let house = |u: f64, v: f64| {
        let x = mix(HX0, HX1, u.powf(0.9));
        let (y0, y1) = (deck_y(x) - 0.01, house_top(x));
        let w0 = house_w(x);
        let w1 = w0 * (0.80 + 0.12 * smooth(0.1, HX1, x));
        let r = ((y1 - y0) * 0.45).min(w1 * 0.5).min(0.055);
        // Round the section: side, corner, roof
        let (side, roof, arc) = ((w0 - w1).hypot(y1 - r - y0), w1 - r, r * FRAC_PI_2);
        let t = (2.0 * v - 1.0).abs() * (side + arc + roof); // 0 at the ridge
        let (y, z) = if t < roof {
            (y1 + 0.012 * (1.0 - (t / roof.max(1e-4)).powi(2)) * (1.0 - clamp01((x - 0.2) / 0.4)), t)
        } else if t < roof + arc {
            let a = (t - roof) / r.max(1e-5);
            (y1 - r + r * a.cos(), roof + r * a.sin())
        } else {
            let k = (t - roof - arc) / side.max(1e-5);
            (mix(y1 - r, y0, k), mix(w1, w0, k))
        };
        v3(x, y, if v < 0.5 { z } else { -z })
    };
    b.sheet(house, 54, 44, HOUSE, PLAIN);
    // Glass doors to the cockpit
    let doors = |u: f64, v: f64| {
        let y = mix(FLOOR, ROOF - 0.01, v);
        let w = if y < deck_y(HX0) { 0.33 } else { mix(house_w(HX0), house_w(HX0) * 0.8, (y - deck_y(HX0)) / (ROOF - deck_y(HX0))) };
        v3(HX0, y, (2.0 * u - 1.0) * w)
    };
    b.sheet(doors, 2, 14, GLASS, PLAIN);
    for z in [-0.3, -0.1, 0.1, 0.3] {
        b.bar(&[v3(HX0 - 0.004, FLOOR, z), v3(HX0 - 0.004, ROOF - 0.02, z * 0.86)], 0.008, WHITE, 6, PLAIN);
    }

    // Flybridge deck, reaching out over the cockpit
    {
        const X0: f64 = -1.16;
        const X1: f64 = 0.2;
        const Y: f64 = ROOF - 0.008;
        const H: f64 = 0.034;
        let slab = |u: f64, v: f64, y: f64| {
            let x = mix(X0, X1, u);
            let w = 0.33 * clamp01(1.0 - ((x - (X0 + X1) / 2.0) / ((X1 - X0) / 2.0)).abs().powi(5)).powf(0.12);
            v3(x, y, (1.0 - 2.0 * v) * w)
        };
        b.sheet(|u, v| slab(u, v, Y + H), 26, 6, TEAK, PLAIN);
        b.sheet(|u, v| slab(u, v, Y), 26, 6, WHITE, FLIP);
        b.sheet(|u, v| slab(u, 0.0, Y + H * v), 26, 1, WHITE, MIRROR);
    }
    b.bar(&[v3(-1.08, sheer(at(-1.08)), 0.375), v3(-0.98, ROOF, 0.27)], 0.013, WHITE, 8, MIRROR);
    // Coaming around the flybridge, taller and raked at the front
    const FY: f64 = ROOF + 0.026;
    // Its plan, from 0 at the aft port corner to 1 at the aft starboard corner: x, z and height
    let rim = |t: f64| {
        let a = mix(-1.0, 1.0, t);
        let q = a.abs();
        let (back, turn) = ((q - 0.42) / 0.58, q / 0.42 * FRAC_PI_2);
        let (x, z) = if q > 0.42 { (mix(0.13, -0.66, back), mix(0.285, 0.3, back)) } else { (0.13 + 0.1 * turn.cos(), 0.285 * turn.sin()) };
        (x, if a < 0.0 { -z } else { z }, mix(0.115, 0.06, smooth(0.35, 1.0, q)))
    };
    let lip = |x: f64| if x > 0.0 { 0.02 } else { 0.0 };
    let outside = |u: f64, v: f64| {
        let (x, z, h) = rim(u);
        v3(x - 0.042 * v, FY + h * v, z * (1.0 - 0.06 * v))
    };
    b.sheet(outside, 60, 3, HOUSE, FLIP);
    let inside = |u: f64, v: f64| {
        let (x, z, h) = rim(u);
        v3(x - 0.042 - lip(x), FY + h * v, z * 0.88)
    };
    b.sheet(inside, 60, 2, WHITE, PLAIN);
    let edge = |u: f64, v: f64| {
        let (x, z, h) = rim(u);
        v3(x - 0.042 - lip(x) * v, FY + h, z * mix(0.94, 0.88, v))
    };
    b.sheet(edge, 60, 1, WHITE, PLAIN);
    // Smoked screen on top of it
    for (gap, narrow, how) in [(0.05, 0.92, LOOSE), (0.054, 0.91, FLIP | LOOSE)] {
        let screen = |u: f64, v: f64| {
            let (x, z, h) = rim(mix(0.17, 0.83, u));
            let tall = 0.085 * smooth(0.0, 0.16, u) * smooth(1.0, 0.84, u) + 0.004;
            v3(x - gap - 0.075 * v, FY + h + tall * v, z * (narrow - 0.05 * v))
        };
        b.sheet(screen, 40, 3, GLASS, how);
    }
    // Helm, seats, sun lounge
    b.tilted(v3(-0.01, FY + 0.062, 0.1), v3(0.045, 0.062, 0.1), 0.02, WHITE, 0.2);
    let wheel = |t: f64| v3(-0.075 - 0.012 * (t * TAU).cos(), FY + 0.125 + 0.026 * (t * TAU).sin(), 0.1 + 0.036 * (t * TAU).cos());
    b.bar(&curve(wheel, 16, 0.0, 1.0), 0.0045, DARK, 6, CLOSED);
    b.cuboid(v3(-0.2, FY + 0.05, 0.1), v3(0.05, 0.018, 0.09), 0.016, TAN);
    b.cuboid(v3(-0.2, FY + 0.018, 0.1), v3(0.04, 0.02, 0.07), 0.008, WHITE);
    b.tilted(v3(-0.25, FY + 0.105, 0.1), v3(0.016, 0.05, 0.09), 0.015, TAN, 0.14);
    b.cuboid(v3(-0.2, FY + 0.03, -0.17), v3(0.2, 0.03, 0.07), 0.012, WHITE);
    b.cuboid(v3(-0.2, FY + 0.072, -0.16), v3(0.195, 0.017, 0.062), 0.016, TAN);
    b.cuboid(v3(-0.2, FY + 0.115, -0.235), v3(0.195, 0.045, 0.016), 0.015, TAN);
    b.cuboid(v3(-0.55, FY + 0.03, 0.0), v3(0.07, 0.03, 0.22), 0.012, WHITE);
    for z in [0.11, -0.11] {
        b.cuboid(v3(-0.55, FY + 0.072, z), v3(0.066, 0.017, 0.105), 0.016, TAN);
    }
    b.cuboid(v3(-0.38, FY + 0.09, 0.04), v3(0.06, 0.007, 0.08), 0.006, TEAK);
    b.bar(&[v3(-0.38, FY, 0.04), v3(-0.38, FY + 0.09, 0.04)], 0.01, STEEL, 6, PLAIN);
    // Rail around the after end
    b.bar(&[v3(-0.66, FY + 0.06, 0.3), v3(-0.72, FY + 0.1, 0.305), v3(-1.02, FY + 0.1, 0.3), v3(-1.1, FY + 0.1, 0.24), v3(-1.12, FY + 0.1, 0.0)], 0.006, STEEL, 6, MIRROR);
    for (x, z) in [(-0.8, 0.303), (-0.95, 0.302), (-1.09, 0.25), (-1.12, 0.09)] {
        b.bar(&[v3(x, FY, z), v3(x, FY + 0.1, z)], 0.005, STEEL, 6, MIRROR);
    }

    // Hardtop on raked struts, with radar and aerials
    const TOP: f64 = 1.155;
    let top_x = |u: f64| mix(-0.72, 0.08, u);
    let top_w = |x: f64| 0.29 * clamp01(1.0 - ((x + 0.32) / 0.4).abs().powi(4)).powf(0.22);
    let roof = |u: f64, v: f64| {
        let x = top_x(u);
        v3(x, TOP + 0.03 + 0.022 * (1.0 - (2.0 * v - 1.0).powi(2)) * (1.0 - ((x + 0.32) / 0.4).powi(2)), (1.0 - 2.0 * v) * top_w(x))
    };
    b.sheet(roof, 28, 12, WHITE, PLAIN);
    b.sheet(|u, v| v3(top_x(u), TOP, (1.0 - 2.0 * v) * top_w(top_x(u)) * 0.97), 28, 4, WHITE, FLIP);
    b.sheet(|u, v| v3(top_x(u), TOP + 0.03 * v, top_w(top_x(u)) * mix(0.97, 1.0, (v * 1.57).sin())), 28, 3, WHITE, MIRROR);
    b.bar(&[v3(-0.02, FY + 0.1, 0.265), v3(-0.1, TOP + 0.005, 0.235)], 0.011, WHITE, 8, MIRROR);
    b.bar(&[v3(-0.72, FY + 0.04, 0.285), v3(-0.58, TOP + 0.005, 0.24)], 0.013, WHITE, 8, MIRROR);
    b.cuboid_with(v3(-0.4, TOP + 0.077, 0.0), v3(0.062, 0.026, 0.062), 0.026, WHITE, 0.0, 5);
    b.bar(&[v3(-0.56, TOP + 0.03, 0.12), v3(-0.64, TOP + 0.38, 0.13)], 0.0035, WHITE, 6, PLAIN);
    b.bar(&[v3(-0.56, TOP + 0.03, -0.12), v3(-0.64, TOP + 0.32, -0.13)], 0.0035, WHITE, 6, PLAIN);

    // Foredeck: sun pads, hatch, windlass
    let fore = |x: f64| deck_y(x) + 0.012;
    let fall = (fore(1.12) - fore(0.82)).atan2(0.3);
    for z in [-0.088, 0.088] {
        b.tilted(v3(0.955, fore(0.955) + 0.026, z), v3(0.135, 0.02, 0.08), 0.018, TAN, fall);
        b.tilted(v3(0.835, fore(0.835) + 0.056, z), v3(0.032, 0.018, 0.078), 0.017, TAN, fall + 0.35);
    }
    b.tilted(v3(1.19, fore(1.19) + 0.006, 0.0), v3(0.045, 0.008, 0.045), 0.007, GLASS, fall);
    b.tilted(v3(1.34, fore(1.34) + 0.016, 0.0), v3(0.028, 0.016, 0.018), 0.012, STEEL, fall);
    b.bar(&[v3(1.36, fore(1.36) + 0.016, 0.0), v3(1.5, sheer(1.0) + 0.014, 0.0), v3(1.525, sheer(1.0) - 0.02, 0.0)], 0.008, STEEL, 6, PLAIN);

    // Bow rail
    let rail = |s: f64, h: f64| v3(sheer_x(s) - 0.012 - 0.012 * s, sheer(s) + h, (beam(s) - 0.016).max(0.0));
    const START: f64 = 0.6;
    let mut top = vec![rail(START - 0.035, 0.006)];
    top.extend(curve(|s| rail(s, 0.125), 30, START, 0.9985));
    b.bar(&top, 0.0062, STEEL, 6, MIRROR);
    b.bar(&curve(|s| rail(s, 0.065), 30, START + 0.01, 0.9985), 0.0032, STEEL, 6, MIRROR);
    for i in 0..=6 {
        let s = mix(START + 0.05, 0.985, i as f64 / 6.0);
        b.bar(&[rail(s, 0.0), rail(s, 0.125)], 0.0048, STEEL, 6, MIRROR);
    }
    // Cleats and stern flag
    for s in [0.08, 0.47, 0.9] {
        let cleat = |d: f64, z: f64| v3(sheer_x(s) + d, sheer(s) + 0.016, beam(s) - 0.018 - z);
        b.bar(&[cleat(-0.03, 0.0), cleat(0.03, 0.01 * s)], 0.006, STEEL, 6, MIRROR);
    }
    b.bar(&[v3(-1.49, sheer(0.0), 0.2), v3(-1.6, sheer(0.0) + 0.27, 0.2)], 0.005, STEEL, 6, PLAIN);
    for how in [LOOSE, FLIP | LOOSE] {
        b.sheet(|u, v| v3(-1.603 - 0.2 * u + 0.036 * v, sheer(0.0) + 0.265 - 0.11 * v - 0.06 * u * u, 0.2 + 0.028 * (u * 6.0).sin() * u), 14, 5, FLAG, how);
    }

    let (mut index, mut solid) = (std::mem::take(&mut b.index), std::mem::take(&mut b.solid));
    b.wind(&mut index);
    b.wind(&mut solid);
    let single = |list: Vec<V3>| list.iter().map(|v| v.as_vec3().to_array()).collect();
    Yacht { position: single(b.p), normal: single(b.n), paint: b.paint, index, solid }
}

// ------------------------------------------------------------------ distance field

/// Signed distance to the solid parts, on a grid of cells.
pub struct Field {
    pub data: Vec<f32>,
    pub dim: [usize; 3],
    pub min: V3,
    pub size: V3,
}

impl Field {
    /// The distance at a point in the frame of the yacht: exact within the grid, at least this much outside.
    pub fn at(&self, p: V3) -> f64 {
        let inside = p.clamp(self.min, self.min + self.size);
        let u = (inside - self.min) / self.size;
        let [nx, ny, nz] = self.dim;
        let cell = |v: f64, n: usize| {
            let v = (v * n as f64 - 0.5).clamp(0.0, n as f64 - 1.001);
            (v as usize, v.fract())
        };
        let ((i, a), (j, b), (k, c)) = (cell(u.x, nx), cell(u.y, ny), cell(u.z, nz));
        let d = |i: usize, j: usize, k: usize| self.data[(k * ny + j) * nx + i] as f64;
        let row = |j: usize, k: usize| mix(d(i, j, k), d(i + 1, j, k), a);
        let layer = |k: usize| mix(row(j, k), row(j + 1, k), b);
        let out = p.distance(inside);
        out.max(mix(layer(k), layer(k + 1), c) - out)
    }
}

const CELL: f64 = 0.034;

/// Works out the field: exact near the surface, spread outwards from there.
pub fn field(yacht: &Yacht) -> Field {
    let min = v3(-1.9, -0.29, -0.6);
    let dim = [3.54, 1.62, 1.2].map(|s: f64| (s / CELL).ceil() as usize);
    let [nx, ny, nz] = dim;
    let n = nx * ny * nz;
    let centre = |x: usize, y: usize, z: usize| min + (v3(x as f64, y as f64, z as f64) + 0.5) * CELL;
    // The square of the distance, and the nearest point
    let mut near = vec![(f64::INFINITY, V3::ZERO); n];
    let band = 2.3 * CELL;
    for t in yacht.solid.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| V3::from(yacht.position[i as usize].map(f64::from)));
        let lo = (((a.min(b).min(c) - band - min) / CELL - 0.5).ceil()).max(V3::ZERO);
        let hi = ((a.max(b).max(c) + band - min) / CELL - 0.5).floor();
        for z in lo.z as usize..(hi.z as usize + 1).min(nz) {
            for y in lo.y as usize..(hi.y as usize + 1).min(ny) {
                for x in lo.x as usize..(hi.x as usize + 1).min(nx) {
                    let p = centre(x, y, z);
                    let q = closest(a, b, c, p);
                    let cell = &mut near[(z * ny + y) * nx + x];
                    let d = p.distance_squared(q);
                    if d < cell.0 {
                        *cell = (d, q);
                    }
                }
            }
        }
    }
    // Hand the nearest point on from cell to cell, sweeping both ways
    for back in [false, true, false, true] {
        let along = |i: usize, n: usize| if back { n - 1 - i } else { i };
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let (u, v, w) = (along(x, nx), along(y, ny), along(z, nz));
                    let i = (w * ny + v) * nx + u;
                    let p = centre(u, v, w);
                    for (there, step) in [(x > 0, 1), (y > 0, nx), (z > 0, nx * ny)] {
                        if there {
                            let (d, q) = near[if back { i + step } else { i - step }];
                            if d.is_finite() && p.distance_squared(q) < near[i].0 {
                                near[i] = (p.distance_squared(q), q);
                            }
                        }
                    }
                }
            }
        }
    }
    // Whatever the outside air cannot reach is inside
    let wall = (0.72 * CELL).powi(2);
    let mut out = vec![false; n];
    out[0] = true;
    let mut queue = vec![0];
    while let Some(i) = queue.pop() {
        let (x, y, z) = (i % nx, i / nx % ny, i / (nx * ny));
        let steps = [(x > 0, x + 1 < nx, 1), (y > 0, y + 1 < ny, nx), (z > 0, z + 1 < nz, nx * ny)];
        for (before, after, step) in steps {
            for j in [before.then(|| i - step), after.then(|| i + step)].into_iter().flatten() {
                if !out[j] && near[j].0 > wall {
                    out[j] = true;
                    queue.push(j);
                }
            }
        }
    }
    let data = near.iter().zip(out).map(|(&(d, _), out)| (if out || d <= wall { d.sqrt() } else { -d.sqrt() } - 0.009) as f32).collect();
    Field { data, dim, min, size: v3(nx as f64, ny as f64, nz as f64) * CELL }
}

/// Closest point on a triangle to p.
fn closest(a: V3, b: V3, c: V3, p: V3) -> V3 {
    let share = |a: f64, b: f64| if a + b == 0.0 { 0.0 } else { a / (a + b) };
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * share(d1, -d3);
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * share(d2, -d6);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * share(d4 - d3, d5 - d6);
    }
    let k = va + vb + vc;
    if k == 0.0 { a } else { a + ab * (vb / k) + ac * (vc / k) }
}
