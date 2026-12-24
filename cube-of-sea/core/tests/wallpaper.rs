//! Drives the wallpaper as an app would: cargo test --release
//!
//! Needs a Vulkan driver, a software one will do. What it draws only has to come without complaints here; the pictures
//! themselves are compared by tools/compare-pictures.py. With -- --nocapture it also tells how long things take, and with
//! SEED=<number> in the environment everything takes another course.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Instant;

use cube_of_sea::math::shuffle;
use cube_of_sea::wallpaper::{Input, Wallpaper};
use wgpu::*;

const USUAL: Input = Input { dt: 1.0 / 30.0, settings: [0.0, 0.35, 0.0, 1.0], page: 0.5, tilt: [0.0; 2], down: [0.0, -1.0, 0.0], touch: None };
const NAMES: [&str; 4] = ["sandbank", "reef", "deep sea", "ice"];
const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

struct Phone {
    device: Device,
    wallpaper: Wallpaper,
    size: [u32; 2],
}

impl Phone {
    fn new(quality: u32, first: &Input) -> Phone {
        shuffle(std::env::var("SEED").map_or(1, |seed| seed.parse().unwrap()));
        let instance = Instance::new(InstanceDescriptor { backends: Backends::VULKAN, ..InstanceDescriptor::new_without_display_handle() });
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a graphics driver");
        let about = DeviceDescriptor { required_limits: Limits::downlevel_defaults(), ..Default::default() };
        let (device, queue) = pollster::block_on(adapter.request_device(&about)).expect("a device");
        device.on_uncaptured_error(Arc::new(|e| panic!("{e}")));
        let wallpaper = pollster::block_on(Wallpaper::new(device.clone(), queue, FORMAT, quality, first));
        let mut phone = Phone { device, wallpaper, size: [0; 2] };
        phone.resize(108, 234, 0.26, quality);
        phone
    }
    fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) {
        self.size = self.wallpaper.resize(width, height, density, quality).into();
    }
    fn draw(&mut self, input: &Input) {
        let [width, height] = self.size;
        let screen = self.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.wallpaper.frame(&screen.create_view(&Default::default()), input);
        self.device.poll(PollType::wait_indefinitely()).unwrap();
    }
    fn run(&mut self, seconds: f32, input: &Input) {
        for _ in 0..(seconds / input.dt).round() as usize {
            self.wallpaper.update(input);
        }
    }
    /// How much higher the water is on the right of the screen than on the left, on average.
    fn slope(&mut self) -> f64 {
        let world = self.wallpaper.world();
        let mut sum = 0.0;
        for i in 0..20 {
            for j in 0..20 {
                let [x, z] = [i, j].map(|i| f64::from(i) * 0.5 - 4.75);
                // The view is from the corner where x and z are greatest
                sum += world.height_at(x, z) * (x - z).signum() / 200.0;
            }
        }
        sum
    }
    /// The yacht is where it belongs. Tells how upright it is, 1 for quite.
    fn afloat(&mut self, when: &str) -> f64 {
        let boat = &self.wallpaper.world().boat;
        assert!(boat.pos.x.abs() < 5.0 && boat.pos.z.abs() < 5.0 && boat.pos.y.abs() < 2.5, "{when}: the yacht is at {}", boat.pos);
        boat.r.y_axis.y
    }
    fn check(&mut self, when: &str) {
        let up = self.afloat(when);
        assert!(up > 0.3, "{when}: the yacht lies on its side ({up:.2})");
    }
}

fn cube(number: usize) -> Input {
    let mut input = USUAL;
    input.settings[0] = number as f32;
    input
}
/// Held upright and rolled to the right by so many turns.
fn rolled(turns: f32) -> Input {
    let (s, c) = (turns * TAU).sin_cos();
    Input { down: [s, -c, 0.0], ..USUAL }
}

#[test]
fn takes_any_size() {
    let mut phone = Phone::new(0, &USUAL);
    for (w, h, density) in [(0, 0, 0.0), (1, 1, 2.6), (3, 2000, 2.6), (4000, 16, f32::NAN), (1080, 2340, 2.6), (2340, 1080, 2.6), (1440, 3120, 3.5)] {
        phone.resize(w, h, density, 0);
        let [a, b] = phone.size;
        assert!(a > 0 && b > 0 && a <= w.max(1) && b <= h.max(1) && a.max(b) <= 2048, "{w} x {h} became {a} x {b}");
        phone.draw(&USUAL);
        phone.draw(&USUAL);
        phone.check("after a change of size");
    }
}

#[test]
fn takes_any_input() {
    let odd = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 1e30, 7.0];
    let mut first = USUAL;
    first.settings = [f32::NAN; 4];
    let mut phone = Phone::new(0, &first);
    for v in odd {
        for input in [
            Input { dt: v, ..USUAL },
            Input { settings: [v, 0.35, 0.0, 1.0], ..USUAL },
            Input { settings: [0.0, v, v, v], ..USUAL },
            Input { page: v, tilt: [v; 2], ..USUAL },
            Input { down: [v, -1.0, v], ..USUAL },
            Input { touch: Some([v; 2]), ..USUAL },
        ] {
            phone.wallpaper.update(&input);
            phone.wallpaper.update(&USUAL);
            phone.draw(&input);
        }
    }
    phone.run(20.0, &USUAL);
    phone.check("after odd inputs");
    assert!(phone.slope().abs() < 0.2);
    phone.draw(&USUAL);
    Phone::new(0, &cube(1000));
}

