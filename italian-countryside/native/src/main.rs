//! Draws the scene to PNG files without a window.
//!
//! native [--size WxH] [--quality low|medium|high] [--scale SHARE] [--time] [--map FILE] [--assets FOLDER] SHOT...
//! where SHOT is `out.png:key=value,key=value,...`; keys: hour, wind, clouds, frames, dt.
//! view=N looks from one of the views; pos=x/y/z (y above the ground), at=x/y/z and fov (upright, in degrees) change it
//! from there on. s=N stands on the track so many metres from its beginning and looks along it.
//! To act like a visitor while the frames run: walk=right/forward walks, turn=right/up turns by so many degrees a second,
//! ride=1 gets on the bicycle.
//! --count tells what takes the most triangles, in thousands for the picture and for the shadows: the mean of the last four
//! frames, as the shadow maps take turns. Give it eight frames or more.
//! --scale renders this share of the pixels along an edge, as the page does where the frame rate drops.
//! --time tells how long each pass of a frame took on average over all but the first. --map draws the land from above,
//! --heights x0/z0/x1/z1 prints how high it is along a line, and --track 20 where the track is every 20 metres.

mod map;

use italian_countryside::assets::{Pictures, files};
use italian_countryside::gfx::Gfx;
use italian_countryside::glam::{Vec2, Vec3, vec2, vec3};
use italian_countryside::{Camera, Engine, Input, Quality, Timer, VIEWS, camera};
use std::collections::HashMap;
use std::future::Future;
use std::path::Path;
use std::task::{Context, Poll, Waker};
use std::time::Instant;
use wgpu::*;
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};

/// All pictures, decoded.
struct Folder(HashMap<String, (u32, u32, Vec<u8>)>);

impl Folder {
    fn load(at: &Path) -> Self {
        let names = files();
        let part = names.len().div_ceil(std::thread::available_parallelism().map_or(4, |n| n.get()));
        let done = std::thread::scope(|scope| {
            let jobs: Vec<_> = names
                .chunks(part)
                .map(|names| scope.spawn(move || names.iter().map(|n| (n.clone(), decode(&at.join(n)))).collect::<Vec<_>>()))
                .collect();
            jobs.into_iter().flat_map(|j| j.join().expect("decoder thread")).collect()
        });
        Self(done)
    }
}

fn decode(path: &Path) -> (u32, u32, Vec<u8>) {
    let file = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(file), options);
    let rgba = decoder.decode().unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (w, h) = decoder.dimensions().expect("size is known after decoding");
    (w as u32, h as u32, rgba)
}

impl Pictures for Folder {
    async fn put(&self, file: &str, queue: &Queue, to: &Texture) {
        let (w, _, rgba) = &self.0[file];
        let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None };
        queue.write_texture(to.as_image_copy(), rgba, layout, to.size());
    }
}

/// Runs work that never has to wait for anything.
fn run<T>(work: impl Future<Output = T>) -> T {
    match std::pin::pin!(work).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(t) => t,
        Poll::Pending => unreachable!("nothing here waits"),
    }
}

fn numbers(s: &str) -> Vec<f32> {
    s.split('/').map(|x| x.parse().expect("number")).collect()
}
fn vec(s: &str) -> Vec3 {
    let v = numbers(s);
    vec3(v[0], v[1], v[2])
}
fn pair(s: &str) -> Vec2 {
    let v = numbers(s);
    vec2(v[0], v[1])
}

static FAULTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn main() {
    let mut size = (1280u32, 720u32);
    let mut quality = Quality::high();
    let mut scale = None;
    let mut shots = vec![];
    let mut time = false;
    let mut count = false;
    let mut assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--size" => {
                let v = args.next().expect("a size");
                let (w, h) = v.split_once('x').expect("a size such as 1280x720");
                size = (w.parse().expect("number"), h.parse().expect("number"));
            }
            "--quality" => {
                quality = match args.next().as_deref() {
                    Some("high") => Quality::high(),
                    Some("medium") => Quality::medium(),
                    Some("low") => Quality::low(),
                    other => panic!("unknown quality {other:?}"),
                }
            }
            "--scale" => scale = Some(args.next().expect("a share").parse().expect("number")),
            "--assets" => assets = args.next().expect("a folder").into(),
            "--map" => map::draw(&args.next().expect("a file")),
            "--heights" => map::heights(&args.next().expect("x0/z0/x1/z1")),
            "--track" => map::track(&args.next().expect("a number of metres")),
            "--count" => count = true,
            "--time" => time = true,
            _ => shots.push(a),
        }
    }
    if shots.is_empty() {
        return;
    }
    quality.scale = scale.unwrap_or(quality.scale);
    let must = if time { Features::TIMESTAMP_QUERY } else { Features::empty() };
    let card = headless::open(must, Features::empty(), |_, _| Limits::default());
    println!("adapter: {}", card.name);
    let (device, queue) = (card.device, card.queue);
    // the first complaint ends it, but only after the shader's mistakes have been printed
    device.on_uncaptured_error(std::sync::Arc::new(|e| {
        eprintln!("{e}");
        FAULTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }));
    let begun = Instant::now();
    let folder = Folder::load(&assets);
    if time {
        println!("{:8.2} s  decoded all pictures", begun.elapsed().as_secs_f32());
    }
    let mut g = Gfx::new(device.clone(), queue.clone());
    let format = headless::FORMAT;
    let timer = time.then(|| Timer::new(&device));
    g.timer = None;
    let mut last = "";
    let mut e = run(Engine::build(g, format, size, quality, &folder, async |_, what| {
        headless::wait(&device);
        if time && what != last {
            println!("{:8.2} s  {what}", begun.elapsed().as_secs_f32());
            last = what;
        }
    }));
    headless::wait(&device);
    if FAULTS.load(std::sync::atomic::Ordering::Relaxed) > 0 {
        std::process::exit(1);
    }
    println!("ready in {:.2} s: {}", begun.elapsed().as_secs_f32(), e.built);
    e.time_with(timer);

    let canvas = headless::canvas(&device, [size.0, size.1], format);
    let view = canvas.create_view(&Default::default());
    let tall = size.0 < size.1;
    let mut eye = VIEWS[0].shot(tall);
    let mut hour = e.settings.hour;
    for shot in shots {
        let (path, opts) = shot.split_once(':').unwrap_or((&shot, ""));
        let (mut frames, mut dt, was) = (1, 1.0 / 60.0, eye);
        let (mut walk, mut turn, mut on) = (Vec2::ZERO, Vec2::ZERO, None);
        for kv in opts.split(',').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').expect("key=value");
            match k {
                "hour" => e.settings.hour = v.parse().expect("number"),
                "wind" => e.settings.wind = v.parse().expect("number"),
                "clouds" => e.settings.clouds = v.parse().expect("number"),
                "frames" => frames = v.parse().expect("number"),
                "dt" => dt = v.parse().expect("number"),
                "view" => eye = VIEWS[v.parse::<usize>().expect("number")].shot(tall),
                "fov" => eye.fov = v.parse().expect("number"),
                "pos" => eye.pos = vec(v),
                "at" => eye.at = vec(v),
                "s" => {
                    let s: f32 = v.parse().expect("number");
                    let (a, b) = (e.land().mark(s), e.land().mark(s + 14.0));
                    (eye.pos, eye.at) = (vec3(a.pos.x, 1.62, a.pos.z), vec3(b.pos.x, 1.2, b.pos.z));
                }
                "walk" => walk = pair(v),
                "turn" => turn = pair(v) * (std::f32::consts::PI / 180.0),
                "ride" => on = Some(v == "1"),
                _ => panic!("unknown key {k}"),
            }
        }
        if (eye.pos, eye.at, eye.fov) != (was.pos, was.at, was.fov) {
            let c: Camera = camera(&eye, e.land());
            e.stand([c.pos.x, c.pos.y, c.pos.z, c.yaw, c.pitch, c.fov]);
        }
        if e.settings.hour != hour {
            hour = e.settings.hour;
            e.settle();
        }
        if let Some(on) = on {
            e.ride(on);
        }
        let t = Instant::now();
        let mut spans: Vec<(&str, f64)> = vec![];
        let mut encoding = 0.0;
        // the shadow maps take turns, so only four frames together tell what one of them costs
        let mut drawn = [0; 3];
        let mut kinds: Vec<(String, [usize; 2])> = vec![];
        for i in 0..frames {
            if walk != Vec2::ZERO || turn != Vec2::ZERO || e.riding() {
                e.act(&Input { walk, look: turn * dt, ..Default::default() }, dt);
            }
            let before = Instant::now();
            e.render(&view, dt);
            let cpu = before.elapsed().as_secs_f64() * 1e3;
            headless::wait(&device);
            if i + 4 >= frames {
                drawn = std::array::from_fn(|k| drawn[k] + e.drawn()[k]);
                for (name, [a, b]) in if count { e.count() } else { vec![] } {
                    match kinds.iter_mut().find(|k| k.0 == name) {
                        Some((_, n)) => *n = [n[0] + a, n[1] + b],
                        None => kinds.push((name, [a, b])),
                    }
                }
            }
            if let Some(timer) = &e.gfx().timer {
                let read = timer.times(&device, &queue);
                if i > 0 {
                    encoding += cpu;
                    for (name, ms) in read {
                        match spans.iter_mut().find(|s| s.0 == name) {
                            Some(s) => s.1 += ms,
                            None => spans.push((name, ms)),
                        }
                    }
                }
            }
        }
        if time && frames > 1 {
            let (n, all) = (f64::from(frames - 1), spans.iter().map(|s| s.1).sum::<f64>());
            spans.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (name, ms) in &spans {
                println!("{:9.2} ms {:5.1} %  {name}", ms / n, 100.0 * ms / all);
            }
            println!("{:9.2} ms on the graphics card, {:.2} ms to prepare", all / n, encoding / n);
        }
        headless::save(path, [size.0, size.1], &headless::rgb(&headless::bytes(&device, &queue, &canvas, 0)));
        let mean = |n: usize| n as f32 / frames.min(4) as f32;
        let [seen, ground, cast] = drawn.map(|n| mean(n) / 1e6);
        println!(
            "{path}: {frames} frames in {:.2} s, {seen:.2} M triangles and {ground:.2} M of ground and rock in view, {cast:.2} M casting shadows",
            t.elapsed().as_secs_f32()
        );
        kinds.sort_by_key(|(_, [a, b])| std::cmp::Reverse(a + b));
        for (name, n) in kinds.iter().take(26) {
            let [a, b] = n.map(|n| mean(n) / 1e3);
            println!("{a:8.0} {b:8.0}  {name}");
        }
    }
}
