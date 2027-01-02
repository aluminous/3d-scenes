//! How fast time passes in a wallpaper. Back on the home screen it is a still picture at first, and then comes to life by and by. On a Mac it is the other way
//! round: it moves on the lock screen, and comes to rest on the desktop, both by and by. A scene notices nothing but smaller steps in time.

const HOLD: f32 = 1.0; // seconds as a still picture
const DEVELOP: u32 = 16; // frames drawn at the start of that: many scenes work a picture out over several
const RAMP: f32 = 2.5; // seconds from still to full speed
const HURRY: f32 = 0.4; // the same once somebody does something
/// The slowest that time passes. Never 0: to a scene that means that nobody has looked, and it may jump to somewhere else.
const LEAST: f32 = 0.02;
#[derive(Clone, Copy, Debug)]
pub struct Tempo { held: f32, drawn: u32, risen: f32, hurry: bool, rest: bool }
impl Default for Tempo { fn default() -> Self { Self::new(true) } }

fn smooth(x: f32) -> f32 { x * x * (3.0 - 2.0 * x) }

impl Tempo {
    /// Comes into sight, at full speed at once or as a still picture.
    pub fn new(at_once: bool) -> Self { Tempo { held: 0.0, drawn: 0, risen: at_once as u32 as f32, hurry: false, rest: false } }
    /// Comes into sight as a still picture, until `rest(false)`.
    pub fn still() -> Self { Tempo { held: HOLD, rest: true, ..Self::new(false) } }
    /// Somebody does something, and wants to see that it is alive.
    pub fn hurry(&mut self) { self.hurry = true; }
    /// Slows down until it is a still picture and stays one, or gets going again, which takes as long.
    pub fn rest(&mut self, rest: bool) {
        if rest != self.rest { (self.rest, self.hurry, self.drawn, self.held) = (rest, false, 0, HOLD); }
    }
    /// It was out of sight while it came to rest, so nobody has to see how.
    pub fn settle(&mut self) { if self.rest { self.risen = 0.0; } }
    /// The scene has only begun to draw what it shows, and is to finish that before it comes to rest.
    pub fn keep_going(&mut self) { if self.rest { self.risen = 1.0; } }
    /// The picture has to be drawn again, as the window or the settings are others, even if nothing moves.
    pub fn again(&mut self) { if self.rest { self.drawn = 0; } }
    /// It has come to rest, and nothing will change by itself.
    pub fn rests(&self) -> bool { self.rest && self.risen <= 0.0 && self.drawn > DEVELOP }
    /// `dt` seconds later: how fast time passes, 1 for as fast as it does. None: the picture on screen is still the right one.
    pub fn next(&mut self, dt: f32) -> Option<f32> {
        if self.rest {
            self.risen = (self.risen - dt / RAMP).max(0.0);
            if self.risen > 0.0 { return Some(smooth(self.risen).max(LEAST)); }
            self.drawn = self.drawn.saturating_add(1);
            return (self.drawn <= DEVELOP).then_some(LEAST);
        }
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
    fn it_comes_to_rest_and_gets_going_again() {
        let mut t = Tempo::new(true);
        t.rest(true);
        let fall: Vec<_> = play(&mut t, 2.4).into_iter().flatten().collect();
        assert!(fall.len() == 72 && fall.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 0.03), "no jerk: {fall:?}");
        play(&mut t, 1.0);
        assert!(t.rests() && play(&mut t, 5.0).iter().all(|s| s.is_none()), "nothing is drawn at rest");
        t.again();
        assert!(!t.rests() && play(&mut t, 1.0).iter().flatten().count() == DEVELOP as usize, "drawn again, but still");
        t.rest(false);
        let rise: Vec<_> = play(&mut t, 2.4).into_iter().flatten().collect();
        assert!(rise.len() == 72 && rise.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.03) && rise[18] < 0.2, "at once, but no jerk: {rise:?}");
        play(&mut t, 0.2);
        assert_eq!(t.next(DT), Some(1.0));
    }
    #[test]
    fn it_turns_round_half_way() {
        let mut t = Tempo::still();
        assert_eq!(play(&mut t, 1.0).iter().flatten().count(), DEVELOP as usize, "still at first");
        t.rest(false);
        play(&mut t, 1.25);
        let half = t.next(DT).unwrap();
        t.rest(true);
        let back = t.next(DT).unwrap();
        t.rest(false);
        let again = t.next(DT).unwrap();
        assert!((half - 0.5).abs() < 0.05 && (back - half).abs() < 0.03 && (again - back).abs() < 0.03, "{half} {back} {again}");
    }
    #[test]
    fn every_picture_stays_equally_long() {
        for (fps, screen, is) in [(30.0, 120.0, 30.0), (60.0, 120.0, 60.0), (60.0, 90.0, 45.0), (30.0, 90.0, 30.0), (24.0, 120.0, 24.0), (20.0, 120.0, 20.0), (24.0, 60.0, 20.0), (120.0, 60.0, 120.0), (30.0, f32::MAX, 30.0), (60.0, 59.94, 60.0), (30.0, 59.94, 29.97)] {
            assert!((even(fps, screen) - is).abs() < 0.01, "{fps} on {screen}: {}", even(fps, screen));
        }
    }
}
