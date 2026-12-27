//! Draws the city without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     place=river  seed=7  size=1280x800  style=0  light=day  view=overview  blur=13  map=0
//!     at=40/10/-200/-0.27/0.225/1240  step=0.016  steps=1  frames=0
//!     small=0  samples=4  maps=512  slant=8  shade=4096  sky=6144x1280  rays=sky/sun/mirrors  gsr2=0.5  turn=0
//!
//! `light` is day, golden, night, or a time such as 18.5. `at` puts the camera anywhere: the spot it looks at, azimuth,
//! elevation, distance. `steps` frames of `step` seconds pass before the picture is taken; the camera follows at once. `turn`:
//! how far it goes round with each of them, to end up at its place, in radians.
//! `frames`: how many to time after that. `small` takes the settings for phones. `rays`: what is found out with rays, if the
//! graphics card can trace them; `rays=all` stands for all of it. `gsr2`: so many pixels are drawn for each one that is shown,
//! along an edge, and Qualcomm's GSR 2 fills in the rest. The last line but for `turn`, and `place` and `seed` count only in the
//! first picture; the share of `gsr2` counts in each of them.

use std::collections::HashMap;
use std::time::Instant;

use native::*;
use tabletop_city::camera::Pose;
use tabletop_city::gen::city::{PlaceId, DEFAULT_SEED};
use tabletop_city::gen::world::World;
use tabletop_city::gpu::Gpu;
use tabletop_city::light::Hour;
use tabletop_city::rays::Traced;
use tabletop_city::scene::*;
use wgpu::MapMode;

/// What was asked for one picture.
struct Shot<'a>(HashMap<&'a str, &'a str>);

