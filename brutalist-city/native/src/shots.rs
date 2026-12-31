//! Pictures of certain places and hours, the same ones that tools/shots.mjs takes of the page.

use crate::device::{self, Pixels, paper};
use brutalist_city::body;
use brutalist_city::pose::Pose;
use brutalist_city::render::{Quality, Renderer, Traced};
use brutalist_city::scene::Scene;
use brutalist_city::stretch::Key;
use std::time::Instant;
use wgpu::*;

fn read(list: &str) -> Vec<Pose> {
    let text = std::fs::read_to_string(list).expect("a list of shots");
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| Pose::parse(l).unwrap_or_else(|| panic!("what is this? {l}"))).collect()
}

/// What rays find out, if the arguments say `rays`, or `rays=mirrors,lamps` for some of it.
fn traced(args: &[String]) -> Traced {
    let Some(what) = args.iter().find_map(|a| a.strip_prefix("rays")) else { return Traced::NONE };
    let Some(some) = what.strip_prefix('=') else { return Traced::ALL };
    let is = |what: &str| some.split(',').any(|s| s == what);
    Traced {
        mirrors: is("mirrors"),
        lamps: is("lamps"),
        sky: is("sky"),
        bounce: is("bounce"),
        baked: is("baked"),
        ..Traced::ALL
    }
}

/// Everything as good as it gets, but for what the arguments say: `rays`, see above, and `gsr2`.
fn renderer(args: &[String]) -> Renderer {
    let (traced, gsr2) = (traced(args), args.iter().any(|a| a == "gsr2"));
    let clock = Instant::now();
    let (gpu, name) = device::open(traced != Traced::NONE);
    let mut r = Renderer::new(gpu, TextureFormat::Rgba8Unorm, Quality { traced, gsr2, ..Quality::HIGH }, [64, 64]);
    r.add_folk(&body::crowd());
    device::wait(&r.gpu.device);
    println!("{name}, ready after {:.1} s", clock.elapsed().as_secs_f64());
    r
}

/// Builds all stretches that are missing, on all cores.
fn fill(scene: &mut Scene) {
    let keys: Vec<Key> = scene.missing().collect();
    let part = keys.len().div_ceil(4).max(1);
    let build = |keys: &[Key]| keys.iter().map(|k| (*k, k.build())).collect::<Vec<_>>();
    let built = std::thread::scope(|s| {
        let threads: Vec<_> = keys.chunks(part).map(|k| s.spawn(move || build(k))).collect();
        threads.into_iter().flat_map(|t| t.join().expect("a stretch that can be built")).collect::<Vec<_>>()
    });
    // they arrive in the order in which they are wanted
    for (key, chunk) in built {
        scene.add(key, chunk);
    }
    scene.renderer.show_all();
}

/// Pixels to draw for each one of the finished picture, along an edge, if the arguments have a number for that.
fn share(args: &[String]) -> f64 {
    args.iter().find_map(|a| a.parse().ok()).unwrap_or(1.)
}

/// Takes the scene there. `share`: see above.
fn go(scene: &mut Scene, pose: &Pose, share: f64) {
    pose.take(scene);
    scene.renderer.resize(pose.size, share);
    fill(scene);
}

/// Lets time stand still until all light that stays has been found, if there shall be any.
fn bake(scene: &mut Scene, view: &TextureView) {
    if !scene.renderer.quality.traced.bakes() {
        return;
    }
    // more at once, as nobody waits for the next frame
    let texels = std::mem::replace(&mut scene.renderer.quality.baked, 1 << 14);
    loop {
        scene.frame(view, 0.);
        device::wait(&scene.renderer.gpu.device);
        if !scene.renderer.is_baking() {
            break;
        }
    }
    scene.renderer.quality.baked = texels;
    scene.renderer.show_all();
}

