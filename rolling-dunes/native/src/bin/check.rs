//! Makes the calls of the wallpaper app, as a phone might: with odd sizes, hours and settings one after another, and
//! through whole days at every place. Ends with an error if the graphics driver complains, a picture is black or anything
//! panics. Then lets sand slide and run with the wind for a while and looks at where it is. `check odd`, `check hands`,
//! `check light`, `check relief`, `check sharp`, `check days`, `check gusts`, `check places` and `check slides` do a part of it each, and
//! `check days 0 3` only every third place, from place 0 on: three of those side by side take less time than all in a row. `check flights 5 4` flies on
//! over 4 lands, of the land with the number 5. `check zoom 5 3` waits for the land with the number 5 and comes down to place 3.

use controls::Moves;
use native::{canvas, FORMAT};
use rolling_dunes::make::{Origin, Sand};
use rolling_dunes::places::PLACES;
use rolling_dunes::wallpaper::{Input, Wallpaper};
use rolling_dunes::wind::{Bench, Wind, Works};
use rolling_dunes::{Effort, Gpu, Now, Scene};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use wgpu::*;

const STILL: Now = Now {
    dt: 0.,
    hour: 16.8,
    wind: 0.,
    dust: 0.25,
    photo: 1.,
    closer: 0.,
    contrast: 0.,
    relief: 1.,
    aside: 0.,
    lean: [0.; 2],
    stand: None,
    touch: None,
    light: 1.,
};

fn picture(device: &Device, size: (u32, u32)) -> Texture {
    canvas(device, [size.0, size.1])
}

/// How bright a picture is, from 0 to 255, and how many of its pixels are black. It has to be 64 pixels wide.
fn look(device: &Device, queue: &Queue, t: &Texture) -> (f32, usize) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(t.height()) * 256,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(256), rows_per_image: None };
    encoder.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, t.size());
    queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("cannot read the picture"));
    device.poll(PollType::wait_indefinitely()).expect("the device is gone");
    let pixels = buffer.get_mapped_range(..).expect("cannot read the picture").to_vec();
    let bright = |p: &[u8]| p[..3].iter().map(|v| f32::from(*v)).sum::<f32>() / 3.;
    let black = pixels.chunks(4).filter(|p| bright(p) == 0.).count();
    (pixels.chunks(4).map(bright).sum::<f32>() / (pixels.len() / 4) as f32, black)
}

/// Days and nights: in steps small and large, and with jumps before the shadows of the last one are done.
fn days(device: &Device, queue: &Queue, w: &mut Wallpaper, plain: Input, places: &[usize]) {
    let size = w.resize(64, 138, 1., 2);
    let t = picture(device, size);
    let view = t.create_view(&Default::default());
    let mut darkest = (f32::MAX, 0, 0.);
    for &place in places {
        let evening = (0..20).map(|i| 17.8 + i as f32 * 0.03);
        let day = (0..24).map(|i| 17. + i as f32 * 1.03);
        let jumps = [23.95, 12., 0., 6.1, 17.9, 23.9, 18.2, 3.].into_iter().flat_map(|h| [h; 2]);
        for hour in evening.chain(day).chain(jumps) {
            let settings = [place as f32, 1., 0.25, 0.];
            w.frame(&view, &Input { hour: hour % 24., settings: &settings, ..plain });
            let (bright, black) = look(device, queue, &t);
            assert!(bright > 15. && black == 0, "place {place} at {hour} h: {bright} bright, {black} black pixels");
            if bright < darkest.0 {
                darkest = (bright, place, hour % 24.);
            }
        }
    }
    println!(
        "a day at {} places: never black. Darkest at place {}, {:.1} h: {:.0} of 255",
        places.len(),
        darkest.1,
        darkest.2,
        darkest.0
    );
}

/// Sand that slides stays sand: no heap grows out of nothing, no hole gets deep, and all of it is somewhere.
fn slides() {
    let place = PLACES.iter().position(|p| p.slides.is_some()).expect("nothing slides anywhere");
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let mut scene = Scene::new(gpu, FORMAT, effort, [64, 138], place);
    let look = |scene: &Scene| native::numbers(&scene.gpu, scene.slid().expect("nothing slides here"));
    let all = |sand: &[[f32; 4]]| sand.iter().map(|c| f64::from(c[0] + c[1])).sum::<f64>();
    let before = look(&scene);
    let (mut ran, mut fast) = (0, 0f32);
    for _ in 0..4 {
        scene.blow(3., 1.);
        let sand = look(&scene);
        for [rests, runs, speed, new] in &sand {
            assert!((-0.2..0.5).contains(rests) && (0. ..0.4).contains(runs), "{rests} m, and {runs} m on top");
            assert!((0. ..=1.01).contains(speed) && (0. ..=1.01).contains(new), "{speed} m/s, {new}");
            fast = fast.max(*speed);
        }
        ran = ran.max(sand.iter().filter(|c| c[1] > 0.01 && c[2] > 0.1).count());
    }
    let more = (all(&look(&scene)) - all(&before)) / 256.;
    println!(
        "slides: at most {ran} squares ran at a time, as fast as {fast:.2} m/s, and {more:.2} cubic meters came to it"
    );
    assert!(ran > 200, "nothing slid");
    assert!((-0.5..4.).contains(&more), "sand came from nowhere, or went there");
    // The dust of the edge above goes over us: we are in one of the bodies that it is drawn with
    let t = picture(&scene.gpu.device, (64, 138));
    let mut sky = |wind: f32| {
        scene.frame(&t.create_view(&Default::default()), &Now { wind, ..STILL });
        let pixels = native::read(&scene.gpu, &t);
        pixels.chunks_exact(4).take(64 * 34).map(|p| f32::from(p[0])).collect::<Vec<_>>()
    };
    let (blown, clear) = (sky(1.), sky(0.));
    let dust = [0, 32].map(|from| {
        let there = |i: &usize| (from..from + 32).contains(&(i % 64)) && (blown[*i] - clear[*i]).abs() > 3.;
        (0..blown.len()).filter(there).count() as f32 / (blown.len() / 2) as f32
    });
    println!("dust in {:.0} % of the sky on the left and {:.0} % on the right", 100. * dust[0], 100. * dust[1]);
    assert!(dust[0] > 0.2 && dust[1] > 0.2, "the dust ends in the middle of the sky");
}

