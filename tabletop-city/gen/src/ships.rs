//! Ships and boats. They lie along x with the bow towards +x; the origin is the middle of the ship at the waterline.

use crate::places::harbour::box_paint;
use crate::prelude::*;

/// How many kinds of vessel there are.
pub const VESSELS: u8 = 10;

const AHEAD: P2 = [1.0, 0.0];
const WHITE: Mat = plain([240.0, 241.0, 240.0]).tone(252.0);
const WINDOW: Mat = plain([40.0, 54.0, 68.0]).flag(flag::WARM).tone(140.0);
const DECK: Mat = plain([176.0, 146.0, 104.0]).tone(238.0);
const STEEL: Mat = plain([96.0, 104.0, 112.0]).tone(226.0);
const BLUE: Mat = plain([24.0, 92.0, 168.0]).flag(flag::BLUE).tone(236.0);
const RED: Mat = plain([164.0, 48.0, 36.0]).tone(226.0);

/// Shape of a vessel of a kind in `boat`.
pub fn vessel(kind: u8) -> Buf {
    single(|b| match kind {
        boat::FERRY => ferry(b),
        boat::FREIGHTER => freighter(b),
        boat::LAUNCH => launch(b),
        boat::CONTAINER_SHIP => container_ship(b),
        boat::CRUISE_SHIP => cruise_ship(b),
        boat::SAILING_BOAT => sailing_boat(b, false),
        boat::CANAL_BOAT => canal_boat(b),
        boat::YACHT => sailing_boat(b, true),
        boat::LAKE_STEAMER => steamer(b),
        _ => tug(b),
    })
}

/// The hull of a vessel of a kind in `boat`.
const fn hull(kind: u8) -> Hull {
    match kind {
        boat::FERRY => Hull::small(46.0, 10.0),
        boat::FREIGHTER => Hull::small(58.0, 11.0),
        boat::LAUNCH => Hull::small(13.0, 4.4),
        boat::CONTAINER_SHIP => Hull::new(196.0, 28.0, 0.78, 0.86),
        boat::CRUISE_SHIP => Hull::new(228.0, 30.0, 0.72, 0.86),
        boat::SAILING_BOAT | boat::YACHT => Hull::new(11.0, 3.3, 0.45, 0.688),
        boat::CANAL_BOAT => Hull::new(19.0, 4.0, 0.8, 0.774),
        boat::LAKE_STEAMER => Hull::new(66.0, 9.0, 0.56, 0.602),
        _ => Hull::new(24.0, 8.4, 0.5, 0.86),
    }
}
/// How long and how wide a vessel is.
pub fn size(kind: u8) -> P2 {
    let Hull { len, wide, .. } = hull(kind);
    [len, wide]
}

/// A hull seen from above.
struct Hull {
    len: f64,
    wide: f64,
    /// where the sides begin to close in towards the bow, as a share of the length
    bow: f64,
    /// width of the stern as a share of the full width
    stern: f64,
    /// points along each side
    n: usize,
}
impl Hull {
    const fn new(len: f64, wide: f64, bow: f64, stern: f64) -> Self {
        Self { len, wide, bow, stern, n: 14 }
    }
    /// A small boat with a square stern.
    const fn small(len: f64, wide: f64) -> Self {
        Self { len, wide, bow: 0.62, stern: 1.0, n: 12 }
    }
    /// Its outline, k times as wide and l times as long as the deck.
    fn at(&self, k: f64, l: f64) -> Vec<P2> {
        let point = |i: usize, side: f64| {
            let t = i as f64 / self.n as f64;
            let wide = if t > self.bow {
                let x = (t - self.bow) / (1.0 - self.bow);
                (1.0 - x * x).max(0.0).sqrt()
            } else if t < 0.06 {
                self.stern + (1.0 - self.stern) * t / 0.06
            } else {
                1.0
            };
            [(t * self.len - self.len / 2.0) * l, side * self.wide / 2.0 * k * wide]
        };
        let right = (0..=self.n).map(|i| point(i, -1.0));
        right.chain((0..self.n).rev().map(|i| point(i, 1.0))).collect()
    }
    /// The sides, which begin with a smaller outline at y0 and lean outwards, and the deck at y1.
    fn build(&self, b: &mut Builder, [k, l]: P2, y0: f64, y1: f64, side: &Mat, deck: &Mat) {
        let rim = self.at(1.0, 1.0);
        b.loft(&self.at(k, l), &rim, y0, y1, side);
        b.cap(&rim, y1, deck);
    }
}
/// A rectangle on deck, l long and w wide.
fn plan(x: f64, l: f64, w: f64) -> Vec<P2> {
    rect_poly([x, 0.0], AHEAD, l, w)
}
/// A band of windows round a deckhouse that is l long and w wide.
fn windows(b: &mut Builder, x: f64, l: f64, w: f64, from: f64, to: f64) {
    b.walls(&plan(x, l + 0.1, w + 0.1), from, to, &WINDOW);
}

