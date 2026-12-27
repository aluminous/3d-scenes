//! Runs the scene as the wallpaper app does.
//!
//!     wallpaper check                                 odd sizes, hours and settings; stops at the first graphics error
//!     wallpaper OUT.png [key=value ...]               a picture
//!
//! The keys: size=1080x1920, density=2.6, quality=2, hour=12, place=0, wind=0.5, page=0.5, tilt=0/0, seconds=0, rate=10.
//! `seconds`: how long to go on before the picture is taken, with `rate` frames a second. What a hand does in each of these frames:
//! look=0/0 and walk=0/0 (both right, then up or ahead), rise=0, zoom=1, run=0, pause=0.
use native::*;
use std::collections::HashMap;
use wgpu::Texture;
use windy_hill::wallpaper::{Input, Moves, Wallpaper};
use windy_hill::Gpu;

struct Phone {
    gpu: Gpu,
    wallpaper: Wallpaper,
    screen: Texture,
}

impl Phone {
    fn new(quality: u32, first: &Input) -> Self {
        let (gpu, _) = pollster::block_on(open());
        let wallpaper = Wallpaper::new(gpu.device.clone(), gpu.queue.clone(), FORMAT, quality, first);
        let screen = canvas(&gpu.device, [1, 1]);
        Self { gpu, wallpaper, screen }
    }

    fn resize(&mut self, [w, h]: [u32; 2], density: f32, quality: u32) -> [u32; 2] {
        let (w, h) = self.wallpaper.resize(w, h, density, quality);
        self.screen = canvas(&self.gpu.device, [w, h]);
        [w, h]
    }

    fn frame(&mut self, input: &Input) {
        self.wallpaper.frame(&self.screen.create_view(&Default::default()), input);
        wait(&self.gpu.device);
    }
}

const USUAL: Input = Input { dt: 0., hour: 12., settings: &[], page: 0.5, tilt: [0.; 2], touch: None, moves: None };

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((a, _)) if a == "check" => check(),
        Some((out, keys)) => picture(out, keys),
        None => panic!("what should be drawn?"),
    }
}

fn picture(out: &str, keys: &[String]) {
    let keys: HashMap<&str, &str> = keys.iter().map(|a| a.split_once('=').expect("key=value")).collect();
    let number = |name: &str, default: f32| keys.get(name).map_or(default, |v| v.parse().expect("a number"));
    let pair = |name: &str, between: char, default: [f32; 2]| {
        keys.get(name).map_or(default, |v| {
            let (a, b) = v.split_once(between).expect("two numbers");
            [a, b].map(|v| v.parse().expect("a number"))
        })
    };
    let settings = [number("place", 0.), number("wind", 0.5)];
    let tilt = pair("tilt", '/', [0.; 2]);
    let input = Input { hour: number("hour", 12.), settings: &settings, page: number("page", 0.5), tilt, ..USUAL };
    let quality = number("quality", 2.) as u32;
    let mut phone = Phone::new(quality, &input);
    phone.resize(pair("size", 'x', [1080., 1920.]).map(|n| n as u32), number("density", 2.6), quality);
    phone.frame(&input);
    let rate = number("rate", 10.);
    let moves = Moves {
        on: 1,
        look: pair("look", '/', [0.; 2]),
        walk: pair("walk", '/', [0.; 2]),
        rise: number("rise", 0.),
        zoom: number("zoom", 1.),
        run: number("run", 0.) as u32,
        pause: number("pause", 0.) as u32,
        ..Moves::default()
    };
    let moves = (moves.busy() || moves.pause > 0).then_some(&moves);
    for _ in 0..(number("seconds", 0.) * rate).round() as usize {
        phone.frame(&Input { dt: 1. / rate, moves, ..input });
    }
    save(out, &phone.gpu, &phone.screen);
}

/// Everything an app may do that a scene does not expect.
fn check() {
    let mut phone = Phone::new(0, &Input { hour: f32::NAN, settings: &[99., f32::NAN, -5.], ..USUAL });
    // the first frame may come before the first size
    phone.screen = canvas(&phone.gpu.device, [16, 16]);
    phone.frame(&USUAL);
    let odd = [
        ([0, 0], 0., 0),
        ([1, 1], 1., 0),
        ([1, 400], 3., 1),
        ([400, 1], f32::NAN, 1),
        ([33, 47], 1.3, 2),
        ([20000, 60], 1., 0),
        ([240, 320], 2., 0),
    ];
    for (size, density, quality) in odd {
        let drawn = phone.resize(size, density, quality);
        phone.frame(&USUAL);
        println!("{size:?} at {density} and quality {quality}: drawn at {drawn:?}");
    }
    for (i, hour) in [0., 24., -3., 1e9, f32::NAN, f32::INFINITY, 18.5, 3.].into_iter().enumerate() {
        phone.frame(&Input { hour, dt: 0.1, touch: Some([i as f32 * 0.3 - 0.5, 0.7]), ..USUAL });
    }
    println!("hours: fine");
    for place in [-1, 5, 6, 8, 9, 10, 11, 1000] {
        for dt in [0., 9., f32::NAN] {
            let wind = place as f32 * 0.3 - 0.5;
            let settings = [place as f32, wind, wind];
            let touch = (dt == 0.).then_some([f32::NAN, 0.5]);
            phone.frame(&Input { dt, settings: &settings, page: wind, tilt: [wind, -9.], touch, ..USUAL });
        }
    }
    println!("settings: fine");
    let wild = Moves { on: 1, held: 1, look: [9., -9.], walk: [1., -1.], rise: 1., zoom: 50., ..Moves::default() };
    let odd = Moves { flick: [-80., 3.], fingers: [[f32::NAN, 2., 1.]; 2], run: 1, rise: -1., pause: 1, ..wild };
    for place in [0, 6, 9, 10] {
        for (dt, moves) in [(0., Some(&wild)), (0.1, Some(&odd)), (9., Some(&wild)), (0.1, None), (0., Some(&odd))] {
            phone.frame(&Input { dt, settings: &[place as f32], moves, ..USUAL });
        }
    }
    println!("hands: fine");
}
