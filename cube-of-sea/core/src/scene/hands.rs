//! Hands on the scene: they stir the water, lift the yacht, lean the block, poke animals and turn the view.
//! Places on the screen are in points, from the top left.

use super::Scene;
use crate::math::{V3, smooth, v3};
use crate::pick::{Hit, level, pick};
use crate::reach::Ray;
use crate::world::Found;

/// How high a hand lifts the yacht.
const LIFT: f64 = 1.25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Finger,
    Mouse,
    /// Leans the block, wherever it comes down.
    Lean,
    /// Turns the view, wherever it comes down.
    Look,
}

/// What a finger or the mouse has hold of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grip {
    /// Nothing any more: another cube has come.
    Nothing,
    View,
    Water,
    Yacht,
    Block,
}

pub(super) struct Hand {
    id: i32,
    grip: Grip,
    /// Where it is, and where it came down.
    at: [f64; 2],
    from: [f64; 2],
    /// How high the point is that it holds.
    level: f64,
    /// What it pokes if it goes up again soon.
    found: Option<Found>,
    age: f64,
}

impl Scene {
    /// The ray under a point of the screen, in block space.
    fn ray(&self, [x, y]: [f64; 2]) -> Ray {
        let (ray, m) = (self.camera.ray(x, y), self.on.world.matrix(0.0).inverse());
        Ray { from: m.transform_point3(ray.from), to: m.transform_vector3(ray.to) }
    }
    fn find(&self, ray: &Ray) -> Option<Found> {
        self.on.world.life.as_ref()?.find(&self.on.world, ray)
    }

    /// What the mouse would take hold of here. Animals count as water.
    pub fn under(&self, at: [f64; 2]) -> Grip {
        let ray = self.ray(at);
        match pick(&self.on.world, &self.renderer.field, &ray, 0.05) {
            Some(Hit::Yacht(_)) => Grip::Yacht,
            Some(Hit::Water(_)) => Grip::Water,
            None if self.find(&ray).is_some() => Grip::Water,
            None => Grip::View,
        }
    }

    /// Something comes down on the screen.
    pub fn press(&mut self, id: i32, at: [f64; 2], tool: Tool) -> Grip {
        self.release(id, false);
        let mut hand = Hand { id, grip: Grip::View, at, from: at, level: 0.0, found: None, age: 0.0 };
        if !self.hands.is_empty() {
            // A second finger: all of them now move the camera
            self.let_go(Grip::View);
        } else if tool == Tool::Lean {
            hand.grip = Grip::Block;
        } else if tool != Tool::Look {
            let ray = self.ray(at);
            match pick(&self.on.world, &self.renderer.field, &ray, if tool == Tool::Mouse { 0.05 } else { 0.2 }) {
                Some(Hit::Yacht(p)) => {
                    self.on.world.grab_boat(p);
                    (hand.grip, hand.level) = (Grip::Yacht, p.y);
                }
                Some(Hit::Water(p)) => {
                    self.on.world.touch(id, p.x, p.z);
                    (hand.grip, hand.level) = (Grip::Water, p.y);
                }
                None => {}
            }
            if hand.grip != Grip::Yacht {
                hand.found = self.find(&ray);
            }
        }
        if hand.grip == Grip::View {
            self.camera.held = true;
            self.camera.spin([0.0; 2]);
        }
        let grip = hand.grip;
        self.hands.push(hand);
        grip
    }

    pub fn drag(&mut self, id: i32, at: [f64; 2]) {
        let Some(i) = self.hands.iter().position(|h| h.id == id) else { return };
        let was = std::mem::replace(&mut self.hands[i].at, at);
        match self.hands[i].grip {
            Grip::View => {
                let views = self.hands.iter().filter(|h| h.grip == Grip::View);
                let n = views.clone().count() as f64;
                if let Some(other) = views.clone().find(|h| h.id != id) {
                    let far = |p: [f64; 2]| (p[0] - other.at[0]).hypot(p[1] - other.at[1]);
                    if far(was) > 20.0 {
                        self.camera.zoom(far(at) / far(was));
                    }
                }
                self.camera.drag((at[0] - was[0]) / n, (at[1] - was[1]) / n);
            }
            Grip::Block => {
                let ([w, h], from) = (self.camera.size(), self.hands[i].from);
                let reach = w.min(h) * 0.28;
                self.lean((at[0] - from[0]) / reach, (at[1] - from[1]) / reach);
            }
            Grip::Water => {
                let p = level(&self.ray(at), self.hands[i].level);
                self.on.world.drag(id, p.x, p.z);
            }
            Grip::Yacht | Grip::Nothing => {}
        }
    }

    /// It goes up again; tap: so soon and so near that it may have meant to poke something. Returns whether it did.
    pub fn release(&mut self, id: i32, tap: bool) -> bool {
        let Some(i) = self.hands.iter().position(|h| h.id == id) else { return false };
        let found = self.hands[i].found.filter(|_| tap);
        self.drop(i, Grip::Nothing);
        self.hands.remove(i);
        self.camera.held = self.hands.iter().any(|h| h.grip == Grip::View);
        found.and_then(|found| self.on.world.with_life(|life, world| life.poke(world, found))).is_some()
    }

    /// Every hand lets go of what it holds.
    pub(super) fn let_go(&mut self, next: Grip) {
        for i in 0..self.hands.len() {
            self.drop(i, next);
        }
    }
    fn drop(&mut self, i: usize, next: Grip) {
        self.hands[i].found = None;
        match std::mem::replace(&mut self.hands[i].grip, next) {
            Grip::Water => self.on.world.lift(self.hands[i].id),
            Grip::Yacht => self.on.world.drop_boat(),
            Grip::Block => self.on.world.set_lean(0.0, 0.0),
            Grip::View | Grip::Nothing => {}
        }
    }

    /// Time passes for the hands.
    pub(super) fn hold(&mut self, dt: f64) {
        for i in 0..self.hands.len() {
            self.hands[i].age += dt;
            let Hand { grip, at, level: y, age, .. } = self.hands[i];
            if grip == Grip::Yacht {
                // The yacht hovers over the spot that the finger points at, and will land there
                let to: V3 = level(&self.ray(at), y);
                self.on.world.drag_boat(to + v3(0.0, LIFT * smooth(0.05, 0.45, age), 0.0));
            }
        }
    }
}