/// A ferry with windows on two decks.
fn ferry(b: &mut Builder) {
    const Y: f64 = 2.2;
    let hull = hull(boat::FERRY);
    hull.build(b, [0.86, 0.96], -0.6, Y, &WHITE.tone(246.0), &DECK);
    for i in 0..2 {
        let (i, y) = (i as f64, Y + i as f64 * 2.6);
        let p = hull.at(0.86 - i * 0.12, 0.9 - i * 0.12);
        let grown = |k: f64| scale_about(&p, k, [0.0; 2]);
        b.walls(&p, y, y + 2.6, &WINDOW);
        b.walls(&grown(1.01), y, y + 0.8, &WHITE);
        b.prism(&grown(1.02), y + 2.3, y + 2.62, &WHITE);
    }
    b.prism_top(&plan(5.0, 6.0, 4.0), Y + 5.2, Y + 7.4, &WINDOW, &WHITE);
    b.beam([2.0, Y + 5.0, 0.0], [0.0, Y + 12.0, 0.0], 0.3, &WHITE);
}
/// A river freighter with containers, one or two on top of each other.
fn freighter(b: &mut Builder) {
    const Y: f64 = 2.4;
    const PAINTS: [Mat; 4] = [
        plain([176.0, 62.0, 44.0]),
        plain([40.0, 98.0, 150.0]).flag(flag::BLUE),
        plain([214.0, 158.0, 52.0]),
        plain([92.0, 126.0, 96.0]),
    ];
    hull(boat::FREIGHTER).build(b, [0.86, 0.96], -0.6, Y, &plain([150.0, 60.0, 44.0]).tone(246.0), &DECK);
    for i in 0..6 {
        for j in 0..2 {
            for k in 0..1 + (i * 7 + j) % 2 {
                let paint = PAINTS[(i + j * 2 + k) % PAINTS.len()].tone(244.0);
                let (c, y) = ([-12.0 + i as f64 * 6.3, j as f64 * 4.2 - 2.1], Y + k as f64 * 2.6);
                b.cuboid(c, AHEAD, 5.9, 3.8, y, y + 2.5, &paint);
            }
        }
    }
    b.prism_top(&plan(-23.0, 7.0, 8.0), Y, Y + 7.0, &WINDOW, &WHITE);
    b.prism(&plan(-23.0, 7.3, 8.3), Y + 6.6, Y + 7.2, &WHITE);
}
fn launch(b: &mut Builder) {
    const Y: f64 = 1.1;
    let hull = hull(boat::LAUNCH);
    hull.build(b, [0.86, 0.96], -0.6, Y, &plain([30.0, 70.0, 120.0]).tone(246.0), &DECK);
    b.loft(&hull.at(0.7, 0.62), &hull.at(0.56, 0.5), Y, Y + 1.5, &WINDOW);
    b.cap(&hull.at(0.58, 0.52), Y + 1.5, &WHITE);
}

