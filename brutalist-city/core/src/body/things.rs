//! What people carry. Each thing hangs on the same bones, so anybody can carry any of them.

use super::hold::{between, on};
use super::net::Draft;
use super::paint::{Bag, Extra, Hard, Look, paint};
use super::sheet::{Outside, Sheet, belt, block, rod};
use crate::gait::skeleton::{ARM, Bone, PALM, Side, joint};
use crate::math::{PI, TAU, Vec2, Vec3, lerp, smooth, v2, v3};
use crate::people::item;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Briefcase,
    Shopper,
    Tote,
    Pack,
    Brolly,
    Phone,
    Cup,
}

impl Thing {
    /// In the order of the bits in `people::item`.
    pub const ALL: [Thing; item::COUNT] =
        [Thing::Briefcase, Thing::Shopper, Thing::Tote, Thing::Pack, Thing::Brolly, Thing::Phone, Thing::Cup];

    pub fn draw(self, draft: &mut Draft) {
        match self {
            Thing::Briefcase => draw_briefcase(draft),
            Thing::Shopper => draw_shopper(draft),
            Thing::Tote => draw_tote(draft),
            Thing::Pack => draw_pack(draft),
            Thing::Brolly => draw_brolly(draft),
            Thing::Phone => draw_phone(draft),
            Thing::Cup => draw_cup(draft),
        }
    }
}

/// Where the handle of a bag is in the left hand.
fn handle() -> Vec3 {
    joint::GRIP + v3(-0.022, -0.014, 0.)
}

fn draw_briefcase(draft: &mut Draft) {
    let (at, look, load) = (handle(), paint(Look::Bag(Bag::Briefcase)), |_| on(Bone::LeftLoad));
    block(draft, at + v3(-0.045, -0.355, -0.20), at + v3(0.045, -0.055, 0.20), 0.018, look, &load);
    if !draft.detail.is_coarse() {
        let line = [
            (at + v3(0., -0.058, -0.07), 0.008),
            (at + v3(0., -0.012, -0.055), 0.009),
            (at + v3(0., -0.006, 0.), 0.010),
            (at + v3(0., -0.012, 0.055), 0.009),
            (at + v3(0., -0.058, 0.07), 0.008),
        ];
        rod(draft, &line, 5, look, &load, &[]);
    }
}

fn draw_shopper(draft: &mut Draft) {
    let (at, look, load) = (handle(), paint(Look::Bag(Bag::Shopper)), |_| on(Bone::LeftLoad));
    block(draft, at + v3(-0.065, -0.54, -0.155), at + v3(0.065, -0.17, 0.155), 0.008, look, &load);
    if !draft.detail.is_coarse() {
        for side in [-1., 1.] {
            let line = [
                at + v3(side * 0.05, -0.172, -0.07),
                at + v3(side * 0.012, -0.02, -0.03),
                at + v3(side * 0.012, -0.02, 0.03),
                at + v3(side * 0.05, -0.172, 0.07),
            ];
            rod(draft, &line.map(|p| (p, 0.004)), 4, look, &load, &[]);
        }
    }
}

/// A bag that hangs from the left shoulder, at the hip.
fn draw_tote(draft: &mut Draft) {
    let look = paint(Look::Bag(Bag::Tote));
    block(draft, v3(0.190, 0.72, -0.185), v3(0.262, 1.02, 0.135), 0.02, look, &|_| on(Bone::Pelvis));
    if !draft.detail.is_coarse() {
        let hold = |p: Vec3| between(Bone::Pelvis, Bone::Chest, smooth(1.0, 1.3, p.y));
        for z in [-0.13, 0.08] {
            let line = [
                (v3(0.225, 1.01, z), 0.008),
                (v3(0.222, 1.20, z * 0.7 - 0.008), 0.009),
                (v3(0.190, 1.40, z * 0.35 - 0.012), 0.010),
                (v3(0.120, 1.482, -0.014), 0.011),
            ];
            rod(draft, &line, 4, look, &hold, &[]);
        }
    }
}

