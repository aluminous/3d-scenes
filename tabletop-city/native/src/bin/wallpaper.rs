//! Draws the wallpaper as the app would, without a phone:
//!
//!     wallpaper OUT.png key=value ...
//!
//! The keys, all of them optional: `size=1080x2400  density=2.625  quality=2  hour=12  page=0.5  tilt=0/0
//! settings=0/0/0/0/0.4  before=0/0/0/0/0.4  frames=40  rays=0  baked=0  gsr2=0`. So many frames pass, a thirtieth of
//! a second each, before the picture is taken. Until half of them have passed, the settings are those of `before`, `page` and
//! `tilt` are in the middle; with `hour=12/22` it is noon until then. `rays=1` traces rays, if the graphics card can,
//! and `baked=1` only bakes light; `gsr2=1` lets GSR 2 put the pictures together.

use std::time::Instant;

use native::*;
use tabletop_city::rays::Traced;
use tabletop_city::wallpaper::{Input, Wallpaper};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (path, keys) = args.split_first().expect("where should the picture go?");
    let text = |name: &str| keys.iter().filter_map(|a| a.split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v);
    let list = |name: &str, default: &[f32]| -> Vec<f32> {
        text(name).map_or(default.to_vec(), |v| v.split(['/', 'x']).map(|v| v.parse().expect("a number")).collect())
    };
    let one = |name, default| list(name, &[default])[0];
    let size = list("size", &[1080.0, 2400.0]);
    let (quality, frames) = (one("quality", 2.0) as u32, one("frames", 40.0) as usize);
    let settings = list("settings", &[0.0, 0.0, 0.0, 0.0, 0.4]);
    let before = list("before", &settings);
    let (page, tilt) = (one("page", 0.5), list("tilt", &[0.0, 0.0]));
    let hour = list("hour", &[12.0]);
    let gsr2 = one("gsr2", 0.0) > 0.5;
    let mut input = Input {
        dt: 0.0,
        hour: hour[0],
        settings: &before,
        page: 0.5,
        tilt: [0.0; 2],
        gsr2,
        metalfx: false,
        traced: if one("baked", 0.0) > 0.5 { Traced::BAKED } else { Traced::ALL },
        moves: Default::default(),
    };

    let (gpu, card) = open(one("rays", 0.0) + one("baked", 0.0) > 0.5);
    let start = Instant::now();
    let mut wallpaper = Wallpaper::new(gpu.device.clone(), gpu.queue.clone(), FORMAT, quality, &input);
    wait(&gpu.device);
    let ready = start.elapsed().as_secs_f64();
    let (w, h) = wallpaper.resize(size[0] as u32, size[1] as u32, one("density", 2.625), quality);
    let target = canvas(&gpu.device, [w, h]);
    let view = target.create_view(&Default::default());
    let start = Instant::now();
    for i in 0..frames.max(1) {
        if i > frames / 2 {
            (input.settings, input.page, input.tilt) = (&settings, page, [tilt[0], tilt[1]]);
            input.hour = hour[hour.len() - 1];
        }
        wallpaper.frame(&view, &input);
        wait(&gpu.device);
        input.dt = 1.0 / 30.0;
    }
    let each = start.elapsed().as_secs_f64() * 1e3 / frames.max(1) as f64;
    save(path, &gpu, &target);
    println!("{card}: ready after {ready:.1} s, {w} x {h}, {each:.0} ms for each of {frames} frames");
}
