//! Drives the wallpaper as an app would: cargo test --release
//!
//! Needs a Vulkan driver, a software one will do. What it draws only has to come without complaints here; the pictures
//! themselves are compared by tools/compare-pictures.py. With -- --nocapture it also tells how long things take, and with
//! SEED=<number> in the environment everything takes another course.

use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::Instant;

use controls::Moves;
use cube_of_sea::math::shuffle;
use cube_of_sea::wallpaper::{Input, Wallpaper};
use wgpu::*;

const USUAL: Input = Input { dt: 1.0 / 30.0, settings: [0.0, 0.35, 0.0, 1.0], page: 0.5, tilt: [0.0; 2], down: [0.0, -1.0, 0.0], touch: None, moves: PLAYS };
/// Nobody can control it, as on a home screen.
const PLAYS: Moves = Moves {
    on: 0, held: 0, run: 0, pause: 0, walk: [0.0; 2], rise: 0.0, look: [0.0; 2], flick: [0.0; 2], pan: [0.0; 2], zoom: 1.0, at: [0.5; 2], tap: [0.0; 3],
    fingers: [[0.0; 3]; 2],
};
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

#[test]
fn draws_as_much_as_it_is_told() {
    let mut phone = Phone::new(0, &USUAL);
    let window = [1080, 2340];
    phone.resize(window[0], window[1], 2.6, 0);
    let usual = phone.size;
    assert_eq!(usual, [679, 1472], "a million pixels at low quality");
    phone.run(2.0, &USUAL);
    let state = |phone: &mut Phone| {
        let (view, moving) = (phone.wallpaper.camera().now(), phone.wallpaper.camera().moving);
        (view.eye, view.clip, moving, phone.wallpaper.world().time, phone.wallpaper.world().boat.pos)
    };
    let before = state(&mut phone);
    let mut scale = |share, native| {
        phone.size = phone.wallpaper.scale(share, native).into();
        assert_eq!(state(&mut phone), before, "nothing moves");
        phone.size
    };
    assert_eq!(scale(1.0, false), usual);
    assert_eq!(scale(0.7, false), usual, "only the water gets softer at first");
    let less = scale(0.4, false);
    assert!(less[0] < usual[0] && less[1] < usual[1]);
    assert!(scale(0.2, false)[0] < less[0]);
    assert_eq!(scale(0.5, true), window.map(|v| v / 2));
    assert_eq!(scale(1.0, true), [945, 2048], "all of the window, but no more than the device can");
    assert_eq!(scale(f32::NAN, false), usual);

    // The window's own, where the device can. The share stays when the window changes, also with the quality
    phone.resize(900, 1800, 2.6, 0);
    phone.size = phone.wallpaper.scale(1.0, true).into();
    assert_eq!(phone.size, [900, 1800]);
    for (width, quality) in [(1000, 0), (108, 0), (108, 1)] {
        phone.resize(width, 234, 0.26, quality);
        assert_eq!(phone.size, [width, 234]);
    }
    // Back and forth between pictures
    for share in [0.4, 1.0, 0.4, 0.2, 0.7, 1.0] {
        phone.size = phone.wallpaper.scale(share, false).into();
        phone.draw(&USUAL);
    }
    phone.check("after changes of resolution");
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

/// One finger here, in the app.
fn finger(x: f32, y: f32) -> Input {
    Input { moves: Moves { on: 1, held: 1, at: [x, y], fingers: [[x, y, 1.0], [0.0; 3]], ..PLAYS }, ..USUAL }
}

#[test]
fn hands_turn_it_in_the_app() {
    let mut phone = Phone::new(0, &USUAL);
    let nobody = Input { moves: Moves { on: 1, ..PLAYS }, ..USUAL };
    // Direction and height that it is seen from, and how far away
    let view = |phone: &Phone| {
        let eye = phone.wallpaper.camera().now().eye;
        [eye.x.atan2(eye.z), (eye.y / eye.length()).asin(), eye.length()]
    };
    let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.02 * b.abs().max(1.0));
    phone.run(5.0, &nobody);
    let home = view(&phone);
    assert!((home[0] - 0.785).abs() < 0.01);

    // Beside the block and on its glass sides: to the right, and it turns from left to right
    for y in [0.15, 0.62] {
        let before = view(&phone);
        for i in 0..=10 {
            phone.wallpaper.update(&finger(0.3 + 0.02 * i as f32, y));
        }
        let turned = view(&phone);
        assert!((0.5..0.9).contains(&(before[0] - turned[0])), "from {before:?} to {turned:?}");
        phone.wallpaper.update(&Input { moves: Moves { held: 0, fingers: PLAYS.fingers, ..finger(0.5, y).moves }, ..USUAL });
        phone.run(0.1, &nobody);
        assert!(view(&phone)[0] < turned[0] - 0.02, "it glides on");
        phone.run(3.0, &nobody);
        let rests = view(&phone);
        phone.run(5.0, &nobody);
        assert!(near(view(&phone), rests), "and stays as it was turned");
    }

    // On the water a finger stirs
    let before = view(&phone);
    for i in 0..=10 {
        phone.wallpaper.update(&finger(0.45 + 0.02 * i as f32, 0.42));
    }
    assert!(!phone.wallpaper.world().fingers.is_empty() && near(view(&phone), before));
    // until a second one comes: both turn it, wherever they are
    for i in 0..=10 {
        let x = 0.02 * i as f32;
        let mut both = finger(0.65 - x, 0.42);
        (both.moves.held, both.moves.fingers[1]) = (2, [0.85 - x, 0.42, 1.0]);
        phone.wallpaper.update(&both);
    }
    let turned = view(&phone);
    assert!(phone.wallpaper.world().fingers.is_empty() && turned[0] > before[0] + 0.5 && near([0.0, 0.0, turned[2]], [0.0, 0.0, before[2]]));
    phone.run(3.0, &nobody);

    // The wheel and the setting
    let mut wheel = nobody;
    wheel.moves.zoom = 1.5;
    phone.wallpaper.update(&wheel);
    phone.run(2.0, &nobody);
    let closer = view(&phone);
    assert!(closer[2] < turned[2] * 0.75);
    let asked = Input { settings: [0.0, 0.35, 0.0, 1.2], ..nobody };
    phone.run(2.0, &asked);
    assert!((view(&phone)[2] - closer[2] * 1.25).abs() < 0.1 * closer[2]);

    // Never far below the surface or over the top. The view is of the middle of the block, a little lower than that
    for rise in [1.0, -1.0] {
        phone.run(5.0, &Input { moves: Moves { rise, ..nobody.moves }, ..asked });
        phone.draw(&asked);
        assert!((-0.15..1.58).contains(&view(&phone)[1]), "{:?}", view(&phone));
    }

    // Back on a home screen everything is as ever
    phone.run(1.0, &USUAL);
    let back = view(&phone);
    assert!(near(back, home), "{back:?} instead of {home:?}");
}

#[test]
fn hands_steer_and_stop_it() {
    let mut phone = Phone::new(0, &USUAL);
    phone.run(8.0, &USUAL);
    let ahead = Input { moves: Moves { on: 1, walk: [0.0, 1.0], ..PLAYS }, ..USUAL };
    phone.run(1.0, &ahead);
    assert!(phone.wallpaper.world().boat.throttle == 1.0 && phone.wallpaper.world().boat.speed() > 0.5);
    let nobody = Input { moves: Moves { walk: [0.0; 2], ..ahead.moves }, ..USUAL };
    phone.run(15.0, &nobody);
    assert!(phone.wallpaper.world().heading.is_none(), "the yacht does not go its own way so soon");

    let still = Input { moves: Moves { pause: 1, ..nobody.moves }, ..USUAL };
    phone.wallpaper.update(&still);
    let time = phone.wallpaper.world().time;
    phone.run(1.0, &still);
    assert_eq!(phone.wallpaper.world().time, time);
    phone.run(1.0, &USUAL);
    assert!(phone.wallpaper.world().time > time + 0.9);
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
