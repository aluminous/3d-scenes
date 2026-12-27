//! Draws the scene without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     place=0  hour=17  size=540x1200  wind=0.5  dust=0.25  photo=1  aside=0  lean=0/0  time=1  touch=0.5/0.8
//!     fine=0.35  upscale=1.5  steps=10  drift=0  frames=0  blow=0
//!
//! and at=X/Y  to  up  pitch  view  noon  slides to stand elsewhere (`places.rs`), or go=X/Y/UP/TO/PITCH to walk there from the
//! viewpoint, as a visitor of the page can (`camera.rs`), or film=SECONDS for where a film is by then (`film.rs`).
//!
//! `time`: seconds that pass before the picture is taken, in so many `steps`. `frames`: how many to time after that.
//! `drift`: by how much `aside` grows during that. `blow`: so many seconds of wind before all that, without pictures.
//! `upscale`: draws the land so many times smaller and lets GSR 2 make it large. `fine` counts only in the first picture.
//!
//! `seed`: on another land than that of the scene, which is made first; `grown=0.2` shows it from above each time so much more
//! of it is there.
//!
//! `slid=FILE`: writes how high the sand that has slid lies (`core/data/slides.bin`), so that it need not begin to do so when
//! somebody comes to see it.
use native::*;
use rolling_dunes::film::Way;
use rolling_dunes::lens::Stand;
use rolling_dunes::pack;
use rolling_dunes::places::PLACES;
use rolling_dunes::{Effort, Gpu, Now, Scene};
use std::collections::HashMap;
use std::time::Instant;

struct Shot<'a>(HashMap<&'a str, &'a str>);

impl<'a> Shot<'a> {
    fn new(list: &'a str) -> Self {
        Self(list.split(',').filter(|a| !a.is_empty()).map(|a| a.split_once('=').expect("key=value")).collect())
    }
    fn number(&self, name: &str, default: f32) -> f32 {
        self.0.get(name).map_or(default, |v| v.parse().expect("a number"))
    }
    fn pair(&self, name: &str, between: char) -> Option<[f32; 2]> {
        let (a, b) = self.0.get(name)?.split_once(between).expect("two numbers");
        Some([a, b].map(|v| v.parse().expect("a number")))
    }
    fn size(&self) -> [u32; 2] {
        self.pair("size", 'x').unwrap_or([540., 1200.]).map(|n| n as u32)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, shots) = args.split_first().expect("where should the pictures go?");
    std::fs::create_dir_all(out).expect("cannot write there");
    let shots: Vec<_> =
        shots.iter().map(|a| a.split_once(':').unwrap_or((a, ""))).map(|(n, l)| (n, Shot::new(l))).collect();
    let first = &shots.first().expect("which pictures?").1;
    let start = Instant::now();
    let (gpu, card) = pollster::block_on(open());
    let effort = Effort { fine: first.number("fine", 0.5), samples: 4, upscale: 1., turn: 60. };
    let mut scene = Scene::new(gpu, FORMAT, effort, first.size(), first.number("place", 0.) as usize);
    wait(&scene.gpu.device);
    println!("{card}: loaded in {:.1} s", start.elapsed().as_secs_f64());
    for (name, shot) in &shots {
        println!("{name}: {}", take(&mut scene, shot, &format!("{out}/{name}.png")));
    }
}

