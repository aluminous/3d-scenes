//! Bridges over the canals, and the one that carries the expressway over the harbour.

use crate::places::spans::{Span, Stretch};
use crate::prelude::*;

/// How much higher a hump-backed bridge is at a share of its length than at its ends.
pub fn hump(t: f64) -> f64 {
    2.2 * sin(PI * t)
}
/// The cross-section of a bar along a bridge: from side to side, from y0 to y1.
fn bar(a: f64, b: f64, y0: f64, y1: f64) -> [P2; 4] {
    let (lo, hi) = (a.min(b), a.max(b));
    [[lo, y0], [hi, y0], [hi, y1], [lo, y1]]
}
/// A bridge over a canal from a to b, w wide: hump-backed on three arches, or a white drawbridge of timber.
pub fn canal_bridge(city: &mut City, a: P2, b: P2, w: f64, draw: bool) {
    step!("canalBridge");
    let (f, len, sea) = (Axes::new(a, unit(a, b)), dist2(b, a), city.sea);
    let c = f.at(len / 2.0, 0.0);
    let b = city.b.at(c[0], c[1]);
    if draw {
        drawbridge(b, &f, len, w, sea);
    } else {
        humpback(b, &f, len, w, sea);
    }
}
const PIECES: usize = 24;
/// How far a deck reaches back over the bank that it starts from: that may be curved, the end of the deck is straight.
const OVERLAP: f64 = 0.6;
fn paving() -> Mat {
    mat(layer::PAVERS, [176.0, 140.0, 118.0]).tone(236.0)
}
fn stone() -> Mat {
    mat(layer::STONE, [196.0, 176.0, 152.0]).seed(2.0).tone(246.0)
}
fn humpback(b: &mut Builder, f: &Axes, len: f64, w: f64, sea: f64) {
    let cope = mat(layer::STONE, pal::STONE[2]).tone(253.0);
    let dark = plain([54.0, 48.0, 44.0]).tone(176.0);
    let deck = |x: f64| 0.07 + hump(clamp(x / len, 0.0, 1.0));
    // from -1 to 1 below each arch; beyond 0.86 stand the piers
    let below = |x: f64| ((x / (len / 3.0)) % 1.0) * 2.0 - 1.0;
    let foot = sea - 2.0;
    let arch = |x: f64| {
        let m = below(x);
        if m.abs() > 0.86 {
            return foot;
        }
        let m = m / 0.86;
        sea + 0.3 + (deck(x) - 0.9 - sea - 0.3) * (1.0 - m * m).max(0.0).sqrt()
    };
    let s = w / 2.0;
    for i in 0..PIECES {
        let [x0, x1] = [i, i + 1].map(|i| i as f64 / PIECES as f64 * len);
        let (h0, h1, pier) = (deck(x0), deck(x1), below((x0 + x1) / 2.0).abs() > 0.86);
        let y0 = if pier { foot } else { arch(x0 + 0.01).min(h0 - 0.3) };
        let y1 = if pier { foot } else { arch(x1 - 0.01).min(h1 - 0.3) };
        let top = [f.up(x0, -s, h0), f.up(x1, -s, h1), f.up(x1, s, h1), f.up(x0, s, h0)];
        b.face_uv(&top, [0.0, 1.0, 0.0], &paving(), [0.0, 0.0, 0.5, w / 8.0]);
        for k in [-1.0, 1.0] {
            let side = [f.up(x0, k * s, y0), f.up(x1, k * s, y1), f.up(x1, k * s, h1), f.up(x0, k * s, h0)];
            b.face_uv(&side, [f.v[0] * k, 0.0, f.v[1] * k], &stone(), [x0 / 4.0, 0.0, x1 / 4.0, 0.6]);
        }
        if y0 > sea - 1.0 {
            let vault = [f.up(x0, -s, y0), f.up(x1, -s, y1), f.up(x1, s, y1), f.up(x0, s, y0)];
            b.face(&vault, [0.0, -1.0, 0.0], &dark);
        }
    }
    b.cap(&f.rect(-OVERLAP, 0.0, -s, s), deck(0.0), &paving());
    let at = |i: usize| i as f64 / PIECES as f64 * len;
    let path = Path::new((0..=PIECES).map(|i| f.up(at(i), 0.0, deck(at(i)))).collect());
    for k in [-1.0, 1.0] {
        let o = k * w / 2.0;
        b.sweep(&path, &bar(o, o - k * 0.45, 0.0, 1.05), &cope);
        for t in [0.02, 0.5, 0.98] {
            let (p, y) = (f.at(t * len, o - k * 0.2), deck(t * len));
            b.cuboid(p, f.u, 0.9, 0.9, y, y + 1.5, &cope);
            b.beam(up(p, y + 1.4), up(p, y + 4.2), 0.18, &metal([70.0, 84.0, 92.0], 196.0));
            b.cuboid(p, f.u, 0.7, 0.7, y + 4.0, y + 4.7, &plain([255.0, 226.0, 170.0]).flag(flag::HEAD).tone(252.0));
        }
    }
}
fn drawbridge(b: &mut Builder, f: &Axes, len: f64, w: f64, sea: f64) {
    let white = plain([244.0, 245.0, 243.0]).tone(254.0);
    let (rect, timber) = (f.rect(-OVERLAP, len, -w / 2.0, w / 2.0), plain([232.0, 232.0, 228.0]).tone(250.0));
    b.prism_top(&rect, -0.5, 0.12, &timber, &paving());
    b.under(&rect, -0.5, &timber);
    for x in [len * 0.3, len * 0.7] {
        b.cuboid(f.at(x, 0.0), f.u, 1.6, w * 0.9, sea - 2.0, -0.5, &stone());
    }
    let path = Path::new((0..=PIECES).map(|i| f.up(i as f64 / PIECES as f64 * len, 0.0, 0.12)).collect());
    let tower = len * 0.3;
    for k in [-1.0, 1.0] {
        let o = k * (w / 2.0 - 0.3);
        b.sweep(&path, &bar(o, o + k * 0.2, 0.9, 1.1), &white);
        for i in 0..=12 {
            let p = f.up(i as f64 / 12.0 * len, o, 0.1);
            b.beam(p, [p[0], 1.1, p[2]], 0.12, &white);
        }
        // a post, and the beam on top of it that lifts the deck by a chain, with a weight at its other end
        b.beam(f.up(tower, o, 0.0), f.up(tower, o, 9.4), 0.8, &white);
        b.beam2(f.up(tower - 9.0, o, 8.6), f.up(tower + 10.0, o, 10.6), 0.6, 0.9, &white);
        b.beam(f.up(tower + 9.8, o, 10.4), f.up(tower + 11.4, o, 0.3), 0.2, &white);
        let weight = plain([28.0, 108.0, 186.0]).flag(flag::BLUE).tone(240.0);
        b.cuboid(f.at(tower - 8.0, o), f.u, 3.0, 1.0, 7.6, 9.0, &weight);
    }
    let side = w / 2.0 - 0.3;
    b.beam2(f.up(tower, -side, 9.2), f.up(tower, side, 9.2), 0.8, 1.0, &white);
    b.beam(f.up(tower - 9.0, -side, 8.5), f.up(tower - 9.0, side, 8.5), 0.7, &white);
}

