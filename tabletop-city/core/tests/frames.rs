//! Draws many frames without a graphics card: wgpu checks everything it is told, and does nothing. Any complaint of its
//! validation ends the test.

use controls::Moves;
use tabletop_city::gpu::Gpu;
use tabletop_city::light::Hour;
use tabletop_city::rays::{limits_for_rays, Traced};
use tabletop_city::scene::{Quality, Scene, Style};
use tabletop_city::wallpaper::{Input, Wallpaper};
use tabletop_gen::city::PlaceId;
use tabletop_gen::prelude::Rng;
use tabletop_gen::world::World;
use wgpu::*;

const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// A device that does nothing. It offers no more than the scene may ask for.
fn device(features: Features) -> (Device, Queue) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::NOOP;
    d.backend_options.noop.enable = true;
    let adapter = pollster::block_on(Instance::new(d).request_adapter(&Default::default())).expect("no adapter");
    let largest = Limits { max_texture_dimension_2d: 4096, ..adapter.limits() };
    let mut required_limits = Limits::downlevel_defaults().using_resolution(largest);
    let mut experimental_features = ExperimentalFeatures::disabled();
    if features.contains(Features::EXPERIMENTAL_RAY_QUERY) {
        required_limits = limits_for_rays(required_limits);
        // Safety: this device does nothing at all
        experimental_features = unsafe { ExperimentalFeatures::enabled() };
    }
    let wanted =
        DeviceDescriptor { required_limits, required_features: features, experimental_features, ..Default::default() };
    pollster::block_on(adapter.request_device(&wanted)).expect("no device")
}