/// Between walls the wind and the slides leave even sand. The slope that lets it slide is taken between four points, and points
/// that are high and low by turns have none there: rows of them once stood 4 m high beside walls.
fn between_walls() {
    const N: usize = 256;
    let (gpu, _) = native::open();
    let works = Works::new(&gpu);
    // aslant to the grid, as the land goes round
    let rock: Vec<f32> = (0..N * N).map(|i| if (i % N + 2 * (i / N)) % 128 < 40 { 40. } else { 0. }).collect();
    let wave = |v: usize, many: f32| (v as f32 / N as f32 * many * std::f32::consts::TAU).sin();
    let sand = |i: usize| if rock[i] > 0. { 0. } else { 8. + 3. * wave(i % N, 5.) * wave(i / N, 7.) };
    let sand: Vec<f32> = (0..N * N).map(sand).collect();
    let mut bench = Bench::new(&gpu, &works, [N as u32; 2], 2., true, false);
    bench.lay(&gpu, 0, &sand, &rock, &[1.; N * N], &[]);
    let wind = |i: usize| {
        let to = 20. + 20. * (i as f32 * 0.7).sin();
        Wind { to, strength: 1.25, dt: 1.6, reach: 2., creep: 0.6, fade: 1. }
    };
    bench.calm(&gpu, &works, &wind(0), 12);
    bench.blow(&gpu, &works, &(0..160).map(wind).collect::<Vec<_>>());
    let number = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let look = |bench: &Bench| -> Vec<[f32; 2]> {
        native::read(&gpu, bench.land()).chunks_exact(8).map(|b| [number(b), number(&b[4..])]).collect()
    };
    let all = |land: &[[f32; 2]]| land.iter().map(|l| f64::from(l[0])).sum::<f64>();
    let before = all(&look(&bench));
    bench.slide(&gpu, &works, &wind(0), 30);
    let land = look(&bench);
    let at = |x: usize, y: usize| land[y % N * N + x % N];
    // how far a point stands above the four beside it, for every second one the other way round, in the mean of 4 x 4
    let row = |x: usize, y: usize| {
        let high = |x: usize, y: usize| at(x, y)[0] + at(x, y)[1];
        let one = |x: usize, y: usize| {
            let beside = high(x + 1, y) + high(x + N - 1, y) + high(x, y + 1) + high(x, y + N - 1);
            (high(x, y) - 0.25 * beside) * if (x + y).is_multiple_of(2) { 0.5 } else { -0.5 }
        };
        let open = (0..36).all(|k| at(x + N - 1 + k % 6, y + N - 1 + k / 6)[0] > 0.05);
        open.then(|| (0..16).map(|k| one(x + k % 4, y + k / 4)).sum::<f32>().abs() / 16.)
    };
    let rows: Vec<f32> = (0..N * N).filter_map(|i| row(i % N, i / N)).collect();
    let most = rows.iter().fold(0f32, |a, b| a.max(*b));
    let more = all(&land) / before - 1.;
    println!(
        "between walls: rows of single points up to {most:.3} m high, {:.4} % more sand after sliding",
        100. * more
    );
    assert!(rows.len() > N * N / 4, "hardly any sand between the walls");
    assert!(most < 0.05, "rows of points that are high and low by turns");
    assert!(more.abs() < 1e-4, "sand came from nowhere, or went there");
}

/// The sand that runs over the ground: at any moment about as much as `running.wgsl` counts on, but not in the same places.
fn streamers() {
    const MEAN: f32 = 0.0975;
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let mut scene = Scene::new(gpu, FORMAT, effort, [64, 138], 0);
    let (mut last, mut means, mut most) = (vec![], vec![], 0f32);
    for _ in 0..12 {
        scene.blow(2., 0.7);
        let sand: Vec<f32> = native::numbers::<1>(&scene.gpu, scene.running()).into_iter().flatten().collect();
        assert!(sand.iter().all(|v| (0. ..1.51).contains(v)), "more sand than the wind lifts");
        means.push(sand.iter().sum::<f32>() / sand.len() as f32 / MEAN);
        most = sand.iter().fold(most, |a, v| a.max(*v / MEAN));
        let changed = sand.iter().zip(&last).map(|(a, b): (&f32, &f32)| (a - b).abs()).sum::<f32>() / sand.len() as f32;
        assert!(last.is_empty() || changed > 0.4 * MEAN, "the streamers stand still");
        last = sand;
    }
    let mean = means.iter().sum::<f32>() / means.len() as f32;
    let [low, high] = [f32::min, f32::max].map(|f| means.iter().copied().reduce(f).expect("some"));
    println!("streamers: {mean:.2} of what is taken for their mean ({low:.2} to {high:.2}), at most {most:.1}");
    assert!((0.9..1.1).contains(&mean) && low > 0.75 && high < 1.25, "`MEAN` in `running.wgsl` is not the mean");
}

