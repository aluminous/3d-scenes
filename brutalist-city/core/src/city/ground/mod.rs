//! The ground: the road, the water or the lawn in the middle, the pavements on both sides, and where they end.

mod carriageway;
mod crossing;
mod garden;
mod ramp;

use super::shapes::{ALL, BACK, FRONT, TOP, on_side, paneled};
use super::site::Site;
use crate::builder::{BLOCK, Builder, M};
use crate::math::Rng;
use crate::path::{District, FORE, L, Place, district, garden_path, hall, place};

/// On paving, the tone of a face says what is laid there.
mod laid {
    /// Slabs with studs, which tell the blind where to cross.
    pub const STUDS: i32 = 0;
    pub const CURB: i32 = 1;
    pub const SLABS: i32 = 128;
}

/// How far out the pavements reach.
const FAR_EDGE: f64 = 60.;

/// A strip of ground that follows the avenue, given by its two edges: meters to the side of the center line, and
/// height.
#[derive(Clone, Copy)]
struct Strip {
    edges: [[f64; 2]; 2],
    mat: M,
    /// How much weather reaches it.
    e: f64,
    tone: i32,
}

const fn strip(from: [f64; 2], to: [f64; 2], mat: M) -> Strip {
    Strip { edges: [from, to], mat, e: 1., tone: laid::SLABS }
}

// Cuts across one half of the avenue, from the middle out.

const WATER: Strip = strip([-11., -1.7], [11., -1.7], M::Water);
const QUAY: [Strip; 4] = [
    Strip { e: 0.4, ..strip([11., -1.7], [11.02, 0.7], M::BoardH) },
    strip([11.02, 0.7], [11.7, 0.7], M::Cast),
    strip([11.7, 0.7], [11.72, 0.15], M::Cast),
    strip([11.72, 0.15], [FAR_EDGE, 0.15], M::Pave),
];
const GARDEN: [Strip; 4] = [
    strip([9.2, -0.2], [9.22, 0.24], M::Cast),
    strip([9.22, 0.24], [9.4, 0.24], M::Cast),
    strip([9.4, 0.24], [9.42, 0.1], M::Cast),
    strip([9.42, 0.1], [FAR_EDGE, 0.12], M::Pave),
];
const HALL: [Strip; 1] = [strip([17.4, 0.16], [FAR_EDGE, 0.18], M::Pave)];
const PAVEMENT: Strip = strip([8.4, 0.16], [FAR_EDGE, 0.18], M::Pave);
const CURB_FACE: Strip = Strip { tone: laid::CURB, ..strip([8., 0.], [8.02, 0.16], M::Pave) };
const CURB_TOP: Strip = Strip { tone: laid::CURB, ..strip([8.02, 0.16], [8.4, 0.16], M::Pave) };
/// In front of a hall the water ends, and one walks straight on.
const FORECOURT: Strip = strip([-12.2, 0.14], [12.2, 0.14], M::Pave);

impl Strip {
    /// The same on the other side of the center line.
    fn mirrored(self) -> Self {
        let [[a, ya], [b, yb]] = self.edges;
        Self { edges: [[-b, yb], [-a, ya]], ..self }
    }

    /// Lays it in `n` pieces between two distances.
    fn lay(&self, b: &mut Builder, site: &Site, n: i32, seed: f64, [from, to]: [f64; 2]) {
        let [[o0, y0], [o1, y1]] = self.edges;
        // on upright ones the pattern runs up the face
        let rise = (y1 - y0).abs();
        let width = if rise < 0.05 { [o0, o1] } else { [o0, o0 + rise] };
        b.tone = self.tone;
        for k in 0..n {
            let z = [k, k + 1].map(|k| from + f64::from(k) / f64::from(n) * (to - from));
            let face = site.paving(width, z, self.mat, seed).e([self.e, 0., 0., self.e]);
            b.quad(site.patch([o0, o1], [y0, y1], z), face);
        }
        b.tone = laid::SLABS;
    }
}

pub fn ground(b: &mut Builder, rng: &mut Rng, site: &Site) {
    let (i, paving) = (site.i, paving(site.i));
    match place(i) {
        Place::Street => {
            // on a ramp the curb follows the road down: see ramp.rs
            let ramp = ramp::here(site);
            let curb: &[Strip] = if ramp { &[PAVEMENT, CURB_TOP] } else { &[PAVEMENT, CURB_FACE, CURB_TOP] };
            lay_both(b, site, curb, paving);
            if ramp {
                ramp::road(b, site);
            } else {
                carriageway::level(b, site);
            }
            crossing::crossing(b, rng, site, paving);
            if ramp {
                ramp::walls(b, site);
            }
            ramp::mouths(b, rng, site);
        }
        Place::Canal => {
            canal(b, site, paving);
            ramp::tunnels(b, site);
            canal_ends(b, site);
        }
        Place::Garden => {
            lay_both(b, site, &GARDEN, paving);
            ramp::tunnels(b, site);
            garden::garden(b, rng, site);
            garden_ends(b, site);
        }
        Place::Hall => {
            lay_both(b, site, &HALL, paving);
            ramp::tunnels(b, site);
        }
    }
    seam(b, site);
}

