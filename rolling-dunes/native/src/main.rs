//! Draws the scene without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     place=0  hour=17  size=540x1200  wind=0.5  dust=0.25  photo=1  aside=0  lean=0/0  time=1  touch=0.5/0.8
//!     focal=2  contrast=0.5  relief=1  fine=0.35  upscale=1.5  steps=10  drift=0  frames=0  blow=0
//!
//! and at=X/Y  to  up  pitch  view  noon  slides to stand elsewhere (`places.rs`), or go=X/Y/UP/TO/PITCH to walk there from the
//! viewpoint, as a visitor of the page can (`camera.rs`), or film=SECONDS for where a film is by then (`film.rs`). look=1: from
//! where the place looks best at that hour (`day.rs`).
//!
//! `focal`: how many times as long the lens is as the one the place is known with. `contrast`: -1 to 1, as on the page.
//! `relief`: 0 to 2, 1 is usual.
//! `time`: seconds that pass before the picture is taken, in so many `steps`. `frames`: how many to time after that.
//! `drift`: by how much `aside` grows during that. `blow`: so many seconds of wind before all that, without pictures.
//! `upscale`: draws the land so many times smaller and lets GSR 2 make it large. `fine` counts only in the first picture.
//!
//! `seed`: on another land than that of the scene, which is made first; `sand`: 1 or 2 for less of it; `grown=0.2` shows it
//! from above each time so much more of it is there.
//!
//! `flight=KIND/CHANCE/LIGHT` flies once (`track.rs`), over the land of the scene or, with `stop=NAME`, over one that
//! `blow` has made: `NAME.bin`, if it is there, and its finer squares `NAME-1.bin` and so on. That goes with `at` as well.
//! `flights=N`: the endless flight as it comes, N flights of it. Both take `many` pictures of each, evenly spread, or with
//! `begin=SECONDS/STEP` one after the other from there on. `wait=1`: each goes on over other land as soon as it can.
//!
//! `slid=FILE`: writes how high the sand that has slid lies (`core/data/slides.bin`), so that it need not begin to do so when
//! somebody comes to see it.
use native::*;
use rolling_dunes::film::{self, Film, Ride};
use rolling_dunes::land::{self, Land};
use rolling_dunes::lens::Stand;
use rolling_dunes::make;
use rolling_dunes::pack;
use rolling_dunes::places::{Which, PLACES};
use rolling_dunes::sites::{self, Site, What};
use rolling_dunes::track::Kind;
use rolling_dunes::work::{now, Work};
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
    let (gpu, card) = open();
    let effort = Effort { fine: first.number("fine", 0.5), samples: 4, upscale: 1., metalfx: false, turn: 60. };
    let mut scene = Scene::new(gpu, FORMAT, effort, first.size(), first.number("place", 0.) as usize);
    wait(&scene.gpu.device);
    println!("{card}: loaded in {:.1} s", start.elapsed().as_secs_f64());
    for (name, shot) in &shots {
        println!("{name}: {}", take(&mut scene, shot, &format!("{out}/{name}.png")));
    }
}

/// A land to fly over, and the best site there: that of the scene, or one with finer squares that `blow` has made.
fn land_for(stop: Option<&str>, what: What) -> (Land, Site) {
    let work = &mut Work::default();
    let land = match stop {
        None => rolling_dunes::load(match what {
            What::Crest => Which::Crest,
            What::Stones => Which::Pan,
            What::Ridge => Which::Rocks,
        }),
        Some(stop) => {
            let pan = stop.rsplit('/').next().is_some_and(|n| n.starts_with('p'));
            let mut land = rolling_dunes::load(if pan { Which::Pan } else { Which::Crest });
            let files = (1..).map_while(|k| std::fs::read(format!("{stop}-{k}.bin")).ok());
            land.levels.truncate(1);
            if let Ok(all) = std::fs::read(format!("{stop}.bin")) {
                land.levels[0] = land::read(&all).into();
            }
            land.levels.extend(files.map(|f| land::read(&f).into()));
            Land::new(land.levels, land.outcrops, land.wind)
        }
    };
    let all = now(sites::find(what, &land, work));
    let fine = land.levels.last().expect("a square");
    let far =
        |s: &Site| [0, 1].map(|k| s.at[k] - fine.corner[k] - fine.side() / 2.).iter().fold(0f32, |a, b| a.hypot(*b));
    let site = *all.iter().min_by(|a, b| far(a).total_cmp(&far(b))).expect("a site");
    let site = sites::finer(site, &land);
    (land, site)
}

/// How high somebody stands who is there, against the middle of the place.
fn floor(scene: &Scene, at: [f32; 2]) -> f64 {
    let middle = scene.at();
    scene.land().exact_floor([0, 1].map(|k| f64::from(middle[k]) + f64::from(at[k])))
}