#[test]
fn shows_every_cube() {
    let start = Instant::now();
    let mut phone = Phone::new(0, &cube(0));
    println!("ready after {:.1} s", start.elapsed().as_secs_f64());
    for next in [1, 2, 3, 0] {
        let (input, start) = (cube(next), Instant::now());
        let (mut frames, mut longest) = (0, 0.0f64);
        while phone.wallpaper.cube() != next {
            let start = Instant::now();
            phone.wallpaper.update(&input);
            longest = longest.max(start.elapsed().as_secs_f64());
            frames += 1;
            assert!(frames < 3000, "{} never came", NAMES[next]);
        }
        println!("{:9} came after {frames} frames, {:.1} s of work, at most {:.0} ms at once", NAMES[next], start.elapsed().as_secs_f64(), longest * 1e3);
        phone.draw(&input);
        phone.draw(&input);
    }
}

#[test]
fn can_be_made_again() {
    for quality in [0, 2, 0] {
        let mut phone = Phone::new(quality, &cube(3));
        phone.draw(&cube(3));
        phone.wallpaper.update(&cube(1)); // and goes while the reef is being built
    }
    let mut phone = Phone::new(0, &cube(1));
    phone.resize(108, 234, 0.26, 1);
    phone.draw(&cube(1));
    phone.check("after a change of quality");
}

/// Then it works the water out for fewer pixels, step by step: wallpaper.rs has the tests of that.
#[test]
fn copes_with_late_pictures() {
    let mut phone = Phone::new(0, &cube(1));
    for _ in 0..130 {
        phone.draw(&Input { dt: 0.05, ..cube(1) });
    }
    phone.check("after late pictures");
}

#[test]
fn the_water_follows_the_phone() {
    let mut phone = Phone::new(0, &USUAL);
    let settle = |phone: &mut Phone, input: &Input| {
        phone.run(6.0, input);
        // Average over a while, because the water sloshes
        let slopes: Vec<_> = (0..40).map(|_| (phone.run(0.1, input), phone.slope()).1).collect();
        slopes.iter().sum::<f64>() / slopes.len() as f64
    };
    let level = settle(&mut phone, &USUAL);
    let right = settle(&mut phone, &rolled(0.05));
    let left = settle(&mut phone, &rolled(-0.05));
    println!("water on the right against the left: {level:.2} upright, {right:.2} rolled to the right, {left:.2} to the left");
    assert!(level.abs() < 0.15 && right > 0.4 && left < -0.4);
    phone.check("after being rolled");

    // It was turned while nobody saw it: it goes on from there without a shock
    let hidden = Input { dt: 0.0, ..rolled(0.2) };
    phone.wallpaper.update(&hidden);
    phone.run(20.0, &rolled(0.25)); // lying on its side
    phone.check("on its side");

    // Shaken hard
    let mut splashes = 0;
    for i in 0..60 {
        phone.wallpaper.update(&Input { down: [if i % 4 < 2 { 3.0 } else { -3.0 }, -1.0, 0.0], ..USUAL });
        splashes += std::mem::take(&mut phone.wallpaper.world().splashes).len();
    }
    assert!(splashes > 0, "a shake throws up no water");
    phone.run(10.0, &USUAL);
    phone.check("after a shake");
}

#[test]
fn a_finger_stirs_the_water() {
    let mut phone = Phone::new(0, &USUAL);
    let anchored = Input { settings: [0.0, 0.0, 1.0, 1.0], ..USUAL };
    phone.run(10.0, &anchored);
    let rough = |phone: &mut Phone| {
        let world = phone.wallpaper.world();
        (0..400).map(|i| world.height_at(f64::from(i % 20) * 0.5 - 4.75, f64::from(i / 20) * 0.5 - 4.75).powi(2)).sum::<f64>().sqrt()
    };
    let before = rough(&mut phone);
    for i in 0..30 {
        phone.wallpaper.update(&Input { touch: Some([0.3 + 0.4 * i as f32 / 30.0, 0.46]), ..anchored });
    }
    let after = rough(&mut phone);
    println!("height of the waves: {before:.2} before, {after:.2} while a finger goes through");
    assert!(after > before + 0.1);
    phone.run(1.0, &anchored);
    phone.draw(&anchored);
}

#[test]
fn runs_for_long() {
    std::thread::scope(|scope| {
        for (number, name) in NAMES.iter().enumerate() {
            scope.spawn(move || {
                let mut phone = Phone::new(0, &cube(number));
                let (mut way, mut idle, mut longest, mut over) = (0.0, 0.0f64, 0.0f64, 0);
                let start = Instant::now();
                const MINUTES: usize = 5;
                for second in 0..60 * MINUTES {
                    let was = phone.wallpaper.world().boat.pos;
                    // It changes hands now and then, and the home screens go by
                    let t = second as f32;
                    let input = Input { page: 0.5 + 0.5 * (t * 0.13).sin(), tilt: [0.3 * (t * 0.7).sin(), 0.2], down: rolled(0.03 * (t * 0.21).sin()).down, ..cube(number) };
                    phone.run(1.0, &input);
                    // A whale may knock it over, but it comes up again
                    over = if phone.afloat(name) > 0.5 { 0 } else { over + 1 };
                    assert!(over < 6, "{name}: the yacht does not come up again");
                    let far = phone.wallpaper.world().boat.pos.distance(was);
                    way += far;
                    idle = if far > 0.12 { 0.0 } else { idle + 1.0 };
                    longest = longest.max(idle);
                }
                let each = start.elapsed().as_secs_f64() * 1e3 / (30 * 60 * MINUTES) as f64;
                println!("{name:9} {each:.2} ms of work a frame; the yacht went {way:.0} in {MINUTES} minutes and lay still for {longest:.0} s at most");
                assert!(way > 30.0 && longest < 120.0, "{name}: the yacht is stuck");
                phone.draw(&cube(number));
            });
        }
    });
}