fn container_ship(b: &mut Builder) {
    const Y: f64 = 9.0;
    let hull = hull(boat::CONTAINER_SHIP);
    b.loft(&hull.at(0.9, 0.97), &hull.at(0.97, 0.985), -0.8, 1.4, &RED);
    hull.build(b, [0.97, 0.985], 1.4, Y, &BLUE, &STEEL);
    let mut rng = Rng::new(31.0);
    for i in 0..12 {
        let x = -56.0 + i as f64 * 12.6;
        let wide = if i > 9 { 6 } else { 9 };
        let high = if i > 10 { 3 } else { rng.int(4, 6) };
        for j in 0..wide {
            let z = (j as f64 - (wide - 1) as f64 / 2.0) * 2.7;
            let high = if rng.chance(0.4) { high - 1 } else { high };
            for k in 0..high.max(2) {
                let y = Y + 0.4 + k as f64 * 2.65;
                b.cuboid([x, z], AHEAD, 12.0, 2.5, y, y + 2.55, &box_paint(rng.next()));
            }
        }
    }
    b.prism(&plan(-78.0, 12.0, 22.0), Y, Y + 24.0, &WHITE);
    for i in 0..7 {
        let y = Y + 2.0 + i as f64 * 3.0;
        windows(b, -78.0, 12.0, 22.0, y, y + 1.4);
    }
    // bridge, funnel and masts
    b.prism(&plan(-77.0, 9.0, 29.0), Y + 22.0, Y + 25.4, &WHITE);
    windows(b, -77.0, 9.0, 29.0, Y + 23.0, Y + 24.6);
    b.prism(&plan(-88.0, 7.0, 8.0), Y, Y + 28.0, &BLUE);
    b.beam([-76.0, Y + 25.0, 0.0], [-76.0, Y + 36.0, 0.0], 0.7, &WHITE);
    b.beam([88.0, Y, 0.0], [88.0, Y + 12.0, 0.0], 0.7, &WHITE);
}

fn cruise_ship(b: &mut Builder) {
    const Y: f64 = 9.5;
    let hull = hull(boat::CRUISE_SHIP);
    b.loft(&hull.at(0.9, 0.96), &hull.at(0.96, 0.98), -0.8, 1.2, &BLUE);
    hull.build(b, [0.96, 0.98], 1.2, Y, &WHITE, &DECK);
    for i in 0..2 {
        let y = 3.6 + i as f64 * 2.6;
        b.walls(&scale_about(&hull.at(0.995, 0.99), 1.002, [0.0; 2]), y, y + 0.8, &WINDOW);
    }
    cabins(b, Y);

    // sun deck with a pool, bridge, funnel and mast
    let y = Y + 21.0;
    b.prism_top(&plan(-4.0, 84.0, 20.0), y, y + 3.0, &WHITE, &DECK);
    b.prism(&plan(-10.0, 26.0, 9.0), y + 3.0, y + 3.5, &BLUE);
    windows(b, -4.0, 84.0, 20.0, y + 1.0, y + 2.2);
    b.prism(&plan(66.0, 20.0, 31.0), y, y + 3.4, &WHITE);
    windows(b, 66.0, 20.0, 31.0, y + 1.3, y + 2.7);
    let funnel = plan(-64.0, 12.0, 6.0);
    b.loft(&plan(-58.0, 20.0, 9.0), &funnel, y, y + 15.0, &BLUE);
    b.cap(&funnel, y + 15.0, &STEEL);
    b.beam([50.0, y + 3.0, 0.0], [48.0, y + 17.0, 0.0], 0.9, &WHITE);
    b.beam([48.5, y + 11.0, -5.0], [48.5, y + 11.0, 5.0], 0.5, &WHITE);

    let lifeboat = plain([232.0, 130.0, 40.0]).tone(246.0);
    for i in 0..9 {
        for s in [-1.0, 1.0] {
            b.cuboid([-70.0 + i as f64 * 13.0, s * 15.4], AHEAD, 9.0, 2.4, Y + 0.6, Y + 3.0, &lifeboat);
        }
    }
}
/// Seven decks of cabins behind balconies, each a little smaller than the one below.
fn cabins(b: &mut Builder, y: f64) {
    const X: f64 = -5.0;
    let hull = Hull::new(206.0, 29.0, 0.84, 0.86);
    for i in 0..7 {
        let y = y + i as f64 * 3.0;
        let mut p = hull.at(1.0 - i as f64 * 0.012, 1.0 - i as f64 * 0.022);
        p.iter_mut().for_each(|q| q[0] += X);
        b.walls(&scale_about(&p, 0.965, [X, 0.0]), y, y + 3.0, &WINDOW);
        b.prism_top(&p, y + 2.1, y + 3.02, &WHITE, if i == 6 { &DECK } else { &WHITE });
        if i == 6 {
            continue;
        }
        // walls between the balconies
        for k in 0..40 {
            let x = -98.0 + k as f64 * 4.6;
            let Some(edge) = half_width(&p, x) else { continue };
            for s in [-1.0, 1.0] {
                b.cuboid([x, s * (edge - 0.65)], AHEAD, 0.3, 1.2, y, y + 2.2, &WHITE);
            }
        }
    }
}
/// How far a deck reaches to each side at x; nothing before its stern and beyond its bow.
fn half_width(deck: &[P2], x: f64) -> Option<f64> {
    let i = deck.iter().position(|q| q[0] >= x)?;
    let ([x0, z0], [x1, z1]) = (*deck.get(i.checked_sub(1)?)?, deck[i]);
    Some(-lerp(z0, z1, (x - x0) / (x1 - x0)))
}