/// Takes one picture. Returns how long it took.
fn take(scene: &mut Scene, shot: &Shot, path: &str) -> String {
    let start = Instant::now();
    let i = shot.number("place", 0.) as usize;
    let seed = shot.number("seed", 0.) as u32;
    let origin = make::Origin { seed, sand: make::Sand::ALL[shot.number("sand", 0.) as usize] };
    if origin != scene.origin() {
        scene.make(origin, true);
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
            scene.frame(&view, &Now { dt, light: 1., relief: 1., ..Default::default() });
            wait(&scene.gpu.device);
            if share > shown {
                save(&path.replace(".png", &format!("-{:.0}.png", share * 100.)), &scene.gpu, &canvas);
                shown += shot.number("grown", 2.);
            }
        }
        scene.work(9.);
        println!("land {seed}: {:.0} s until {}", start.elapsed().as_secs_f32(), PLACES[i].name);
    }
    if seed > 0 {
        let p = scene.as_it_is().as_known();
        let [turned, noon] = [p.to - PLACES[i].to, p.noon - PLACES[i].noon];
        println!("{}: at {:.0?}, turned by {turned:.0}, and the sun by {noon:.0}", p.name, p.at);
    }
    if ["at", "to", "up", "pitch", "view", "noon", "slides"].iter().any(|k| shot.0.contains_key(k)) {
        let mut p = *scene.as_it_is();
        p.at = shot.pair("at", '/').unwrap_or(p.at);
        p.to = shot.number("to", p.to);
        p.up = shot.number("up", p.up);
        p.on_rock = shot.number("rock", f32::from(u8::from(p.on_rock))) > 0.;
        p.grains &= !shot.0.contains_key("up");
        p.pitch = shot.number("pitch", p.pitch);
        p.view = shot.number("view", p.view);
        p.noon = shot.number("noon", p.noon);
        p.slides = p.slides.map(|(edge, down, every)| (edge, down, shot.number("slides", every)));
        match shot.0.get("stop").filter(|_| !shot.0.contains_key("flight")) {
            Some(stop) => scene.try_land(i, p, land_for(Some(stop), What::Crest).0),
            None => scene.try_out(i, p),
        }
    }
    if shot.0.contains_key("look") {
        scene.look(shot.number("hour", 17.));
        let p = scene.as_it_is();
        println!("{}: from {:.0}/{:.0} to {:.0}", p.name, p.at[0], p.at[1], p.to);
    }
    let alone = shot.0.get("flight").map(|v| {
        // which kind, chance, and where the light comes from
        let mut v = v.split('/');
        let kind = v.next().expect("a kind");
        let kind = Kind::ALL.iter().find(|k| format!("{k:?}").to_lowercase() == kind).expect("such a kind");
        let mut number = || v.next().map_or(0, |v| v.parse::<u32>().expect("a number"));
        let what = [What::Crest, What::Ridge, What::Stones].into_iter().find(|w| kind.suits(*w));
        let (land, site) = land_for(shot.0.get("stop").copied(), what.expect("some site"));
        println!("{site:.0?}");
        let (chance, light) = (number(), number() as usize);
        assert!(scene.try_flight(land, site, *kind, chance, light, shot.number("hour", 16.4)), "no such way");
    });
    let entered = start.elapsed().as_secs_f32();
    let mut now = Now {
        dt: 0.,
        hour: shot.number("hour", 17.),
        wind: shot.number("wind", 0.5),
        dust: shot.number("dust", 0.25),
        photo: shot.number("photo", 1.),
        closer: shot.number("focal", 1.).log2(),
        contrast: shot.number("contrast", 0.),
        relief: shot.number("relief", 1.),
        aside: shot.number("aside", 0.),
        lean: shot.pair("lean", '/').unwrap_or([0.; 2]),
        stand: shot
            .0
            .get("film")
            .map(|t| {
                let size = shot.size().map(|n| n as f32);
                let mut film = Film::default();
                film.start(Ride::Here, false);
                let hour = shot.number("hour", 17.);
                let mut go = |dt| film.go_on(i, scene.as_it_is(), scene.land(), hour, size, dt);
                let mut left: f32 = t.parse().expect("a number");
                let mut last = go(0.);
                while left > 0. {
                    last = go(left.min(0.1));
                    left -= 0.1;
                }
                match last {
                    film::Shot::To(s) => (s, floor(&scene, s.at) + f64::from(s.up)),
                    film::Shot::At { stand, height, .. } => (stand, height),
                    _ => panic!("no film there"),
                }
            })
            .or(shot.0.get("go").map(|v| {
                let v: Vec<f32> = v.split('/').map(|v| v.parse().expect("a number")).collect();
                let [x, y, up, to, pitch] = v[..] else { panic!("go=X/Y/UP/TO/PITCH") };
                (Stand { at: [x, y], up, to, pitch }, floor(&scene, [x, y]) + f64::from(up))
            })),
        touch: shot.pair("touch", '/'),
        light: shot.number("light", 1.),
    };
    let canvas = canvas(&scene.gpu.device, scene.size());
    let view = canvas.create_view(&Default::default());
    scene.blow(shot.number("blow", 0.), now.wind);
    let flights = shot.0.get("flights").map(|v| v.parse::<usize>().expect("a number")).or(alone.map(|()| 1));
    if let Some(flights) = flights {
        for f in 0..flights {
            fly(scene, shot, now, &canvas, &path.replace(".png", &format!("{f:02}")));
        }
        return format!("{:.0} s", start.elapsed().as_secs_f32());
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
    let ([triangles, steps], dark, [room, used]) = scene.rocks();
    let ([open, near, bare], runs) = scene.squares();
    let mut told = format!(
        "{all:.2} s, {entered:.2} of them to get there, {open} squares of open sand, {near} near rock and {bare} with bare ground in {runs} steps, {triangles} triangles of rock in {steps} steps, {dark:?} for their shadows, {used} of {room} there"
    );
    if frames > 0 {
        now.dt = 1. / 60.;
        if let Some(t) = &scene.gpu.timer {
            t.passes.clear();
        }
        // what else the computer does only ever adds to it: the least is nearest to the truth
        let mut least = f32::MAX;
        let (mut times, mut counts) = (vec![], String::new());
        for _ in 0..frames {
            if let Some(t) = &scene.gpu.timer {
                t.passes.clear();
            }
            let start = Instant::now();
            scene.frame(&view, &now);
            wait(&scene.gpu.device);
            least = least.min(start.elapsed().as_secs_f32() * 1000.);
            counts = passes(&scene.gpu, &mut times);
        }
        told += &format!("; {least:.1} ms a frame");
        told.extend(times.iter().map(|(name, ms)| format!(", {name} {ms:.1}")));
        told += &counts;
    }
    told
}

