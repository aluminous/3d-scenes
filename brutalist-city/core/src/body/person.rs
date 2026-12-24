//! Somebody from head to foot.

use super::collar::Collar;
use super::hair::Hairdo;
use super::hand::Hand;
use super::head::{self, Skull};
use super::hold;
use super::legs::Lower;
use super::net::{Detail, Draft};
use super::paint::{Look, Skin, Top, paint};
use super::shoe::Shoe;
use super::solid::{Solid, meld};
use super::top::{Garment, Trunk};
use super::who::{Hair, Who};
use super::wrap::{Ring, Wrap, ring};
use crate::gait::skeleton::{FOREARM, Side, UPPER_ARM};
use crate::math::{Vec3, lerp, sat, v3};

/// Somebody, dressed.
pub struct Person {
    who: Who,
    top: Garment,
    lower: Lower,
    skull: Skull,
    hand: Hand,
    shoe: Shoe,
}

impl Person {
    pub fn new(who: &Who) -> Self {
        let top = Garment::new(who);
        let hand = Hand::new(top.arm_at(Side::Left, UPPER_ARM + FOREARM), if who.woman { 0.93 } else { 1. });
        let (lower, skull, shoe) = (Lower::new(who), Skull::new(who), Shoe::new(who.shoes));
        Self { who: *who, top, lower, skull, hand, shoe }
    }

    pub fn draw(&self, draft: &mut Draft) {
        self.top.draw_trunk(draft, self);
        for side in Side::BOTH {
            self.top.draw_arm(draft, side, self);
            self.hand.draw(draft, side);
        }
        self.lower.draw_seat(draft, self);
        self.lower.draw_skirt(draft, self);
        for side in Side::BOTH {
            self.lower.draw_leg(draft, side, self);
            self.shoe.draw(draft, side);
        }
        self.draw_neck(draft);
        self.draw_head(draft);
        if draft.detail != Detail::Sparse {
            Collar::new(&self.who, &self.top).draw(draft, self);
        }
    }

    /// A dress is cut so low that it shows the top of the chest too. There the net begins with a fan of rays just
    /// beneath the cloth. It ends inside the jaw.
    fn draw_neck(&self, draft: &mut Draft) {
        let low = self.who.top == Top::Dress;
        let mut rings: Vec<Ring> = Vec::new();
        if low {
            let fan = [[1.0, -0.52], [1.10, -0.44], [1.22, -0.36], [1.32, -0.26]];
            let shown = fan.iter().enumerate().filter(|&(i, _)| draft.detail.is_fine() || i != 1);
            rings.extend(shown.map(|(_, &[lift, front])| ring(v3(0., 1.335, -0.014), 0.30).lift(lift).front(front)));
        }
        let heights: &[f64] = if low { &[1.52, 1.54] } else { &[1.425, 1.45, 1.475, 1.50, 1.52, 1.54] };
        let level = |y: f64| {
            let z = lerp(-0.026, -0.008, sat((y - 1.44) / 0.14));
            ring(v3(0., y, z), if y > 1.53 { 0.082 } else { 0.10 })
        };
        rings.extend(draft.detail.some(heights).into_iter().map(level));
        rings.push(ring(v3(0., 1.556, -0.008), 0.066));
        rings.push(ring(v3(0., 1.575, -0.006), 0.066).inset(0.014));

        let look = paint(Look::Skin(if self.who.beard { Skin::Beard } else { Skin::Plain }));
        let around = draft.detail.pick([16, 10, 6]);
        if low {
            let skin = |p: Vec3| meld(0.025, Trunk(&self.top).distance(p) + 0.010, self.skull.distance(p));
            let hold = |p: Vec3| if p.y > 1.50 { hold::head(p) } else { self.top.hold(p) };
            Wrap { shade: Some(self), ..Wrap::new(around, look, &hold) }.draw(draft, &skin, &rings);
        } else {
            Wrap { shade: Some(self), ..Wrap::new(around, look, &hold::head) }.draw(draft, &self.skull, &rings);
        }
    }

    fn draw_head(&self, draft: &mut Draft) {
        self.skull.draw_face(draft, &self.who, self);
        let near = !draft.detail.is_coarse();
        if near && !matches!(self.who.hair, Hair::Bob | Hair::Long) {
            for side in Side::BOTH {
                head::draw_ear(draft, side);
            }
        }
        Hairdo::new(&self.who, &self.skull.head).draw(draft, self);
        if near && self.who.glasses {
            head::draw_glasses(draft);
        }
    }
}

/// Everything big about somebody, which keeps the light away from the rest.
impl Solid for Person {
    fn at(&self, p: Vec3, far: f64) -> f64 {
        let mut d = far;
        // the top ends at the neck
        if p.y < 1.56 + far {
            d = self.top.at(p, d);
        }
        // above and below these heights the legs and the neck are inside the top
        if p.y < 1.04 {
            d = d.min(self.lower.at(p, d));
        }
        if p.y > 1.38 {
            d = d.min(self.skull.at(p, d));
        }
        d
    }
}

#[cfg(test)]
mod tests {
    use super::super::who::WHO;
    use super::*;

    /// What `Solid::at` promises: a distance is right if it is below `far`, and otherwise some number that is not.
    #[test]
    fn far_is_enough() {
        for who in &WHO {
            let person = Person::new(who);
            let solids: [&dyn Solid; 4] = [&person.top, &Trunk(&person.top), &person.lower, &person.skull];
            for i in 0..5000 {
                // spread evenly in a box round the person
                let [x, y, z] = [0.8191725134, 0.6710436067, 0.5497004779].map(|step| (f64::from(i) * step).fract());
                let p = v3(1.2 * x - 0.6, 2. * y, 0.8 * z - 0.4);
                for (solid, far) in solids.iter().flat_map(|solid| [0.018, 0.11].map(|far| (solid, far))) {
                    let (d, exact) = (solid.at(p, far), solid.distance(p));
                    assert!(if exact < far { (d - exact).abs() < 1e-9 } else { d > far - 1e-9 }, "{p}: {d}, {exact}");
                }
            }
        }
    }
}
