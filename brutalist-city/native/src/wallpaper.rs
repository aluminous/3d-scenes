//! Tries out the scene as a live wallpaper, through the three calls that the app makes.

use crate::device;
use brutalist_city::render::Traced;
use brutalist_city::wallpaper::{Input, Wallpaper};
use controls::Moves;
use std::time::Instant;
use wgpu::*;

/// native wallpaper DIR [WIDTHxHEIGHT] [gsr2]: for low, medium and high quality a picture, how long a frame takes, and what needs
/// how much of the graphics card's memory.
pub fn try_out(args: &[String]) {
    let dir = &args[0];
    std::fs::create_dir_all(dir).expect("a folder that can be made");
    let size = args[1..].iter().find(|a| a.contains('x')).map_or("1080x2400", String::as_str);
    let (width, height) = size.split_once('x').expect("a size like 1080x2400");
    let [width, height] = [width, height].map(|n| n.parse::<u32>().expect("a size like 1080x2400"));
    let gsr2 = args.iter().any(|a| a == "gsr2");
    let mut input = Input {
        dt: 0.,
        hour: 17.4,
        settings: &[0., 0.4, 1.],
        page: 0.5,
        tilt: [0.; 2],
        gsr2,
        metalfx: false,
        traced: Traced::ALL,
        rate: 30.,
        resolution: 0.,
        moves: Moves::default(),
    };
    for (quality, name) in (0..).zip(["low", "medium", "high"]) {
        let (gpu, _) = pollster::block_on(device::open(false));
        let clock = Instant::now();
        let mut city =
            Wallpaper::new(gpu.device.clone(), gpu.queue.clone(), TextureFormat::Rgba8Unorm, quality, &input);
        device::wait(&gpu.device);
        let ready = clock.elapsed().as_secs_f64();
        let (w, h) = city.resize(width, height, 2.6, quality);
        let paper = device::paper(&gpu, [w, h]);
        let view = paper.create_view(&Default::default());
        let mut took = Vec::new();
        for i in 0..20 {
            input.dt = if i == 0 { 0. } else { 1. / 30. };
            let clock = Instant::now();
            city.frame(&view, &input);
            device::wait(&gpu.device);
            took.push(clock.elapsed().as_secs_f64() * 1000.);
        }
        took.sort_by(f64::total_cmp);
        device::save(&format!("{dir}/{name}.png"), &device::read(&gpu, &paper, 0));
        println!("{name}: ready after {ready:.1} s, {w} x {h}, {:.0} ms", took[took.len() / 2]);
        tell_memory(&gpu.device);
    }
}

/// Megabytes for all buffers and textures, and which of them are the largest.
fn tell_memory(device: &Device) {
    let Some(report) = device.generate_allocator_report() else { return };
    let mut parts: Vec<(&str, u64, usize)> = Vec::new();
    for a in &report.allocations {
        match parts.iter_mut().find(|p| p.0 == a.name) {
            Some(p) => (p.1, p.2) = (p.1 + a.size, p.2 + 1),
            None => parts.push((&a.name, a.size, 1)),
        }
    }
    parts.sort_by_key(|p| std::cmp::Reverse(p.1));
    let mb = |bytes: u64| bytes as f64 / f64::from(1 << 20);
    let largest: Vec<_> = parts.iter().take(16).map(|(n, b, count)| format!("{n} {:.1} ({count})", mb(*b))).collect();
    println!("  {:.0} MB: {}", mb(report.total_allocated_bytes), largest.join(", "));
}
