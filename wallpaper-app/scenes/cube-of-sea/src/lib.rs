#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use cube_of_sea::{camera::Margins, scene::Tool, Quality, Scene};
use std::time::{Duration, Instant};
use wgpu::*;

struct Sea { scene: Scene, points: [f64; 2], finger: Option<Finger> }
/// Where it came down, how long ago, and whether it has stayed there: then it is a tap, which pokes animals.
struct Finger { from: [f64; 2], age: f64, still: bool }

/// The most pixels to draw at each quality. The display stretches the picture to fit.
const PIXELS: [f64; 3] = [0.6e6, 1.1e6, 2.1e6];

// the order of wallpaper/scene.json
fn cube(i: &Input) -> usize { i.settings[0] as usize }
fn waves(i: &Input) -> f64 { i.settings[1] as f64 }
fn stirs(i: &Input) -> bool { i.settings[2] < 0.5 }

impl Core for Sea {
    const FIXED_QUALITY: bool = true;

    async fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, i: &Input) -> Self {
        let quality = [Quality::Low, Quality::Medium, Quality::High][quality.min(2) as usize];
        let mut scene = Scene::new(device, queue, format, quality, cube(i), false).await;
        scene.set_sea(waves(i));
        Sea { scene, points: [1.0; 2], finger: None }
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (w, h) = (width.max(1) as f64, height.max(1) as f64);
        let k = (PIXELS[quality.min(2) as usize] / (w * h)).sqrt().min(1.0);
        let size = [(w * k).round().max(2.0) as u32, (h * k).round().max(2.0) as u32];
        self.points = [w / density as f64, h / density as f64];
        // clear of the clock above and the icons below
        self.scene.resize(self.points, Margins { left: 0.0, right: 0.0, top: self.points[1] * 0.12, bottom: self.points[1] * 0.12 }, size);
        size.into()
    }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        let (s, dt) = (&mut self.scene, i.dt as f64);
        s.choose(cube(i));
        if s.is_late() {
            // the next cube is made a little at a time, while this one plays on
            let start = Instant::now();
            s.work(false, || start.elapsed() > Duration::from_millis(8));
        } else if s.cube() == cube(i) { s.forget(); }
        if (s.sea() - waves(i)).abs() > 1e-6 { s.set_sea(waves(i)); }
        s.feel(i.down.map(f64::from), dt);

        let at = [i.touch[0] as f64 * self.points[0], i.touch[1] as f64 * self.points[1]];
        let down = i.touch[2] > 0.0 && stirs(i);
        match &mut self.finger {
            None if down => {
                s.press(0, at, Tool::Finger);
                self.finger = Some(Finger { from: at, age: 0.0, still: true });
            }
            Some(f) if down => {
                f.age += dt;
                f.still &= (at[0] - f.from[0]).hypot(at[1] - f.from[1]) < 10.0;
                s.drag(0, at);
            }
            Some(f) => {
                s.release(0, f.still && f.age < 0.35);
                self.finger = None;
            }
            None => {}
        }
        s.update(dt);
        s.draw(target);
    }
}
export_scene!(Sea);
