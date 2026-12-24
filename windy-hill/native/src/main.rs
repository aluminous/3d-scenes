//! Draws the scene without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     place=0  hour=0.3  size=1280x720  time=20  wind=0.5  travelled=160  turned=0  look=0/0  zoom=1  layer=0
//!     go=5  walk=1/0  point=0.5/0.8  step=0  clouds=3072  blades=0.8  samples=4  frames=0
//!
//! `hour` runs from 0 noon to 1 night; without it each place has its own. `step`: seconds that pass before the picture is taken.
//! In that time the visitor sets out for place `go`, or walks ahead and to the right, and the pointer is at `point`, from the upper
//! left. `frames`: how many to time after that. `clouds` and `samples` count only in the first picture.
use std::collections::HashMap;
use std::time::Instant;
use wgpu::*;
use windy_hill::{Effort, Gpu, Scene, Steps, Timer};

const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

/// What was asked for one picture.
struct Shot<'a>(HashMap<&'a str, &'a str>);

impl<'a> Shot<'a> {
    fn new(list: &'a str) -> Self {
        Self(list.split(',').filter(|a| !a.is_empty()).map(|a| a.split_once('=').expect("key=value")).collect())
    }

    fn number(&self, name: &str, default: f64) -> f64 {
        self.0.get(name).map_or(default, |v| v.parse().expect("a number"))
    }

    fn pair(&self, name: &str, between: char, default: [f64; 2]) -> [f64; 2] {
        let split = |v: &&str| v.split_once(between).map(|(a, b)| [a, b].map(|v| v.parse().expect("a number")));
        self.0.get(name).map_or(default, |v| split(v).expect("two numbers"))
    }

    fn place(&self) -> usize {
        self.number("place", 0.) as usize
    }

    fn hour(&self) -> Option<f64> {
        self.0.contains_key("hour").then(|| self.number("hour", 0.))
    }

    fn size(&self) -> [u32; 2] {
        self.pair("size", 'x', [1280., 720.]).map(|n| n as u32)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, shots) = args.split_first().expect("where should the pictures go?");
    let shots: Vec<_> =
        shots.iter().map(|a| a.split_once(':').unwrap_or((a, ""))).map(|(n, l)| (n, Shot::new(l))).collect();
    let first = &shots.first().expect("which pictures?").1;

    let start = Instant::now();
    let (gpu, card) = pollster::block_on(open());
    let effort = Effort {
        panorama: first.number("clouds", 3072.) as u32,
        tiles: 0,
        blades: 1.,
        samples: first.number("samples", 4.) as u32,
    };
    let mut scene = Scene::new(gpu, FORMAT, effort, first.size(), first.place(), first.hour());
    wait(&scene.gpu.device);
    println!("{card}: loaded in {:.1} s", start.elapsed().as_secs_f64());
    for (name, shot) in &shots {
        println!("{name}: {}", take(&mut scene, shot, &format!("{out}/{name}.png")));
    }
}

