//! Draws the scene without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     place=0  hour=0.3  size=1280x720  time=20  wind=0.5  travelled=160  turned=0  look=0/0  zoom=1  layer=0
//!     go=5  walk=1/0  point=0.5/0.8  to=0.7/0.8  lift=0  blow=1/0  step=0  clouds=3072  blades=0.8  samples=4  fine=1  birds=4096  mist=1  lamps=1  frames=0
//!
//! `hour` runs from 0 noon over 1 night to 2, noon again; without it each place has its own. `step`: seconds that pass before the picture is taken.
//! In that time the visitor sets out for place `go`, or walks ahead and to the right, a gust blows to the right and ahead, and the
//! pointer goes from `point` to `to`, measured from the upper left, and is gone for the last `lift` seconds. `frames`: how many to
//! time after that. `clouds`, `samples`, `fine` and `birds` count only in the first picture.
use native::*;
use std::collections::HashMap;
use std::time::Instant;
use wgpu::MapMode;
use windy_hill::{Effort, Gpu, Scene, Steps};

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
        tiles: 0.,
        blades: 1.,
        samples: first.number("samples", 4.) as u32,
        fine: first.number("fine", 1.) > 0.,
        starlings: first.number("birds", 4096.) as u32,
        mist: true,
        lamps: true,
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
    while scene.prepare() < 1. {
        wait(&scene.gpu.device);
    }
    let painted = start.elapsed().as_secs_f64();

    let air = &mut scene.air;
    (air.time, air.wind) = (shot.number("time", 20.), shot.number("wind", 0.5));
    (air.travelled, air.turned) = (shot.number("travelled", 160.), shot.number("turned", 0.));
    scene.layer = shot.number("layer", 0.) as u32;
    let [mist, lamps] = ["mist", "lamps"].map(|k| shot.number(k, 1.) > 0.);
    let effort = Effort { blades: shot.number("blades", 0.8), tiles: 0., mist, lamps, ..scene.effort() };
    scene.set_effort(effort);
    scene.visit.turned = shot.pair("look", '/', [0.; 2]);
    scene.visit.turn_to = scene.visit.turned;
    (scene.visit.zoom, scene.visit.zoom_to) = (shot.number("zoom", 1.), shot.number("zoom", 1.));

    let target = canvas(&scene.gpu.device, shot.size());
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
    if shot.0.contains_key("blow") {
        scene.blow(shot.pair("blow", '/', [0.; 2]), 1.);
    }
    let point = shot.pair("point", '/', [0.; 2]);
    let to = shot.pair("to", '/', point);
    let [steps, lift] = ["step", "lift"].map(|k| (shot.number(k, 0.) * 60.).round() as usize);
    for i in 0..steps {
        let k = i as f64 / steps.saturating_sub(lift).max(1) as f64;
        let touches = shot.0.contains_key("point") && k < 1.;
        scene.pointer = touches.then(|| [0, 1].map(|j| point[j] + (to[j] - point[j]) * k));
        scene.step(1. / 60.);
    }
    let first = frame(scene)[1];
    save(path, &scene.gpu, &target);
    let mut report = format!("clouds {painted:.1} s, first frame {first:.0} ms");
    let count = shot.number("frames", 0.) as usize;
    if count > 0 {
        scene.set_effort(Effort { tiles: 120., ..effort });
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