/// Hands move the view, also when they come and go between two frames; two taps on the sand lead there, and two on the sky
/// back. Behind the icons of a home screen nothing of that happens.
fn quick_hands(device: &Device, queue: &Queue, plain: Input) {
    let plain = Input { settings: &[3., 0., 0.25, 0.], ..plain };
    let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 0, &plain);
    let t = picture(device, w.resize(64, 138, 1., 0));
    let mut look = |moves: Moves| {
        // a key is held for a while
        for _ in 0..if moves.travels() { 20 } else { 1 } {
            w.frame(&t.create_view(&Default::default()), &Input { moves, ..plain });
        }
        // until it stands still again, also after the way back from afar
        for _ in 0..70 {
            w.frame(&t.create_view(&Default::default()), &Input { dt: 0.1, ..plain });
        }
        headless::bytes(device, queue, &t, 0)
    };
    let apart =
        |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>() / a.len() as f32;
    let first = look(Moves::default());
    let on = Moves { on: 1, ..Moves::default() };
    for (name, moves) in [
        ("a drag", Moves { look: [0.3, 0.], ..on }),
        ("a flick", Moves { flick: [2., 0.], ..on }),
        ("two fingers", Moves { pan: [0., 0.4], at: [0.5, 0.7], ..on }),
        ("two that spread", Moves { zoom: 3., at: [0.5, 0.7], ..on }),
        ("a walk", Moves { walk: [0., 1.], rise: 1., run: 1, ..on }),
        ("two taps", Moves { tap: [0.5, 0.7, 2.], ..on }),
    ] {
        let moved = apart(&first, &look(moves));
        let back = apart(&first, &look(Moves { tap: [0.5, 0.02, 2.], ..on }));
        println!("quick hands, {name}: the picture changes by {moved:.1} of 255, and by {back:.1} once it is back");
        assert!(moved > 2. && back < 1.5, "{name}");
        let none = apart(&first, &look(Moves { on: 0, ..moves }));
        assert!(none < 1.5, "{name} on a home screen");
    }
}

/// Whoever comes back to a place in the morning sees the sun come up, as they saw it set. But who has turned away by hand is not
/// turned round.
fn best_light(device: &Device, queue: &Queue, plain: Input) {
    for place in [1, 2, 4, 5] {
        let settings = [place as f32, 0., 0.25, 0.];
        let plain = Input { settings: &settings, ..plain };
        let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 0, &plain);
        let t = picture(device, w.resize(64, 138, 1., 0));
        // how many points of the picture are as bright as the sun
        let mut sun = |hour: f32, back: bool, moves: Moves| {
            for dt in [if back { 0. } else { 0.1 }, 0.1] {
                w.frame(&t.create_view(&Default::default()), &Input { hour, dt, moves, ..plain });
            }
            headless::bytes(device, queue, &t, 0).chunks(4).filter(|p| p[0].min(p[1]) > 235).count()
        };
        let still = Moves::default();
        let [evening, morning, day] = [17., 7., 12.].map(|hour| sun(hour, true, still));
        sun(7., true, still);
        let away = sun(7., false, Moves { on: 1, look: [4., 0.], ..still });
        let later = sun(7.1, true, still);
        println!(
            "{}: the sun has {evening} points in the evening, {morning} in the morning and {day} at noon; {away} once \
             somebody has turned away, and {later} when they come back",
            PLACES[place].name
        );
        assert!(evening > 20 && morning > 20 && day == 0 && away == 0 && later == 0);
    }
}

/// At sunset, at noon and under a high moon all sides of a dune get nearly the same light. The setting "Relief" has to tell them apart, and leave the sky alone.
fn relief(device: &Device, queue: &Queue, plain: Input) {
    let bright = |hour: f32, relief: f32| {
        let settings = [0., 0., 0.25, 0., 0., 0., 0., 0., 1., 0., relief];
        let plain = Input { hour, settings: &settings, ..plain };
        let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 1, &plain);
        let t = picture(device, w.resize(320, 208, 1., 1));
        for dt in [0., 0.1] {
            w.frame(&t.create_view(&Default::default()), &Input { dt, ..plain });
        }
        let wide = t.width() as usize;
        let all: Vec<f32> = headless::bytes(device, queue, &t, 0)
            .chunks(4)
            .map(|p| p[..3].iter().map(|v| f32::from(*v)).sum::<f32>() / 3.)
            .collect();
        let high = all.len() / wide;
        // the dune fills the lower part, from side to side
        let mut land = all[high * 11 / 20 * wide..].to_vec();
        land.sort_by(f32::total_cmp);
        let spread = land[land.len() * 19 / 20] - land[land.len() / 20];
        (spread, all[..high / 5 * wide].to_vec())
    };
    for hour in [17.72, 12., 23.] {
        let [(flat, sky), (usual, same), (most, _)] = [0., 100., 200.].map(|r| bright(hour, r));
        let off = sky.iter().zip(&same).map(|(a, b)| (a - b).abs()).sum::<f32>() / sky.len() as f32;
        println!("relief at {hour} h: the land spreads over {flat:.0}, {usual:.0} and {most:.0} of 255, and the sky is {off:.2} off");
        assert!(usual > flat * 1.35 && most > usual * 1.15 && off < 1.);
    }
    assert!(bright(12., f32::NAN).0 == bright(12., 100.).0);
}