/// A sailing boat under way, or moored, with a bare mast and its sail under a cover.
fn sailing_boat(b: &mut Builder, moored: bool) {
    const Y: f64 = 1.1;
    let hull = hull(boat::SAILING_BOAT);
    b.loft(&hull.at(0.55, 0.88), &hull.at(1.0, 1.0), -0.5, Y, &WHITE);
    b.cap(&hull.at(0.98, 1.0), Y, &DECK);
    b.loft(&hull.at(0.5, 0.42), &hull.at(0.36, 0.34), Y, 1.8, &WINDOW);
    b.cap(&hull.at(0.4, 0.36), 1.8, &WHITE);
    b.beam([0.7, 1.0, 0.0], [0.7, 14.5, 0.0], 0.16, &WHITE);
    b.beam([0.6, 2.3, 0.0], [-4.8, 2.3, 0.0], 0.16, &WHITE);
    if moored {
        b.beam([0.4, 2.55, 0.0], [-4.6, 2.55, 0.0], 0.42, &BLUE);
    } else {
        sail(b, [[-4.7, 2.5], [0.5, 2.5]], [0.62, 14.2], 0.9);
        sail(b, [[0.9, 2.0], [5.3, 1.4]], [0.8, 12.6], -0.8);
    }
}
/// A sail that can be seen from both sides: x and height of the two ends of its foot and of its top.
fn sail(b: &mut Builder, foot: [P2; 2], top: P2, bulge: f64) {
    const UP: usize = 5;
    const ALONG: usize = 3;
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f64 / UP as f64, j as f64 / ALONG as f64);
        let [from, to] = foot.map(|p| lerp(p[0], top[0], u));
        let y = lerp(lerp(foot[0][1], foot[1][1], v), top[1], u);
        [lerp(from, to, v), y, sin(PI * v) * (1.0 - u) * bulge]
    };
    for i in 0..UP {
        for j in 0..ALONG {
            let [p, q, r, s] = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            b.quad([p, q, r, s], &WHITE);
            b.quad([q, p, s, r], &WHITE);
        }
    }
}

/// A low boat for sightseeing on canals, with a glass roof.
fn canal_boat(b: &mut Builder) {
    const X: f64 = -0.8;
    hull(boat::CANAL_BOAT).build(b, [0.8, 0.95], -0.5, 0.8, &BLUE, &WHITE);
    b.walls(&plan(X, 14.0, 3.3), 0.8, 1.9, &WINDOW);
    b.prism(&plan(X, 14.4, 3.5), 1.9, 2.1, &WHITE);
    b.prism(&plan(X, 11.0, 1.8), 2.1, 2.16, &WINDOW);
}

fn tug(b: &mut Builder) {
    hull(boat::TUG).build(b, [0.84, 0.95], -0.6, 2.6, &BLUE, &DECK);
    b.prism(&plan(2.0, 8.0, 5.0), 2.6, 5.4, &WHITE);
    b.prism(&plan(2.6, 5.0, 4.2), 5.4, 8.0, &WHITE);
    windows(b, 2.6, 5.0, 4.2, 6.0, 7.4);
    b.prism(&plan(-3.6, 2.0, 2.0), 2.6, 8.6, &RED);
    b.beam([1.0, 8.0, 0.0], [1.0, 13.0, 0.0], 0.3, &WHITE);
}

const GOLD: Mat = metal([216.0, 172.0, 74.0], 250.0);

