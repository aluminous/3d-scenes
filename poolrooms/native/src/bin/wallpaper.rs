//! Runs the scene as the wallpaper app does.
//!
//!     wallpaper check                                 odd sizes, settings and hands; stops at the first graphics error
//!     wallpaper OUT.png [key=value ...]               a picture
//!
//! The keys: size=1080x1920, density=2.6, quality=2, hour=12 (for where it begins), show=0, every=40, light=0, waves=0.4, haze=0.4,
//! page=0.5, tilt=0/0, seconds=0, rate=10, share=1 and native=0 (what `scale` is told).
//! `seconds`: how long to go on before the picture is taken, with `rate` frames a second. What a hand does in each of these frames:
//! look=0/0 and walk=0/0 (both right, then up or ahead), zoom=1, run=0, pause=0.
use native::*;
use poolrooms::gpu::Gpu;
use poolrooms::wallpaper::{Input, Moves, Wallpaper};
use std::collections::HashMap;
use wgpu::Texture;

struct Phone {
    gpu: Gpu,
    wallpaper: Wallpaper,
    screen: Texture,
}

impl Phone {
    fn new(quality: u32, first: &Input) -> Self {
        let (gpu, _) = open();
        let wallpaper = Wallpaper::new(gpu.device.clone(), gpu.queue.clone(), FORMAT, quality, first);
        let screen = canvas(&gpu.device, [1, 1]);
        Self { gpu, wallpaper, screen }
    }
    /// The same scene made again, with another quality.
    fn again(&mut self, quality: u32, first: &Input) {
        let (device, queue) = (self.gpu.device.clone(), self.gpu.queue.clone());
        self.wallpaper = Wallpaper::again(device, queue, FORMAT, quality, first, self.wallpaper.leave());
    }

    fn resize(&mut self, [w, h]: [u32; 2], density: f32) -> [u32; 2] {
        let size = self.wallpaper.resize(w, h, density);
        self.fit(size)
    }
    fn scale(&mut self, share: f32, native: bool) -> [u32; 2] {
        let size = self.wallpaper.scale(share, native);
        self.fit(size)
    }
    fn fit(&mut self, (w, h): (u32, u32)) -> [u32; 2] {
        self.screen = canvas(&self.gpu.device, [w, h]);
        [w, h]
    }

