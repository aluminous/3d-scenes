#[path = "../../../adapter/adapter.rs"]
#[macro_use]
mod adapter;

use adapter::{Core, Input};
use unfinished_city_core::stage::{Fit, Stage, Stick};
use wgpu::*;

struct City { stage: Stage, sheet: usize, page: f32 }

/// The most pixels to draw at each quality, and how readily small things are left out.
const PIXELS: [f64; 3] = [0.8e6, 1.5e6, 2.6e6];
const SPARE: [f64; 3] = [2.0, 1.5, 1.2];

// the order of wallpaper/scene.json
fn sheet(i: &Input) -> usize { i.settings[0] as usize }
fn turns(i: &Input) -> bool { i.settings[1] < 0.5 }
fn black(i: &Input) -> bool {
    match i.settings[2] as u32 { 0 => false, 1 => !(6.5..19.0).contains(&i.hour), _ => true }
}
fn flips(i: &Input) -> bool { i.settings[3] > 0.5 }
fn border(i: &Input) -> bool { i.settings[4] < 0.5 }

fn set(s: &mut Stage, i: &Input) {
    s.set_night(black(i));
    s.set_border(border(i));
    s.boils = flips(i);
    if !turns(i) { s.touch(); } // a sheet stays for as long as someone is busy with it
}

impl Core for City {
    async fn new(device: Device, queue: Queue, format: TextureFormat, _: u32, i: &Input) -> Self {
        let mut stage = Stage::new(device, queue, format, sheet(i), false);
        set(&mut stage, i);
        City { stage, sheet: sheet(i), page: 0.5 }
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let (w, h, q) = (width.max(2) as f64, height.max(2) as f64, quality.min(2) as usize);
        let k = (PIXELS[q] / (w * h)).sqrt().min(1.0);
        let size = [w, h].map(|x| (x * k).round().max(2.0) as u32);
        // clear of the phone's own bars
        self.stage.resize(Fit { size, px: density as f64 * k * 0.82, margin: [13.0, 40.0, 13.0, 52.0], spare: SPARE[q] });
        size.into()
    }
    fn lasts(i: &Input) -> f32 { if flips(i) { 0.08 } else { 0.0 } }
    fn frame(&mut self, target: &TextureView, i: &Input) {
        let s = &mut self.stage;
        set(s, i);
        if sheet(i) != self.sheet { self.sheet = sheet(i); s.turn_to(self.sheet); }
        // changing home screens turns the head; the sheets that fly turn it back by themselves
        if i.page != self.page {
            self.page = i.page;
            let want = (0.5 - i.page as f64) * 0.5;
            s.look(want - s.state().yaw, 0.0);
        }
        s.step(i.dt as f64, &Stick::default());
        s.draw(target);
    }
}
export_scene!(City);
