//! Draws the scene without a window, for comparing pictures and timing.
//! native w h level hour squalls pitch dice "frames x dt,..." out.png [timed frames]
//! Environment: DPR=2.625 sets the screen density, THRIFT=1 draws the clouds every other frame, SHARE=0.5 draws at half the resolution, with NATIVE=1 half of all pixels along an edge, TURN=0.1 looks to the side, that far a second.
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
    let (device, queue) = adapter.request_device(&DeviceDescriptor { required_limits: Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()), ..Default::default() }).await.unwrap();
    let t = Instant::now();
    let s = State { hour: n(4), ..Default::default() };
    let mut scene = Scene::new(Gpu::new(device, queue), s, n(3) as usize, TextureFormat::Rgba8Unorm, n(7) as u32).await;
    scene.s.pitch = n(6);
    scene.thrift = env("THRIFT", 0.0) > 0.0;
    let turn = env("TURN", 0.0);
    scene.resize(n(1), n(2), env("DPR", 1.0));
    let [w, h] = scene.scale(env("SHARE", 1.0), env("NATIVE", 0.0) > 0.0);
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

/// Needs a graphics driver, and passes without one.
#[test]
fn another_share_moves_nothing() {
    pollster::block_on(async {
        let mut d = InstanceDescriptor::new_without_display_handle();
        d.backends = Backends::PRIMARY;
        let Ok(adapter) = Instance::new(d).request_adapter(&RequestAdapterOptions::default()).await else { return };
        let (device, queue) = adapter.request_device(&DeviceDescriptor { required_limits: Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()), ..Default::default() }).await.unwrap();
        let mut scene = Scene::new(Gpu::new(device, queue), State::default(), 0, TextureFormat::Rgba8Unorm, 5).await;
        let place = |s: &Scene| { let s = &s.s; [s.t, s.cx, s.cz, s.yaw, s.pitch, s.alt, s.course, s.pace] };
        let whole = scene.resize(60.0, 120.0, 2.0);
        assert_eq!(whole, [120, 240]);
        for (share, native, size) in [(0.4, false, [48, 96]), (0.7, false, whole), (1.0, true, whole), (1.0, false, whole)] {
            let was = place(&scene);
            assert_eq!(scene.scale(share, native), size);
            assert_eq!(place(&scene), was);
            assert_eq!(scene.resize(60.0, 120.0, 2.0), size, "a new size keeps the share");
            let target = scene.gpu.device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm, usage: TextureUsages::RENDER_ATTACHMENT, view_formats: &[], texture_binding_view_dimension: None });
            for _ in 0..2 { scene.render(&target.create_view(&Default::default()), 0.05); scene.gpu.wait().await; }
            assert!((scene.s.t - was[0] - 0.1).abs() < 1e-9);
        }
    });
}
