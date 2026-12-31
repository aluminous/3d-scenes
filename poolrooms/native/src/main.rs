//! Draws the poolrooms without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     seed=7  level=0  size=1280x720  time=3  frames=0  quality=1
//!     block=0/0  spot=0            a good place in this block, the best first
//!     kind=Rotunda  n=0  mood=Dark the best place in the n-th room of this kind that is found
//!     eye=0/11/0  to=10/5/0  fov=62    somewhere else, in tiles
//!     map=1                        prints the plan of the block
//!     radius=70                    how much of the maze must have its light, in tiles around the eye
//!     ask=0.2/0.7                  tells what is at this place of the picture, from its left and its top, and which lights shine there
//!     raw=1                        also writes OUT_FOLDER/name.png.raw, the light before it is developed
//!
//! `quality`: 0 to 2, and `rays`, `spread` and `spacing` to change what it says about light (`bake::Care`): those of the first picture
//! count. `frames`: how many to time after the picture.
use native::*;
use poolrooms::math::*;
use poolrooms::maze::{Level, Maze};
use poolrooms::near::Maze as _;
use poolrooms::scene::{Eye, Scene, QUALITIES};
use poolrooms::site::Spot;
use poolrooms::walk::march;
use std::collections::HashMap;
use std::time::Instant;

/// What was asked for one picture.
struct Shot<'a>(HashMap<&'a str, &'a str>);

impl<'a> Shot<'a> {
    fn new(list: &'a str) -> Self {
        Self(list.split(',').filter(|a| !a.is_empty()).map(|a| a.split_once('=').expect("key=value")).collect())
    }
    fn number(&self, name: &str, default: f64) -> f64 {
        self.0.get(name).map_or(default, |v| v.parse().expect("a number"))
    }
    fn list<const N: usize>(&self, name: &str, between: char, default: [f64; N]) -> [f64; N] {
        let Some(v) = self.0.get(name) else { return default };
        let all: Vec<f64> = v.split(between).map(|v| v.parse().expect("a number")).collect();
        all.try_into().unwrap_or_else(|_| panic!("{name}: {N} numbers"))
    }
    fn size(&self) -> [u32; 2] {
        self.list("size", 'x', [1280., 720.]).map(|n| n as u32)
    }
    fn maze(&self) -> Maze {
        Maze::new(Level { seed: self.number("seed", 7.) as u64, deep: self.number("level", 0.) as i32 })
    }

    /// Where the picture is taken from.
    fn eye(&self, maze: &Maze) -> Eye {
        if self.0.contains_key("eye") {
            let to = self.list("to", '/', [0., 5., 0.]);
            return Eye::looking(self.list("eye", '/', [0., 11., 0.]), to, self.number("fov", 62.).to_radians());
        }
        let block = self.list("block", '/', [0.; 2]).map(|n| n as i32);
        let from = |s: &Spot| Eye::looking(s.eye, s.to, s.fov);
        let Some(kind) = self.0.get("kind") else {
            return from(&maze.spots(block)[self.number("spot", 0.) as usize]);
        };
        // blocks around the first one, the nearest first
        let mut blocks: Vec<[i32; 2]> = (0..441).map(|i| [i % 21 - 10, i / 21 - 10]).collect();
        blocks.sort_by_key(|[x, z]| x * x + z * z);
        let found = blocks.iter().flat_map(|b| {
            let plan = maze.plan(*b);
            let all: Vec<_> = maze
                .spots(*b)
                .into_iter()
                .filter(|s| {
                    maze.room_at([s.eye[0], s.eye[2]]).is_some_and(|(_, id)| {
                        let room = &plan.rooms[id];
                        let mood = self.0.get("mood").is_none_or(|m| format!("{:?}", room.mood) == *m);
                        format!("{:?}", room.kind) == *kind && mood
                    })
                })
                .collect();
            all
        });
        let mut found = found.skip(self.number("n", 0.) as usize);
        from(&found.next().expect("no such room anywhere near"))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, shots) = args.split_first().expect("where should the pictures go?");
    let shots: Vec<_> =
        shots.iter().map(|a| a.split_once(':').unwrap_or((a, ""))).map(|(n, l)| (n, Shot::new(l))).collect();
    let (_, first) = shots.first().expect("which pictures?");

    let start = Instant::now();
    let (gpu, card) = open();
    let mut quality = QUALITIES[first.number("quality", 1.) as usize];
    let care = &mut quality.care;
    care.rays = first.number("rays", f64::from(care.rays)) as u32;
    care.spread = first.number("spread", f64::from(care.spread)) as u32;
    care.spacing = first.number("spacing", care.spacing);
    let maze = first.maze();
    let mut scene = Scene::new(gpu, FORMAT, quality, first.size(), first.eye(&maze));
    wait(&scene.gpu.device);
    println!("{card}: loaded in {:.1} s", start.elapsed().as_secs_f64());
    for (name, shot) in &shots {
        println!("{name}: {}", take(&mut scene, shot, &format!("{out}/{name}.png")));
    }
}

