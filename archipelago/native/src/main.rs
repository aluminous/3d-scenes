//! Draws the scene without a window, for comparing pictures and timing.
//! native w h level hour squalls pitch dice "frames x dt,..." out.png [timed frames]
//! Environment: DPR=2.625 sets the screen density, THRIFT=1 draws the clouds every other frame, TURN=0.1 looks to the side, that far a second.
use archipelago::{wgpu, Gpu, Scene, State};
use std::time::Instant;
use wgpu::*;

fn main() { pollster::block_on(run()) }

fn env(name: &str, other: f64) -> f64 { std::env::var(name).map_or(other, |v| v.parse().unwrap()) }

async fn run() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<f64>().unwrap();
    let headless::Card { device, queue, name, backend, .. } = headless::open(Features::empty(), Features::empty(), |most, _| Limits::downlevel_webgl2_defaults().using_resolution(most));
    let t = Instant::now();
    let s = State { hour: n(4), ..Default::default() };
    let mut scene = Scene::new(Gpu::new(device, queue), s, n(3) as usize, TextureFormat::Rgba8Unorm, n(7) as u32).await;
    scene.s.pitch = n(6);
    scene.thrift = env("THRIFT", 0.0) > 0.0;
    let turn = env("TURN", 0.0);
    let [w, h] = scene.resize(n(1), n(2), env("DPR", 1.0));
    let target = headless::canvas(&scene.gpu.device, [w, h], TextureFormat::Rgba8Unorm);
    let view = target.create_view(&Default::default());
    let load = t.elapsed().as_secs_f64();
    for (i, run) in a[8].split(',').enumerate() {
        if i == 1 { scene.s.squalls = n(5) as usize; }
        let (c, dt) = run.split_once('x').unwrap();
        let dt = dt.parse().unwrap();
        for _ in 0..c.parse().unwrap() { scene.s.yaw += turn * dt; scene.render(&view, dt); scene.gpu.wait().await; }
    }
    let px = scene.gpu.read(&target).await;
    headless::save(&a[9], [w, h], &px);
    let mut out = format!("{name} [{backend:?}] {w}x{h} load {load:.2} s");
    if let Some(k) = a.get(10) {
        let (mut ms, mut cpu) = (vec![], vec![]);
        for _ in 0..k.parse().unwrap() {
            let t = Instant::now();
            scene.render(&view, 1.0 / 60.0);
            cpu.push(t.elapsed().as_secs_f64() * 1e3);
            scene.gpu.wait().await;
            ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        for v in [&mut ms, &mut cpu] { v.sort_by(f64::total_cmp); }
        out += &format!(" frame {:.1} ms cpu {:.2} ms", ms[ms.len() / 2], cpu[cpu.len() / 2]);
    }
    println!("{out}");
}