/// The outline of a rucksack from its bottom up: height, half its width, and where it starts and ends behind the back.
const PACK: [[f64; 4]; 8] = [
    [1.02, 0.001, -0.18, -0.181],
    [1.02, 0.10, -0.150, -0.215],
    [1.05, 0.135, -0.142, -0.262],
    [1.16, 0.148, -0.138, -0.282],
    [1.30, 0.142, -0.140, -0.270],
    [1.40, 0.110, -0.140, -0.225],
    [1.43, 0.07, -0.142, -0.190],
    [1.44, 0.001, -0.17, -0.171],
];

/// Where the left strap of a rucksack runs, and how high and how far forward it faces there.
const STRAP: [(Vec3, [f64; 2]); 13] = [
    (v3(0.082, 1.395, -0.146), [0.5, -1.]),
    (v3(0.088, 1.455, -0.118), [0.9, -0.6]),
    (v3(0.094, 1.492, -0.066), [1., -0.2]),
    (v3(0.098, 1.497, -0.010), [1., 0.25]),
    (v3(0.101, 1.472, 0.046), [0.8, 0.7]),
    (v3(0.105, 1.420, 0.092), [0.35, 1.]),
    (v3(0.112, 1.350, 0.122), [0.12, 1.]),
    (v3(0.122, 1.275, 0.130), [-0.05, 1.]),
    (v3(0.137, 1.200, 0.112), [-0.1, 0.8]),
    (v3(0.152, 1.145, 0.060), [-0.1, 0.3]),
    (v3(0.156, 1.110, -0.020), [-0.1, -0.1]),
    (v3(0.140, 1.085, -0.120), [-0.1, -0.5]),
    (v3(0.108, 1.076, -0.164), [-0.1, -0.8]),
];

fn draw_pack(draft: &mut Draft) {
    let (look, chest) = (paint(Look::Bag(Bag::Pack)), |_| on(Bone::Chest));
    let ring = |[y, wide, front, back]: [f64; 4]| {
        // a square with round corners
        let point = |j| {
            let turn = Vec2::from_angle(f64::from(j) / 14. * TAU);
            let out = turn.signum() * turn.abs().powf(0.6);
            v3(out.x * wide, y, lerp(front, back, 0.5 - 0.5 * out.y))
        };
        (0..14).map(point).collect()
    };
    let rows: Vec<Vec<Vec3>> = PACK.into_iter().map(ring).collect();
    Sheet { ring: true, ..Sheet::new(look, &chest) }.draw(draft, &rows);
    if !draft.detail.is_coarse() {
        // it bends most where it passes under the arm
        let fine = draft.detail.is_fine();
        let shown = |i: usize| fine || i.is_multiple_of(2) || i > 8;
        for side in Side::BOTH {
            let place = |(_, &(at, [up, forward])): (usize, &(Vec3, [f64; 2]))| {
                (side.place(at), side.place(v3((at.x - 0.05) * 1.2, up, forward)))
            };
            let line: Vec<(Vec3, Vec3)> = STRAP.iter().enumerate().filter(|&(i, _)| shown(i)).map(place).collect();
            belt(draft, &line, 0.021, 0.007, look, &chest);
        }
    }
}

