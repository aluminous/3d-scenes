//! What lies across a hall: landings with a stair up to them, and bridges higher up.

use super::furniture::planter;
use super::{DROP, EDGE, FLOOR, Hall, LEVEL, PARAPET, RIM, SLAB, THICK, downlight, handrail};
use crate::builder::{Block, Builder, Face, M};
use crate::city::shapes::{BACK, BOTTOM, FRONT, TOP, only, paneled};
use crate::math::{Rng, v3};

/// From one side of a hall to the other, between two galleries.
pub struct Deck {
    pub z: [f64; 2],
    pub story: usize,
    /// Half the width of the stair that leads up to it from the front, if there is one.
    pub stair: Option<f64>,
}

pub const DECKS: [Deck; 4] = [
    Deck { z: [38.2, 44.4], story: 0, stair: Some(2.2) },
    Deck { z: [108.4, 114.], story: 0, stair: Some(3.1) },
    Deck { z: [19., 22.6], story: 2, stair: None },
    Deck { z: [78., 82.], story: 2, stair: None },
];

/// How long a stair is, seen from above, how many steps it has, and how thick its parapets are.
pub const STAIR: f64 = 11.2;
pub const STEPS: i32 = 26;
const PARAPET_THICK: f64 = 0.32;

pub fn decks(b: &mut Builder, rng: &mut Rng, hall: &Hall) {
    for deck in DECKS.iter().filter(|deck| hall.holds(deck.z[0])) {
        let [from, to] = deck.z;
        hall.stand(b, [0., 0., (from + to) / 2.], 0.);
        deck.build(b, rng);
        b.pop();
        if let Some(half) = deck.stair {
            hall.stand(b, [0., 0., from - STAIR], 0.);
            stair(b, half);
            b.pop();
        }
    }
}

/// On patterns, x is counted from here, so that it is never below zero.
const PATTERN: f64 = 60.;

impl Deck {
    /// Half its length across the hall.
    fn half(&self) -> f64 {
        EDGE[self.story]
    }

    /// Half its width.
    fn depth(&self) -> f64 {
        (self.z[1] - self.z[0]) / 2.
    }

    /// Around its own middle.
    fn build(&self, b: &mut Builder, rng: &mut Rng) {
        let (half, d, y) = (self.half(), self.depth(), LEVEL[self.story]);
        let below = y - SLAB;
        let soffit = Block { bottom: Some(M::Soffit), ..paneled(BOTTOM, 4., 3.) };
        b.block([-half, below, -d], [half, y, d], M::Cast, 0.4, soffit);
        self.carpet(b);
        if let Some(gap) = self.stair {
            self.edge(b, -1., [-half, -gap]);
            self.edge(b, -1., [gap, half]);
            b.block([-gap, below - DROP, -d], [gap, y, -d + 0.01], M::Cast, 0.5, only(BACK));
        } else {
            self.edge(b, -1., [-half, half]);
        }
        self.edge(b, 1., [-half, half]);
        for x in [-half * 0.55, 0., half * 0.55] {
            downlight(b, [x, below - 0.02, 0.], 0.17);
        }
        if self.stair.is_some() {
            for x in [half - 1.9, 1.9 - half] {
                planter(b, rng, [x, y, d - 0.95], [1.5, 0.55], 5, None);
            }
        }
    }

    fn carpet(&self, b: &mut Builder) {
        let (half, d, y) = (self.half(), self.depth(), LEVEL[self.story]);
        for j in 0..6 {
            let [x0, x1] = [j, j + 1].map(|j| -half + f64::from(j) * half / 3.);
            let corners = [v3(x0, y, d), v3(x1, y, d), v3(x1, y, -d), v3(x0, y, -d)];
            b.quad(corners, Face::new([x0 + PATTERN, 0., x1 + PATTERN, 2. * d], [-4.; 2], M::Carpet, 0.5));
        }
    }