/// Whoever chooses another place gets there at once, also as long as the land that is asked for is not made. And a flight goes on
/// meanwhile.
fn chosen_places(device: &Device, queue: &Queue, plain: Input, only: Option<usize>) {
    let apart =
        |a: &[u8], b: &[u8]| a.iter().zip(b).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>() / a.len() as f32;
    let lands = [("the first land", 0., 0.), ("little sand", 0., 2.), ("another land each day", 1., 0.)];
    for (_, (name, land, sand)) in lands.into_iter().enumerate().filter(|l| only.is_none_or(|k| k == l.0)) {
        // somebody left it at another place than the first last time
        let mut now = [3., 0., 0.25, 0., if sand > 0. { 1. } else { 0. }, land, sand];
        let plain = Input { gsr2: land > 0., ..plain };
        let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 0, &Input { settings: &now, ..plain });
        let t = picture(device, w.resize(64, 138, 1., 0));
        let mut look = |place: usize, dt: f32| {
            now[0] = place as f32;
            // whoever flies does so three times as fast
            let on = Moves { on: 1, walk: [0., if place == 9 { 1. } else { 0. }], run: 1, ..Moves::default() };
            let input = Input { dt, settings: &now, moves: on, ..plain };
            w.frame(&t.create_view(&Default::default()), &input);
            headless::bytes(device, queue, &t, 0)
        };
        let mut last = look(3, 0.);
        let mut least = f32::MAX;
        for place in [1, 6, 8, 0, 4, 2, 9] {
            look(place, 1. / 30.);
            let next = look(place, 1. / 30.);
            let by = apart(&last, &next);
            assert!(by > 5., "{name}: nobody gets to {}, the picture changes by {by:.1}", PLACES[place].name);
            (last, least) = (next, least.min(by));
        }
        // the flight ends, and after a dark moment the next one begins
        let light = |all: &[u8]| all.chunks(4).map(|p| f32::from(p[0])).sum::<f32>() / (all.len() / 4) as f32;
        let ends = (0..500).position(|_| light(&look(9, 0.1)) < 4.);
        let ends = ends.unwrap_or_else(|| panic!("{name}: no second flight"));
        let next = (0..20).map(|_| look(9, 0.1)).last().expect("a picture");
        let goes_on = apart(&next, &look(9, 0.1));
        println!("{name}: each choice changes the picture by {least:.1} of 255 or more, and flights go on after {ends} pictures");
        assert!(light(&next) > 20. && goes_on > 0.05, "{name}: the second flight stands still");
    }
}

/// A picture gets as many pixels as the app says, in a window that stays as it is, or as many as somebody chose. Where the eye
/// is and what time it is have nothing to do with that.
fn as_sharp_as_told(device: &Device, queue: &Queue, plain: Input) {
    for gsr2 in [false, true] {
        // the endless flight, so that everything moves
        let plain = Input { gsr2, settings: &[9., 0.5, 0.25, 0.], ..plain };
        let run = |scales: [(f32, bool); 5]| {
            let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 1, &plain);
            let size = w.resize(100, 200, 2., 1);
            let drawn = scales.map(|(share, native)| {
                let size = w.scale(share, native);
                let t = picture(device, size);
                for _ in 0..3 {
                    w.frame(&t.create_view(&Default::default()), &plain);
                }
                (size, w.drawn())
            });
            // a turn of the phone does not make it forget the share
            w.scale(0.5, false);
            w.resize(200, 100, 2., 1);
            assert!(w.drawn()[1] < 45);
            w.resize(100, 200, 2., 1);
            w.scale(1., false);
            let t = picture(device, size);
            w.frame(&t.create_view(&Default::default()), &Input { dt: 1e-3, ..plain });
            (size, drawn, headless::bytes(device, queue, &t, 0))
        };
        let own = (1., false);
        let (size, all, one) = run([own; 5]);
        let (_, drawn, other) = run([own, (0.4, false), (0.25, true), (1., true), own]);
        println!("pixels, GSR 2 {gsr2}: {size:?}, {drawn:?}");
        let (large, land) = if gsr2 { ((100, 200), [60, 120]) } else { ((75, 150), [75, 150]) };
        assert_eq!((size, all), (large, [(large, land); 5]));
        assert_eq!(drawn[0], drawn[4]);
        assert_eq!(drawn[1], (large, land.map(|n| n * 2 / 5)));
        assert_eq!(drawn[2], (if gsr2 { (50, 100) } else { (25, 50) }, [25, 50]));
        assert_eq!(drawn[3], ((100, 200), if gsr2 { [95, 190] } else { [100, 200] }));
        let apart = one.iter().zip(&other).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>() / one.len() as f32;
        println!("in the end the picture is {apart:.2} of 255 from one that always had the same share");
        assert!(apart < if gsr2 { 3. } else { 0.5 }, "it jumped");
    }
}

