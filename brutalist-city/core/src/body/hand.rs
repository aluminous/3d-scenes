//! Hands: a palm, four fingers a little curled, and a thumb.

use super::hold::on;
use super::net::{Detail, Draft};
use super::paint::{Look, Skin, paint};
use super::sheet::{Bead, rod};
use super::solid::Oval;
use super::wrap::{Cap, Ring, Wrap, ring};
use crate::gait::skeleton::{ARM, PALM, Side};
use crate::math::{Vec3, lerp, smooth};

/// A left hand, which is taken over to the other side for a right one.
pub struct Hand {
    wrist: Vec3,
    size: f64,
    /// The palm seen from the wrist.
    oval: Oval,
}

/// A finger of the fine net. Lengths are in meters.
struct Finger {
    /// How far forward on the palm it starts.
    from: f64,
    long: f64,
    thick: f64,
}

const FINGERS: [Finger; 4] = [
    Finger { from: 0.0305, long: 0.077, thick: 0.0087 },
    Finger { from: 0.0110, long: 0.086, thick: 0.0090 },
    Finger { from: -0.0085, long: 0.081, thick: 0.0086 },
    Finger { from: -0.0270, long: 0.063, thick: 0.0076 },
];

impl Hand {
    pub fn new(wrist: Vec3, size: f64) -> Self {
        Self { wrist, size, oval: Oval::new(2.6) }
    }

    /// A place on the left hand: how far it is beyond the wrist, forward toward the thumb, and out of the palm.
    fn at(&self, down: f64, forward: f64, out: f64) -> Vec3 {
        self.wrist + (ARM * down + PALM * out + Vec3::Z * forward) * self.size
    }

    pub fn draw(&self, draft: &mut Draft, side: Side) {
        let hand = side.limbs().hand;
        let downs: &[f64] = draft.detail.pick([
            &[-0.012, 0.004, 0.022, 0.042, 0.062, 0.080, 0.090, 0.097],
            &[-0.01, 0.035, 0.07, 0.098],
            &[-0.01, 0.06, 0.135],
        ]);
        let level = |&down: &f64| ring(side.place(self.at(down, 0.002, 0.)), 0.06);
        let rings: Vec<Ring> = downs.iter().map(level).collect();
        let palm = |p: Vec3| self.palm(side.place(p));
        let around = draft.detail.pick([11, 7, 5]);
        let skin = paint(Look::Skin(Skin::Limb));
        Wrap { x: side.place(PALM), cap: Cap::Last, ..Wrap::new(around, skin, &|_| on(hand)) }
            .draw(draft, &palm, &rings);

        match draft.detail {
            Detail::Fine => {
                for finger in &FINGERS {
                    self.draw_rod(draft, side, &self.finger(finger), 6, &[0., 1. / 3., 2. / 3., 1.]);
                }
                let thumb = [
                    (self.at(0.012, 0.026, 0.004), 0.0125),
                    (self.at(0.036, 0.044, 0.010), 0.0112),
                    (self.at(0.062, 0.052, 0.018), 0.0098),
                    (self.at(0.084, 0.053, 0.024), 0.0072),
                ];
                self.draw_rod(draft, side, &thumb, 6, &[]);
            }
            Detail::Medium => {
                // all fingers in one
                let fingers = [
                    (self.at(0.090, 0.004, 0.), 0.024),
                    (self.at(0.128, 0.004, 0.016), 0.021),
                    (self.at(0.152, 0.004, 0.036), 0.012),
                ];
                self.draw_rod(draft, side, &fingers, 5, &[0., 0.55, 1.]);
                let thumb = [(self.at(0.02, 0.034, 0.004), 0.011), (self.at(0.075, 0.052, 0.02), 0.008)];
                self.draw_rod(draft, side, &thumb, 4, &[]);
            }
            Detail::Coarse | Detail::Sparse => {}
        }
    }

    /// Draws a finger or a thumb. `bend`: how far each of its points follows the grip.
    fn draw_rod(&self, draft: &mut Draft, side: Side, line: &[Bead], around: usize, bend: &[f64]) {
        let hand = side.limbs().hand;
        let line: Vec<Bead> = line.iter().map(|&(at, radius)| (side.place(at), radius * self.size)).collect();
        rod(draft, &line, around, paint(Look::Skin(Skin::Limb)), &|_| on(hand), bend);
    }

    /// The middle line of a finger, a little curled.
    fn finger(&self, finger: &Finger) -> [Bead; 4] {
        const CURL: f64 = 0.62;
        let (mut down, mut forward, mut out) = (0.086, finger.from, 0.);
        let mut bent = CURL * 0.45;
        [1., 1.02, 0.94, 0.72].map(|thick| {
            let bead = (self.at(down, forward, out), finger.thick * thick);
            bent += CURL * 0.36;
            down += bent.cos() * finger.long * 0.33;
            out += bent.sin() * finger.long * 0.33;
            forward += finger.from * 0.02;
            bead
        })
    }

    /// How far a point is outside the palm, which has soft edges and gets flatter toward the fingers.
    fn palm(&self, p: Vec3) -> f64 {
        let p = (p - self.wrist) / self.size;
        let (down, out, forward) = (p.dot(ARM), p.dot(PALM), p.z);
        let wide = lerp(0.0220, 0.0285, smooth(-0.013, 0.012, down)) + 0.0115 * smooth(0.012, 0.060, down);
        let thick = lerp(0.0140, 0.0188, smooth(-0.013, 0.010, down)) - 0.0056 * smooth(0.015, 0.075, down);
        let thumb = 0.004 * smooth(0., 0.03, forward) * smooth(0.07, 0.02, down);
        let thick = thick * (1. - 0.42 * smooth(0.074, 0.098, down)) + thumb;
        let k = self.oval.length((forward - 0.002).abs() / wide, out.abs() / thick);
        if k > 0.001 { (forward * forward + out * out).sqrt() * (1. - 1. / k) * self.size } else { -0.01 }
    }
}