    /// A parapet that hangs down below the deck, like those of the galleries: at the back of the deck (`way` is 1) or
    /// at its front (-1).
    fn edge(&self, b: &mut Builder, way: f64, [x0, x1]: [f64; 2]) {
        let y = LEVEL[self.story];
        let (below, top) = (y - SLAB, y + PARAPET);
        let hem = below - DROP;
        let outer = way * self.depth();
        let inner = way * (self.depth() - THICK);
        let [z0, z1] = [outer.min(inner), outer.max(inner)];
        // as somebody sees it who looks at its outer side
        let [left, right] = if way > 0. { [x0, x1] } else { [x1, x0] };

        let corners = [v3(left, hem, outer), v3(right, hem, outer), v3(right, top, outer), v3(left, top, outer)];
        let uv = [left + PATTERN, hem, right + PATTERN, top];
        b.quad(corners, Face::new(uv, [-4.533, -RIM], M::Board, 0.37));
        let corners = [v3(right, y, inner), v3(left, y, inner), v3(left, top, inner), v3(right, top, inner)];
        let uv = [right + PATTERN, 0., left + PATTERN, PARAPET];
        b.quad(corners, Face::new(uv, [-4.5, -PARAPET], M::BoardH, 0.6));
        b.block([x0, top - 0.01, z0], [x1, top, z1], M::Cast, 0.4, only(TOP));
        let back = if way > 0. { BACK } else { FRONT };
        b.block([x0, hem, z0], [x1, below, z1], M::Cast, 0.3, only(back | BOTTOM));
        let z = (z0 + z1) / 2.;
        handrail(b, v3(x0, top, z), v3(x1, top, z));
    }
}

/// From the floor up to the first gallery, between two solid parapets. `half` is half its width.
fn stair(b: &mut Builder, half: f64) {
    let tread = STAIR / f64::from(STEPS);
    let riser = (LEVEL[0] - FLOOR) / f64::from(STEPS);
    let w = 2. * half;
    for j in 0..STEPS {
        let (y, z) = (FLOOR + f64::from(j) * riser, f64::from(j) * tread);
        let up = y + riser;
        let front = [v3(half, y, z), v3(-half, y, z), v3(-half, up, z), v3(half, up, z)];
        b.quad(front, Face::sized(w, riser, M::Cast, 0.2).a([0.55, 0.55, 0.8, 0.8]));
        let (back, nose) = (z + tread, z - 0.03);
        let top = [v3(-half, up, back), v3(half, up, back), v3(half, up, nose), v3(-half, up, nose)];
        let seed = 0.7 + 0.01 * f64::from(j % 5);
        b.quad(top, Face::sized(w, tread, M::Cast, seed).a([0.7, 0.7, 1., 1.]));
    }
    for side in [1., -1.] {
        stair_parapet(b, side, half);
    }

    // its back, as one sees it from under the landing
    let (x, top) = (half + PARAPET_THICK, LEVEL[0] - SLAB);
    let corners = [v3(-x, FLOOR, STAIR), v3(x, FLOOR, STAIR), v3(x, top, STAIR), v3(-x, top, STAIR)];
    let back = Face::new([0., 0., 2. * x, top - FLOOR], [-2.4; 2], M::Cast, 0.35);
    b.quad(corners, back.a([0.6, 0.6, 0.8, 0.8]));
}

/// The parapet on one side of a stair. It goes down to the floor.
fn stair_parapet(b: &mut Builder, side: f64, half: f64) {
    const HIGH: f64 = 0.95;
    let (inner, outer) = (side * half, side * (half + PARAPET_THICK));
    let (low, high) = (FLOOR + HIGH, LEVEL[0] + HIGH);
    for (x, faces_left) in [(outer, side > 0.), (inner, side < 0.)] {
        // from where somebody stands who looks at it
        let ([z0, z1], [y0, y1]) = if faces_left { ([STAIR, 0.], [high, low]) } else { ([0., STAIR], [low, high]) };
        let corners = [v3(x, FLOOR, z0), v3(x, FLOOR, z1), v3(x, y1, z1), v3(x, y0, z0)];
        b.quad(corners, Face::new([z0, 0., z1, 3.], [-2.4; 2], M::Cast, 0.35));
    }
    let (x0, x1) = (inner.min(outer), inner.max(outer));
    let top = [v3(x1, low, 0.), v3(x0, low, 0.), v3(x0, high, STAIR), v3(x1, high, STAIR)];
    b.quad(top, Face::sized(PARAPET_THICK, STAIR, M::Cast, 0.5));
    let front = [v3(x1, FLOOR, 0.), v3(x0, FLOOR, 0.), v3(x0, low, 0.), v3(x1, low, 0.)];
    b.quad(front, Face::sized(PARAPET_THICK, HIGH, M::Cast, 0.5));
}