/// An open umbrella in the right hand. It hangs on the bone that stays upright.
fn draw_brolly(draft: &mut Draft) {
    /// How many ribs it has.
    const RIBS: u32 = 8;
    let hold = |_| on(Bone::RightLoad);
    let hand = Side::Right.place(joint::GRIP) + v3(0.0215, 0., 0.004);
    let top = hand + v3(0.09, 0.78, -0.10);
    let stick = [
        (hand + v3(0., -0.10, 0.), 0.011),
        (hand + v3(0., -0.02, 0.), 0.010),
        (hand + v3(0.02, 0.05, 0.), 0.0055),
        (top, 0.0050),
    ];
    let look = paint(Look::Hard(Hard::Stick));
    rod(draft, &stick, 5, look, &hold, &[]);

    // the edge is drawn in and hangs lower between two ribs
    let ring = |radius: f64, height: f64| -> Vec<Vec3> {
        let point = |j: u32| {
            let slack = if j % 2 == 1 { radius / 0.56 } else { 0. };
            let out = Vec2::from_angle(f64::from(j) / f64::from(2 * RIBS) * TAU) * radius * (1. - 0.06 * slack);
            top + v3(out.x, height - 0.012 * slack, out.y)
        };
        (0..2 * RIBS).map(point).collect()
    };
    for (below, face) in [(0., Vec3::Y), (0.022, -Vec3::Y)] {
        let rows = [[0.60, -0.20], [0.46, -0.095], [0.27, -0.028], [0.10, 0.], [0.001, 0.006]]
            .map(|[radius, height]| ring(radius, height - below));
        Sheet { ring: true, outside: Outside::Toward(face), ..Sheet::new(paint(Look::Extra(Extra::Brolly)), &hold) }
            .draw(draft, &rows);
    }
    if draft.detail.is_fine() {
        for j in 0..RIBS {
            let way = Vec2::from_angle(f64::from(j) / f64::from(RIBS) * TAU);
            let at = |out: f64, height: f64| (top + v3(way.x * out, height, way.y * out), 0.002);
            rod(draft, &[at(0., -0.025), at(0.30, -0.06), at(0.59, -0.222)], 3, look, &hold, &[]);
        }
    }
}

fn draw_phone(draft: &mut Draft) {
    let hand = |_: Vec3| on(Bone::RightHand);
    // a place on the phone as it lies in the right palm: along the fingers, across them, and out of the palm
    let at = |along: f64, across: f64, out: f64| {
        let palm = joint::WRIST + ARM * (0.072 + along) + PALM * (0.0235 + out);
        Side::Right.place(palm + v3(0., 0., 0.016 + across))
    };
    let corner = if draft.detail.is_fine() { 3 } else { 1 };
    let ring = |soft: f64, out: f64| -> Vec<Vec3> {
        let point = |j: usize| {
            let (side, step) = (j / corner, j % corner);
            let part = if corner > 1 { step as f64 / (corner - 1) as f64 } else { 0.5 };
            let turn = Vec2::from_angle((side as f64 + part) * PI / 2.) * soft;
            let place = [v2(1., 1.), v2(-1., 1.), v2(-1., -1.), v2(1., -1.)][side] * v2(0.027, 0.061) + turn;
            at(place.x, place.y, out)
        };
        (0..4 * corner).map(point).collect()
    };
    let back = vec![at(0., 0., 0.); 4 * corner];
    let rows = [back, ring(0.006, 0.), ring(0.0085, 0.002), ring(0.0085, 0.0065)];
    let inside = |_| at(0., 0., 0.004);
    Sheet { ring: true, outside: Outside::AwayFrom(&inside), ..Sheet::new(paint(Look::Hard(Hard::Phone)), &hand) }
        .draw(draft, &rows);

    let row = |across: f64| vec![at(-0.0355, across, 0.0085), at(0.0355, across, 0.0085)];
    let face = Side::Right.place(PALM);
    Sheet { outside: Outside::Toward(face), ..Sheet::new(paint(Look::Hard(Hard::Screen)), &hand) }
        .draw(draft, &[row(-0.0695), row(0.0695)]);
}

fn draw_cup(draft: &mut Draft) {
    let middle = Side::Right.place(joint::WRIST + ARM * 0.095 + PALM * 0.036) + v3(0., 0., 0.004);
    let around = if draft.detail.is_fine() { 12 } else { 7 };
    let ring = |[radius, along]: [f64; 2]| -> Vec<Vec3> {
        let point = |j| {
            let out = Vec2::from_angle(f64::from(j) / f64::from(around) * TAU) * radius;
            middle + v3(out.x, out.y, along)
        };
        (0..around).map(point).collect()
    };
    // from the bottom to the lid. At rest the hand hangs down, so the cup lies
    let rows =
        [[0.001, -0.048], [0.027, -0.048], [0.036, 0.052], [0.038, 0.054], [0.034, 0.062], [0.001, 0.062]].map(ring);
    Sheet { ring: true, ..Sheet::new(paint(Look::Hard(Hard::Cup)), &|_| on(Bone::RightHand)) }.draw(draft, &rows);
}
