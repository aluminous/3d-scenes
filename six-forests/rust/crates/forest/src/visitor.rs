//! What a visitor does with their hands, on the page as in the app.
use crate::{camera::Key, engine::Engine};
use controls::Moves;
use glam::dvec2;

/// Pixels of a drag that keys and sticks stand for when they turn the view by 1. A drag over a large window turns it
/// much further than that, and keys would whirl one round.
const KEYS_TURN: f64 = 360.0;

/// Does what the visitor wants, in a window whose shorter side has so many points. Until then the camera is on tour, or
/// stands where the wallpaper has put it.
pub fn steer(engine: &mut Engine, moves: &Moves, side: f64) {
    engine.paused = moves.pause != 0;
    let (looks, zooms) = (moves.look != [0.0; 2], moves.zoom != 1.0);
    let rig = &mut engine.rig;
    if looks || zooms || moves.travels() {
        rig.step_in();
    }
    let [right, ahead] = moves.walk.map(f64::from);
    rig.stick = dvec2(right, -ahead);
    rig.press(Key::Up, moves.rise > 0.0);
    rig.press(Key::Down, moves.rise < 0.0);
    rig.press(Key::Fast, moves.run != 0);
    if moves.travels() {
        rig.manual_focus = None; // what was in focus is left behind
    }
    if looks {
        let pixels = if moves.held > 0 { side } else { KEYS_TURN };
        let [right, up] = moves.look.map(|share| f64::from(share) * pixels);
        rig.look(right, up);
    }
    if zooms {
        rig.zoom(f64::from(moves.zoom));
    }
    let [x, y, taps] = moves.tap.map(f64::from);
    if taps > 0.0 {
        engine.focus_at(x * 2.0 - 1.0, 1.0 - y * 2.0);
    }
}