/// GSR 2 puts many pictures together, but the first has to do alone, and so has the first after a jump of the clock.
fn upscaled() {
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let mut scene = Scene::new(gpu, FORMAT, effort, [64, 138], 5);
    let t = picture(&scene.gpu.device, (64, 138));
    // how bright each of 2 x 2 pixels is, on average over the picture
    let mut look = |upscale: f32| {
        scene.set_upscale(upscale);
        scene.frame(&t.create_view(&Default::default()), &STILL);
        let mut sum = [0.; 4];
        for (i, p) in native::read(&scene.gpu, &t).chunks_exact(4).enumerate() {
            sum[i % 2 + i / 64 % 2 * 2] += f32::from(p[0]) / (64. * 138. / 4.);
        }
        sum
    };
    let whole = look(1.);
    for by in [1.5, 2.] {
        let small = look(by);
        let far = (0..4).map(|i| (small[i] - whole[i]).abs()).fold(0., f32::max);
        println!("GSR 2 x {by}: the first picture is at most {far:.1} of 255 off");
        assert!(far < 4., "{small:?} instead of {whole:?}");
    }
    // between two places it goes dark
    let shown = [1., 0.5, 0.].map(|light| {
        scene.frame(&t.create_view(&Default::default()), &Now { light, ..STILL });
        let all = native::read(&scene.gpu, &t);
        all.chunks_exact(4).map(|p| f32::from(p[1])).sum::<f32>() / all.len() as f32 * 4.
    });
    assert!(shown[1] < 0.6 * shown[0] && shown[2] < 1., "it does not go dark: {shown:?}");
    let mut at = |hour: f32| {
        scene.frame(&t.create_view(&Default::default()), &Now { hour, dt: 1. / 60., wind: 0., ..STILL });
        native::read(&scene.gpu, &t)
    };
    let day = at(16.);
    for _ in 0..20 {
        at(22.);
    }
    let again = at(16.);
    let far = day.iter().zip(&again).map(|(a, b)| f32::from(a.abs_diff(*b))).sum::<f32>() / day.len() as f32;
    println!("GSR 2: a picture of the day is {far:.1} of 255 off if there was night before it");
    assert!(far < 2.);
}

/// How many milliseconds this thread has worked by now. While it waits for a software driver that does not count.
fn worked() -> f32 {
    extern "C" {
        fn clock_gettime(clock: i32, time: *mut [i64; 2]) -> i32;
    }
    let own = if cfg!(target_os = "macos") { 16 } else { 3 };
    let mut time = [0; 2];
    assert_eq!(unsafe { clock_gettime(own, &mut time) }, 0, "there is no such clock");
    (time[0] as f64 * 1e3 + time[1] as f64 / 1e6) as f32
}

/// While somebody waits for a new land they see it from above, and then come down to the place. That has to look like one
/// movement: no picture waits for long, and the view gets under way and comes to rest bit by bit.
fn zoom(seed: u32, place: usize) {
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let mut scene = Scene::new(gpu, FORMAT, effort, [64, 138], place);
    scene.make(Origin { seed, sand: if seed == 0 { Sand::Thin } else { Sand::Deep } }, true);
    let t = picture(&scene.gpu.device, (64, 138));
    let view = t.create_view(&Default::default());
    // for each picture: ms of the processor, how much of the land is made, and how wide the view is
    let mut all: Vec<[f32; 3]> = vec![];
    loop {
        let before = worked();
        let there = scene.work(1. / 60.);
        let ms = worked() - before;
        if there {
            break;
        }
        scene.frame(&view, &Now { dt: 1. / 60., ..STILL });
        scene.gpu.device.poll(PollType::wait_indefinitely()).expect("the device is gone");
        all.push([ms, scene.making().unwrap_or(1.), scene.from_above().map_or(0., |v| v.1)]);
        assert!(all.len() < 20000, "it is never ready");
    }
    let first = (1..all.len()).find(|k| all[*k][2] > 0. && all[*k][2] < all[*k - 1][2]).expect("nobody comes down");
    let (mut last, mut jump, mut fast) = (0f32, 0f32, 0f32);
    for k in first..all.len() {
        let by = (all[k - 1][2] / all[k][2]).ln();
        (jump, fast, last) = (jump.max((by - last).abs()), fast.max(by.abs()), by);
        assert!(all[k][1] >= all[k - 1][1], "picture {k}: less of the land is made than before");
    }
    let mut ms: Vec<f32> = all[first..].iter().map(|a| a[0]).collect();
    ms.sort_by(f32::total_cmp);
    let (often, most) = (ms[ms.len() * 95 / 100], ms[ms.len() - 1]);
    let down = all[first - 1][2] / all[all.len() - 1][2];
    println!(
        "zoom to {}: after {first} pictures, {} pictures long, {down:.1} times as close. The fastest one is {:.2} % closer than \
         the one before, and none changes that by more than {:.2} %. Beside them 95 of 100 times up to {often:.1} ms, at most {most:.1} ms",
        PLACES[place].name,
        all.len() - first,
        fast * 100.,
        jump * 100.
    );
    // the clock says that every picture was in time, as with a very fast graphics card
    let long = all.len() as f32 / 60.;
    println!("All in all {long:.1} s, if no picture had to wait for the graphics card");
    assert!(long < 6.5, "a new land takes too long, however fast the graphics card is");
    assert!(down > 5., "it goes dark before anybody is there");
    assert!(jump < 0.0015 && fast < 0.025, "the view jumps");
    assert!(often < 12. && most < 60., "pictures have to wait");
}