/// Takes one picture. Returns how long it took.
fn take(scene: &mut Scene, shot: &Shot, path: &str) -> String {
    let start = Instant::now();
    scene.begin(shot.place(), shot.hour());
    scene.resize(shot.size());
    let mut done = 0.;
    while done < 1. {
        done = scene.prepare(done);
        wait(&scene.gpu.device);
    }
    let painted = start.elapsed().as_secs_f64();

    let air = &mut scene.air;
    (air.time, air.wind) = (shot.number("time", 20.), shot.number("wind", 0.5));
    (air.travelled, air.turned) = (shot.number("travelled", 160.), shot.number("turned", 0.));
    scene.layer = shot.number("layer", 0.) as u32;
    scene.effort.blades = shot.number("blades", 0.8);
    scene.effort.tiles = 0;
    scene.visit.turned = shot.pair("look", '/', [0.; 2]);
    scene.visit.turn_to = scene.visit.turned;
    (scene.visit.zoom, scene.visit.zoom_to) = (shot.number("zoom", 1.), shot.number("zoom", 1.));

    let [width, height] = shot.size();
    let target = scene.gpu.device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());
    let frame = |scene: &mut Scene| {
        let start = Instant::now();
        scene.draw(&view);
        let told = start.elapsed();
        wait(&scene.gpu.device);
        [told, start.elapsed()].map(|t| t.as_secs_f64() * 1e3)
    };
    if shot.0.contains_key("go") {
        scene.go(shot.number("go", 0.) as usize);
    }
    let [ahead, right] = shot.pair("walk", '/', [0.; 2]);
    scene.visit.steps = Steps { ahead, right, run: false };
    scene.pointer = shot.0.contains_key("point").then(|| shot.pair("point", '/', [0.; 2]));
    for _ in 0..(shot.number("step", 0.) * 60.).round() as usize {
        scene.step(1. / 60.);
    }
    let first = frame(scene)[1];
    save(path, &scene.gpu, &target);
    let mut report = format!("clouds {painted:.1} s, first frame {first:.0} ms");
    let count = shot.number("frames", 0.) as usize;
    if count > 0 {
        scene.effort.tiles = 2;
        passes(&scene.gpu);
        let mut parts: Vec<(&str, f64)> = Vec::new();
        let mut times: Vec<_> = (0..count)
            .map(|_| {
                scene.step(1. / 60.);
                let time = frame(scene);
                for (pass, ms) in passes(&scene.gpu) {
                    match parts.iter_mut().find(|(p, _)| *p == pass) {
                        Some((_, all)) => *all += ms,
                        None => parts.push((pass, ms)),
                    }
                }
                time
            })
            .collect();
        times.sort_by(|a, b| a[1].total_cmp(&b[1]));
        let [told, all] = times[count / 2];
        report += &format!(", {count} frames: {all:.1} ms each, {told:.1} ms of it on the processor\n   ");
        for (pass, ms) in parts {
            report += &format!(" {pass} {:.1}", ms / count as f64);
        }
    }
    report
}

async fn open() -> (Gpu, String) {
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::PRIMARY;
    let instance = Instance::new(d);
    let adapter = instance.request_adapter(&Default::default()).await.expect("no graphics adapter");
    let required_limits = Limits::downlevel_defaults().using_resolution(adapter.limits());
    let required_features = adapter.features() & Features::TIMESTAMP_QUERY;
    let wanted = DeviceDescriptor { required_limits, required_features, ..Default::default() };
    let (device, queue) = adapter.request_device(&wanted).await.expect("no graphics device");
    device.set_device_lost_callback(|why, message| eprintln!("the graphics device is gone ({why:?}): {message}"));
    let timer = (!required_features.is_empty()).then(|| Timer::new(&device));
    (Gpu { device, queue, timer }, adapter.get_info().name)
}

/// How long each pass of the last frame took, in milliseconds. Passes of the same name count as one.
fn passes(gpu: &Gpu) -> Vec<(&'static str, f64)> {
    let Some(timer) = &gpu.timer else { return vec![] };
    timer.read.map_async(MapMode::Read, .., |r| r.expect("the times cannot be read"));
    wait(&gpu.device);
    let bytes = timer.read.get_mapped_range(..).expect("the times cannot be read");
    let ticks: Vec<u64> = bytes.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().unwrap())).collect();
    let mut out: Vec<(&str, f64)> = Vec::new();
    for (pass, t) in timer.passes.lock().unwrap().drain(..).zip(ticks.chunks_exact(2)) {
        let ms = t[1].saturating_sub(t[0]) as f64 * f64::from(gpu.queue.get_timestamp_period()) / 1e6;
        match out.iter_mut().find(|(p, _)| *p == pass) {
            Some((_, all)) => *all += ms,
            None => out.push((pass, ms)),
        }
    }
    drop(bytes);
    timer.read.unmap();
    out
}

fn wait(device: &Device) {
    device.poll(PollType::Wait { submission_index: None, timeout: None }).expect("the graphics device is gone");
}

fn save(path: &str, gpu: &Gpu, texture: &Texture) {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: None,
        size: u64::from(row * h),
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo { buffer: &buffer, layout },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.expect("the picture cannot be read"));
    wait(&gpu.device);
    let bytes = buffer.get_mapped_range(..).expect("the picture cannot be read");
    let pixels: Vec<u8> = bytes.chunks_exact(row as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect();
    let file = std::fs::File::create(path).expect("the picture cannot be written");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header().and_then(|mut w| w.write_image_data(&pixels)).expect("the picture cannot be written");
}
