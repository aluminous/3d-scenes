//! From what hands do to what the visitor does.

use crate::visitor::Input;
use controls::Moves;
use glam::Vec2;

/// Knows how the view goes on turning after a finger has let go of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Steer {
    /// In drags a second.
    spin: Vec2,
}

impl Steer {
    /// `tans`: half the angle of view, see `Engine::tans`. `calm`: nothing moves on by itself after a hand has let go of it.
    pub fn read(&mut self, m: &Moves, dt: f32, calm: bool, tans: Vec2) -> Input {
        if m.held > 0 || m.travels() {
            self.spin = Vec2::ZERO;
        }
        if !calm && m.flick != [0.0; 2] {
            self.spin = Vec2::from(m.flick);
        }
        self.spin *= (-dt * 4.5).exp();
        if self.spin.length() < 0.003 {
            self.spin = Vec2::ZERO;
        }
        // the picture stays under the finger: a drag over its shorter side turns by what one sees there
        let angle = 2.0 * tans.min_element().atan();
        Input {
            walk: Vec2::from(m.walk),
            run: m.run > 0,
            rise: m.rise,
            look: (Vec2::from(m.look) + self.spin * dt) * angle,
            zoom: m.zoom.max(0.01).ln(),
            still: m.pause > 0,
        }
    }
}
