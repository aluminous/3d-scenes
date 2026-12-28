//! How fast time passes in a wallpaper. Back on the home screen it is a still picture at first, and then comes to life by and by. A scene notices nothing
//! but smaller steps in time.

const HOLD: f32 = 1.0; // seconds as a still picture
const DEVELOP: u32 = 16; // frames drawn at the start of that: many scenes work a picture out over several
const RAMP: f32 = 2.5; // seconds from still to full speed
const HURRY: f32 = 0.4; // the same once somebody does something
/// The slowest that time passes. Never 0: to a scene that means that nobody has looked, and it may jump to somewhere else.
const LEAST: f32 = 0.02;
#[derive(Clone, Copy, Debug)]
pub struct Tempo { held: f32, drawn: u32, risen: f32, hurry: bool }
impl Default for Tempo { fn default() -> Self { Self::new(true) } }

fn smooth(x: f32) -> f32 { x * x * (3.0 - 2.0 * x) }

impl Tempo {
    /// Comes into sight, at full speed at once or as a still picture.
    pub fn new(at_once: bool) -> Self { Tempo { held: 0.0, drawn: 0, risen: at_once as u32 as f32, hurry: false } }
    /// Somebody does something, and wants to see that it is alive.
    pub fn hurry(&mut self) { self.hurry = true; }
    /// `dt` seconds later: how fast time passes, 1 for as fast as it does. None: the picture on screen is still the right one.
    pub fn next(&mut self, dt: f32) -> Option<f32> {
        if self.risen < 1.0 {
            if self.held < HOLD && !self.hurry {
                self.held += dt;
                self.drawn += 1;
                return (self.drawn <= DEVELOP).then_some(LEAST);
            }
            self.risen = (self.risen + dt / if self.hurry { HURRY } else { RAMP }).min(1.0);
        }
        Some(smooth(self.risen).max(LEAST))
    }
}

/// The nearest pace, not above `fps`, at which every picture stays on a display of `screen` pictures a second for equally long.
pub fn even(fps: f32, screen: f32) -> f32 {
    let fps = fps.clamp(1.0, 240.0);
    if screen.is_finite() && screen > fps { screen / (screen / fps - 0.05).ceil() } else { fps }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1.0 / 30.0;
    fn play(t: &mut Tempo, seconds: f32) -> Vec<Option<f32>> { (0..(seconds / DT).round() as usize).map(|_| t.next(DT)).collect() }

    #[test]
    fn a_still_picture_comes_to_life() {
        let mut t = Tempo::new(false);
        let still = play(&mut t, 0.9);
        assert!(still[..DEVELOP as usize].iter().all(|s| *s == Some(LEAST)) && still[DEVELOP as usize..].iter().all(|s| s.is_none()));
        let rise: Vec<_> = play(&mut t, 3.0).into_iter().flatten().collect();
        assert!(rise.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.03), "no jerk: {rise:?}");
        assert_eq!(rise.last(), Some(&1.0));
    }
    #[test]
    fn at_once_is_at_once() { assert_eq!(Tempo::new(true).next(0.0), Some(1.0)); }
    #[test]
    fn a_swipe_wakes_it() {
        let mut t = Tempo::new(false);
        play(&mut t, 0.6);
        t.hurry();
        assert!(t.next(DT).is_some());
        play(&mut t, 0.5);
        assert_eq!(t.next(DT), Some(1.0));
    }
    #[test]
    fn every_picture_stays_equally_long() {
        for (fps, screen, is) in [(30.0, 120.0, 30.0), (60.0, 120.0, 60.0), (60.0, 90.0, 45.0), (30.0, 90.0, 30.0), (24.0, 120.0, 24.0), (20.0, 120.0, 20.0), (24.0, 60.0, 20.0), (120.0, 60.0, 120.0), (30.0, f32::MAX, 30.0), (60.0, 59.94, 60.0), (30.0, 59.94, 29.97)] {
            assert!((even(fps, screen) - is).abs() < 0.01, "{fps} on {screen}: {}", even(fps, screen));
        }
    }
}