/// native shots LIST DIR [all] [rays] [gsr2] [SHARE]: with `all`, every picture on the way to the finished one is written, too,
/// as numbers.
pub fn take(args: &[String]) {
    let (list, dir) = (&args[0], &args[1]);
    let (all, share) = (args.iter().any(|a| a == "all"), share(&args[2..]));
    std::fs::create_dir_all(dir).expect("a folder that can be made");
    let mut scene = Scene::new(renderer(&args[2..]));
    for pose in read(list) {
        let clock = Instant::now();
        go(&mut scene, &pose, share);
        let paper = paper(&scene.renderer.gpu, pose.size);
        let view = paper.create_view(&Default::default());
        bake(&mut scene, &view);
        for _ in 0..pose.ticks {
            scene.frame(&view, 1. / 30.);
            device::wait(&scene.renderer.gpu.device);
        }
        let (name, gpu) = (&pose.name, &scene.renderer.gpu);
        if let Some(why) = scene.renderer.trouble() {
            eprintln!("{name}: drawing from lists: {why}");
        }
        device::save(&format!("{dir}/{name}.png"), &device::read(gpu, &paper, 0));
        let steps = if all { scene.renderer.pictures() } else { Vec::new() };
        for (step, view) in steps {
            for layer in 0..view.texture().depth_or_array_layers() {
                write_numbers(&format!("{dir}/{name} {step} {layer}"), &device::read(gpu, view.texture(), layer));
            }
        }
        println!("{name} after {:.1} s", clock.elapsed().as_secs_f64());
    }
}

/// Milliseconds of work that this program has made for the processor, which draws the picture if there is no graphics card. Other
/// programs that run at the same time change this less than the time on the clock. Works on Linux only.
fn work() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let numbers = stat.rsplit(')').next().unwrap_or_default().split_whitespace();
    // hundredths of a second for the program itself and for the system
    numbers.skip(11).take(2).filter_map(|n| n.parse::<f64>().ok()).sum::<f64>() * 10.
}

/// native time LIST [passes] [rays] [gsr2] [SHARE]: milliseconds that a frame takes from beginning to end, and of work for the
/// processor; with `passes`, those of each pass, too.
pub fn time(args: &[String]) {
    const FRAMES: usize = 6;
    let (with_passes, share) = (args.iter().any(|a| a == "passes"), share(&args[1..]));
    let mut scene = Scene::new(renderer(&args[1..]));
    for pose in read(&args[0]) {
        go(&mut scene, &pose, share);
        let view = paper(&scene.renderer.gpu, pose.size).create_view(&Default::default());
        bake(&mut scene, &view);
        let mut whole = Vec::new();
        let mut parts: Vec<(&str, f64)> = Vec::new();
        let mut before = 0.;
        for i in 0..FRAMES + 2 {
            if i == 2 {
                before = work();
            }
            let clock = Instant::now();
            scene.frame(&view, 1. / 30.);
            device::wait(&scene.renderer.gpu.device);
            let took = clock.elapsed().as_secs_f64() * 1000.;
            let passes = device::times(&scene.renderer.gpu);
            // the first frames have more to do
            if i < 2 {
                continue;
            }
            whole.push(took);
            for (name, ms) in passes {
                match parts.iter_mut().find(|p| p.0 == name) {
                    Some(p) => p.1 += ms / FRAMES as f64,
                    None => parts.push((name, ms / FRAMES as f64)),
                }
            }
        }
        whole.sort_by(f64::total_cmp);
        let work = (work() - before) / FRAMES as f64;
        let [middle, least, most] = [FRAMES / 2, 0, FRAMES - 1].map(|i| whole[i]);
        println!("{:10} {middle:6.0} ms, {least:.0} to {most:.0}, work {work:.0}", pose.name);
        if with_passes {
            parts.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!("{}", parts.iter().map(|(n, ms)| format!("  {n} {ms:.1}")).collect::<Vec<_>>().join(","));
        }
    }
}

/// Width, height, then four numbers for each texel; of large pictures only every fourth one, along both edges.
fn write_numbers(path: &str, p: &Pixels) {
    let every = if p.size[0] >= 2048 { 4 } else { 1 };
    let mut bytes: Vec<u8> = p.size.iter().flat_map(|v| (v / every).to_le_bytes()).collect();
    for row in p.values.chunks_exact(p.size[0] as usize).step_by(every as usize) {
        for texel in row.iter().step_by(every as usize) {
            bytes.extend_from_slice(bytemuck::bytes_of(texel));
        }
    }
    std::fs::write(path, bytes).expect("a file that can be written");
}
