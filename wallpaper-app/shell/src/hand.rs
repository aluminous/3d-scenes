//! Turns fingers into moves of the view, and adds those up until the next frame takes them.
use crate::abi::Hand;
use std::time::{Duration, Instant};

/// The number Android gives a finger, and where it is, in pixels.
pub type Finger = (i32, [f32; 2]);

/// After one of two fingers is lifted, the other one stays a moment and does not mean to look round.
const STILL: Duration = Duration::from_millis(200);
/// A tap is shorter than this, and so is the pause between two that belong together.
const TAP: Duration = Duration::from_millis(300);
/// How far a finger may slip in a tap, and between two, in parts of the longer side.
const SLIP: (f32, f32) = (0.015, 0.06);
/// Two fingers closer than this count as this far apart: their distance says little then.
const APART: f32 = 0.03;

/// A finger that came down alone, or the tap it turned out to be.
#[derive(Clone, Copy)]
struct Touch { at: [f32; 2], time: Instant }

#[derive(Default)]
pub struct Fingers {
    /// Those that are down, at most two, in parts of the longer side.
    down: Vec<Finger>,
    so_far: Hand,
    still: Option<Instant>,
    /// What may become a tap, and the last one.
    maybe: Option<Touch>,
    tap: Option<Touch>,
}

fn middle(f: &[Finger]) -> [f32; 2] { [0, 1].map(|i| f.iter().map(|f| f.1[i]).sum::<f32>() / f.len().max(1) as f32) }
fn far(a: [f32; 2], b: [f32; 2]) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }
fn apart(f: &[Finger]) -> f32 { far(f[0].1, f[1].1).max(APART) }

impl Fingers {
    /// The fingers that are down now, on a picture of this size in pixels.
    pub fn are(&mut self, down: &[Finger], size: [f32; 2], now: Instant) {
        let longer = size[0].max(size[1]).max(1.0);
        let mut down: Vec<Finger> = down.iter().filter(|f| f.1.iter().all(|v| v.is_finite())).take(2).map(|f| (f.0, f.1.map(|v| v / longer))).collect();
        down.sort_by_key(|f| f.0); // Android gives a finger that comes back its old place in the list
        let before = std::mem::replace(&mut self.down, down);
        let down = &self.down;
        let same = before.len() == down.len() && before.iter().zip(down).all(|(a, b)| a.0 == b.0);
        let h = &mut self.so_far;
        h.fingers = down.len() as u32;
        if same {
            let (a, b) = (middle(&before), middle(down));
            let by = [b[0] - a[0], b[1] - a[1]];
            match down.len() {
                1 if self.still.is_none_or(|t| now >= t) => h.look = [h.look[0] + by[0], h.look[1] + by[1]],
                2 => { h.pull = [h.pull[0] + by[0], h.pull[1] + by[1]]; h.spread *= apart(down) / apart(&before); }
                _ => {}
            }
        } else if down.len() == 2 {
            let m = middle(down);
            h.at = [0, 1].map(|i| m[i] * longer / size[i].max(1.0));
        }
        if before.len() == 2 && down.len() < 2 { self.still = Some(now + STILL); }

        // taps
        if before.is_empty() && down.len() == 1 { self.maybe = Some(Touch { at: down[0].1, time: now }); }
        else if down.len() > 1 { self.maybe = None; }
        else if down.is_empty() {
            let Some(t) = self.maybe.take().filter(|t| now - t.time < TAP && far(t.at, before[0].1) < SLIP.0) else { self.tap = None; return };
            let second = self.tap.take().is_some_and(|b| t.time - b.time < TAP && far(t.at, b.at) < SLIP.1);
            if second { h.back = 1.0; } else { self.tap = Some(Touch { at: t.at, time: now }); }
        }
    }

