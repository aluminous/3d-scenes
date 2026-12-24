//! The speed test, done the same way as the web page's: the same view and size, frames back to back, nothing shown.
use crate::play::{instance, open};
use archipelago::{Scene, State};
use std::sync::atomic::Ordering;
use std::time::Instant;
use wgpu::*;

fn median(v: &mut [f64]) -> f64 { v.sort_by(f64::total_cmp); v[v.len() / 2] }

/// Draws `n` frames at a time; 1 is a quick check that it works, not a fair timing.
pub async fn run(file: &str, n: usize) -> Result<String, String> {
    let t = Instant::now();
    let instance = instance();
    let (adapter, gpu, lost) = open(&instance).await?;
    let info = adapter.get_info();
    let mut scene = Scene::new(gpu, State { hour: 15.8, ..Default::default() }, 1, TextureFormat::Rgba8Unorm, 5).await;
    let mut target = None;
    let mut fit = |scene: &mut Scene, level: usize| {
        scene.set_level(level);
        let [w, h] = scene.resize(411.0, 838.0, 2.625);
        target = Some(scene.gpu.device.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm, usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC, view_formats: &[], texture_binding_view_dimension: None }));
        target.clone().unwrap()
    };
    let mut tex = fit(&mut scene, 1);
    scene.gpu.wait().await;
    let load = t.elapsed().as_secs_f64();
    let view = tex.create_view(&Default::default());
    for _ in 0..4 { scene.render(&view, 0.05); }
    let px = scene.gpu.read(&tex).await;
    let mut out = [tex.width().to_le_bytes(), tex.height().to_le_bytes()].concat();
    out.extend(px);
    std::fs::write(file, out).map_err(|e| e.to_string())?;

    async fn time(scene: &mut Scene, view: &TextureView, n: usize, seconds: f64) -> (f64, f64, usize) {
        let (mut ms, mut cpu) = (vec![], vec![]);
        for _ in 0..n { scene.render(view, 1.0 / 60.0); }
        scene.gpu.wait().await;
        let start = Instant::now();
        while start.elapsed().as_secs_f64() < seconds || ms.len() < n.min(3) {
            let t = Instant::now();
            for _ in 0..n { scene.render(view, 1.0 / 60.0); }
            cpu.push(t.elapsed().as_secs_f64() * 1e3 / n as f64);
            scene.gpu.wait().await;
            ms.push(t.elapsed().as_secs_f64() * 1e3 / n as f64);
        }
        (median(&mut ms), median(&mut cpu), ms.len() * n)
    }
    let (all, cpu, frames) = time(&mut scene, &view, n, 3.5).await;
    let mut left = [0.0; 3];
    for (l, skip) in left.iter_mut().zip([1, 5, 2]) { scene.skip = skip; *l = time(&mut scene, &view, n, 1.2).await.0; }
    scene.skip = 0;
    let (trees, ground, clouds) = (all - left[0], left[0] - left[1], all - left[2]);
    let mut s = format!("Archipelago native test 1\ndrawn at {}x{}\nNative ({:?}): {all:.2} ms, cpu {cpu:.2} ms, load {load:.1} s, {frames} frames\n  clouds {clouds:.1}, trees {trees:.1}, ground {ground:.1}, rest {:.1} ms\n",
        tex.width(), tex.height(), info.backend, all - trees - ground - clouds);
    for (level, name) in [(0, "Low"), (2, "High")] {
        tex = fit(&mut scene, level);
        let view = tex.create_view(&Default::default());
        let (ms, _, _) = time(&mut scene, &view, n, 1.2).await;
        s += &format!("{name} detail, {}x{}: {ms:.2} ms\n", tex.width(), tex.height());
    }
    if lost.load(Ordering::Relaxed) { return Err("the system took the graphics chip away".into()); }
    Ok(s + &format!("{} {}", info.name, info.driver_info))
}
