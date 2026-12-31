//! Fingers, mouse, keys and game controllers, and what they mean. It is the same in every scene:
//!
//! | | |
//! | --- | --- |
//! | W A S D, up and down arrows, left stick, left thumb | walk, or whatever moves in this scene |
//! | drag, left and right arrows, right stick | look around, or turn what one looks at |
//! | E and Q, shoulder buttons | up and down |
//! | Shift, the stick pushed all the way | faster |
//! | wheel, two fingers | closer and away |
//! | right button, two fingers | move the picture along |
//! | click, tap | touch what is there; twice to go there |

/// What the hands did since the last frame, and what they hold on to. Plain numbers, so that it can be handed to a
/// scene in another library. Places go from 0 to 1 from the upper left.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moves {
    /// 1 where the scene can be controlled, 0 where it only plays, as behind the icons of a home screen.
    pub on: u32,
    /// Fingers or mouse buttons that are down on the picture, without the one on the thumb stick.
    pub held: u32,
    /// 1 to hurry.
    pub run: u32,
    /// 1 while whatever moves by itself is to stand still. The visitor can still look and walk around.
    pub pause: u32,
    /// To the right and ahead, each from -1 to 1.
    pub walk: [f32; 2],
    /// Up or down, from -1 to 1.
    pub rise: f32,
    /// How far to turn the view to the right and up. 1 is a drag over the shorter side of the picture.
    pub look: [f32; 2],
    /// Set in the frame in which a finger lets go of a view that still turns: how far it would turn in a second.
    pub flick: [f32; 2],
    /// How far the picture is moved along, to the right and down, in the same measure.
    pub pan: [f32; 2],
    /// How much closer to come: 2 for twice as close, 1 to stay.
    pub zoom: f32,
    /// Where the hand is, or was last.
    pub at: [f32; 2],
    /// A tap: where, then 1 for one tap, 2 for the second one in the same place, 0 for none.
    pub tap: [f32; 3],
    /// The first two fingers, for scenes in which each does something of its own: where, and 1 while it is down.
    pub fingers: [[f32; 3]; 2],
}

impl Default for Moves {
    fn default() -> Self {
        Self {
            on: 0,
            held: 0,
            run: 0,
            pause: 0,
            walk: [0.0; 2],
            rise: 0.0,
            look: [0.0; 2],
            flick: [0.0; 2],
            pan: [0.0; 2],
            zoom: 1.0,
            at: [0.5; 2],
            tap: [0.0; 3],
            fingers: [[0.0; 3]; 2],
        }
    }
}