    fn frame(&mut self, input: &Input) {
        self.wallpaper.frame(&self.screen.create_view(&Default::default()), input);
        wait(&self.gpu.device);
    }
    /// How bright the picture is, from 0 to 1.
    fn bright(&self) -> f64 {
        let all = pixels(&self.gpu, &self.screen);
        let sum: f64 = all.chunks(4).flat_map(|p| &p[..3]).map(|v| f64::from(*v)).sum();
        sum / (all.len() / 4 * 3 * 255) as f64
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
    let settings =
        [("show", 0.), ("every", 40.), ("light", 0.), ("waves", 0.4), ("haze", 0.4)].map(|(n, v)| number(n, v));
    let tilt = pair("tilt", '/', [0.; 2]);
    let input = Input { hour: number("hour", 12.), settings: &settings, page: number("page", 0.5), tilt, ..USUAL };
    let mut phone = Phone::new(number("quality", 2.) as u32, &input);
    phone.resize(pair("size", 'x', [1080., 1920.]).map(|n| n as u32), number("density", 2.6));
    phone.scale(number("share", 1.), number("native", 0.) > 0.);
    phone.frame(&input);
    let rate = number("rate", 10.);
    let moves = Moves {
        on: 1,
        look: pair("look", '/', [0.; 2]),
        walk: pair("walk", '/', [0.; 2]),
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
    println!("{out}: {}", phone.wallpaper.about());
}

/// Everything an app may do that a scene does not expect.
fn check() {
    let mut phone = Phone::new(0, &Input { hour: f32::NAN, settings: &[99., f32::NAN, -5.], ..USUAL });
    // the first frame may come before the first size
    phone.screen = canvas(&phone.gpu.device, [16, 16]);
    phone.frame(&USUAL);
    let odd = [
        ([0, 0], 0.),
        ([1, 1], 1.),
        ([1, 400], 3.),
        ([400, 1], f32::NAN),
        ([33, 47], 1.3),
        ([20000, 60], 1.),
        ([240, 320], 2.),
    ];
    for (size, density) in odd {
        let drawn = phone.resize(size, density);
        for dt in [0., 0.1] {
            phone.frame(&Input { dt, ..USUAL });
        }
        println!("{size:?} at {density}: drawn at {drawn:?}");
    }
    for (i, hour) in [0., 24., -3., 1e9, f32::NAN, f32::INFINITY, 18.5, 3.].into_iter().enumerate() {
        phone.frame(&Input { hour, dt: 0.1, touch: Some([i as f32 * 0.3 - 0.5, 0.7]), ..USUAL });
    }
    println!("hours: fine");
    for i in [-1, 0, 1, 2, 3, 1000] {
        for dt in [0., 9., f32::NAN] {
            let odd = i as f32 * 0.3 - 0.5;
            let settings = [i as f32, odd, i as f32, odd, odd];
            let touch = (dt == 0.).then_some([f32::NAN, 0.5]);
            phone.frame(&Input { dt, settings: &settings, page: odd, tilt: [odd, -9.], touch, ..USUAL });
        }
    }
    println!("settings: fine");
    let wild = Moves { on: 1, held: 1, look: [9., -9.], walk: [1., -1.], rise: 1., zoom: 50., ..Moves::default() };
    let odd = Moves { flick: [-80., 3.], fingers: [[f32::NAN, 2., 1.]; 2], run: 1, rise: -1., pause: 1, ..wild };
    let taps = Moves { on: 1, tap: [0.5, 0.9, 2.], ..Moves::default() };
    for show in [0., 1.] {
        for (dt, moves) in
            [(0., Some(&wild)), (0.1, Some(&odd)), (9., Some(&wild)), (0.1, Some(&taps)), (0.1, None), (0., Some(&odd))]
        {
            phone.frame(&Input { dt, settings: &[show], moves, ..USUAL });
        }
    }
    println!("hands: fine");
    let bright = phone.bright();
    phone.again(1, &USUAL);
    phone.resize([240, 320], 2.);
    phone.frame(&USUAL);
    println!("made again: {:.2} bright, {bright:.2} before", phone.bright());
    scaled();
}

/// Between two frames the share may change: the picture may get coarser, but not brighter, and nothing jumps.
fn scaled() {
    let run = |shares: &[(f32, bool)]| {
        let input = Input { touch: Some([0.5, 0.8]), ..USUAL };
        let mut phone = Phone::new(0, &input);
        let own = phone.resize([270, 600], 1.7);
        phone.frame(&input);
        for (share, native) in [(1., false)].iter().chain(shares) {
            let drawn = phone.scale(*share, *native);
            phone.frame(&Input { dt: 0.1, ..input });
            println!("a share of {share}, of the window: {native}: drawn at {drawn:?}, {:.3} bright", phone.bright());
        }
        assert_eq!(phone.scale(1., false), own);
        phone.frame(&Input { dt: 0.1, ..input });
        pixels(&phone.gpu, &phone.screen)
    };
    let still = run(&[(1., false); 5]);
    let changed = run(&[(0.2, false), (0.4, false), (1., true), (f32::NAN, true), (0.7, true)]);
    let most = still.iter().zip(&changed).map(|(a, b)| a.abs_diff(*b)).max();
    // Light is never quite the same twice: each place in the air takes it from its neighbours, in whatever order the card gets to them.
    // An edge that moves makes a difference of tens.
    assert!(most < Some(12), "a change of the share moved something: {most:?}");
    println!("shares: fine");
}