fn canvas(device: &Device, (width, height): (u32, u32)) -> TextureView {
    let texture = device.create_texture(&TextureDescriptor {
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
    texture.create_view(&Default::default())
}

/// Draws with everything that can change while the wallpaper runs.
fn run(quality: u32, features: Features, gsr2: bool) {
    let (device, queue) = device(features);
    let river = [0.0, 0.0, 0.0, 0.0, 0.4];
    let first = Input {
        dt: 0.0,
        hour: 12.0,
        settings: &river,
        page: 0.5,
        tilt: [0.0; 2],
        gsr2,
        metalfx: false,
        traced: Traced::ALL,
        moves: Moves::default(),
    };
    let mut wallpaper = Wallpaper::new(device.clone(), queue, FORMAT, quality, &first);
    let mut draw = |size: Option<(u32, u32)>, frames: usize, hour: f32, settings: &[f32]| {
        let size = size.unwrap_or((1080, 2400));
        let target = canvas(&device, wallpaper.resize(size.0, size.1, 2.75, quality));
        for i in 0..frames {
            // the first frame after each change comes after the wallpaper was out of sight
            let dt = if i == 0 { 0.0 } else { 1.0 / 30.0 };
            let page = i as f32 / frames as f32;
            wallpaper.frame(
                &target,
                &Input {
                    dt,
                    hour,
                    settings,
                    page,
                    tilt: [page, -page],
                    gsr2,
                    metalfx: false,
                    traced: Traced::ALL,
                    moves: Moves::default(),
                },
            );
            device.poll(PollType::Poll).expect("the device is gone");
        }
    };
    draw(None, 5, 12.0, &river);
    // the phone is turned while the look spreads and the light changes
    draw(Some((2400, 1080)), 120, 22.0, &[0.0, 0.0, 1.0, 0.0, 0.4]);
    // another city from view to view, then another place with a new view each time
    draw(None, 200, 22.0, &[0.0, 2.0, 1.0, 2.0, 1.0]);
    draw(Some((1, 1)), 3, 19.0, &[3.0, 1.0, 0.0, 1.0, 0.0]);
    // nonsense
    draw(Some((0, 7)), 3, f32::NAN, &[f32::NAN, -1.0, 99.0]);
    draw(None, 3, -1e9, &[]);
}

#[test]
fn a_phone_with_few_features_draws_without_complaints() {
    run(0, Features::empty(), false);
}
#[test]
fn a_better_one_does_too() {
    run(2, Features::SHADER_EARLY_DEPTH_TEST, false);
}
#[test]
fn both_do_so_with_gsr2() {
    std::thread::scope(|s| {
        s.spawn(|| run(0, Features::empty(), true));
        s.spawn(|| run(2, Features::SHADER_EARLY_DEPTH_TEST, true));
    });
}

/// What the visitor does moves the camera, and stays when the window changes. On a home screen nothing comes of it.
#[test]
fn hands_take_over_and_views_take_it_back() {
    let (device, queue) = device(Features::empty());
    let (afar, trip) = ([0.0, 0.0, 0.0, 0.0, 0.4], [0.0, 0.0, 0.0, 2.0, 0.4]);
    let begin = Input {
        dt: 0.0,
        hour: 12.0,
        settings: &trip,
        page: 0.5,
        tilt: [0.0; 2],
        gsr2: false,
        metalfx: false,
        traced: Traced::ALL,
        moves: Moves { on: 1, ..Moves::default() },
    };
    let mut w = Wallpaper::new(device.clone(), queue, FORMAT, 0, &begin);
    let target = canvas(&device, w.resize(1280, 800, 2.0, 0));
    let mut pass = |w: &mut Wallpaper, settings: &[f32], frames: usize, moves: Moves| {
        for _ in 0..frames {
            w.frame(&target, &Input { dt: 0.1, settings, moves, ..begin });
            device.poll(PollType::Poll).expect("the device is gone");
        }
        w.camera().goal
    };
    let still = begin.moves;
    let start = pass(&mut w, &trip, 1, still);

    // the hand goes to the left, so the camera goes round to the right
    let turned = pass(&mut w, &trip, 1, Moves { held: 1, look: [0.1, 0.1], ..still });
    assert!((turned.az - start.az - 0.18).abs() < 1e-3 && turned.el > start.el, "{turned:?}");
    let near = pass(&mut w, &trip, 1, Moves { zoom: 2.0, ..still });
    assert!((near.d / turned.d - 0.5).abs() < 1e-6);
    let up = pass(&mut w, &trip, 5, Moves { rise: 1.0, ..still });
    assert!(up.el > near.el && up.d > near.d && up.t == near.t);
    let there = pass(&mut w, &trip, 5, Moves { walk: [0.0, 1.0], ..still });
    let ahead = |to: [f64; 3], from: [f64; 3]| -(to[0] - from[0]) * up.az.sin() - (to[2] - from[2]) * up.az.cos();
    let walked = ahead(there.t, up.t);
    assert!(walked > 50.0);
    let hurried = pass(&mut w, &trip, 5, Moves { walk: [0.0, 1.0], run: 1, ..still });
    assert!(ahead(hurried.t, there.t) > walked * 1.5);

    // the round trip does not go on, nor does it drift, and a turned phone changes nothing
    assert_eq!(pass(&mut w, &trip, 300, still), hurried);
    w.resize(800, 1280, 2.0, 0);
    assert_eq!(pass(&mut w, &trip, 1, still), hurried);

    // twice on a house flies there
    pass(&mut w, &trip, 1, Moves { tap: [0.5, 0.6, 2.0], ..still });
    let house = pass(&mut w, &trip, 30, still);
    assert!(house.d < hurried.d * 0.6);

    // another view takes over again
    let overview = pass(&mut w, &afar, 40, still);
    assert!((overview.az - start.az).abs() < 0.1 && overview.d > near.d * 1.5, "{overview:?}");

    // standing still
    let time = w.time();
    pass(&mut w, &afar, 5, Moves { pause: 1, ..still });
    assert_eq!(w.time(), time);

    // a home screen that comes after that begins where home screens do, and hands do nothing there
    pass(&mut w, &afar, 1, Moves { zoom: 2.0, ..still });
    let home = pass(&mut w, &afar, 1, Moves { on: 0, ..still });
    assert!(home.d > near.d * 1.5 && w.time() > time);
}

/// The app says how much to draw. Neither the camera nor the clock notices, not even in the middle of a flight.
fn scaled(gsr2: bool) {
    let (device, queue) = device(Features::empty());
    let trip = [0.0, 0.0, 0.0, 2.0, 0.4];
    let begin = Input {
        dt: 0.0,
        hour: 12.0,
        settings: &trip,
        page: 0.5,
        tilt: [0.0; 2],
        gsr2,
        metalfx: false,
        traced: Traced::ALL,
        moves: Moves::default(),
    };
    let make = || Wallpaper::new(device.clone(), queue.clone(), FORMAT, 1, &begin);
    let (mut w, mut other) = (make(), make());
    // 800 x 1000 is where the camera chooses its distance: no rounding may push it over
    let whole = w.resize(800, 1000, 2.75, 1);
    assert_eq!(other.resize(800, 1000, 2.75, 1), whole);
    // as it was before there were shares
    assert_eq!(whole, if gsr2 { (524, 655) } else { (436, 545) });
    let all = w.drawn();
    assert_eq!(all, if gsr2 { [262, 328] } else { [436, 545] });
    let mut size = whole;
    // at first in view, then on the way to the next one
    let steps = [(1.0, false), (0.8, false), (0.4, false), (0.2, false), (0.4, true), (1.0, true), (1.0, false)];
    for i in 0..300 {
        if i % 3 == 0 {
            let (share, native) = steps[i / 3 % steps.len()];
            let (goal, now, time) = (w.camera().goal, w.camera().now, w.time());
            size = w.scale(share, native);
            assert_eq!((w.camera().goal, w.camera().now, w.time()), (goal, now, time));
            let wide = if native { 800.0 } else { all[0] as f32 } * share;
            assert!((w.drawn()[0] as f32 - wide).abs() <= 1.0, "{share} {native}: {:?}", w.drawn());
            // GSR 2 fills in the rest as long as there is enough to go by; without it nothing does
            match (gsr2, native) {
                (true, true) => assert_eq!(size, (800, 1000)),
                (true, false) if share > 0.7 => assert_eq!(size, whole),
                (true, false) => assert!(size.0 < whole.0 && size.0 <= w.drawn()[0] * 3 + 2),
                (false, _) => assert_eq!([size.0, size.1], w.drawn()),
            }
        }
        let input = Input { dt: if i == 0 { 0.0 } else { 0.1 }, ..begin };
        w.frame(&canvas(&device, size), &input);
        other.frame(&canvas(&device, whole), &input);
        device.poll(PollType::Poll).expect("the device is gone");
        assert_eq!((w.camera().now, w.time()), (other.camera().now, other.time()), "frame {i}");
    }
    // a turned phone keeps the share
    w.scale(0.5, false);
    let turned = w.resize(1000, 800, 2.75, 1);
    assert!(turned.0 < whole.1 && w.drawn()[0] <= all[1] / 2 + 1);
    // never more than the device can hold
    w.resize(9000, 100, 2.75, 1);
    assert_eq!(w.scale(1.0, true).0, 4096);
}
#[test]
fn fewer_pixels_change_nothing_else() {
    std::thread::scope(|s| {
        s.spawn(|| scaled(false));
        s.spawn(|| scaled(true));
    });
}

/// Whoever switches rays on or off sees the same as before, wherever the camera was.
#[test]
fn another_device_goes_on_where_the_last_one_was() {
    let trip = [0.0, 0.0, 0.0, 2.0, 0.4];
    let begin = Input {
        dt: 0.0,
        hour: 12.0,
        settings: &trip,
        page: 0.5,
        tilt: [0.0; 2],
        gsr2: false,
        metalfx: false,
        traced: Traced::ALL,
        moves: Moves { on: 1, ..Moves::default() },
    };
    let open = |features| {
        let (device, queue) = device(features);
        // see `trace`
        let complain = |e: Error| assert!(e.to_string().contains("is used before it is built"), "{e}");
        device.on_uncaptured_error(std::sync::Arc::new(complain));
        (device, queue)
    };
    let draw = |w: &mut Wallpaper, device: &Device, frames: usize, input: Input| {
        // the app tells each new one the share after its size
        w.resize(1080, 2400, 2.0, 0);
        let target = canvas(device, w.scale(0.4, false));
        for i in 0..frames {
            w.frame(&target, &Input { dt: if i == 0 { 0.0 } else { 0.1 }, ..input });
            device.poll(PollType::Poll).expect("the device is gone");
        }
        (w.camera().goal, w.camera().now, w.time())
    };
    let by_hand = Moves { look: [0.1, 0.02], zoom: 1.02, ..begin.moves };
    // by itself on its way to another view, and led by a hand; each time with another new view, too
    for (frames, moves, view) in [(250, begin.moves, 2.0), (20, by_hand, 2.0), (30, begin.moves, 1.0)] {
        let settings = [0.0, 0.0, 0.0, view, 0.4];
        let input = Input { settings: &settings, moves, ..begin };
        let (one, queue) = open(Features::empty());
        let mut w = Wallpaper::new(one.clone(), queue, FORMAT, 0, &input);
        let was = draw(&mut w, &one, frames, input);
        let (two, queue) = open(Features::EXPERIMENTAL_RAY_QUERY);
        let calm = Input { moves: begin.moves, ..input };
        let mut w = Wallpaper::again(two.clone(), queue, FORMAT, 0, &calm, w.leave());
        assert_eq!(draw(&mut w, &two, 1, calm), was);
        assert!(draw(&mut w, &two, 5, calm).2 > was.2);
        // but another city begins where cities do
        let (one, queue) = open(Features::empty());
        let hills = Input { settings: &[2.0, 0.0, 0.0, view, 0.4], ..calm };
        let mut w = Wallpaper::again(one.clone(), queue, FORMAT, 0, &hills, w.leave());
        assert_eq!(draw(&mut w, &one, 1, hills).2, 0.0);
    }
}

/// Draws a city with these rays while everything changes on which they depend.
fn trace(features: Features, traced: Traced, gsr2: bool) {
    let (device, queue) = device(features);
    // a device that does nothing builds no scenes for rays either, and wgpu notices: the only complaint that is all right
    let complain = |e: Error| assert!(e.to_string().contains("is used before it is built"), "{e}");
    device.on_uncaptured_error(std::sync::Arc::new(complain));
    let gpu = Gpu { device: device.clone(), queue, brief: true, timer: None };
    let quality = Quality { maps: 64, shade: [512; 2], sky: [512, 128], traced, gsr2, ..Quality::LARGE };
    let mut scene = Scene::new(gpu, FORMAT, World::build(PlaceId::River, 7.0, quality.much), quality);
    let draw = |scene: &mut Scene, [width, height]: [u32; 2], frames| {
        // a share that divides nothing evenly; without GSR 2 it does not matter
        scene.resize_from(0.6, [width, height]);
        let target = canvas(&device, (width, height));
        for _ in 0..frames {
            scene.frame(&target, 1.0 / 30.0);
            device.poll(PollType::Poll).expect("the device is gone");
        }
    };
    draw(&mut scene, [1280, 800], 5);
    // the look spreads and night falls
    scene.set_style(Style::Real, false);
    scene.set_hour(Hour::Night);
    draw(&mut scene, [801, 1279], 40);
    // another city has rays of its own
    scene.show(World::build(PlaceId::Canals, 7.0, quality.much));
    draw(&mut scene, [801, 1279], 3);
    draw(&mut scene, [2, 3], 3);
}
#[test]
fn rays_are_traced_without_complaints() {
    trace(Features::EXPERIMENTAL_RAY_QUERY, Traced::ALL, false);
}
#[test]
fn gsr2_gets_along_with_them() {
    trace(Features::EXPERIMENTAL_RAY_QUERY, Traced::ALL, true);
}
#[test]
fn some_of_them_are_enough() {
    let only =
        |sky, sun, mirrors| trace(Features::EXPERIMENTAL_RAY_QUERY, Traced { sky, sun, mirrors, baked: false }, false);
    std::thread::scope(|s| {
        s.spawn(|| only(true, false, false));
        s.spawn(|| only(false, true, false));
        s.spawn(|| only(false, false, true));
    });
}
#[test]
fn light_is_baked_without_complaints() {
    trace(Features::EXPERIMENTAL_RAY_QUERY, Traced::BAKED, false);
}
#[test]
fn nobody_minds_when_they_cannot_be_traced() {
    trace(Features::empty(), Traced::ALL, false);
}

/// Everything changes at random moments, for as many frames as FRAMES says; with GSR 2 if there is a variable GSR2.
#[test]
#[ignore = "takes a while"]
fn whatever_happens_does_no_harm() {
    let frames = std::env::var("FRAMES").map_or(100_000, |n| n.parse().expect("a number"));
    let gsr2 = std::env::var("GSR2").is_ok();
    let rng = &mut Rng::new(1.0);
    let (device, queue) = device(Features::empty());
    let mut settings = [0.0, 0.0, 0.0, 0.0, 0.4];
    let (mut hour, mut page, mut tilt) = (12.0, 0.5, [0.0; 2]);
    let first = Input {
        dt: 0.0,
        hour,
        settings: &settings,
        page,
        tilt,
        gsr2,
        metalfx: false,
        traced: Traced::ALL,
        moves: Moves::default(),
    };
    let mut wallpaper = Wallpaper::new(device.clone(), queue, FORMAT, 1, &first);
    let mut target = canvas(&device, wallpaper.resize(1080, 2400, 2.75, 1));
    for _ in 0..frames {
        let mut dt = 1.0 / 30.0;
        hour += 0.0003;
        if rng.chance(0.002) {
            // out of sight for some hours
            (dt, hour) = (0.0, hour + rng.next() as f32 * 9.0);
        } else if rng.chance(0.002) {
            dt = rng.pick(&[f32::NAN, -5.0, 1e9, 0.1, 1e-7]);
        }
        if rng.chance(0.002) {
            let (width, height) = rng.pick(&[(1080, 2400), (2400, 1080), (1440, 3200), (300, 5000), (1, 1)]);
            let size = wallpaper.resize(width, height, 2.75, rng.pick(&[0, 1, 2]));
            target = canvas(&device, size);
        }
        if rng.chance(0.0003) {
            (settings[0], settings[1]) = (rng.int(0, 5) as f32, rng.int(0, 4) as f32);
        }
        if rng.chance(0.006) {
            (settings[2], settings[3], settings[4]) = (rng.int(0, 1) as f32, rng.int(0, 2) as f32, rng.next() as f32);
        }
        if rng.chance(0.005) {
            target = canvas(&device, wallpaper.scale(rng.pick(&[1.0, 0.75, 0.4, 0.2, f32::NAN]), rng.chance(0.3)));
        }
        page = (page + rng.range(-0.1, 0.1) as f32).clamp(0.0, 1.0);
        tilt = tilt.map(|t: f32| (t + rng.range(-0.1, 0.1) as f32).clamp(-1.0, 1.0));
        let mut some = |most: f64| if rng.chance(0.1) { rng.range(-most, most) as f32 } else { 0.0 };
        let moves = Moves {
            on: u32::from(some(1.0) >= 0.0),
            pause: u32::from(some(1.0) > 0.0),
            walk: [some(1.0), some(1.0)],
            rise: some(1.0),
            look: [some(0.3), some(0.3)],
            pan: [some(0.3), some(0.3)],
            zoom: some(1.0).exp(),
            tap: [0.5 + some(0.5), 0.5 + some(0.5), some(3.0).max(0.0).ceil()],
            ..Moves::default()
        };
        wallpaper.frame(
            &target,
            &Input { dt, hour, settings: &settings, page, tilt, gsr2, metalfx: false, traced: Traced::ALL, moves },
        );
        device.poll(PollType::Poll).expect("the device is gone");
    }
}
