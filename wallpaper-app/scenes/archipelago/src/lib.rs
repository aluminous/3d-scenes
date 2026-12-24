#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use archipelago::{Gpu, Scene, State};

struct Archipelago(Scene);

// the order of wallpaper/scene.json
fn squalls(i: &Input) -> usize { i.settings[0] as usize }
fn cover(i: &Input) -> f64 { i.settings[1] as f64 }
fn seed(i: &Input) -> u32 { [7, 21, 42, 77][(i.settings[2] as usize).min(3)] }
/// Changing home screens looks to the side, and so, a little, does turning the phone.
fn yaw(i: &Input) -> f64 { (i.page as f64 - 0.5) * 0.5 + i.tilt[0] as f64 * 0.12 }

impl Core for Archipelago {
    async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, i: &Input) -> Self {
        let state = State { hour: i.hour as f64, squalls: squalls(i), cover: cover(i), seed: seed(i), yaw: yaw(i), ..Default::default() };
        let dice = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.subsec_nanos().max(1));
        Archipelago(Scene::new(Gpu::new(device, queue), state, quality as usize, format, dice).await)
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let d = density as f64;
        self.0.set_level(quality as usize);
        self.0.thrift = quality == 0; // clouds every other frame: a little softer while things move, and much less work
        self.0.resize(width as f64 / d, height as f64 / d, d).into()
    }
    fn frame(&mut self, target: &wgpu::TextureView, i: &Input) {
        let s = &mut self.0;
        if s.s.seed != seed(i) {
            s.s.seed = seed(i);
            pollster::block_on(s.build_land());
            s.restart();
        } else if i.dt == 0.0 && s.s.t > 2e4 { s.restart(); } // after hours of flying, back to the start while nobody has looked
        (s.s.hour, s.s.squalls, s.s.cover, s.s.yaw) = (i.hour as f64, squalls(i), cover(i), yaw(i));
        s.render(target, i.dt as f64);
    }
}
export_scene!(Archipelago);