/// The seed that chooses the kind of paving.
fn paving(i: i32) -> f64 {
    let row = match district(i) {
        _ if hall(i) != 0 => 1.,
        District::Housing | District::Garden => 0.,
        District::Ministry => 1.,
        District::Monolith => 2.,
        District::Water => 3.,
    };
    (row + 0.5) / 256.
}

fn seed_of(strip: &Strip, paving: f64) -> f64 {
    if strip.mat == M::Pave { paving } else { 0.5 }
}

/// Lays strips on both sides of the center line from one end of the chunk to the other.
fn lay_both(b: &mut Builder, site: &Site, strips: &[Strip], paving: f64) {
    for strip in strips {
        for strip in [*strip, strip.mirrored()] {
            strip.lay(b, site, 8, seed_of(&strip, paving), [site.z0, site.z1()]);
        }
    }
}

/// From where to where the water reaches.
fn water(site: &Site) -> [f64; 2] {
    let forecourt = |i| if hall(i) != 0 { FORE } else { 0. };
    [site.z0 + forecourt(site.i - 1), site.z0 + (L - forecourt(site.i + 1))]
}

fn canal(b: &mut Builder, site: &Site, paving: f64) {
    let [from, to] = water(site);
    WATER.lay(b, site, 8, 0.5, [from, to]);
    for strip in QUAY {
        // only the pavement goes on past the end of the water
        let reach = if strip.mat == M::Pave { [site.z0, site.z1()] } else { [from, to] };
        for strip in [strip, strip.mirrored()] {
            strip.lay(b, site, 8, seed_of(&strip, paving), reach);
        }
    }
    if from > site.z0 {
        FORECOURT.lay(b, site, 2, paving, [site.z0, from]);
    }
    if to < site.z1() {
        FORECOURT.lay(b, site, 2, paving, [to, site.z1()]);
    }
}

/// A wall across the water where it ends.
fn canal_ends(b: &mut Builder, site: &Site) {
    let [from, to] = water(site);
    for (z, next) in [(from, site.i - 1), (to, site.i + 1)] {
        if place(next) == Place::Canal {
            continue;
        }
        let w = if hall(next) != 0 { 11.72 } else { 12. };
        site.stand(b, [0., 0., z], 0.);
        b.block([-w, -2.2, -1.2], [w, 0.72, 1.2], M::Board, 0.4, paneled(ALL, 4., 2.));
        b.pop();
    }
}

/// The ends of the curbs round the lawn, and in front of a hall a low wall across it.
fn garden_ends(b: &mut Builder, site: &Site) {
    let ends = [(site.z0, site.i - 1, 1.), (site.z1(), site.i + 1, -1.)];
    for (z, next, inward) in ends {
        if place(next) == Place::Garden {
            continue;
        }
        site.stand(b, [0., 0., z], 0.);
        let [z0, z1] = on_side(inward, [-0.02, 0.22]);
        for side in [1., -1.] {
            let [x0, x1] = on_side(side, [9.19, 9.43]);
            b.block([x0, -0.2, z0], [x1, 0.243, z1], M::Cast, 0.5, BLOCK);
        }
        b.pop();
    }
    for (z, next, inward) in ends {
        if hall(next) == 0 {
            continue;
        }
        let path = garden_path(z);
        site.stand(b, [0., 0., z], 0.);
        let [z0, z1] = on_side(inward, [0.08, 0.4]);
        for [x0, x1] in [[-9.2, path - 2.1], [path + 2.1, 9.2]] {
            b.block([x0, -0.2, z0], [x1, 0.43, z1], M::Cast, 0.4, paneled(ALL, 2.6, 0.63));
        }
        b.pop();
    }
}

/// Where one kind of place meets the next, the pavements differ by a few centimeters. A band of stone takes up the
/// step.
fn seam(b: &mut Builder, site: &Site) {
    let here = place(site.i);
    let before = place(site.i - 1);
    if here == before || here == Place::Hall || before == Place::Hall {
        return;
    }
    site.stand(b, [0., 0., site.z0], 0.);
    for side in [1., -1.] {
        for (reach, y) in [([8.7, 21.], 0.169), ([21., 34.], 0.174), ([34., FAR_EDGE], 0.184)] {
            let [x0, x1] = on_side(side, reach);
            let skin = paneled(FRONT | BACK | TOP, 2.05, 2.);
            b.block([x0, -0.4, -0.17], [x1, y, 0.17], M::Cast, 0.3, skin);
        }
    }
    b.pop();
}
