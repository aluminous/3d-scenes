//! Draws the poolrooms without a window, to compare pictures and to measure how long a frame takes.
//!
//!     native OUT_FOLDER name:key=value,key=value ...
//!
//! writes OUT_FOLDER/name.png for each. The keys, all of them optional:
//!
//!     seed=7  level=0  size=1280x720  time=3  frames=0  quality=1
//!     block=0/0  spot=0            a good place in this block, the best first
//!     kind=Rotunda  n=0  mood=Dark  style=Vault    the best place in the n-th room of this kind that is found
//!     find=Buoy  n=0  far=14       the n-th of these things that is found, from so far away
//!     door=Moon  n=0  far=24       the n-th opening of this form, `turn=1.6` from there to the side, from the other side if `far` is
//!                                  less than 0
//!     eye=0/11/0  to=10/5/0  fov=62    somewhere else, in tiles
//!     map=1                        prints the plan of the block
//!     radius=70                    how much of the maze must have its light, in tiles around the eye
//!     ask=0.2/0.7                  tells what is at this place of the picture, from its left and its top, and which lights shine there
//!     toys=Duck/Ball  look=0  large=1  turn=0.6  apart=6  off=20      puts toys onto the water, that far away
//!     raw=1                        also writes OUT_FOLDER/name.png.raw, the light before it is developed
//!
//! `quality`: 0 to 2, and `rays`, `spread` and `spacing` to change what it says about light (`bake::Care`): those of the first picture
//! count. `frames`: how many to time after the picture. Tells about memory, too.
use native::*;
use poolrooms::bake::Sun;
use poolrooms::math::*;
use poolrooms::maze::{Level, Maze};
use poolrooms::near::{self, Maze as _};
use poolrooms::scene::{Eye, Scene, QUALITIES};
use poolrooms::site::{Spot, Works};
use poolrooms::things::{Thing, What};
use poolrooms::tiles::{CELL, CHUNK};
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

    /// Toys to put onto the water, side by side in the middle of the picture.
    fn toys(&self, eye: &Eye) -> Vec<Thing> {
        let names = self.0.get("toys").map_or(vec![], |v| v.split('/').collect());
        let way = ahead(eye.turn, eye.up.min(-0.1));
        let mid = add(eye.at, mul(way, self.number("off", -eye.at[1] / way[1])));
        let count = names.len() as f64;
        let one = |(i, name): (usize, &str)| {
            let kind = What::ALL.into_iter().find(|w| format!("{w:?}") == name).expect("a toy");
            let aside = (i as f64 - (count - 1.) / 2.) * self.number("apart", 6.);
            let [x, _, z] = add(mid, mul(ahead(eye.turn + PI / 2., 0.), aside));
            let (turn, look) = (eye.turn + PI + self.number("turn", 0.6), self.number("look", 0.) as u8);
            Thing { at: [x, 0., z], turn, kind, look, size: self.number("large", 1.) }
        };
        names.into_iter().enumerate().map(one).collect()
    }

    /// Where the picture is taken from.
    fn eye(&self, maze: &Maze) -> Eye {
        if self.0.contains_key("eye") {
            let to = self.list("to", '/', [0., 5., 0.]);
            return Eye::looking(self.list("eye", '/', [0., 11., 0.]), to, self.number("fov", 62.).to_radians());
        }
        // blocks around the first one, the nearest first
        let mut blocks: Vec<[i32; 2]> = (0..441).map(|i| [i % 21 - 10, i / 21 - 10]).collect();
        blocks.sort_by_key(|[x, z]| x * x + z * z);
        if let Some(what) = self.0.get("find") {
            let rooms = blocks.iter().flat_map(|b| (0..maze.plan(*b).rooms.len()).map(move |id| (*b, id)));
            let mut found =
                rooms.flat_map(|room| maze.sights(room).things).filter(|t| format!("{:?}", t.kind) == *what);
            let t = found.nth(self.number("n", 0.) as usize).expect("no such thing anywhere near");
            // from its front, a little to the side
            let from = add(t.at, mul(ahead(t.turn + self.number("turn", 0.5), 0.), self.number("far", 14.)));
            let to = [t.at[0], t.at[1] + self.number("up", 1.), t.at[2]];
            return Eye::looking([from[0], 11., from[2]], to, self.number("fov", 50.).to_radians());
        }
        if let Some(form) = self.0.get("door") {
            let doors = blocks.iter().flat_map(|b| maze.plan(*b).doors.clone());
            let mut found = doors.filter(|d| format!("{:?}", d.form) == *form);
            let d = found.nth(self.number("n", 0.) as usize).expect("no such door anywhere near");
            let mid = f64::from(d.cell[1 - d.way] * CELL + d.wide * CELL / 2);
            let at = f64::from(d.cell[d.way] * CELL);
            let to = if d.way == 0 { [at, 9., mid] } else { [mid, 9., at] };
            let straight = if d.way == 0 { PI / 2. } else { PI };
            let from = add(to, mul(ahead(straight + self.number("turn", 0.35), 0.), -self.number("far", 24.)));
            return Eye::looking([from[0], 11.8, from[2]], to, self.number("fov", 62.).to_radians());
        }
        let block = self.list("block", '/', [0.; 2]).map(|n| n as i32);
        let from = |s: &Spot| Eye::looking(s.eye, s.to, s.fov);
        let Some(kind) = self.0.get("kind") else {
            return from(&maze.spots(block)[self.number("spot", 0.) as usize]);
        };
        let found = blocks.iter().flat_map(|b| {
            let plan = maze.plan(*b);
            let all: Vec<_> = maze
                .spots(*b)
                .into_iter()
                .filter(|s| {
                    maze.room_at([s.eye[0], s.eye[2]]).is_some_and(|(_, id)| {
                        let room = &plan.rooms[id];
                        let mood = self.0.get("mood").is_none_or(|m| format!("{:?}", room.mood) == *m);
                        let style = self.0.get("style").is_none_or(|m| format!("{:?}", room.style) == *m);
                        format!("{:?}", room.kind) == *kind && mood && style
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
    std::fs::create_dir_all(out).expect("a folder for the pictures");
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

/// The maze, and some toys that somebody has put there.
struct Shelf<'a> {
    maze: &'a Maze,
    toys: Vec<Thing>,
}
impl near::Maze for Shelf<'_> {
    fn build(&self, at: [i32; 2]) -> Works {
        let mut works = self.maze.build(at);
        let here = |t: &&Thing| [t.at[0], t.at[2]].map(|v| (v / f64::from(CHUNK)).floor() as i32) == at;
        works.things.extend(self.toys.iter().filter(here));
        works
    }
    fn sun(&self) -> Option<Sun> {
        self.maze.sun()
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
    let shelf = Shelf { maze: &maze, toys: shot.toys(&eye) };
    scene.go(eye);
    scene.resize(shot.size());
    // all the light around, or only that of what is in the picture
    let radius = shot.number("radius", 0.);
    let mut steps = 0;
    while (radius == 0. && !scene.near.stays() || scene.near.ready([eye.at[0], eye.at[2]], radius) < 1.)
        && scene.prepare(&shelf, [eye.at[0], eye.at[2]], 4e6)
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
    scene.things.step(&scene.near, scene.time, 0., None);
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
        report += &memory(&scene.gpu.device).unwrap_or_default();
    }
    report
}

/// How much memory the driver was asked for, and for what most of it. Some drivers don't tell.
fn memory(device: &wgpu::Device) -> Option<String> {
    let report = device.generate_allocator_report()?;
    let mut parts: HashMap<&str, u64> = HashMap::new();
    for one in &report.allocations {
        *parts.entry(&one.name).or_default() += one.size;
    }
    let mut parts: Vec<_> = parts.into_iter().collect();
    parts.sort_by_key(|p| std::cmp::Reverse(p.1));
    let mb = |bytes: u64| bytes as f64 / 1e6;
    let mut told = format!("\n    {:.0} MB of memory:", mb(report.total_allocated_bytes));
    for (name, bytes) in parts.into_iter().take(12) {
        told += &format!(" {name} {:.1},", mb(bytes));
    }
    Some(told)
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