/// Takes some pictures along the flight that goes on now, and lets the next one begin. `wait`: only once new land is ready.
fn fly(scene: &mut Scene, shot: &Shot, mut now: Now, canvas: &wgpu::Texture, path: &str) {
    let view = canvas.create_view(&Default::default());
    let many = shot.number("many", 10.) as usize;
    let track = scene.flying(None).expect("a flight").0.clone();
    let long = track.long();
    println!("{path}: {:?} for {long:.0} s", track.kind.expect("a kind"));
    now.dt = 0.;
    scene.frame(&view, &now);
    println!("  the sun at noon {:.0}", scene.as_it_is().noon);
    for k in 0..many {
        let (until, steps) = match shot.pair("begin", '/') {
            // one picture after the other, as somebody sees them
            Some([begin, every]) => {
                now.dt = every;
                (begin + k as f32 * every, 1)
            }
            // the last steps as they would come one after the other
            None => {
                now.dt = 0.1;
                (long * (k as f32 + 0.5) / many as f32, 4)
            }
        };
        if k == 0 && steps == 1 {
            // until it is in focus
            scene.flying(Some(until - 1.));
            let settles = Now { dt: 0.1, ..now };
            for _ in 0..10 {
                scene.frame(&view, &settles);
                wait(&scene.gpu.device);
            }
        }
        scene.flying(Some(until - now.dt * steps as f32));
        for _ in 0..steps {
            scene.frame(&view, &now);
            wait(&scene.gpu.device);
        }
        let q = track.at(until);
        println!(
            "{until:5.1} s: {:7.3} m up at {:.1?} {:.1}, to {:6.1}, pitch {:5.1}, view {:2.0}",
            q.up, q.at, q.height, q.to, q.pitch, q.view
        );
        save(&format!("{path}-{k:02}.png"), &scene.gpu, canvas);
    }
    if shot.0.contains_key("flights") {
        let start = Instant::now();
        while shot.0.contains_key("wait") && !scene.hurry(1. / 30.) {
            wait(&scene.gpu.device);
        }
        println!("  {:.0} s until the next land is ready", start.elapsed().as_secs_f32());
        scene.flying(Some(long));
        while scene.flying(None).expect("a flight").1 > 0. {
            scene.work(0.5);
        }
        scene.work(5.);
    }
}

/// How long each pass of the last frame took, if that is less than it took before. Returns how often shaders ran.
fn passes(gpu: &Gpu, least: &mut Vec<(&'static str, f64)>) -> String {
    let Some(timer) = &gpu.timer else { return String::new() };
    for (name, ms) in timer.passes.times(&gpu.device, &gpu.queue) {
        match least.iter_mut().find(|s| s.0 == name) {
            Some(s) => s.1 = s.1.min(ms),
            None => least.push((name, ms)),
        }
    }
    let mut told = String::new();
    let counts = timer.counts(&gpu.device).into_iter().zip(["ground before them", "rock", "ground", "sky"]);
    for (c, name) in counts.filter(|(c, _)| c[1] > 0) {
        told += &format!("; {name}: {:.0} thousand points, {:.2} million pixels", c[0] as f64 / 1e3, c[1] as f64 / 1e6);
    }
    told
}
