//! What a visitor of the app does with the scene, in the words that the web page uses: fingers come down, move and go up again,
//! and what they take hold of decides what becomes of it. See ../scene/hands.rs.

use controls::Moves;

use crate::camera::DRAG;
use crate::scene::Tool;

/// How far keys and sticks turn the view, radians for what would be a drag over the shorter side: at full speed as fast as
/// the keys on the web page.
const KEYS: f64 = 0.7;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Act {
    Press(i32, [f64; 2], Tool),
    Drag(i32, [f64; 2]),
    /// And whether it was a tap.
    Release(i32, bool),
    /// Turns the view to the right and up, radians.
    Turn([f64; 2]),
    /// Comes so many times closer.
    Zoom(f64),
}

#[derive(Default)]
pub(super) struct Visitor {
    /// The fingers that are down: a number for each, and where it is.
    down: Vec<(i32, [f64; 2])>,
    /// Those that `Moves` counted.
    held: u32,
    /// Whether what is down turns the view, wherever it is.
    turning: bool,
    last: i32,
}

fn far(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Visitor {
    /// What to do about the moves since the last picture. size: of the picture, in points.
    pub fn follow(&mut self, m: &Moves, size: [f64; 2]) -> Vec<Act> {
        let place = |x: f32, y: f32| [f64::from(x) * size[0], f64::from(y) * size[1]];
        let now: Vec<_> = m.fingers.iter().filter(|f| f[2] > 0.0).map(|f| place(f[0], f[1])).collect();
        let (tap, mut acts) = (m.tap[2] > 0.0, vec![]);

        if now.is_empty() && self.down.is_empty() {
            if tap {
                // So quick that nobody saw it come down
                self.last += 1;
                acts.extend([Act::Press(self.last, place(m.tap[0], m.tap[1]), self.tool(m)), Act::Release(self.last, true)]);
            } else if m.look != [0.0; 2] {
                acts.push(Act::Turn(m.look.map(|v| f64::from(v) * if m.held > 0 { DRAG } else { KEYS })));
            }
        }

        // Those that have gone. The others move up, so the one that stays is the one that is nearest
        match (&self.down[..], &now[..]) {
            ([(id, _)], []) => {
                if !tap {
                    acts.push(Act::Drag(*id, place(m.at[0], m.at[1]))); // the last bit of the way
                }
                self.release(&mut acts, 0, tap);
            }
            ([_], [_]) if tap => self.release(&mut acts, 0, true), // and another one has come
            ([a, b], [at]) => {
                let gone = usize::from(far(a.1, *at) <= far(b.1, *at));
                self.release(&mut acts, gone, false);
            }
            ([_, _], [_, _]) if m.held >= self.held => {}
            ([_, _], _) => {
                self.release(&mut acts, 1, false);
                self.release(&mut acts, 0, false);
            }
            _ => {}
        }
        self.turning &= !self.down.is_empty();

        // Another button of the mouse moves the picture along with a single finger down: here that turns the view
        if let ([(id, at)], [_], true, false) = (&self.down[..], &now[..], m.pan != [0.0; 2], self.turning) {
            acts.extend([Act::Release(*id, false), Act::Press(*id, *at, Tool::Look)]);
            self.turning = true;
        }
        for ((id, was), at) in self.down.iter_mut().zip(&now) {
            if was != at {
                acts.push(Act::Drag(*id, *at));
                *was = *at;
            }
        }
        for at in now.iter().skip(self.down.len()) {
            self.last += 1;
            let tool = self.tool(m);
            acts.push(Act::Press(self.last, *at, tool));
            self.down.push((self.last, *at));
            self.turning = self.down.len() > 1 || tool == Tool::Look;
        }
        self.held = m.held;

        // Two fingers on the scene see to that themselves
        if now.len() < 2 && m.zoom != 1.0 && m.zoom > 0.0 {
            acts.push(Act::Zoom(f64::from(m.zoom)));
        }
        acts
    }
    /// While everything stands still the water cannot be stirred, so that every finger turns the view.
    fn tool(&self, m: &Moves) -> Tool {
        if m.pause > 0 || m.pan != [0.0; 2] { Tool::Look } else { Tool::Finger }
    }
    fn release(&mut self, acts: &mut Vec<Act>, i: usize, tap: bool) {
        acts.push(Act::Release(self.down.remove(i).0, tap));
    }
    /// Nobody controls it any more.
    pub fn leave(&mut self) -> Vec<Act> {
        self.down.drain(..).map(|(id, _)| Act::Release(id, false)).collect()
    }
}

#[cfg(test)]
mod tests {
    use controls::By::{self, *};
    use controls::Hands;
    use controls::Phase::{self, *};

    use super::Act::*;
    use super::*;

    /// A phone held upright.
    const SIZE: [f64; 2] = [400.0, 800.0];

    struct Phone {
        hands: Hands,
        visitor: Visitor,
        ms: f64,
    }
    impl Phone {
        fn new() -> Phone {
            let mut hands = Hands::new(false);
            hands.resize(SIZE[0] as f32, SIZE[1] as f32);
            Phone { hands, visitor: Visitor::default(), ms: 0.0 }
        }
        fn does(&mut self, id: u32, by: By, phase: Phase, at: [f32; 2]) {
            self.ms += 8.0;
            self.hands.finger(id, by, phase, at, self.ms);
        }
        fn next(&mut self) -> Vec<Act> {
            let round = |at: [f64; 2]| at.map(|v| (v * 100.0).round() / 100.0);
            let acts = self.visitor.follow(&self.hands.next(1.0 / 60.0), SIZE);
            acts.into_iter()
                .map(|act| match act {
                    Press(id, at, tool) => Press(id, round(at), tool),
                    Drag(id, at) => Drag(id, round(at)),
                    other => other,
                })
                .collect()
        }
    }

    #[test]
    fn a_finger_comes_moves_and_goes() {
        let mut phone = Phone::new();
        phone.does(5, Finger, Down, [100.0, 200.0]);
        assert_eq!(phone.next(), [Press(1, [100.0, 200.0], Tool::Finger)]);
        assert_eq!(phone.next(), []);
        phone.does(5, Finger, Move, [150.0, 210.0]);
        assert_eq!(phone.next(), [Drag(1, [150.0, 210.0])], "and the view does not turn a second time");
        phone.does(5, Finger, Move, [170.0, 210.0]);
        phone.does(5, Finger, Up, [180.0, 210.0]);
        assert_eq!(phone.next(), [Drag(1, [180.0, 210.0]), Release(1, false)]);
        assert_eq!(phone.next(), []);
    }

    #[test]
    fn taps_poke() {
        let mut phone = Phone::new();
        phone.does(1, Finger, Down, [100.0, 200.0]);
        phone.next();
        phone.does(1, Finger, Up, [100.0, 200.0]);
        assert_eq!(phone.next(), [Release(1, true)]);
        // Within one frame
        phone.does(1, Finger, Down, [300.0, 200.0]);
        phone.does(1, Finger, Up, [300.0, 200.0]);
        assert_eq!(phone.next(), [Press(2, [300.0, 200.0], Tool::Finger), Release(2, true)]);
        // Taken away by the system
        phone.does(1, Finger, Down, [100.0, 200.0]);
        phone.next();
        phone.does(1, Finger, Cancel, [100.0, 200.0]);
        assert_eq!(phone.next().last(), Some(&Release(3, false)));
    }

    #[test]
    fn whichever_of_two_fingers_goes_the_other_one_stays() {
        for gone in [1, 2] {
            let mut phone = Phone::new();
            phone.does(1, Finger, Down, [100.0, 200.0]);
            phone.next();
            phone.does(2, Finger, Down, [300.0, 200.0]);
            assert_eq!(phone.next(), [Press(2, [300.0, 200.0], Tool::Finger)]);
            phone.does(2, Finger, Move, [320.0, 200.0]);
            assert_eq!(phone.next(), [Drag(2, [320.0, 200.0])], "the zoom comes from the fingers alone");
            phone.does(gone, Finger, Up, if gone == 1 { [100.0, 200.0] } else { [320.0, 200.0] });
            assert_eq!(phone.next(), [Release(gone as i32, false)]);
            phone.does(3 - gone, Finger, Move, [200.0, 300.0]);
            assert_eq!(phone.next(), [Drag(3 - gone as i32, [200.0, 300.0])]);
        }
    }

    #[test]
    fn a_third_finger_that_comes_and_goes_makes_nothing_jump() {
        let mut phone = Phone::new();
        for id in 1..=3 {
            phone.does(id, Finger, Down, [100.0 * id as f32, 200.0]);
        }
        phone.next();
        phone.does(1, Finger, Up, [100.0, 200.0]);
        let acts = phone.next();
        assert!(!acts.iter().any(|act| matches!(act, Drag(..) | Zoom(_))), "{acts:?}");
        assert_eq!(acts.iter().filter(|act| matches!(act, Press(..))).count(), 2);
    }

    #[test]
    fn the_other_button_turns_the_view_wherever_it_is() {
        let mut phone = Phone::new();
        phone.does(1, OtherButton, Down, [100.0, 200.0]);
        phone.next();
        phone.does(1, OtherButton, Move, [150.0, 200.0]);
        assert_eq!(phone.next(), [Release(1, false), Press(1, [100.0, 200.0], Tool::Look), Drag(1, [150.0, 200.0])]);
        phone.does(1, OtherButton, Move, [160.0, 200.0]);
        assert_eq!(phone.next(), [Drag(1, [160.0, 200.0])]);
    }

    #[test]
    fn keys_turn_and_the_wheel_zooms() {
        let mut phone = Phone::new();
        phone.hands.key("ArrowRight", true);
        let turned: f64 = (0..60).map(|_| phone.next().iter().map(|act| if let Turn([right, _]) = act { *right } else { panic!("{act:?}") }).sum::<f64>()).sum();
        assert!((0.7..1.0).contains(&turned), "{turned} radians in a second");
        phone.hands.key("ArrowRight", false);
        phone.hands.let_go();
        phone.hands.wheel(-100.0);
        assert!(matches!(phone.next()[..], [Zoom(closer)] if closer > 1.05));
    }

    #[test]
    fn while_it_stands_still_every_finger_turns_the_view() {
        let mut phone = Phone::new();
        phone.hands.pause = true;
        phone.does(1, Finger, Down, [100.0, 200.0]);
        assert_eq!(phone.next(), [Press(1, [100.0, 200.0], Tool::Look)]);
    }
}