impl Moves {
    /// Whether somebody is doing something right now.
    pub fn busy(&self) -> bool {
        self.held > 0 || self.travels() || self.turns() || self.pan != [0.0; 2] || self.zoom != 1.0 || self.tap[2] > 0.0
    }
    /// Whether somebody wants to get somewhere.
    pub fn travels(&self) -> bool {
        self.walk != [0.0; 2] || self.rise != 0.0
    }
    /// Whether the view is being turned.
    pub fn turns(&self) -> bool {
        self.look != [0.0; 2] || self.flick != [0.0; 2]
    }
    /// Adds what came before and was never seen, because no frame was drawn for it.
    pub fn after(mut self, missed: &Moves) -> Moves {
        for i in 0..2 {
            self.look[i] += missed.look[i];
            self.pan[i] += missed.pan[i];
        }
        self.zoom *= missed.zoom;
        if self.held == 0 && self.flick == [0.0; 2] {
            self.flick = missed.flick;
        }
        if self.tap[2] == 0.0 {
            self.tap = missed.tap;
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Down,
    Move,
    Up,
    /// Taken away by the system: it was no tap.
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Finger,
    Mouse,
    /// A mouse with its right or middle button.
    OtherButton,
}

/// By number, for callers in other languages.
impl From<u32> for Phase {
    fn from(n: u32) -> Self {
        [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel][n.min(3) as usize]
    }
}
impl From<u32> for By {
    fn from(n: u32) -> Self {
        [By::Finger, By::Mouse, By::OtherButton][n.min(2) as usize]
    }
}

/// Distance in points that the thumb moves for full speed.
const REACH: f32 = 52.0;
/// Points that a finger may move while it taps.
const STILL: f32 = 7.0;
/// Milliseconds that a tap may last, and that may pass until the second one.
const TAP: f64 = 450.0;
const TWICE: f64 = 380.0;
/// A finger has less room than a mouse.
const FINGER: f32 = 1.5;
/// How long the drag is that counts as 1 in `Moves`: as the shorter side of the picture, or a little more on an upright screen.
pub fn drag_length(width: f64, height: f64) -> f64 {
    height.min(width * 1.2)
}

/// How fast keys and sticks turn the view, in drags over the picture per second.
const TURN: f32 = 1.3;

struct Finger {
    id: u32,
    by: By,
    thumb: bool,
    from: [f32; 2],
    at: [f32; 2],
    down: f64,
    moved: f64,
    speed: [f32; 2],
    far: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Key {
    Ahead,
    Back,
    Left,
    Right,
    LookLeft,
    LookRight,
    Up,
    Down,
    Run,
}

/// By the place of the key, as browsers name it, so that they lie together on every keyboard.
fn key(code: &str) -> Option<Key> {
    Some(match code {
        "KeyW" | "ArrowUp" => Key::Ahead,
        "KeyS" | "ArrowDown" => Key::Back,
        "KeyA" => Key::Left,
        "KeyD" => Key::Right,
        "ArrowLeft" => Key::LookLeft,
        "ArrowRight" => Key::LookRight,
        "KeyE" => Key::Up,
        "KeyQ" => Key::Down,
        "ShiftLeft" | "ShiftRight" => Key::Run,
        _ => return None,
    })
}

/// Leaves out what a stick tells while nobody touches it, and is finer near the middle.
fn stick(v: [f32; 2]) -> [f32; 2] {
    let v = v.map(|x| if x.is_finite() { x } else { 0.0 });
    let far = v[0].hypot(v[1]);
    if far < 0.15 {
        return [0.0; 2];
    }
    let want = ((far.min(1.0) - 0.15) / 0.85).powf(1.4);
    v.map(|x| x / far * want)
}

/// Collects what the hands do, and tells it once per frame.
pub struct Hands {
    /// Whether a finger in the lower left holds a thumb stick. Only where one can walk.
    pub thumb: bool,
    /// Whether the scene stands still. See `Moves::pause`.
    pub pause: bool,
    size: [f32; 2],
    fingers: Vec<Finger>,
    keys: Vec<(String, Key)>,
    /// Buttons on the screen, and a game controller: left stick, right stick, up or down.
    lift: f32,
    sticks: [[f32; 2]; 2],
    trigger: f32,
    /// How fast keys and sticks turn the view just now.
    turning: [f32; 2],
    tapped: Option<(f64, [f32; 2])>,
    /// What has come together since the last frame.
    next: Moves,
}

impl Hands {
    pub fn new(thumb: bool) -> Self {
        Self {
            thumb,
            pause: false,
            size: [1280.0, 800.0],
            fingers: Vec::new(),
            keys: Vec::new(),
            lift: 0.0,
            sticks: [[0.0; 2]; 2],
            trigger: 0.0,
            turning: [0.0; 2],
            tapped: None,
            next: Moves::default(),
        }
    }

    /// The size of the picture, in the points that `finger` counts in: what the system calls points, dp or CSS pixels.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.size = [width.max(1.0), height.max(1.0)];
    }

    /// The length that counts as 1.
    fn unit(&self) -> f32 {
        drag_length(self.size[0].into(), self.size[1].into()) as f32
    }
    fn place(&self, at: [f32; 2]) -> [f32; 2] {
        [at[0] / self.size[0], at[1] / self.size[1]]
    }

    /// A finger or the mouse, at this place at `now` in milliseconds.
    pub fn finger(&mut self, id: u32, by: By, phase: Phase, at: [f32; 2], now: f64) {
        self.next.at = self.place(at);
        match phase {
            Phase::Down => self.down(id, by, at, now),
            Phase::Move => self.drag(id, at, now),
            Phase::Up => self.up(id, at, now, true),
            Phase::Cancel => self.up(id, at, now, false),
        }
    }

    fn down(&mut self, id: u32, by: By, at: [f32; 2], now: f64) {
        self.fingers.retain(|f| f.id != id);
        // two fingers at once are a pinch, also where the thumb stick would be
        let mut pinch = false;
        for f in &mut self.fingers {
            if f.far < STILL && now - f.down < 150.0 {
                (f.thumb, pinch) = (false, true);
            }
        }
        let [x, y] = self.place(at);
        let free = !pinch && !self.fingers.iter().any(|f| f.thumb);
        let thumb = self.thumb && by == By::Finger && free && x < 0.42 && y > 0.3;
        self.fingers.push(Finger { id, by, thumb, from: at, at, down: now, moved: now, speed: [0.0; 2], far: 0.0 });
    }

    fn drag(&mut self, id: u32, at: [f32; 2], now: f64) {
        let unit = self.unit();
        let Some(i) = self.fingers.iter().position(|f| f.id == id) else { return };
        // two fingers, neither of them on the stick, move and scale the picture between them
        let other = (0..self.fingers.len()).find(|k| *k != i && !self.fingers[*k].thumb).map(|k| self.fingers[k].at);
        let f = &mut self.fingers[i];
        let (was, ms) = (f.at, (now - f.moved).max(1.0) as f32);
        (f.at, f.moved) = (at, now);
        f.far = f.far.max((at[0] - f.from[0]).hypot(at[1] - f.from[1]));
        if f.thumb {
            return;
        }
        let by = [at[0] - was[0], at[1] - was[1]];
        if let Some(other) = other {
            let apart = |p: [f32; 2]| (p[0] - other[0]).hypot(p[1] - other[1]).max(20.0);
            f.speed = [0.0; 2];
            self.next.zoom *= apart(at) / apart(was);
            for (pan, by) in self.next.pan.iter_mut().zip(by) {
                *pan += by * 0.5 / unit;
            }
            self.next.at = self.place([(at[0] + other[0]) * 0.5, (at[1] + other[1]) * 0.5]);
            return;
        }
        if f.far < 4.0 {
            return; // a hand that taps is never quite still
        }
        if f.by == By::OtherButton {
            for (pan, by) in self.next.pan.iter_mut().zip(by) {
                *pan += by / unit;
            }
            return;
        }
        // the picture goes along with the hand, so the view turns the other way
        let far = if f.by == By::Finger { FINGER } else { 1.0 } / unit;
        let look = [-by[0] * far, by[1] * far];
        for k in 0..2 {
            self.next.look[k] += look[k];
            f.speed[k] = f.speed[k] * 0.6 + look[k] / ms * 1000.0 * 0.4;
        }
    }

    fn up(&mut self, id: u32, at: [f32; 2], now: f64, really: bool) {
        let Some(i) = self.fingers.iter().position(|f| f.id == id) else { return };
        let f = self.fingers.remove(i);
        for g in &mut self.fingers {
            // the finger that stays goes on with the view, but it does not tap
            (g.speed, g.far) = ([0.0; 2], g.far.max(STILL));
        }
        if !really {
            return;
        }
        if f.far < STILL && now - f.down < TAP && f.by != By::OtherButton {
            let twice = self.tapped.is_some_and(|(t, p)| now - t < TWICE && (at[0] - p[0]).hypot(at[1] - p[1]) < 30.0);
            self.tapped = (!twice).then_some((now, at));
            let [x, y] = self.place(at);
            self.next.tap = [x, y, if twice { 2.0 } else { 1.0 }];
        } else if !f.thumb && self.fingers.iter().all(|g| g.thumb) && now - f.moved < 60.0 {
            self.next.flick = f.speed;
        }
    }

    /// A key, by its name in browsers. Returns whether it means anything here.
    pub fn key(&mut self, code: &str, down: bool) -> bool {
        let Some(key) = key(code) else { return false };
        self.keys.retain(|(c, _)| c != code);
        if down {
            self.keys.push((code.into(), key));
        }
        true
    }

    /// The wheel or two fingers on a trackpad, in points; down is away.
    pub fn wheel(&mut self, down: f32) {
        if down.is_finite() {
            self.next.zoom *= (-down.clamp(-120.0, 120.0) * 0.0012).exp();
        }
    }
    /// A pinch that the system has already made out.
    pub fn pinch(&mut self, closer: f32) {
        if closer.is_finite() && closer > 0.0 {
            self.next.zoom *= closer.clamp(0.5, 2.0);
        }
    }
    /// The mouse is here, with no button down.
    pub fn hover(&mut self, at: [f32; 2]) {
        self.next.at = self.place(at);
    }
    /// Buttons for up and down on the screen: 1, -1, or 0 when let go.
    pub fn lift(&mut self, by: f32) {
        self.lift = by;
    }
    /// A game controller: both sticks to the right and down, and up or down.
    pub fn sticks(&mut self, left: [f32; 2], right: [f32; 2], rise: f32) {
        (self.sticks, self.trigger) = ([stick(left), stick(right)], rise);
    }
    /// The window is no longer in use: nobody will tell when keys and fingers are let go.
    pub fn let_go(&mut self) {
        self.fingers.clear();
        self.keys.clear();
        (self.lift, self.sticks, self.trigger, self.turning) = (0.0, [[0.0; 2]; 2], 0.0, [0.0; 2]);
        self.next = Moves { at: self.next.at, ..Moves::default() };
    }

    /// Where the thumb stick is, for drawing it: its middle, and how far it is pushed, up to 1.
    pub fn stick(&self) -> Option<([f32; 2], [f32; 2])> {
        let f = self.fingers.iter().find(|f| f.thumb && f.far >= STILL)?;
        let by = [f.at[0] - f.from[0], f.at[1] - f.from[1]];
        let far = by[0].hypot(by[1]).max(REACH);
        Some((f.from, by.map(|v| v / far)))
    }

    /// What has happened since the last call, which is `dt` seconds ago.
    pub fn next(&mut self, dt: f32) -> Moves {
        let mut m = std::mem::take(&mut self.next);
        self.next.at = m.at;
        let key = |k| self.keys.iter().any(|(_, held)| *held == k) as u32 as f32;
        let thumb = self.stick().map_or([0.0; 2], |(_, by)| by);
        let [left, right] = self.sticks;
        m.on = 1;
        m.pause = self.pause as u32;
        m.held = self.fingers.iter().filter(|f| !f.thumb).count() as u32;
        m.walk = [
            (key(Key::Right) - key(Key::Left) + thumb[0] + left[0]).clamp(-1.0, 1.0),
            (key(Key::Ahead) - key(Key::Back) - thumb[1] - left[1]).clamp(-1.0, 1.0),
        ];
        m.rise = (key(Key::Up) - key(Key::Down) + self.lift + self.trigger).clamp(-1.0, 1.0);
        m.run = (key(Key::Run) > 0.0 || thumb[0].hypot(thumb[1]) > 0.97) as u32;
        // keys and sticks turn the view evenly, and set out and stop softly
        let want = [key(Key::LookRight) - key(Key::LookLeft) + right[0], -right[1] * 0.7];
        let share = 1.0 - (-dt.clamp(0.0, 0.1) * 12.0).exp();
        for k in 0..2 {
            self.turning[k] += (want[k].clamp(-1.0, 1.0) - self.turning[k]) * share;
            if self.turning[k].abs() < 1e-3 {
                self.turning[k] = 0.0;
            }
            m.look[k] += self.turning[k] * TURN * dt.clamp(0.0, 0.1);
        }
        for (slot, f) in m.fingers.iter_mut().zip(&self.fingers) {
            let [x, y] = self.place(f.at);
            *slot = [x, y, 1.0];
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use By::*;
    use Phase::*;

    fn hands() -> Hands {
        let mut h = Hands::new(true);
        h.resize(1000.0, 500.0);
        h
    }
    const NEXT: f32 = 1.0 / 60.0;

    #[test]
    fn a_drag_turns_the_view_the_other_way() {
        let mut h = hands();
        h.finger(1, Mouse, Down, [600.0, 200.0], 0.0);
        h.finger(1, Mouse, Move, [700.0, 250.0], 16.0);
        let m = h.next(NEXT);
        assert_eq!((m.look, m.held, m.walk), ([-0.2, 0.1], 1, [0.0; 2]));
        assert_eq!(h.next(NEXT).look, [0.0; 2]);
    }

    #[test]
    fn a_finger_that_lets_go_in_passing_flicks() {
        let mut h = hands();
        h.finger(1, Finger, Down, [800.0, 200.0], 0.0);
        for i in 1..6 {
            h.finger(1, Finger, Move, [800.0 - i as f32 * 10.0, 200.0], i as f64 * 16.0);
        }
        h.finger(1, Finger, Up, [750.0, 200.0], 85.0);
        let m = h.next(NEXT);
        assert!(m.flick[0] > 1.0 && m.flick[1] == 0.0 && m.tap[2] == 0.0, "{m:?}");
        h.finger(1, Finger, Down, [800.0, 200.0], 200.0);
        h.finger(1, Finger, Move, [700.0, 200.0], 216.0);
        h.finger(1, Finger, Up, [700.0, 200.0], 600.0);
        assert_eq!(h.next(NEXT).flick, [0.0; 2]);
    }

    #[test]
    fn the_left_thumb_walks_while_the_right_one_looks() {
        let mut h = hands();
        h.finger(1, Finger, Down, [100.0, 400.0], 0.0);
        h.finger(1, Finger, Move, [100.0, 340.0], 200.0);
        h.finger(2, Finger, Down, [800.0, 200.0], 300.0);
        h.finger(2, Finger, Move, [850.0, 200.0], 316.0);
        let m = h.next(NEXT);
        assert_eq!((m.walk, m.run, m.held, m.zoom), ([0.0, 1.0], 1, 1, 1.0));
        assert!(m.look[0] < 0.0);
        assert_eq!(h.stick(), Some(([100.0, 400.0], [0.0, -1.0])));
        h.finger(1, Finger, Up, [100.0, 340.0], 400.0);
        assert_eq!((h.next(NEXT).walk, h.stick()), ([0.0; 2], None));
    }

    #[test]
    fn without_walking_the_left_thumb_looks_too() {
        let mut h = hands();
        h.thumb = false;
        h.finger(1, Finger, Down, [100.0, 400.0], 0.0);
        h.finger(1, Finger, Move, [150.0, 400.0], 16.0);
        let m = h.next(NEXT);
        assert!(m.walk == [0.0; 2] && m.look[0] < 0.0);
    }

    #[test]
    fn two_fingers_come_closer_and_do_not_tap() {
        let mut h = hands();
        h.finger(1, Finger, Down, [200.0, 400.0], 0.0);
        h.finger(2, Finger, Down, [400.0, 400.0], 60.0);
        h.finger(2, Finger, Move, [600.0, 400.0], 80.0);
        h.finger(2, Finger, Up, [600.0, 400.0], 90.0);
        h.finger(1, Finger, Up, [200.0, 400.0], 95.0);
        let m = h.next(NEXT);
        assert!((m.zoom - 2.0).abs() < 1e-4 && m.pan[0] > 0.0, "{m:?}");
        assert_eq!((m.look, m.walk, m.tap[2], m.flick), ([0.0; 2], [0.0; 2], 0.0, [0.0; 2]));
    }

    #[test]
    fn taps_are_counted() {
        let mut h = hands();
        for (t, times) in [(0.0, 1.0), (200.0, 2.0), (300.0, 1.0), (1500.0, 1.0)] {
            h.finger(1, Mouse, Down, [500.0, 250.0], t);
            h.finger(1, Mouse, Move, [501.0, 250.0], t + 10.0);
            h.finger(1, Mouse, Up, [501.0, 250.0], t + 50.0);
            assert_eq!(h.next(NEXT).tap, [0.501, 0.5, times], "at {t}");
        }
        h.finger(1, Mouse, Down, [500.0, 250.0], 5000.0);
        h.finger(1, Mouse, Cancel, [500.0, 250.0], 5010.0);
        assert_eq!(h.next(NEXT).tap[2], 0.0);
    }

    #[test]
    fn keys_walk_rise_run_and_turn() {
        let mut h = hands();
        for k in ["KeyW", "KeyD", "ShiftLeft", "KeyQ", "ArrowRight"] {
            assert!(h.key(k, true));
        }
        assert!(!h.key("KeyX", true));
        let m = h.next(NEXT);
        assert_eq!((m.walk, m.rise, m.run), ([1.0, 1.0], -1.0, 1));
        assert!(m.look[0] > 0.0);
        // two keys for the same: one may be let go
        h.key("ArrowUp", true);
        h.key("KeyW", false);
        assert_eq!(h.next(NEXT).walk[1], 1.0);
        h.let_go();
        assert!(!h.next(NEXT).busy());
    }

    #[test]
    fn keys_turn_as_far_at_every_frame_rate() {
        let far = |fps: u32| {
            let mut h = hands();
            h.key("ArrowRight", true);
            (0..fps).map(|_| h.next(1.0 / fps as f32).look[0]).sum::<f32>()
        };
        assert!((far(30) - far(120)).abs() < 0.05, "{} and {}", far(30), far(120));
    }

    #[test]
    fn the_middle_of_a_stick_is_quiet() {
        let mut h = hands();
        h.sticks([0.1, -0.08], [0.05, 0.1], 0.0);
        assert!(!h.next(NEXT).busy());
        h.sticks([0.0, -1.0], [1.0, 0.0], 1.0);
        let m = h.next(NEXT);
        assert!(m.walk[1] > 0.99 && m.look[0] > 0.0 && m.rise == 1.0);
    }

    #[test]
    fn nothing_is_lost_when_a_frame_is_left_out() {
        let mut h = hands();
        h.finger(1, Mouse, Down, [500.0, 250.0], 0.0);
        h.finger(1, Mouse, Move, [550.0, 250.0], 16.0);
        h.wheel(-100.0);
        let missed = h.next(NEXT);
        h.finger(1, Mouse, Move, [600.0, 250.0], 32.0);
        let m = h.next(NEXT).after(&missed);
        assert!((m.look[0] + 0.2).abs() < 1e-5 && m.zoom > 1.0);
    }
}
