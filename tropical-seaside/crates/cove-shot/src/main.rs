//! Renders the scene to PNG files without a window.
//!
//! cove-shot [--size WxH] [--quality low|medium|high|test] [--time] [--atlas DIR] SHOT...
//! where SHOT is `out.png:key=value,key=value,...`; keys: hour, wind, swell, cloud, warm, frames, dt.
//! view=N looks from one of the views; pos=x/y/z, at=x/y/z and fov (upright, in degrees) change it from there on.
//! To act like a visitor while the frames run: tap=x/y clicks once, drag=x/y/x/y... draws through these points of the
//! picture (0..1 from the top left), walk=right/forward walks, turn=right/up turns by so many degrees a second.
//! --time tells how long each step of the start took, and each pass of a frame on average over all but the first.
//! --atlas writes the painted leaf textures there.

use cove::glam::{Vec2, Vec3, vec2, vec3};
use cove::{Camera, Engine, Input, Quality, clock};
use std::time::Instant;

fn vec(s: &str) -> Vec3 {
    let v: Vec<f32> = s.split('/').map(|x| x.parse().expect("number")).collect();
    vec3(v[0], v[1], v[2])
}

fn points(s: &str) -> Vec<Vec2> {
    let v: Vec<f32> = s.split('/').map(|x| x.parse().expect("number")).collect();
    v.chunks(2).map(|c| vec2(c[0], c[1])).collect()
}

