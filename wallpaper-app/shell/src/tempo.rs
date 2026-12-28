//! How fast time passes in a wallpaper. Back on the home screen it is a still picture at first, and then comes to life by and by. Behind the app drawer, which lets it
//! shine through blurred, it goes on with less work. A scene notices nothing but smaller steps in time.

const HOLD: f32 = 1.0; // seconds as a still picture
const DEVELOP: u32 = 16; // frames drawn at the start of that: many scenes work a picture out over several
const RAMP: f32 = 2.5; // seconds from still to full speed
const HURRY: f32 = 0.4; // the same once somebody does something
const EASE: f32 = 0.3; // seconds from uncovered to covered, and back
/// The slowest that time passes. Never 0: to a scene that means that nobody has looked, and it may jump to somewhere else.
const LEAST: f32 = 0.02;
/// Frames a second behind something blurred, and the share of the window's size along an edge.
pub const COVERED_FPS: f32 = 20.0;
pub const COVERED_SHARE: f32 = 0.4;
/// Seconds that seem to pass at most in each of those frames. Some scenes take longer steps for a phone that can't keep up, and would look worse for a while afterwards.
const COVERED_STEP: f32 = 1.0 / 30.0;

#[derive(Clone, Copy, Debug)]
pub struct Tempo { held: f32, drawn: u32, risen: f32, hurry: bool, cover: f32 }
impl Default for Tempo { fn default() -> Self { Self::new(true) } }

fn smooth(x: f32) -> f32 { x * x * (3.0 - 2.0 * x) }

impl Tempo {
    /// Comes into sight, at full speed at once or as a still picture.
    pub fn new(at_once: bool) -> Self { Tempo { held: 0.0, drawn: 0, risen: at_once as u32 as f32, hurry: false, cover: 0.0 } }
    /// Somebody does something, and wants to see that it is alive.
    pub fn hurry(&mut self) { self.hurry = true; }
    /// `dt` seconds later: how fast time passes, 1 for as fast as it does. None: the picture on screen is still the right one.
    pub fn next(&mut self, dt: f32, covered: bool) -> Option<f32> {
        self.cover = (self.cover + if covered { dt } else { -dt } / EASE).clamp(0.0, 1.0);
        if self.risen < 1.0 {
            if self.held < HOLD && !self.hurry {
                self.held += dt;
                self.drawn += 1;
                return (self.drawn <= DEVELOP).then_some(LEAST);
            }
            self.risen = (self.risen + dt / if self.hurry { HURRY } else { RAMP }).min(1.0);
        }
        let calm = COVERED_STEP * COVERED_FPS;
        Some((smooth(self.risen) * (1.0 + (calm - 1.0) * smooth(self.cover))).max(LEAST))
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
    fn play(t: &mut Tempo, seconds: f32, covered: bool) -> Vec<Option<f32>> { (0..(seconds / DT).round() as usize).map(|_| t.next(DT, covered)).collect() }

    #[test]
    fn a_still_picture_comes_to_life() {
        let mut t = Tempo::new(false);
        let still = play(&mut t, 0.9, false);
        assert!(still[..DEVELOP as usize].iter().all(|s| *s == Some(LEAST)) && still[DEVELOP as usize..].iter().all(|s| s.is_none()));
        let rise: Vec<_> = play(&mut t, 3.0, false).into_iter().flatten().collect();
        assert!(rise.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.03), "no jerk: {rise:?}");
        assert_eq!(rise.last(), Some(&1.0));
    }
    #[test]
    fn at_once_is_at_once() { assert_eq!(Tempo::new(true).next(0.0, false), Some(1.0)); }
    #[test]
    fn a_swipe_wakes_it() {
        let mut t = Tempo::new(false);
        play(&mut t, 0.6, false);
        t.hurry();
        assert!(t.next(DT, false).is_some());
        play(&mut t, 0.5, false);
        assert_eq!(t.next(DT, false), Some(1.0));
    }
    #[test]
    fn it_goes_on_behind_the_drawer() {
        let mut t = Tempo::new(true);
        let s = play(&mut t, 1.0, true);
        assert!(s.iter().all(|s| s.unwrap() > 0.6));
        assert!((s.last().unwrap().unwrap() / COVERED_FPS - COVERED_STEP).abs() < 1e-4, "no step looks like that of a slow phone");
        assert_eq!(play(&mut t, 0.5, false).last(), Some(&Some(1.0)));
    }
    #[test]
    fn every_picture_stays_equally_long() {
        for (fps, screen, is) in [(30.0, 120.0, 30.0), (60.0, 120.0, 60.0), (60.0, 90.0, 45.0), (30.0, 90.0, 30.0), (24.0, 120.0, 24.0), (20.0, 120.0, 20.0), (24.0, 60.0, 20.0), (120.0, 60.0, 120.0), (30.0, f32::MAX, 30.0), (60.0, 59.94, 60.0), (30.0, 59.94, 29.97)] {
            assert!((even(fps, screen) - is).abs() < 0.01, "{fps} on {screen}: {}", even(fps, screen));
        }
    }
}
