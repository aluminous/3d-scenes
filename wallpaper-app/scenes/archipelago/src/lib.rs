#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{abi::HDR, Core, Input};
use archipelago::{Gpu, Scene, State};

struct Archipelago { scene: Scene, view: [f64; 2],
    /// How far a hand has turned the view, without what the page and the tilt add.
    turned: f64 }

controls::settings!(Setting: squalls, clouds, cloud_height, islands);
fn squalls(i: &Input) -> usize { i.settings[Setting::squalls as usize] as usize }
fn cover(i: &Input) -> f64 { i.settings[Setting::clouds as usize] as f64 }
/// From the sea to the base of the clouds, in km.
fn base(i: &Input) -> f64 { i.settings[Setting::cloud_height as usize] as f64 }
fn seed(i: &Input) -> u32 { [7, 21, 42, 77][(i.settings[Setting::islands as usize] as usize).min(3)] }
/// Changing home screens looks to the side, and so, a little, does turning the phone.
fn yaw(i: &Input) -> f64 { (i.page as f64 - 0.5) * 0.5 + i.tilt[0] as f64 * 0.12 }

impl Core for Archipelago {
    const EXTRAS: u32 = HDR;
    async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, i: &Input) -> Self {
        let mut state = State { hour: i.hour as f64, squalls: squalls(i), cover: cover(i), seed: seed(i), yaw: yaw(i), ..Default::default() };
        state.raise_clouds(base(i));
        let dice = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos().max(1));
        let scene = Scene::new(Gpu::new(device, queue), state, quality as usize, format, dice).await;
        Archipelago { scene, view: [1.0; 2], turned: 0.0 }
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let d = density as f64;
        self.view = [width as f64 / d, height as f64 / d];
        self.scene.set_level(quality as usize);
        self.scene.thrift = quality == 0; // clouds every other frame: a little softer while things move, and much less work
        self.scene.resize(self.view[0], self.view[1], d).into()
    }
    fn scale(&mut self, share: f32, native: bool) -> (u32, u32) { self.scene.scale(share as f64, native).into() }
    fn frame(&mut self, target: &wgpu::TextureView, i: &Input) {
        let s = &mut self.scene;
        if s.s.seed != seed(i) {
            s.s.seed = seed(i);
            pollster::block_on(s.build_land());
            s.restart();
        } else if i.dt == 0.0 && (s.s.t > 2e4 || s.s.cx.hypot(s.s.cz) > 2e3) { s.restart(); } // after hours of flying, or a long way by hand, back to the start while nobody has looked
        s.s.yaw = self.turned;
        // the length of a drag of 1, in points, as controls/src/hands.rs measures it
        if i.moves.on > 0 { s.s.follow(&i.moves, controls::drag_length(self.view[0], self.view[1]), i.dt as f64); } else { s.s.let_go(); }
        self.turned = s.s.yaw;
        s.s.raise_clouds(base(i));
        s.paused = i.moves.on > 0 && i.moves.pause > 0;
        (s.s.hour, s.s.squalls, s.s.cover, s.s.yaw) = (i.hour as f64, squalls(i), cover(i), self.turned + yaw(i));
        s.render(target, i.dt as f64);
    }
}
export_scene!(Archipelago);

#[cfg(test)]
mod tests {
    #[test]
    fn settings_are_those_of_the_file() { assert_eq!(super::Setting::IDS, controls::setting_ids(include_str!("../../../../archipelago/wallpaper/scene.json"))); }
}
