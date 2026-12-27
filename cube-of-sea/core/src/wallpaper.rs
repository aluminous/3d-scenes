//! The scene as a live wallpaper: settings instead of controls, water that feels how the phone moves, and a yacht that
//! finds its own way. Where the app lets people control it, their hands do what they do on the web page. What the app expects
//! of it is in ../../../wallpaper-app/INTERFACE.md.

mod visitor;

use controls::Moves;
use wgpu::{Device, Queue, TextureFormat, TextureView};

use self::visitor::{Act, Visitor};
use crate::camera::{Camera, HOME, Margins};
use crate::cubes::CUBES;
use crate::math::{ease, mix, random};
use crate::scene::{Keys, Tool};
use crate::work::Job;
use crate::world::{Heading, World};
use crate::{Chip, Quality, Scene};

/// Everything that can change between two pictures.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    /// Seconds since the last one. Exactly 0 on the first one after it was hidden.
    pub dt: f32,
    /// In the order of wallpaper/scene.json: which cube, how rough the sea is, whether the yacht stays at anchor, and how near
    /// it all is.
    pub settings: [f32; 4],
    /// Which home screen it is behind, from 0 for the first one to 1 for the last.
    pub page: f32,
    /// How far the phone is turned, from -1 to 1: right edge down, top edge back.
    pub tilt: [f32; 2],
    /// Where gravity pulls and how hard, shaking included, in units of gravity: to the right, up, and out of the screen.
    pub down: [f32; 3],
    /// Where a finger is, from 0 to 1 from the top left.
    pub touch: Option<[f32; 2]>,
    /// What people do where they can control the scene. They cannot on a home screen, and there `touch` counts instead.
    pub moves: Moves,
}

/// At most, for each quality: in the picture, and in the water and the ground, which take the most work.
const PIXELS: [[f64; 2]; 3] = [[1.0e6, 0.45e6], [1.8e6, 0.9e6], [3.0e6, 1.7e6]];
/// Steps of work on another cube between two pictures.
const STEPS: usize = 4;
/// How fine the water and the ground are worked out, for as long as the pictures come late: at first, and after ever more steps
/// down.
const LEVELS: [f64; 4] = [1.0, 0.86, 0.74, 0.63];
/// Seconds between two pictures that are too many. The app asks for 30 pictures a second or more.
const LATE: f64 = 0.038;
/// Seconds for which the yacht stays where people have taken it before it goes its own way again.
const LEFT_ALONE: f64 = 20.0;

pub struct Wallpaper {
    chip: Chip,
    quality: Quality,
    scene: Scene,
    /// The cube whose sea is as rough as it was asked to be.
    known: Option<usize>,
    /// Size of the picture in points and in pixels, and how fine the water is in it at best.
    size: [f64; 2],
    pixels: [u32; 2],
    share: f64,
    pace: Pace,
    /// How far the view is turned from the usual one.
    turn: [f64; 2],
    finger: Option<Finger>,
    pilot: Pilot,
    /// Whether people can control the scene. Then the view stays as they turned it, and this is how near it was asked to be.
    visited: Option<f64>,
    visitor: Visitor,
}

/// Where a finger came down, where it is now, and since when.
struct Finger {
    from: [f64; 2],
    at: [f64; 2],
    age: f64,
}

fn grade(quality: u32) -> Quality {
    [Quality::Low, Quality::Medium, Quality::High][quality.min(2) as usize]
}
/// An input within its limits, or the usual if it is no number at all.
fn within(v: f32, from: f64, to: f64, usual: f64) -> f64 {
    if v.is_finite() { f64::from(v).clamp(from, to) } else { usual }
}
fn which(cube: f32) -> usize {
    (cube as usize).min(CUBES.len() - 1)
}

