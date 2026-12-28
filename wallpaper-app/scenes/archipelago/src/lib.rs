#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::HDR, Core, Input};
use archipelago::{Gpu, Scene, State};

struct Archipelago { scene: Scene, pace: Pace, quality: u32, view: [f64; 3],
    /// How far a hand has turned the view, without what the page and the tilt add.
    turned: f64 }

// the order of wallpaper/scene.json
fn squalls(i: &Input) -> usize { i.settings[0] as usize }
fn cover(i: &Input) -> f64 { i.settings[1] as f64 }
fn seed(i: &Input) -> u32 { [7, 21, 42, 77][(i.settings[2] as usize).min(3)] }
/// Changing home screens looks to the side, and so, a little, does turning the phone.
fn yaw(i: &Input) -> f64 { (i.page as f64 - 0.5) * 0.5 + i.tilt[0] as f64 * 0.12 }

impl Core for Archipelago {
    const EXTRAS: u32 = HDR;
    async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, i: &Input) -> Self {
        let state = State { hour: i.hour as f64, squalls: squalls(i), cover: cover(i), seed: seed(i), yaw: yaw(i), ..Default::default() };
        let dice = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos().max(1));
        let scene = Scene::new(Gpu::new(device, queue), state, quality as usize, format, dice).await;
        Archipelago { scene, pace: Pace::default(), quality, view: [1.0; 3], turned: 0.0 }
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let d = density as f64;
        if quality != self.quality { (self.quality, self.pace) = (quality, Pace::default()); }
        self.view = [width as f64 / d, height as f64 / d, d];
        self.scene.set_level(quality as usize);
        self.fit().into()
    }
    fn frame(&mut self, target: &wgpu::TextureView, i: &Input) {
        if self.pace.feel(i.dt as f64) { self.fit(); }
        let s = &mut self.scene;
        if s.s.seed != seed(i) {
            s.s.seed = seed(i);
            pollster::block_on(s.build_land());
            s.restart();
        } else if i.dt == 0.0 && (s.s.t > 2e4 || s.s.cx.hypot(s.s.cz) > 2e3) { s.restart(); } // after hours of flying, or a long way by hand, back to the start while nobody has looked
        s.s.yaw = self.turned;
        // the length of a drag of 1, in points, as controls/src/hands.rs measures it
        if i.moves.on > 0 { s.s.follow(&i.moves, self.view[1].min(self.view[0] * 1.2), i.dt as f64); } else { s.s.let_go(); }
        self.turned = s.s.yaw;
        s.paused = i.moves.on > 0 && i.moves.pause > 0;
        (s.s.hour, s.s.squalls, s.s.cover, s.s.yaw) = (i.hour as f64, squalls(i), cover(i), self.turned + yaw(i));
        s.render(target, i.dt as f64);
    }
}
impl Archipelago {
    /// Low detail starts one step down, as it draws the clouds every other frame anyway.
    fn fit(&mut self) -> [u32; 2] {
        let down = self.pace.down + (self.quality == 0) as usize;
        self.scene.thrift = down > 0; // clouds every other frame: a little softer while things move, and much less work
        self.scene.share = SHARE[down.min(SHARE.len() - 1)];
        let [w, h, d] = self.view;
        self.scene.resize(w, h, d)
    }
}
export_scene!(Archipelago);

/// How sharp the picture is with each step down. The first one only saves on the clouds.
const SHARE: [f64; 5] = [1.0, 1.0, 0.85, 0.72, 0.61];
const STEPS: usize = 3;
/// Seconds between two frames that are too many, and few enough to try more. The app asks for 30 frames a second or 60, and for 20 when it has to save power.
const SLOW: f64 = 0.038;
const FINE: f64 = 0.035;

/// Finds out how much the phone can draw in time, as brutalist-city does. A slow or hot one gets less to do, and more again once it has time to spare.
#[derive(Debug)]
struct Pace {
    down: usize,
    /// Seconds between two frames as of late, for how many they have been watched, and how many since the last step.
    usual: f64, watched: f64, since: f64,
    /// Seconds to wait before a step up, and whether the last step was one.
    patience: f64, tried: bool,
}
impl Default for Pace { fn default() -> Self { Pace { down: 0, usual: FINE, watched: 0.0, since: 0.0, patience: 15.0, tried: false } } }
impl Pace {
    /// Takes in the seconds since the last frame, 0 if nobody was looking. Returns whether there is a step to take.
    fn feel(&mut self, dt: f64) -> bool {
        if dt <= 0.0 { (self.usual, self.watched) = (FINE, 0.0); return false; }
        self.usual += (dt.min(0.1) - self.usual) * 0.06;
        self.watched += dt;
        self.since += dt;
        if self.watched < 2.0 { return false; }
        if self.usual > SLOW && self.down < STEPS {
            self.down += 1;
            if self.tried { self.patience = (self.patience * 2.0).min(900.0); } // it has just been tried in vain
            self.tried = false;
        } else if self.usual < FINE && self.down > 0 && self.since > self.patience {
            self.down -= 1;
            self.tried = true;
        } else { return false; }
        (self.usual, self.watched, self.since) = (FINE, 0.0, 0.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Plays for some seconds on a phone that needs `whole` seconds for a frame with everything. Returns how many steps were taken.
    fn play(p: &mut Pace, seconds: f64, whole: f64) -> usize {
        let (mut t, mut steps) = (0.0, 0);
        while t < seconds {
            let dt = (whole * [1.0, 0.8, 0.62, 0.48][p.down]).max(1.0 / 30.0);
            steps += p.feel(dt) as usize;
            t += dt;
        }
        steps
    }
    #[test]
    fn a_slow_phone_gets_less_to_do() {
        let mut p = Pace::default();
        assert_eq!(play(&mut p, 600.0, 0.030), 0, "a quick one draws it all");
        assert_eq!((play(&mut p, 12.0, 0.050), p.down), (2, 2));
        let tries = play(&mut p, 1800.0, 0.050);
        assert!(tries <= 16 && p.down <= 2, "{tries} steps in half an hour");
        play(&mut p, 1800.0, 0.020);
        assert_eq!(p.down, 0, "all again once it has cooled down");
        play(&mut p, 60.0, 0.5);
        assert_eq!(p.down, STEPS);
    }
    #[test]
    fn what_nobody_sees_does_not_count() {
        let mut p = Pace::default();
        for _ in 0..100 { assert!(!p.feel(0.0)); play(&mut p, 1.5, 0.2); }
        assert_eq!(p.down, 0);
    }
}