/// Takes one picture. Returns how long it took.
fn take(scene: &mut Scene, shot: &Shot, path: &str) -> String {
    let start = Instant::now();
    let maze = shot.maze();
    let eye = shot.eye(&maze);
    if shot.number("map", 0.) > 0. {
        let block = shot.list("block", '/', [0.; 2]).map(|n| n as i32);
        println!("{}", maze.plan(block).map());
    }
    scene.go(eye);
    scene.resize(shot.size());
    // all the light around, or only that of what is in the picture
    let radius = shot.number("radius", 0.);
    let mut steps = 0;
    while (radius == 0. && !scene.near.stays() || scene.near.ready([eye.at[0], eye.at[2]], radius) < 1.)
        && scene.prepare(&maze, [eye.at[0], eye.at[2]], 4e6)
    {
        if radius == 0. && !scene.near.stays() && scene.near.built() {
            scene.stay(true);
        }
        wait(&scene.gpu.device);
        steps += 1;
    }
    let lit = start.elapsed().as_secs_f64();
    scene.near.wake(1.);

    scene.time = shot.number("time", 3.);
    let target = canvas(&scene.gpu.device, shot.size());
    let view = target.create_view(&Default::default());
    let frame = |scene: &mut Scene| {
        let start = Instant::now();
        scene.draw(&view, maze.sun());
        let told = start.elapsed();
        wait(&scene.gpu.device);
        [told, start.elapsed()].map(|t| t.as_secs_f64() * 1e3)
    };
    let first = frame(scene)[1];
    save(path, &scene.gpu, &target);
    if shot.number("raw", 0.) > 0. {
        std::fs::write(format!("{path}.raw"), pixels(&scene.gpu, scene.whole())).expect("written");
    }
    let at = eye.at.map(|v| v.round());
    let mut report = format!("at {at:?}, light in {lit:.1} s and {steps} steps, first frame {first:.0} ms");
    if shot.0.contains_key("ask") {
        let [w, h] = shot.size().map(f64::from);
        report += &format!("\n  {}", ask(scene, &maze, &eye, w / h, shot.list("ask", '/', [0.5; 2])));
    }
    let count = shot.number("frames", 0.) as usize;
    if count > 0 {
        passes(&scene.gpu);
        let mut parts: Vec<(&str, f64)> = Vec::new();
        let mut times: Vec<_> = (0..count)
            .map(|_| {
                scene.time += 1. / 60.;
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

/// What there is at a place of the picture, counted from 0 to 1 from its left and its top.
fn ask(scene: &Scene, maze: &Maze, eye: &Eye, aspect: f64, [x, y]: [f64; 2]) -> String {
    let forward = ahead(eye.turn, eye.up);
    let right = norm(cross(forward, [0., 1., 0.]));
    let up = cross(right, forward);
    let high = (eye.fov / 2.).tan();
    let way = add(forward, add(mul(right, (2. * x - 1.) * high * aspect), mul(up, (1. - 2. * y) * high)));
    let near = &scene.near;
    let way = norm(way);
    let Some(far) = march(near, eye.at, way, 400., |_| ()) else { return "nothing".into() };
    let at = add(eye.at, mul(way, far - 0.05));
    let room = maze.room_at([at[0], at[2]]).map(|(block, id)| {
        let room = &maze.plan(block).rooms[id];
        format!("{:?} {:?} {:?} in {block:?}, from {:?}", room.kind, room.mood, room.size(), room.inside())
    });
    let mut report = format!("{at:.1?}, {far:.1} tiles away: {}", room.unwrap_or_default());
    for chunk in near.chunks() {
        for l in &chunk.lights {
            // some places on it
            let seen = (0..25).filter(|i| {
                let part = |n: i32| f64::from(n) * 0.49 - 0.98;
                let to = add(add(l.at, mul(l.up, 0.05)), add(mul(l.u, part(i % 5)), mul(l.v, part(i / 5))));
                let way = sub(to, at);
                dot(way, l.up) < 0. && march(near, at, norm(way), len(way) - 0.05, |_| ()).is_none()
            });
            let seen = seen.count();
            if seen > 0 {
                let [u, v] = [l.u, l.v].map(len);
                report += &format!(
                    "\n    light {} at {:.1?}, {u:.1} x {v:.1}, looks to {:?}: {seen} of 25",
                    l.glow, l.at, l.up
                );
            }
        }
    }
    report
}

/// How long each pass of the last frame took, in milliseconds. Passes of the same name count as one.
fn passes(gpu: &poolrooms::gpu::Gpu) -> Vec<(&'static str, f64)> {
    gpu.timer.as_ref().map_or(vec![], |timer| timer.times(&gpu.device, &gpu.queue))
}
