//! Draws the scene without a window, for comparing pictures and timing.
//! native w h level hour squalls pitch dice "frames x dt,..." out.png [timed frames]
//! Environment: DPR=2.625 sets the screen density, THRIFT=1 draws the clouds every other frame, TURN=0.1 looks to the side, that far a second,
//! HALF=1 uses the half-precision shaders (build with --features half).
use archipelago::{wgpu, Gpu, Scene, State};
use std::time::Instant;
use wgpu::*;

fn main() { pollster::block_on(run()) }

fn env(name: &str, other: f64) -> f64 { std::env::var(name).map_or(other, |v| v.parse().unwrap()) }

async fn run() {
    let a: Vec<String> = std::env::args().collect();
    let n = |i: usize| a[i].parse::<f64>().unwrap();
    let mut d = InstanceDescriptor::new_without_display_handle();
    d.backends = Backends::PRIMARY;
    let instance = Instance::new(d);
    let adapter = instance.request_adapter(&RequestAdapterOptions::default()).await.expect("no graphics adapter");
    let info = adapter.get_info();
    let (device, queue) = adapter.request_device(&DeviceDescriptor { required_features: if env("HALF", 0.) > 0. { Features::SHADER_F16 } else { Features::empty() }, required_limits: Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()), ..Default::default() }).await.unwrap();
    let t = Instant::now();
    let s = State { hour: n(4), ..Default::default() };
    let mut scene = Scene::new(Gpu::new(device, queue), s, n(3) as usize, TextureFormat::Rgba8Unorm, n(7) as u32).await;
    scene.s.pitch = n(6);
    scene.thrift = env("THRIFT", 0.0) > 0.0;
    let turn = env("TURN", 0.0);
    let [w, h] = scene.resize(n(1), n(2), env("DPR", 1.0));
    let target = scene.gpu.device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None });
    let view = target.create_view(&Default::default());
    let load = t.elapsed().as_secs_f64();
    for (i, run) in a[8].split(',').enumerate() {
        if i == 1 { scene.s.squalls = n(5) as usize; }
        let (c, dt) = run.split_once('x').unwrap();
        let dt = dt.parse().unwrap();
        for _ in 0..c.parse().unwrap() { scene.s.yaw += turn * dt; scene.render(&view, dt); scene.gpu.wait().await; }
    }
    let px = scene.gpu.read(&target).await;
    let mut p = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&a[9]).unwrap()), w, h);
    p.set_color(png::ColorType::Rgba);
    p.set_depth(png::BitDepth::Eight);
    p.write_header().unwrap().write_image_data(&px).unwrap();
    let mut out = format!("{} [{:?}] {w}x{h} load {load:.2} s", info.name, info.backend);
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