/// The endless flight goes on as long as one likes: another kind and another light each time, and other land after some of
/// them. Nothing that is worked out on the way takes long at once.
fn flights(seed: u32, lands: usize) {
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let mut scene = Scene::new(gpu, FORMAT, effort, [64, 138], 9);
    scene.make(Origin { seed, sand: Sand::Deep }, false);
    while scene.making().is_some() {
        scene.work(0.05);
        scene.gpu.device.poll(PollType::wait_indefinitely()).expect("the device is gone");
    }
    // it has got light
    scene.work(5.);
    let t = picture(&scene.gpu.device, (64, 138));
    let view = t.create_view(&Default::default());
    let (mut kinds, mut lights, mut sites) = (vec![], vec![], vec![scene.at()]);
    let mut times: Vec<f32> = vec![];
    while sites.len() <= lands {
        let track = scene.flying(None).expect("nobody flies").0.clone();
        scene.frame(&view, &Now { hour: 16.6, ..STILL });
        for share in [0.1, 0.5, 0.9] {
            scene.flying(Some(share * track.long()));
            scene.frame(&view, &Now { hour: 16.6, ..STILL });
            let pixels = native::read(&scene.gpu, &t);
            let bright = pixels.chunks_exact(4).map(|p| f32::from(p[1])).sum::<f32>() / (64. * 138.);
            assert!(bright > 25., "{:?} is dark: {bright} of 255", track.kind);
        }
        let from = scene.as_it_is().noon - (16.6 - 12.) / 6. * 100.;
        let off = ((from - track.at(track.heart).to + 540.).rem_euclid(360.) - 180.).abs();
        let (kind, long) = (track.kind.expect("a kind"), track.long());
        println!("  {kind:?} at {:.0?} for {long:.0} s, the sun {off:.0} degrees to one side", scene.at());
        kinds.push(track.kind);
        lights.push(off);
        // two flights over each land
        if kinds.len() % 2 == 0 {
            let (start, before_all) = (std::time::Instant::now(), times.len());
            while !scene.ready() {
                let before = worked();
                scene.hurry(1. / 30.);
                times.push(worked() - before);
                scene.gpu.device.poll(PollType::wait_indefinitely()).expect("the device is gone");
                assert!(start.elapsed().as_secs() < 1200, "the next land is never ready");
            }
            let pictures = times.len() - before_all;
            println!(
                "  the next land beside {pictures} pictures: {:.0} s if there are 30 a second",
                pictures as f32 / 30.
            );
        }
        scene.flying(Some(track.long()));
        while scene.flying(None).expect("nobody flies").1 > 0. {
            scene.work(0.1);
        }
        scene.work(5.);
        if scene.at() != *sites.last().expect("some") {
            sites.push(scene.at());
        }
    }
    times.sort_by(f32::total_cmp);
    let at = |share: f32| times[((times.len() - 1) as f32 * share) as usize];
    let long = times.iter().filter(|t| **t > 8.).count();
    println!(
        "{} flights over {lands} lands. What is worked out beside a picture: {:.1} ms, 1 of 100 {:.1} ms, at most {:.1} ms, \
         {long} of {} over 8 ms",
        kinds.len(),
        at(0.5),
        at(0.99),
        at(1.),
        times.len()
    );
    assert!(kinds.windows(2).all(|k| k[0] != k[1]), "the same kind twice in a row");
    for third in [0. ..50., 50. ..125., 125. ..181.].into_iter().filter(|_| kinds.len() > 3) {
        assert!(lights.iter().any(|l| third.contains(l)), "the sun is never {third:?} degrees to one side: {lights:?}");
    }
}

/// The wind at one spot for an hour, many times over, against what Stout and Zobeck (1997) measured for three hours in a storm.
fn gusts() {
    const HOUR: usize = 3600;
    const SPOTS: usize = 256;
    let (gpu, _) = native::open();
    let effort = Effort { fine: 1., samples: 4, upscale: 1., metalfx: false, turn: 0. };
    let scene = Scene::new(gpu, FORMAT, effort, [64, 138], 5);
    let Gpu { device, queue, .. } = &scene.gpu;
    let common = include_str!("../../../core/src/shaders/common.wgsl");
    let (from, to) = (common.find("fn gust(").expect("no gusts"), common.find("fn dusty(").expect("no dust"));
    let code = format!(
        "@group(0) @binding(0) var noise_t: texture_2d<f32>;
        @group(0) @binding(1) var round_: sampler;
        @group(0) @binding(2) var<storage, read_write> wind: array<f32>;
        {}
        @compute @workgroup_size(16) fn main(@builtin(global_invocation_id) id: vec3u) {{
            // the second half of the spots are the first ones again, when the clock has gone round
            let k = f32(id.y % {}u);
            let spot = vec2f(k*0.618034 % 1., k*0.754878 % 1.)*vec2f(16384., 6144.);
            wind[id.y*{HOUR}u + id.x] = gust(spot, f32(id.x) + 8192.*f32(id.y/{}u), 1.).x;
        }}",
        &common[from..to],
        SPOTS / 2,
        SPOTS / 2
    );
    let module =
        device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(code.into()) });
    let pipeline = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: None,
        compilation_options: Default::default(),
        cache: None,
    });
    let size = (HOUR * SPOTS * 4) as u64;
    let buffer =
        |usage| device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
    let (out, back) = (
        buffer(BufferUsages::STORAGE | BufferUsages::COPY_SRC),
        buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
    );
    let sampler = device.create_sampler(&SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: MipmapFilterMode::Linear,
        ..Default::default()
    });
    let resources =
        [BindingResource::TextureView(scene.noise()), BindingResource::Sampler(&sampler), out.as_entire_binding()];
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[0, 1, 2].map(|i| BindGroupEntry { binding: i, resource: resources[i as usize].clone() }),
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    let mut pass = encoder.begin_compute_pass(&Default::default());
    pass.set_pipeline(&pipeline);
    pass.set_bind_group(0, &group, &[]);
    pass.dispatch_workgroups((HOUR / 16) as u32, SPOTS as u32, 1);
    drop(pass);
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.map_async(MapMode::Read, .., |r| r.expect("cannot read the wind"));
    device.poll(PollType::wait_indefinitely()).expect("the device is gone");
    let bytes = back.get_mapped_range(..).expect("cannot read the wind").to_vec();
    let wind: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();

    let (first, again) = wind.split_at(wind.len() / 2);
    let jump = first.iter().zip(again).map(|(a, b)| (a - b).abs()).fold(0., f32::max);
    assert!(jump < 0.03, "the wind jumps by {jump} when its clock goes round");
    let mean = |w: &[f32]| w.iter().sum::<f32>() / w.len() as f32;
    let spread = |w: &[f32]| (w.iter().map(|v| (v - mean(w)).powi(2)).sum::<f32>() / w.len() as f32).sqrt();
    let of_all = |f: &dyn Fn(&[f32]) -> f32| mean(&wind.chunks_exact(HOUR).map(f).collect::<Vec<_>>());
    let hour = of_all(&|w| spread(w) / mean(w));
    let minutes = of_all(&|w| mean(&w.chunks_exact(300).map(|m| spread(m) / mean(m)).collect::<Vec<_>>()));
    let most = of_all(&|w| w.iter().fold(0., |a: f32, v| a.max(*v)) / mean(w));
    let least = of_all(&|w| w.iter().fold(9., |a: f32, v| a.min(*v)) / mean(w));
    println!("gusts: {:.3} on the whole, {hour:.3} off that in an hour, {minutes:.3} in five minutes", mean(&wind));
    println!("the strongest second {most:.2} and the weakest {least:.2} times the mean, and a jump of {jump:.4} when the clock goes round");
    // how often sand moves, for the mean wind and the threshold of the two hours that the paper lists in full
    for (storm, needs, moves) in [(12.58, 13.75, 0.26), (10.72, 13.26, 0.06)] {
        let share = wind.iter().filter(|w| **w * storm > needs).count() as f32 / wind.len() as f32;
        println!("at {storm} m/s sand moves {:.1} % of the time, measured {:.1} %", 100. * share, 100. * moves);
        assert!((share - moves).abs() < 0.06);
    }
    assert!((mean(&wind) - 1.).abs() < 0.05 && (0.14..0.18).contains(&hour) && (0.11..0.16).contains(&minutes));
    assert!((1.45..1.7).contains(&most) && (0.42..0.65).contains(&least));
}