/// Carries an expressway from s0 to s1 along it: two arches that lean together, with the road hung between them.
pub fn bowstring(city: &mut City, path: &Line, s0: f64, s1: f64) -> Span {
    step!("bowstring", Span::default());
    /// height of the arches above the road, and half the distance between their hangers
    const HEIGHT: f64 = 82.0;
    const HALF: f64 = 13.4;
    const N: usize = 44;
    let (road, white, sea) = (Stretch { path, s0, s1 }, metal([236.0, 240.0, 243.0], 254.0), city.sea);
    let len = s1 - s0;
    // corner i of an arch; k is -1 for the left one and 1 for the right one
    let arch = |i: usize, k: f64| {
        let t = i as f64 / N as f64;
        let (s, rise) = (s0 + t * len, sin(PI * t));
        let y = path.at(s)[1] - 1.5 + HEIGHT * rise;
        road.side_at(s, k * lerp(HALF + 2.4, 2.2, pow(rise, 1.2)), y)
    };
    let b = &mut city.b;
    for k in [-1.0, 1.0] {
        for i in 0..N {
            let (p, q) = (arch(i, k), arch(i + 1, k));
            let w = lerp(4.2, 2.6, sin(PI * (i as f64 + 0.5) / N as f64));
            b.at(p[0], p[2]).beam2(p, q, w, w * 1.25, &white);
            if i > 1 && i < N - 2 && i % 2 == 0 {
                for lean in [-1.4, 1.4] {
                    let t = clamp(i as f64 / N as f64 + lean / N as f64, 0.0, 1.0);
                    let foot = road.side(s0 + t * len, k * (HALF + 0.5));
                    if p[1] > foot[1] + 5.0 {
                        b.beam(p, foot, 0.3, &white);
                    }
                }
            }
            if k > 0.0 && i > 5 && i < N - 5 && i % 3 == 0 {
                b.beam(p, arch(i, -1.0), 1.3, &white);
            }
        }
    }
    for s in [s0, s0 + len] {
        let (p, d) = (path.at(s), path.dir(s));
        let (c, u) = ([p[0], p[2]], unit([0.0, 0.0], [d[0], d[2]]));
        b.at(p[0], p[2]).cuboid(c, u, 9.0, 36.0, sea - 5.0, p[1] - 3.0, &concrete());
        b.prism(&chamfer(&rect_poly(c, u, 17.0, 48.0), 0.3), sea - 5.0, sea + 1.6, &concrete());
    }
    road.deck(b, &[[-9.0, -4.6], [9.0, -4.6], [14.4, -1.8], [-14.4, -1.8]], &white);
    Span { skip: Box::new(move |_, s| s > s0 - 14.0 && s < s1 + 14.0), c: path.at((s0 + s1) / 2.0) }
}