impl Wallpaper {
    /// format: of the pictures to draw into. What they get is ready for the screen. quality: 0 to 2.
    pub async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let (quality, chip) = (grade(quality), Chip::new(device, queue, format));
        let scene = Scene::new(chip.clone(), quality, which(first.settings[0]), false).await;
        Wallpaper {
            chip, quality, scene, known: None, size: [1.0; 2], pixels: [1; 2], share: 1.0, pace: Pace::default(),
            turn: [0.0; 2], finger: None, pilot: Pilot::default(), visited: None, visitor: Visitor::default(),
        }
    }

    /// Size of the window in pixels, and pixels to a point. Returns the size to draw at, which may be smaller.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        if self.quality != grade(quality) {
            self.quality = grade(quality);
            self.scene = Job::new(Scene::new(self.chip.clone(), self.quality, self.scene.cube(), false)).finish();
            (self.known, self.finger, self.pace) = (None, None, Pace::default());
            (self.visited, self.visitor) = (None, Visitor::default());
        }
        let [w, h] = [width, height].map(|v| f64::from(v.max(1)));
        self.size = [w, h].map(|v| v / f64::from(density).max(0.1));
        let fits = f64::from(self.chip.device.limits().max_texture_dimension_2d) / w.max(h);
        let [all, water] = PIXELS[self.quality as usize].map(|n| (n / (w * h)).sqrt().min(fits).min(1.0));
        (self.pixels, self.share) = ([w, h].map(|v| (v * all).round().max(1.0) as u32), water / all);
        self.fit();
        self.pixels.into()
    }
    fn fit(&mut self) {
        // On a screen that stands upright the block keeps clear of the clock above it and the icons below it
        let [w, h] = self.size;
        let (side, top, bottom) = if h > w { (0.03 * w, 0.20 * h, 0.12 * h) } else { (0.06 * w, 0.08 * h, 0.12 * h) };
        self.scene.resize([w, h], Margins { left: side, right: side, top, bottom }, self.pixels, self.share * LEVELS[self.pace.level]);
    }

    /// Draws the next picture.
    pub fn frame(&mut self, into: &TextureView, input: &Input) {
        // While another cube is being built that takes the time, and fewer pixels would not bring it any sooner
        let dt = if self.scene.is_late() { 0.0 } else { within(input.dt, 0.0, 0.1, 0.0) };
        if self.pace.watch(dt) {
            self.fit();
        }
        self.update(input);
        self.scene.draw(into);
    }
    /// All of that but the drawing.
    pub fn update(&mut self, input: &Input) {
        let Input { settings: [cube, sea, anchored, near], tilt, down, touch, moves, .. } = *input;
        let (dt, page) = (within(input.dt, 0.0, 0.1, 0.0), within(input.page, 0.0, 1.0, 0.5));
        let (cube, sea, near) = (which(cube), within(sea, 0.0, 1.0, 0.35), within(near, 1.0, 2.0, 1.0));
        let scene = &mut self.scene;
        if dt == 0.0 {
            scene.rest(); // whoever holds the phone may have turned it meanwhile
        }
        scene.choose(cube);
        let mut steps = 0;
        scene.work(false, || {
            steps += 1;
            steps > STEPS
        });
        if scene.sea() != sea {
            scene.set_sea(sea);
        }
        if self.known != Some(scene.cube()) {
            (self.known, self.pilot, self.pace.patience) = (Some(scene.cube()), Pilot::default(), PATIENCE);
            scene.world().set_sea(sea, true); // it has only just come: no need to see the sea get up
        }
        if down.iter().all(|v| v.is_finite()) {
            scene.feel(down.map(f64::from), dt);
        }

        let by_hand = moves.on != 0;
        let touch = touch.filter(|_| !by_hand).map(|at| [0, 1].map(|k| within(at[k], 0.0, 1.0, 0.5) * self.size[k]));
        match (touch, &mut self.finger) {
            (Some(at), None) => {
                scene.press(0, at, Tool::Finger);
                self.finger = Some(Finger { from: at, at, age: 0.0 });
            }
            (Some(at), Some(finger)) => {
                (finger.at, finger.age) = (at, finger.age + dt);
                scene.drag(0, at);
            }
            (None, Some(Finger { from, at, age })) => {
                scene.release(0, *age < 0.5 && (at[0] - from[0]).hypot(at[1] - from[1]) < 10.0);
                self.finger = None;
            }
            (None, None) => {}
        }

        // The view follows the home screens and, a little, the phone, as if the block stood behind its screen
        let tilt = tilt.map(|v| within(v, -1.0, 1.0, 0.0));
        let want = [0.8 * (page - 0.5) - 0.10 * tilt[0], -0.08 * tilt[1]];
        let k = if dt == 0.0 { 1.0 } else { ease(dt, 0.1) };
        let was = self.turn;
        self.turn = [0, 1].map(|i| mix(was[i], want[i], k));
        if let (true, Some(asked)) = (by_hand, self.visited) {
            scene.camera.turn([0, 1].map(|i| self.turn[i] - was[i]));
            if near != asked {
                scene.camera.zoom_to(near);
            }
        } else {
            scene.camera.look([HOME[0] + self.turn[0], HOME[1] + self.turn[1]], near);
        }

        let paused = by_hand && moves.pause != 0;
        if by_hand || self.visited.is_some() {
            let acts = if by_hand { self.visitor.follow(&moves, self.size) } else { self.visitor.leave() };
            for act in acts {
                match act {
                    Act::Press(id, at, tool) => _ = scene.press(id, at, tool),
                    Act::Drag(id, at) => scene.drag(id, at),
                    Act::Release(id, tap) => _ = scene.release(id, tap),
                    Act::Turn(by) => scene.camera.turn(by),
                    Act::Zoom(closer) => scene.camera.zoom(closer),
                }
            }
            // The same as with the keys on the web page
            let [rudder, ahead] = moves.walk.map(|v| within(v, -1.0, 1.0, 0.0));
            scene.keys = Keys { throttle: if ahead < 0.0 { 0.7 * ahead } else { ahead }, rudder, spin: [0.0, within(moves.rise, -1.0, 1.0, 0.0)] };
            scene.pause(paused);
        }
        self.visited = by_hand.then_some(near);

        if anchored < 0.5 {
            self.pilot.steer(scene.world(), if paused { 0.0 } else { dt });
            if by_hand && (moves.walk != [0.0; 2] || scene.world().boat.grab.is_some()) {
                (self.pilot.to, self.pilot.left, scene.world().heading) = (None, LEFT_ALONE, None);
            }
        } else {
            let home = CUBES[scene.cube()].home;
            let world = scene.world();
            (world.heading, world.boat.home) = (None, home);
        }
        scene.update(dt);
        if scene.cube() == cube {
            scene.forget(); // the others only take up room
        }
    }
    /// The number of the cube on show, and what goes on in it.
    pub fn cube(&self) -> usize {
        self.scene.cube()
    }
    pub fn camera(&self) -> &Camera {
        &self.scene.camera
    }
    pub fn world(&mut self) -> &mut World {
        self.scene.world()
    }
}