fn main() {
    let half = std::env::args().nth(1);
    let number = |n| std::env::args().nth(n).map(|a| a.parse().expect("not a number"));
    let places: Vec<usize> = (number(2).unwrap_or(0)..PLACES.len()).step_by(number(3).unwrap_or(1).max(1)).collect();
    if matches!(half.as_deref(), None | Some("slides")) {
        slides();
        between_walls();
        streamers();
    }
    if matches!(half.as_deref(), None | Some("gusts")) {
        gusts();
    }
    if matches!(half.as_deref(), Some("slides" | "gusts")) {
        return;
    }
    if half.as_deref() == Some("flights") {
        return flights(number(2).unwrap_or(0) as u32, number(3).unwrap_or(4));
    }
    if half.as_deref() == Some("zoom") {
        return zoom(number(2).unwrap_or(0) as u32, number(3).unwrap_or(3));
    }
    let limits = |most: Limits, _| Limits::downlevel_defaults().using_resolution(most);
    let card = headless::open(Features::empty(), Features::empty(), limits);
    let (device, queue) = (card.device, card.queue);
    let wrong = Arc::new(AtomicUsize::new(0));
    let count = wrong.clone();
    device.on_uncaptured_error(Arc::new(move |e: Error| {
        eprintln!("{e}");
        count.fetch_add(1, Ordering::Relaxed);
    }));

    let nan = f32::NAN;
    let hand = Moves { on: 1, ..Moves::default() };
    let plain = Input {
        dt: 1. / 30.,
        hour: 17.,
        settings: &[0., 0.5, 0.25, 0., 0.],
        page: 0.5,
        tilt: [0.; 2],
        day: 20_000,
        luck: 0,
        gsr2: false,
        metalfx: false,
        moves: Moves::default(),
    };
    let one = Moves { held: 1, ..hand };
    let two = Moves { held: 2, at: [0.5, 0.8], ..hand };
    let odd = [
        ("plain", plain),
        ("back again", Input { dt: 0., ..plain }),
        ("another place", Input { settings: &[4., 1., 1., 1.], ..plain }),
        ("sand up close", Input { settings: &[7., 0.5, 0.2, 0.], ..plain }),
        ("from the rocks", Input { settings: &[10., 0.5, 0.25, 0.], ..plain }),
        ("another each time", Input { settings: &[11., 0., 0., 0.], dt: 0., ..plain }),
        ("another land", Input { settings: &[3., 0.5, 0.25, 0., 0., 1.], ..plain }),
        ("the day after", Input { settings: &[3., 0.5, 0.25, 0., 0., 1.], day: 20_001, dt: 0., ..plain }),
        ("the first land again", Input { settings: &[3., 0.5, 0.25, 0., 0., 0.], ..plain }),
        ("little sand", Input { settings: &[3., 0.5, 0.25, 0., 0., 0., 2.], ..plain }),
        ("that on another land", Input { settings: &[3., 0.5, 0.25, 0., 0., 1., 1.], ..plain }),
        ("no such depth", Input { settings: &[3., 0.5, 0.25, 0., 0., nan, 99.], ..plain }),
        ("deep sand again", Input { settings: &[3., 0.5, 0.25, 0., 0., 0., 0.], ..plain }),
        ("no such place", Input { settings: &[99., 7., -3., 5.], ..plain }),
        ("below zero", Input { settings: &[-3., nan, nan, nan], ..plain }),
        ("no settings", Input { settings: &[], ..plain }),
        ("a flight", Input { settings: &[9., 0.5, 0.25, 0.], ..plain }),
        ("farther on", Input { settings: &[9., 0.5, 0.25, 0.], dt: 0.1, page: 1., ..plain }),
        (
            "looking back there",
            Input { settings: &[9., 1., 1., 1.], moves: Moves { look: [0.9, 0.1], ..one }, ..plain },
        ),
        (
            "faster there",
            Input { settings: &[9., 1., 1., 1.], moves: Moves { walk: [nan, 1.], run: 1, ..hand }, ..plain },
        ),
        ("no pace there", Input { settings: &[9., 1., 1., 1.], moves: Moves { walk: [0., nan], ..hand }, ..plain }),
        ("a film there", Input { settings: &[9., 1., 1., 1., 1.], dt: 0.1, ..plain }),
        ("midnight", Input { hour: 0., ..plain }),
        ("24", Input { hour: 24., ..plain }),
        ("no hour", Input { hour: nan, ..plain }),
        ("sunrise", Input { hour: 6., page: 0., tilt: [1., 1.], ..plain }),
        ("sunset", Input { hour: 18., page: 1., tilt: [-1., -1.], ..plain }),
        ("far off", Input { hour: -1e9, page: nan, tilt: [nan, 1e30], ..plain }),
        ("long wait", Input { dt: 1e6, ..plain }),
        ("time runs back", Input { dt: -5., ..plain }),
        ("a finger", Input { moves: Moves { look: [0.2, -0.1], ..one }, ..plain }),
        ("two of them", Input { moves: Moves { pan: [0.1, 0.3], zoom: 1.7, ..two }, ..plain }),
        ("odd fingers", Input { moves: Moves { look: [nan; 2], pan: [f32::INFINITY; 2], zoom: nan, ..two }, ..plain }),
        ("farther than far", Input { moves: Moves { at: [nan, 7.], pan: [1e9; 2], zoom: 1e-9, ..two }, ..plain }),
        ("odd steps", Input { moves: Moves { walk: [nan, 1e9], rise: nan, flick: [nan; 2], ..hand }, ..plain }),
        ("odd taps", Input { moves: Moves { tap: [nan, 1e9, 2.], ..hand }, ..plain }),
        ("let go", Input { moves: hand, ..plain }),
        ("still", Input { moves: Moves { pause: 1, walk: [0., 1.], ..hand }, ..plain }),
        ("elsewhere after that", Input { settings: &[3., 0.5, 0.2, 0.], ..plain }),
        ("a finger at night", Input { hour: 1., moves: Moves { look: [0.5, 0.], ..one }, ..plain }),
        ("two taps", Input { moves: Moves { tap: [0.5, 0.8, 2.], ..hand }, ..plain }),
    ];
    let mut w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, 7, &odd[9].1);
    if matches!(half.as_deref(), None | Some("days")) {
        days(&device, &queue, &mut w, plain, &places);
        assert_eq!(0, wrong.load(Ordering::Relaxed));
    }
    if half.as_deref() == Some("days") {
        return;
    }
    if matches!(half.as_deref(), None | Some("hands")) {
        quick_hands(&device, &queue, plain);
    }
    if matches!(half.as_deref(), None | Some("light")) {
        best_light(&device, &queue, plain);
    }
    if matches!(half.as_deref(), None | Some("relief")) {
        relief(&device, &queue, plain);
    }
    if matches!(half.as_deref(), None | Some("places")) {
        chosen_places(&device, &queue, plain, number(2));
    }
    if matches!(half.as_deref(), None | Some("sharp")) {
        as_sharp_as_told(&device, &queue, plain);
    }
    assert_eq!(0, wrong.load(Ordering::Relaxed));
    if matches!(half.as_deref(), Some("hands" | "light" | "sharp" | "places")) {
        return;
    }
    upscaled();
    let scales = [(1., false), (0.4, false), (0.5, true), (1., true), (nan, false), (0., true), (9., true)];
    let sizes = [(180, 390, 2.6), (1, 1, 1.), (1, 900, 3.), (700, 3, 0.), (333, 217, nan), (0, 0, 2.)];
    for (n, (wide, high, density)) in sizes.into_iter().enumerate() {
        let quality = n as u32 % 4;
        if n % 2 == 1 {
            // the app makes the scene again for that
            w = Wallpaper::new(device.clone(), queue.clone(), FORMAT, quality, &Input { gsr2: true, ..plain });
        }
        let mut size = w.resize(wide, high, density, quality);
        let mut t = picture(&device, size);
        for (i, (name, input)) in odd.iter().enumerate().skip(if n > 1 { 6 } else { 0 }) {
            let before = wrong.load(Ordering::Relaxed);
            if i % 4 == 3 {
                // more or fewer pixels, between any two frames
                let (share, native) = scales[i / 4 % scales.len()];
                size = w.scale(share, native);
                t = picture(&device, size);
            }
            assert!(size.0 > 0 && size.1 > 0);
            w.frame(&t.create_view(&Default::default()), input);
            device.poll(PollType::wait_indefinitely()).expect("the device is gone");
            assert_eq!(before, wrong.load(Ordering::Relaxed), "{name} at {size:?}");
        }
        println!("{wide} x {high}: fine, drawn at {} x {}", size.0, size.1);
    }
}
