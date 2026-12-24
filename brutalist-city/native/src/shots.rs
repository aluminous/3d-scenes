//! Pictures of certain places and hours, the same ones that tools/shots.mjs takes of the original.

use crate::device::{self, Pixels};
use brutalist_city::body;
use brutalist_city::pose::Pose;
use brutalist_city::render::{Gpu, Quality, Renderer};
use brutalist_city::scene::Scene;
use brutalist_city::stretch::Key;
use std::time::Instant;
use wgpu::*;

fn read(list: &str) -> Vec<Pose> {
    let text = std::fs::read_to_string(list).expect("a list of shots");
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| Pose::parse(l).unwrap_or_else(|| panic!("what is this? {l}"))).collect()
}

fn renderer() -> Renderer {
    let clock = Instant::now();
    let (gpu, name) = pollster::block_on(device::open());
    let mut r = Renderer::new(gpu, TextureFormat::Rgba8Unorm, Quality::HIGH, [64, 64], [64, 64]);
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

/// Something to draw on, as large as the shot.
fn paper(gpu: &Gpu, [width, height]: [u32; 2]) -> Texture {
    gpu.device.create_texture(&TextureDescriptor {
        label: Some("paper"),
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// native shots LIST DIR [all]: with `all`, every picture on the way to the finished one is written, too, as numbers.
pub fn take(args: &[String]) {
    let (list, dir, all) = (&args[0], &args[1], args.get(2).is_some_and(|a| a == "all"));
    std::fs::create_dir_all(dir).expect("a folder that can be made");
    let mut scene = Scene::new(renderer());
    for pose in read(list) {
        let clock = Instant::now();
        pose.take(&mut scene);
        fill(&mut scene);
        let paper = paper(&scene.renderer.gpu, pose.size);
        let view = paper.create_view(&Default::default());
        for _ in 0..pose.ticks {
            scene.frame(&view, 1. / 30.);
            device::wait(&scene.renderer.gpu.device);
        }
        let (name, gpu) = (&pose.name, &scene.renderer.gpu);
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

/// native time LIST [passes]: milliseconds that a frame takes from beginning to end; with `passes`, those of each pass, too.
pub fn time(args: &[String]) {
    const FRAMES: usize = 6;
    let with_passes = args.get(1).is_some_and(|a| a == "passes");
    let mut scene = Scene::new(renderer());
    for pose in read(&args[0]) {
        pose.take(&mut scene);
        fill(&mut scene);
        let view = paper(&scene.renderer.gpu, pose.size).create_view(&Default::default());
        let mut whole = Vec::new();
        let mut parts: Vec<(&str, f64)> = Vec::new();
        for i in 0..FRAMES + 2 {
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
        println!("{:10} {:6.0} ms, {:.0} to {:.0}", pose.name, whole[FRAMES / 2], whole[0], whole[FRAMES - 1]);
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
