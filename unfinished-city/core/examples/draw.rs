//! Draws sheets without a window, to look at, to compare or to time.
//!
//!     cargo run --release --example draw -- FOLDER 390x720x2 0:14 5:14:n 8:0:d0.5
//!
//! The size is that of the page on its screen and the pixels to a point. A view is a sheet, the seconds spent on it, and perhaps `n` for
//! night and `d` with how far it is drawn. With MOVE=30 the picture is the last of so many frames in motion, and the time that each took
//! is printed. DETAIL=1.5 leaves out more small things, as on a phone.
use std::{env, fs, time::Instant};
use unfinished_city_core::stage::*;
use wgpu::*;

fn number(name: &str) -> Option<f64> {
    env::var(name).ok()?.parse().ok()
}

fn main() {
    let mut args = env::args().skip(1);
    let (Some(folder), Some(size)) = (args.next(), args.next()) else { panic!("which folder, and which size?") };
    let views: Vec<String> = args.collect();
    let [w, h, dense]: [f64; 3] =
        size.split('x').map(|x| x.parse().unwrap()).collect::<Vec<_>>().try_into().expect("a size like 390x720x2");

    let mut instance = InstanceDescriptor::new_without_display_handle();
    instance.backends = Backends::VULKAN;
    let instance = Instance::new(instance);
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).expect("no graphics card");
    let wants = DeviceDescriptor {
        required_limits: Limits { max_texture_dimension_2d: 4096, ..Limits::downlevel_defaults() },
        ..Default::default()
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wants)).unwrap();
    println!("{}", adapter.get_info().name);

    let begun = Instant::now();
    let format = TextureFormat::Rgba8Unorm;
    let mut stage = Stage::new(device.clone(), queue.clone(), format, 0, true);
    println!("city built in {:.0} ms", begun.elapsed().as_secs_f64() * 1e3);
    // the margins that the web page would choose
    let (unit, margin) = if w.min(h) < 560.0 {
        (0.82, [13.0, 92.0, 13.0, 44.0])
    } else {
        ((w / 1700.0).min(h / 1000.0).sqrt().max(1.0), [30.0, 66.0, 30.0, 30.0])
    };
    let size = [w, h].map(|x| (x * dense) as u32);
    let spare = number("DETAIL").unwrap_or(if w.min(h) < 560.0 { 1.5 } else { 1.0 });
    stage.resize(Fit { size, px: dense * unit, margin: margin.map(|m| m / unit), spare });

    let extent = Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 };
    let page = device.create_texture(&TextureDescriptor {
        label: None,
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let to = page.create_view(&Default::default());
    let wait = || device.poll(PollType::wait_indefinitely()).unwrap();
    fs::create_dir_all(&folder).unwrap();
    for view in views {
        let mut parts = view.split(':');
        let mut next = || parts.next().and_then(|x| x.parse().ok()).expect("a view like 5:14");
        let (sheet, t): (f64, f64) = (next(), next());
        let (mut night, mut drawn) = (false, 9.0);
        for p in parts {
            match p.split_at(1) {
                ("n", _) => night = true,
                ("d", x) => drawn = x.parse().unwrap(),
                _ => panic!("n or d, but not {p}"),
            }
        }
        stage.set_night(night);
        stage.show(sheet as usize, t, drawn);
        // the first frames find out what hides what, and draw all shadows
        for _ in 0..5 {
            stage.draw(&to);
            wait();
        }
        if let Some(frames) = number("MOVE") {
            stage.holds = false;
            let begun = Instant::now();
            for _ in 0..frames as u32 {
                stage.step(1.0 / 30.0, &Stick::default());
                stage.draw(&to);
                wait();
            }
            println!("{view}: {:.1} ms a frame", begun.elapsed().as_secs_f64() * 1e3 / frames);
        }
        println!("{view}: groups of faces, strokes, people, leaves: {:?}", stage.engine.groups());
        let file = fs::File::create(format!("{folder}/{}_{}.png", env::args().nth(2).unwrap(), view.replace(':', "_"))).unwrap();
        let mut png = png::Encoder::new(file, size[0], size[1]);
        png.set_color(png::ColorType::Rgba);
        png.write_header().unwrap().write_image_data(&read(&device, &queue, &page, extent)).unwrap();
    }
}

fn read(device: &Device, queue: &Queue, from: &Texture, size: Extent3d) -> Vec<u8> {
    let row = (size.width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
    let buffer =
        device.create_buffer(&BufferDescriptor { label: None, size: (row * size.height) as u64, usage, mapped_at_creation: false });
    let mut encoder = device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(from.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, size);
    queue.submit([encoder.finish()]);
    buffer.map_async(MapMode::Read, .., |r| r.unwrap());
    device.poll(PollType::wait_indefinitely()).unwrap();
    let data = buffer.get_mapped_range(..).unwrap();
    data.chunks_exact(row as usize).flat_map(|r| r[..size.width as usize * 4].to_vec()).collect()
}