/// Takes one picture. Returns how long it took.
fn take(scene: &mut Scene, shot: &Shot, path: &str) -> String {
    let start = Instant::now();
    let i = shot.number("place", 0.) as usize;
    let seed = shot.number("seed", 0.) as u32;
    if seed != scene.seed() {
        scene.make(seed, true);
    }
    scene.visit(i);
    scene.resize(shot.size());
    scene.set_upscale(shot.number("upscale", 1.));
    if scene.making().is_some() {
        let canvas = canvas(&scene.gpu.device, scene.size());
        let view = canvas.create_view(&Default::default());
        let mut shown = shot.number("grown", 2.);
        while let Some(share) = scene.making() {
            // as much at once as may be, and in between how it looks
            let dt = if share > shown { 0.3 } else { 0. };
            if scene.work(dt) {
                break;
            }
            scene.frame(&view, &Now { dt, light: 1., ..Default::default() });
            wait(&scene.gpu.device);
            if share > shown {
                save(&path.replace(".png", &format!("-{:.0}.png", share * 100.)), &scene.gpu, &canvas);
                shown += shot.number("grown", 2.);
            }
        }
        scene.work(9.);
        println!("land {seed}: {:.0} s until {}", start.elapsed().as_secs_f32(), PLACES[i].name);
    }
    if ["at", "to", "up", "pitch", "view", "noon", "slides"].iter().any(|k| shot.0.contains_key(k)) {
        let mut p = *scene.as_it_is();
        p.at = shot.pair("at", '/').unwrap_or(p.at);
        p.to = shot.number("to", p.to);
        p.up = shot.number("up", p.up);
        p.pitch = shot.number("pitch", p.pitch);
        p.view = shot.number("view", p.view);
        p.noon = shot.number("noon", p.noon);
        p.slides = p.slides.map(|(edge, down, every)| (edge, down, shot.number("slides", every)));
        scene.try_out(i, p);
    }
    let entered = start.elapsed().as_secs_f32();
    let mut now = Now {
        dt: 0.,
        hour: shot.number("hour", 17.),
        wind: shot.number("wind", 0.5),
        dust: shot.number("dust", 0.25),
        photo: shot.number("photo", 1.),
        aside: shot.number("aside", 0.),
        lean: shot.pair("lean", '/').unwrap_or([0.; 2]),
        stand: shot
            .0
            .get("film")
            .map(|t| {
                let (at, size) = (scene.at(), shot.size().map(|n| n as f32));
                let s = Way::of(i).stand(scene.as_it_is(), t.parse().expect("a number"), size);
                (s, scene.land().floor(at[0] + s.at[0], at[1] + s.at[1]) + s.up)
            })
            .or(shot.0.get("go").map(|v| {
                let v: Vec<f32> = v.split('/').map(|v| v.parse().expect("a number")).collect();
                let [x, y, up, to, pitch] = v[..] else { panic!("go=X/Y/UP/TO/PITCH") };
                let at = scene.at();
                (Stand { at: [x, y], up, to, pitch }, scene.land().floor(at[0] + x, at[1] + y) + up)
            })),
        touch: shot.pair("touch", '/'),
        light: shot.number("light", 1.),
    };
    let canvas = canvas(&scene.gpu.device, scene.size());
    let view = canvas.create_view(&Default::default());
    scene.blow(shot.number("blow", 0.), now.wind);
    // how far to fly before the picture is taken, in meters
    if let Some(far) = shot.0.get("flown").map(|v| v.parse::<f32>().expect("a number")) {
        let mut n = 0;
        now.dt = 0.;
        loop {
            scene.hold = true;
            scene.frame(&view, &now);
            let (gone, comes) = loop {
                wait(&scene.gpu.device);
                if let Some(there) = scene.hurry() {
                    break there;
                }
            };
            scene.hold = false;
            if comes {
                // the same picture before and after
                let one = |scene: &mut Scene, what: &str| {
                    scene.frame(&view, &Now { dt: 0., ..now });
                    if shot.0.contains_key("swaps") {
                        save(&path.replace(".png", &format!("-swap{gone:05.0}-{what}.png")), &scene.gpu, &canvas);
                    }
                };
                scene.hold = true;
                one(scene, "a");
                scene.hold = false;
                one(scene, "b");
            }
            if shot.0.contains_key("strip") {
                save(&path.replace(".png", &format!("-{n:04}-{gone:.0}.png")), &scene.gpu, &canvas);
                n += 1;
            }
            if gone >= far {
                break;
            }
            now.dt = shot.number("step", 0.5).min((far - gone) / 12.).max(0.02);
        }
        println!("{:.0} s for {far} m", start.elapsed().as_secs_f32());
    }
    let mut left = shot.number("time", 0.1);
    let (all_, from) = (left, now.touch);
    while left > 0. {
        // the finger goes to the right and is lifted halfway
        now.touch = from.filter(|_| left > all_ / 2.).map(|t| [t[0] + 0.5 * (1. - left / all_), t[1]]);
        // in few steps: without a graphics card each takes most of a second
        now.dt = left.min(shot.0.get("steps").map_or((all_ / 10.).max(0.1), |_| all_ / shot.number("steps", 10.)));
        left -= now.dt;
        now.aside = shot.number("aside", 0.) - shot.number("drift", 0.) * left / all_;
        scene.work(now.dt);
        scene.frame(&view, &now);
        wait(&scene.gpu.device);
    }
    save(path, &scene.gpu, &canvas);
    if let (Some(to), Some(sand)) = (shot.0.get("slid"), scene.slid()) {
        let high: Vec<f32> = numbers::<4>(&scene.gpu, sand).iter().map(|c| c[0] + c[1]).collect();
        let mut bytes = vec![];
        pack::pack(&pack::Grid::new(sand.width() as usize, &high, 0.001), &mut bytes);
        std::fs::write(to, bytes).expect("cannot write");
    }
    let all = start.elapsed().as_secs_f32();
    let frames = shot.number("frames", 0.) as u32;
    let [triangles, steps] = scene.rocks();
    let squares = scene.squares();
    let mut told = format!(
        "{all:.2} s, {entered:.2} of them to get there, {squares} squares of ground, {triangles} triangles of rock in {steps} steps"
    );
    if frames > 0 {
        now.dt = 1. / 60.;
        if let Some(t) = &scene.gpu.timer {
            t.passes.lock().expect("no other thread").clear();
        }
        let start = Instant::now();
        for _ in 0..frames {
            if let Some(t) = &scene.gpu.timer {
                t.passes.lock().expect("no other thread").clear();
            }
            scene.frame(&view, &now);
            wait(&scene.gpu.device);
        }
        told += &format!("; {:.1} ms a frame", start.elapsed().as_secs_f32() * 1000. / frames as f32);
        told += &passes(&scene.gpu);
    }
    told
}

/// How long each pass of the last frame took.
fn passes(gpu: &Gpu) -> String {
    let Some(timer) = &gpu.timer else { return String::new() };
    let names = timer.passes.lock().expect("no other thread").clone();
    timer.read.map_async(wgpu::MapMode::Read, .., |r| r.expect("no times"));
    wait(&gpu.device);
    let ticks: Vec<u64> = {
        let bytes = timer.read.get_mapped_range(..).expect("no times");
        bytes.chunks_exact(8).map(|b| u64::from_le_bytes(b.try_into().expect("8 bytes"))).collect()
    };
    timer.read.unmap();
    let by = f64::from(gpu.queue.get_timestamp_period()) / 1e6;
    let mut sums: Vec<(&str, f64)> = vec![];
    for (i, name) in names.iter().enumerate().take(ticks.len() / 2) {
        let ms = ticks[i * 2 + 1].saturating_sub(ticks[i * 2]) as f64 * by;
        match sums.iter_mut().find(|s| s.0 == *name) {
            Some(s) => s.1 += ms,
            None => sums.push((name, ms)),
        }
    }
    sums.iter().map(|(n, ms)| format!(", {n} {ms:.1}")).collect()
}