/// Finds out how fine the water can be for the pictures to come in time: a phone may be slow, or it gets hot. On battery saver,
/// and when it is very hot, the app itself wants fewer pictures. That looks the same from here, but to save some more is as
/// welcome then.
#[derive(Clone, Copy)]
struct Pace {
    /// One of the LEVELS.
    level: usize,
    /// Pictures since it last decided, and how many of them came late.
    all: u32,
    late: u32,
    /// Seconds for which they have come in time, and for how many they have to before it tries more pixels again. Only those on
    /// show count, and that may be few in a day.
    good: f64,
    patience: f64,
}
const PATIENCE: f64 = 10.0;

impl Default for Pace {
    fn default() -> Self {
        Pace { level: 0, all: 0, late: 0, good: 0.0, patience: PATIENCE }
    }
}

impl Pace {
    /// Takes the time since the last picture, or 0 if that tells nothing, as after it was hidden. Returns whether the level is
    /// another one from now on.
    fn watch(&mut self, dt: f64) -> bool {
        if dt == 0.0 {
            (self.all, self.late) = (0, 0);
        } else {
            (self.all, self.late, self.good) = (self.all + 1, self.late + u32::from(dt > LATE), self.good + dt);
        }
        if self.all < 40 {
            return false;
        }
        let (slow, always) = (self.late > self.all / 4, self.late == self.all);
        (self.all, self.late) = (0, 0);
        let level = if slow { (self.level + 1).min(LEVELS.len() - 1) } else { self.level.saturating_sub((self.good > self.patience) as usize) };
        if level > self.level {
            self.patience = (2.0 * self.patience).min(240.0); // that was too much: wait longer before trying it again
        } else if always {
            self.patience = PATIENCE; // not even the fewest pixels help: the app wants fewer pictures, and that may end any time
        }
        if slow || level != self.level {
            self.good = 0.0;
        }
        std::mem::replace(&mut self.level, level) != level
    }
}