    /// What happened since the last call.
    pub fn take(&mut self) -> Hand {
        let now = self.so_far;
        self.so_far = Hand { fingers: now.fingers, at: now.at, ..Hand::default() };
        now
    }
    /// The frame it was meant for was not drawn: the next one gets it too.
    pub fn give_back(&mut self, h: Hand) {
        let n = &mut self.so_far;
        for i in 0..2 { n.look[i] += h.look[i]; n.pull[i] += h.pull[i]; }
        n.spread *= h.spread;
        n.back = n.back.max(h.back);
    }
    /// All are gone, and what they did last does not count.
    pub fn rest(&mut self) { *self = Fingers { so_far: Hand { at: self.so_far.at, ..Hand::default() }, ..Default::default() }; }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZE: [f32; 2] = [500.0, 1000.0];
    fn near(a: &[f32], b: &[f32]) { assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4), "{a:?} is not {b:?}"); }

    #[test]
    fn one_looks_and_two_move() {
        let (mut f, t) = (Fingers::default(), Instant::now());
        f.are(&[(0, [100.0, 500.0])], SIZE, t);
        assert_eq!(f.take(), Hand { fingers: 1, ..Hand::default() }, "coming down moves nothing");
        f.are(&[(0, [150.0, 500.0])], SIZE, t);
        f.are(&[(0, [150.0, 400.0])], SIZE, t);
        let h = f.take();
        near(&h.look, &[0.05, -0.1]);
        near(&f.take().look, &[0.0; 2]);
        // the second one comes, with a place before the first in the list
        f.are(&[(3, [350.0, 400.0]), (0, [150.0, 400.0])], SIZE, t);
        let h = f.take();
        assert_eq!((h.fingers, h.look, h.pull, h.spread), (2, [0.0; 2], [0.0; 2], 1.0));
        near(&h.at, &[0.5, 0.4]);
        f.are(&[(0, [100.0, 500.0]), (3, [500.0, 500.0])], SIZE, t);
        let h = f.take();
        near(&[h.pull[0], h.pull[1], h.spread], &[0.05, 0.1, 2.0]);
        near(&h.at, &[0.5, 0.4]);
    }
    #[test]
    fn a_finger_that_goes_or_is_swapped_makes_no_jump() {
        let (mut f, t) = (Fingers::default(), Instant::now());
        f.are(&[(0, [100.0, 500.0]), (1, [300.0, 500.0])], SIZE, t);
        f.are(&[(1, [300.0, 500.0])], SIZE, t);
        f.are(&[(1, [320.0, 500.0])], SIZE, t + STILL / 2);
        near(&f.take().look, &[0.0; 2]);
        f.are(&[(1, [340.0, 500.0])], SIZE, t + STILL);
        near(&f.take().look, &[0.02, 0.0]);
        f.are(&[(2, [10.0, 10.0])], SIZE, t + STILL);
        let h = f.take();
        assert_eq!((h.fingers, h.look), (1, [0.0; 2]));
        f.are(&[], SIZE, t + STILL);
        assert_eq!(f.take().fingers, 0);
        for odd in [f32::NAN, f32::INFINITY] { f.are(&[(0, [odd, 1.0]), (1, [1.0, 1.0])], SIZE, t); f.are(&[(0, [odd, 2.0]), (1, [1.0, 2.0])], [0.0; 2], t); }
        let h = f.take();
        assert!(h.look.iter().chain(&h.pull).chain(&h.at).chain([&h.spread]).all(|v| v.is_finite()), "{h:?}");
    }
    #[test]
    fn two_taps_ask_for_the_first_view() {
        let ms = Duration::from_millis;
        // when the finger comes and goes, where it is, and whether that is a double tap
        for (times, x, wanted) in [([0, 80, 200, 280], 100.0, 1.0), ([0, 80, 500, 580], 100.0, 0.0), ([0, 400, 500, 580], 100.0, 0.0), ([0, 80, 200, 280], 300.0, 0.0)] {
            let (mut f, t) = (Fingers::default(), Instant::now());
            for (i, at) in times.into_iter().enumerate() {
                let finger = (0, [if i < 2 { 100.0 } else { x }, 500.0]);
                f.are(if i % 2 == 0 { std::slice::from_ref(&finger) } else { &[] }, SIZE, t + ms(at));
            }
            assert_eq!((f.take().back, f.take().back), (wanted, 0.0), "{times:?} {x}");
        }
    }
    #[test]
    fn a_frame_that_is_not_drawn_loses_nothing() {
        let (mut f, t) = (Fingers::default(), Instant::now());
        f.are(&[(0, [100.0, 500.0]), (1, [300.0, 500.0])], SIZE, t);
        f.are(&[(0, [50.0, 500.0]), (1, [350.0, 500.0])], SIZE, t);
        let h = f.take();
        f.give_back(h);
        f.are(&[(0, [50.0, 600.0]), (1, [350.0, 600.0])], SIZE, t);
        let h = f.take();
        near(&[h.pull[1], h.spread], &[0.1, 1.5]);
        f.are(&[(0, [50.0, 700.0]), (1, [350.0, 700.0])], SIZE, t);
        f.rest();
        assert_eq!((f.take().fingers, f.take().pull), (0, [0.0; 2]));
    }
}