/// A steamer for trips on the lake, with paddle wheels.
fn steamer(b: &mut Builder) {
    let hull = hull(boat::LAKE_STEAMER);
    hull.build(b, [0.7, 0.94], -0.6, 2.4, &WHITE, &DECK);
    let stripe = scale_about(&hull.at(1.0, 1.0), 1.004, [0.0; 2]);
    b.walls(&stripe, 0.1, 0.7, &BLUE);
    b.walls(&stripe, 1.7, 2.0, &GOLD);
    saloon(b);
    upper_deck(b);
    funnel(b);
    for x in [22.0, -24.0] {
        b.beam([x, 2.4, 0.0], [x - 1.2, 16.0, 0.0], 0.24, &WHITE);
    }
    for s in [-1.0, 1.0] {
        paddle_box(b, s);
    }
    for i in 0..9 {
        let bench = plain([178.0, 132.0, 84.0]).tone(240.0);
        b.prism(&plan(-26.0 + i as f64 * 2.2, 0.7, 5.0), 5.2, 5.7, &bench);
    }
}
/// The main deck: windows behind posts.
fn saloon(b: &mut Builder) {
    b.walls(&plan(-4.0, 46.0, 7.0), 2.4, 4.8, &WINDOW);
    for i in 0..16 {
        for s in [-1.0, 1.0] {
            b.cuboid([-26.4 + i as f64 * 3.0, s * 3.56], AHEAD, 0.7, 0.3, 2.4, 4.8, &WHITE);
        }
    }
}
/// The deck above it with its railing, a smaller saloon under an awning, and the wheelhouse on top.
fn upper_deck(b: &mut Builder) {
    let deck = plan(-3.0, 52.0, 9.2);
    b.prism_top(&deck, 4.8, 5.2, &WHITE, &DECK);
    b.under(&deck, 4.8, &WHITE);
    for i in 0..18 {
        for s in [-1.0, 1.0] {
            b.cuboid([-28.0 + i as f64 * 2.95, s * 4.45], AHEAD, 0.16, 0.16, 5.2, 6.2, &WHITE);
        }
    }
    for s in [-1.0, 1.0] {
        b.beam([-29.0, 6.2, s * 4.45], [23.0, 6.2, s * 4.45], 0.14, &WHITE);
    }
    b.walls(&plan(2.0, 24.0, 5.0), 5.2, 7.5, &WINDOW);
    let awning = plan(-2.0, 42.0, 7.6);
    b.prism(&awning, 7.5, 7.8, &WHITE);
    b.under(&awning, 7.5, &WHITE);
    for x in [-22.0, -16.0, 16.0] {
        for s in [-1.0, 1.0] {
            b.beam([x, 5.2, s * 3.5], [x, 7.6, s * 3.5], 0.16, &WHITE);
        }
    }
    b.prism(&plan(13.0, 4.4, 4.6), 7.8, 10.0, &WHITE);
    windows(b, 13.0, 4.4, 4.6, 8.5, 9.6);
    b.prism(&plan(13.0, 5.4, 5.6), 10.0, 10.3, &WHITE);
}
fn funnel(b: &mut Builder) {
    let black = plain([38.0, 40.0, 44.0]).tone(90.0);
    let oval = |x: f64, more: f64| ngon([x, 0.0], 1.6 + more, 1.3 + more, 14);
    b.loft(&oval(3.4, 0.0), &oval(2.0, 0.0), 7.6, 13.4, &GOLD);
    b.loft(&oval(2.0, 0.08), &oval(1.5, 0.08), 13.4, 15.4, &black);
    b.cap(&oval(1.5, -0.1), 15.4, &black);
}
/// Half a drum over a paddle wheel on side s, painted like a fan.
fn paddle_box(b: &mut Builder, s: f64) {
    const N: usize = 12;
    const C: P2 = [1.0, 0.9];
    let (inner, outer) = (s * 4.2, s * 7.4);
    let arc = |i: usize, r: f64, z: f64| {
        let a = PI * i as f64 / N as f64;
        [C[0] + cos(a) * r, C[1] + sin(a) * r, z]
    };
    for i in 0..N {
        let a = PI * i as f64 / N as f64;
        let (rim, ring) = (|i, z| arc(i, 5.2, z), |i| arc(i, 3.6, outer));
        let top = [rim(i, inner), rim(i + 1, inner), rim(i + 1, outer), rim(i, outer)];
        b.face(&top, [cos(a), sin(a) + 0.01, 0.0], &WHITE);
        let (border, blade) = if i % 2 == 1 { (&GOLD, &WHITE) } else { (&WHITE, &BLUE) };
        let side = [0.0, 0.0, s];
        b.face(&[rim(i, outer), rim(i + 1, outer), ring(i + 1), ring(i)], side, border);
        b.face(&[ring(i), ring(i + 1), [C[0], C[1], outer]], side, blade);
    }
    b.cuboid([C[0], s * 5.8], AHEAD, 12.0, 3.2, 0.2, 0.9, &WHITE);
}