impl<'a> Shot<'a> {
    fn new(list: &'a str) -> Self {
        Self(list.split(',').filter(|a| !a.is_empty()).map(|a| a.split_once('=').expect("key=value")).collect())
    }
    fn text(&self, name: &str, default: &'a str) -> &'a str {
        self.0.get(name).copied().unwrap_or(default)
    }
    fn number(&self, name: &str, default: f64) -> f64 {
        self.0.get(name).map_or(default, |v| v.parse().expect("a number"))
    }
    fn size(&self, name: &str) -> Option<[u32; 2]> {
        let (w, h) = self.0.get(name)?.split_once('x').expect("width x height");
        Some([w, h].map(|v| v.parse().expect("a number")))
    }
    fn hour(&self) -> Hour {
        match self.text("light", "day") {
            "golden" => Hour::Golden,
            "night" => Hour::Night,
            "day" => Hour::Day,
            time => Hour::At(time.parse().expect("a light or a time of day")),
        }
    }
    fn style(&self) -> Style {
        if self.number("style", 0.0) > 0.5 {
            Style::Real
        } else {
            Style::Paper
        }
    }
    fn traced(&self) -> Traced {
        let mut traced = Traced::NONE;
        for part in self.text("rays", "").split('/').filter(|p| !p.is_empty()) {
            match part {
                "all" => traced = Traced::ALL,
                "sky" => traced.sky = true,
                "sun" => traced.sun = true,
                "mirrors" => traced.mirrors = true,
                _ => panic!("no rays for {part}"),
            }
        }
        traced
    }
    fn pose(&self, scene: &Scene) -> Pose {
        if let Some(at) = self.0.get("at") {
            let v: Vec<f64> = at.split('/').map(|v| v.parse().expect("a number")).collect();
            return Pose { t: [v[0], v[1], v[2]], az: v[3], el: v[4], d: v[5] };
        }
        let name = self.text("view", "overview");
        let view = scene.views.get(name);
        Pose::of(view.unwrap_or_else(|| panic!("no view {name}; there are {:?}", scene.views.keys())))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, shots) = args.split_first().expect("where should the pictures go?");
    let shots: Vec<_> =
        shots.iter().map(|a| a.split_once(':').unwrap_or((a, ""))).map(|(n, l)| (n, Shot::new(l))).collect();
    let first = &shots.first().expect("which pictures?").1;

    let traced = first.traced();
    let (gpu, card) = pollster::block_on(open(traced.any()));
    let small = first.number("small", 0.0) > 0.5;
    let quality = if small { Quality::SMALL } else { Quality::LARGE };
    let quality = Quality {
        samples: first.number("samples", 4.0) as u32,
        maps: first.number("maps", quality.maps.into()) as u32,
        slant: first.number("slant", quality.slant.into()) as u16,
        shade: quality.shade.map(|s| first.number("shade", s.into()) as u32),
        sky: first.size("sky").unwrap_or(quality.sky),
        traced,
        gsr2: first.0.contains_key("gsr2"),
        ..quality
    };
    let start = Instant::now();
    let place = PlaceId::from_name(first.text("place", "river")).expect("a place");
    let world = World::build(place, first.number("seed", DEFAULT_SEED), quality.much);
    let built = start.elapsed().as_secs_f64();
    let mut scene = Scene::new(gpu, FORMAT, world, quality);
    scene.camera.drifts = false;
    scene.camera.at_once = true;
    scene.begin_at(first.hour());
    wait(&scene.gpu.device);
    println!("{card}: city built in {built:.2} s, ready after {:.2} s", start.elapsed().as_secs_f64());
    for (name, shot) in &shots {
        println!("{name}: {}", take(&mut scene, shot, &format!("{out}/{name}.png")));
    }
}

/// Takes one picture. Returns how long it took.
fn take(scene: &mut Scene, shot: &Shot, path: &str) -> String {
    let start = Instant::now();
    if scene.hour() != shot.hour() {
        scene.begin_at(shot.hour());
    }
    while scene.load() < 1.0 {
        wait(&scene.gpu.device);
    }
    let clouds = start.elapsed().as_secs_f64();
    let size = shot.size("size").unwrap_or([1280, 800]);
    scene.resize_from(shot.number("gsr2", 1.0), size);
    let target = canvas(&scene.gpu.device, size);
    let view = target.create_view(&Default::default());
    if scene.time() == 0.0 {
        // the original shows a first frame as soon as it is ready
        scene.frame(&view, 0.016);
    }
    scene.set_style(shot.style(), true);
    let steps = (shot.number("steps", 1.0) as usize).max(1);
    let (end, turn) = (shot.pose(scene), shot.number("turn", 0.0));
    scene.camera.stand_at(end);
    scene.blur = shot.number("blur", 13.0);
    scene.map = shot.number("map", 0.0) as u32;

    let step = shot.number("step", 0.016);
    let frame = |scene: &mut Scene| {
        let (start, work) = (Instant::now(), work());
        scene.frame(&view, step);
        let told = start.elapsed().as_secs_f64();
        wait(&scene.gpu.device);
        [told * 1e3, start.elapsed().as_secs_f64() * 1e3, self::work() - work]
    };
    let mut first = 0.0;
    for i in 1..=steps {
        let az = end.az - turn * (steps - i) as f64;
        (scene.camera.now.az, scene.camera.goal.az) = (az, az);
        first = frame(scene)[1];
    }
    save(path, &scene.gpu, &target);
    let mut report = format!("clouds {clouds:.1} s, last frame {first:.0} ms");
    let count = shot.number("frames", 0.0) as usize;
    if count > 0 {
        passes(&scene.gpu);
        let mut parts: Vec<(&str, f64)> = Vec::new();
        let mut times: Vec<_> = (0..count)
            .map(|_| {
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
        let [told, all, _] = times[count / 2];
        let work = times.iter().map(|t| t[2]).sum::<f64>() / count as f64;
        report += &format!(
            ", {count} frames: {all:.1} ms each, {told:.1} ms of it before drawing, {work:.0} ms of work\n   "
        );
        for (pass, ms) in parts {
            report += &format!(" {pass} {:.1}", ms / count as f64);
        }
    }
    report
}

/// The processor time that this program has used on all cores, in milliseconds: tells the cost of a frame in a software
/// driver even when the machine has other things to do. 0 where the system does not say.
fn work() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // after the name in brackets: state and ten more, then ticks of 10 ms in the program and in the system
    let numbers = stat.rsplit(')').next().unwrap_or("").split_whitespace().skip(11).take(2);
    numbers.filter_map(|n| n.parse::<f64>().ok()).sum::<f64>() * 10.0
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