/// Takes the yacht somewhere else now and then.
struct Pilot {
    to: Option<[f64; 2]>,
    /// Time left to get there, or to lie at anchor.
    left: f64,
}

impl Default for Pilot {
    fn default() -> Self {
        Pilot { to: None, left: 12.0 } // it has only just come in
    }
}

impl Pilot {
    fn steer(&mut self, world: &mut World, dt: f64) {
        self.left -= dt;
        let at = [world.boat.pos.x, world.boat.pos.z];
        let way = |to: [f64; 2]| {
            let d = [to[0] - at[0], to[1] - at[1]];
            (d, d[0].hypot(d[1]))
        };
        if world.boat.grab.is_some() {
            (self.to, self.left) = (None, 6.0);
        }
        if self.to.is_some_and(|to| self.left < 0.0 || way(to).1 < 1.2) {
            (self.to, self.left) = (None, 6.0 + 14.0 * random());
        }
        if self.to.is_none() && self.left < 0.0 {
            let to = [0; 2].map(|_| 7.4 * (random() - 0.5));
            if way(to).1 > 2.8 && is_open(world, at, to) {
                (self.to, self.left, world.boat.home) = (Some(to), 14.0, to);
            }
        }
        world.heading = self.to.map(|to| {
            let (d, far) = way(to);
            Heading { dir: d.map(|v| v / far.max(1e-9)), power: 0.45 }
        });
    }
}

/// Whether the yacht can go straight there.
fn is_open(world: &World, from: [f64; 2], to: [f64; 2]) -> bool {
    let d = [to[0] - from[0], to[1] - from[1]];
    let far = d[0].hypot(d[1]);
    let deep = |along: f64, across: f64| {
        let [x, z] = [from[0] + d[0] * along - d[1] / far * across, from[1] + d[1] * along + d[0] / far * across];
        x.abs().max(z.abs()) < 4.6 && (world.ground)(x, z) < -1.0 && !world.life.as_ref().is_some_and(|life| life.bars(x, z))
    };
    (1..=9).all(|i| [-0.9, 0.0, 0.9].iter().all(|across| deep(i as f64 / 8.0, *across)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lets it watch for some minutes. need: seconds that a picture takes at a level. least: seconds that the app wants between
    /// two of them. Returns how often the level changed.
    fn watch(pace: &mut Pace, minutes: f64, least: f64, need: impl Fn(f64) -> f64) -> usize {
        let (mut time, mut changes) = (0.0, 0);
        while time < 60.0 * minutes {
            let dt = need(LEVELS[pace.level]).max(least).min(0.1);
            changes += usize::from(pace.watch(dt));
            time += dt;
        }
        changes
    }

    #[test]
    fn a_fast_phone_keeps_all_pixels() {
        let mut pace = Pace::default();
        assert_eq!(watch(&mut pace, 10.0, 1.0 / 30.0, |_| 0.030), 0);
        assert_eq!(watch(&mut pace, 10.0, 1.0 / 60.0, |_| 0.025), 0);
    }

    #[test]
    fn a_slow_phone_settles() {
        let slow = |level: f64| 0.015 + 0.036 * level * level; // in time from the third level on
        let mut pace = Pace::default();
        watch(&mut pace, 1.0, 1.0 / 30.0, slow);
        assert_eq!(pace.level, 2);
        let changes = watch(&mut pace, 60.0, 1.0 / 30.0, slow);
        assert!(changes <= 40, "{changes} changes in an hour");
        // It has cooled down
        watch(&mut pace, 9.0, 1.0 / 30.0, |_| 0.020);
        assert_eq!(pace.level, 0);
    }

    #[test]
    fn battery_saver_comes_and_goes() {
        let mut pace = Pace::default();
        for _ in 0..5 {
            assert_eq!(watch(&mut pace, 1.0, 1.0 / 20.0, |_| 0.020), LEVELS.len() - 1);
            watch(&mut pace, 1.0, 1.0 / 30.0, |_| 0.020);
            assert_eq!(pace.level, 0);
        }
    }

    #[test]
    fn hiccups_do_not_count() {
        let mut pace = Pace::default();
        for i in 0..100_000 {
            let dt = if i % 200 == 0 { 0.0 } else if i % 8 == 1 { 0.1 } else { 1.0 / 30.0 };
            assert!(!pace.watch(dt));
        }
    }
}