fn main() {
    let mut size = (1280u32, 720u32);
    let mut quality = Quality::test();
    let mut shots = vec![];
    let mut atlas = None;
    let mut time = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--size" => {
                let v = args.next().unwrap();
                let (w, h) = v.split_once('x').unwrap();
                size = (w.parse().unwrap(), h.parse().unwrap());
            }
            "--quality" => match args.next().unwrap().as_str() {
                "high" => quality = Quality::high(),
                "medium" => quality = Quality::medium(),
                "low" => quality = Quality::low(),
                "test" => quality = Quality::test(),
                other => panic!("unknown quality {other}"),
            },
            "--atlas" => atlas = args.next(),
            "--time" => time = true,
            _ => shots.push(a),
        }
    }
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::VULKAN | wgpu::Backends::METAL | wgpu::Backends::DX12;
    let instance = wgpu::Instance::new(desc);
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("adapter");
    println!("adapter: {}", adapter.get_info().name);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: None,
        required_features: if time { wgpu::Features::TIMESTAMP_QUERY } else { wgpu::Features::empty() },
        required_limits: wgpu::Limits::default(),
        ..Default::default()
    }))
    .expect("device");
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let t = Instant::now();
    let mut e = pollster::block_on(Engine::build(device.clone(), queue.clone(), format, size, quality, async |_, what| {
        if time {
            println!("{:8.2} s  {what}", t.elapsed().as_secs_f32());
        }
    }));
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    if time {
        clock::start(&device);
    }
    println!("engine ready in {:.2} s: {}", t.elapsed().as_secs_f32(), e.built);

    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shot"),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = tex.create_view(&Default::default());
    let row = (size.0 * 4).div_ceil(256) * 256;
    let read = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read"),
        size: (row * size.1) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    if let Some(dir) = &atlas {
        for (k, t) in e.leaf_textures().into_iter().enumerate() {
            dump_layers(&device, &queue, t, &format!("{dir}/leaf{k}.png"));
        }
    }

    let mut last = (e.settings.hour, e.settings.cloud);
    let mut eye = cove::VIEWS[0];
    for shot in shots {
        let (path, opts) = shot.split_once(':').unwrap_or((&shot, ""));
        let (mut frames, mut dt, was) = (1, 1.0 / 60.0, eye);
        let (mut tap, mut drag, mut walk, mut turn) = (None, vec![], Vec2::ZERO, Vec2::ZERO);
        for kv in opts.split(',').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').expect("key=value");
            match k {
                "hour" => e.settings.hour = v.parse().unwrap(),
                "wind" => e.settings.wind = v.parse().unwrap(),
                "swell" => e.settings.swell = v.parse().unwrap(),
                "cloud" => e.settings.cloud = v.parse().unwrap(),
                "warm" => e.warm(v.parse().unwrap()),
                "frames" => frames = v.parse().unwrap(),
                "dt" => dt = v.parse().unwrap(),
                "view" => eye = cove::VIEWS[v.parse::<usize>().unwrap()],
                "fov" => eye.fov = v.parse().unwrap(),
                "pos" => eye.pos = vec(v),
                "at" => eye.at = vec(v),
                "tap" => tap = Some(points(v)[0]),
                "drag" => drag = points(v),
                "walk" => walk = points(v)[0],
                "turn" => turn = points(v)[0] * (std::f32::consts::PI / 180.0),
                _ => panic!("unknown key {k}"),
            }
        }
        if (eye.pos, eye.at, eye.fov) != (was.pos, was.at, was.fov) {
            let c = Camera::looking(eye.pos, eye.at, eye.fov);
            e.stand([c.pos.x, c.pos.y, c.pos.z, c.yaw, c.pitch, c.fov]);
        }
        if (e.settings.hour, e.settings.cloud) != last {
            last = (e.settings.hour, e.settings.cloud);
            e.settle();
        }
        let t = Instant::now();
        let acts = tap.is_some() || !drag.is_empty() || walk != Vec2::ZERO || turn != Vec2::ZERO;
        let mut spans: Vec<(String, f32)> = vec![];
        let mut encoding = 0.0;
        let mut drawn = [0.0; 2];
        for i in 0..frames {
            if acts {
                let mut input = Input { walk, look: turn * dt, pointer: tap, tap: tap.is_some() && i == 0, ..Default::default() };
                if drag.len() > 1 {
                    let t = i as f32 / frames.max(2) as f32 * (drag.len() - 1) as f32;
                    let k = (t as usize).min(drag.len() - 2);
                    input.pointer = Some(drag[k].lerp(drag[k + 1], t - k as f32));
                    input.touch = true;
                }
                e.act(&input, dt);
            }
            let before = Instant::now();
            e.render(&view, dt);
            let cpu = before.elapsed().as_secs_f32() * 1e3;
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            let read = clock::read(&device, &queue);
            for (sum, n) in drawn.iter_mut().zip(e.drawn()) {
                *sum += n as f32 / 1e6 / frames as f32;
            }
            if i > 0 {
                encoding += cpu;
                for (name, ms) in read {
                    match spans.iter_mut().find(|s| s.0 == name) {
                        Some(s) => s.1 += ms,
                        None => spans.push((name, ms)),
                    }
                }
            }
        }
        if time && frames > 1 {
            let (n, all) = ((frames - 1) as f32, spans.iter().map(|s| s.1).sum::<f32>());
            spans.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (name, ms) in &spans {
                println!("{:9.2} ms {:5.1} %  {name}", ms / n, 100.0 * ms / all);
            }
            println!("{:9.2} ms on the graphics card, {:.2} ms to prepare", all / n, encoding / n);
        }
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            tex.size(),
        );
        queue.submit([enc.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let mut rgb = Vec::with_capacity((size.0 * size.1 * 3) as usize);
        {
            let data = read.slice(..).get_mapped_range().unwrap();
            for y in 0..size.1 as usize {
                for x in 0..size.0 as usize {
                    let i = y * row as usize + x * 4;
                    rgb.extend_from_slice(&data[i..i + 3]);
                }
            }
        }
        read.unmap();
        let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let mut enc = png::Encoder::new(file, size.0, size.1);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&rgb).unwrap();
        let [seen, cast] = drawn;
        println!(
            "{path}: {frames} frames in {:.2} s, {seen:.2} M triangles in view, {cast:.2} M casting shadows",
            t.elapsed().as_secs_f32()
        );
    }
}

/// Write every layer of an RGBA8 texture side by side, coverage shown over grey.
fn dump_layers(device: &wgpu::Device, queue: &wgpu::Queue, t: &wgpu::Texture, path: &str) {
    let (n, layers) = (t.width(), t.depth_or_array_layers());
    let row = n * 4;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * n * layers) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        t.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(n) },
        },
        t.size(),
    );
    queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = buf.slice(..).get_mapped_range().unwrap();
    let cols = 4;
    let rows = layers.div_ceil(cols);
    let mut out = vec![0u8; (n * cols * n * rows * 4) as usize];
    for l in 0..layers {
        for y in 0..n {
            let src = ((l * n + y) * row) as usize;
            let dst = (((l / cols * n + y) * cols + l % cols) * n * 4) as usize;
            out[dst..dst + row as usize].copy_from_slice(&data[src..src + row as usize]);
        }
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, n * cols, n * rows);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&out).unwrap();
}
