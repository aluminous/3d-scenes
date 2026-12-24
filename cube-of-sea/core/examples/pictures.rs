//! cargo run --release --example pictures -- <output folder> [name ...]
//!
//! Draws the pictures listed in tools/pictures.txt without a window, as tools/pictures.mjs does with the original.
//! With FRAMES=5 in the environment it draws each of them five more times, and tells the median of the times that takes.
//! With SHARE=0.7 it works out the water for fewer pixels, see `Renderer::resize`. SHOAL=1 leaves in the shoal of small fish,
//! which the original does not have.

use std::fs::{self, File};
use std::io::BufWriter;
use std::rc::Rc;
use std::time::Instant;

use cube_of_sea::{Chip, Quality};
use cube_of_sea::camera::{Camera, Margins};
use cube_of_sea::cubes::CUBES;
use cube_of_sea::draw::{Place, Renderer};
use cube_of_sea::math::{V3, shuffle};
use cube_of_sea::terrain::bake;
use cube_of_sea::work::Job;
use cube_of_sea::world::World;
use cube_of_sea::yacht;
use wgpu::*;

fn device() -> (Device, Queue) {
    let instance = Instance::new(InstanceDescriptor { backends: Backends::VULKAN, ..InstanceDescriptor::new_without_display_handle() });
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("a graphics driver");
    eprintln!("{}", adapter.get_info().name);
    let about = DeviceDescriptor { required_limits: Limits::downlevel_defaults(), ..Default::default() };
    pollster::block_on(adapter.request_device(&about)).expect("a device")
}

/// Reads a picture back and writes it to a file.
fn save(device: &Device, queue: &Queue, picture: &Texture, path: &str) {
    let (w, h) = (picture.width(), picture.height());
    let row = (4 * w).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&BufferDescriptor { label: None, size: (row * h).into(), usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut to = device.create_command_encoder(&Default::default());
    let layout = TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    to.copy_texture_to_buffer(picture.as_image_copy(), TexelCopyBufferInfo { buffer: &buffer, layout }, picture.size());
    queue.submit([to.finish()]);
    buffer.slice(..).map_async(MapMode::Read, |r| r.unwrap());
    device.poll(PollType::wait_indefinitely()).unwrap();
    let data = buffer.slice(..).get_mapped_range().unwrap();
    let pixels: Vec<u8> = data.chunks(row as usize).flat_map(|r| &r[..4 * w as usize]).copied().collect();
    let mut png = png::Encoder::new(BufWriter::new(File::create(path).unwrap()), w, h);
    png.set_color(png::ColorType::Rgba);
    png.write_header().unwrap().write_image_data(&pixels).unwrap();
}

fn play(world: &mut World, renderer: &mut Renderer, place: &Place, frames: usize) {
    for _ in 0..frames {
        let span = world.advance(1.0 / 60.0);
        world.with_life(|life, world| life.show(world, world.left));
        renderer.skip(place, world, span);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("where to?");
    let names: Vec<_> = args.collect();
    let number = |name, usual: f64| std::env::var(name).map_or(usual, |n| n.parse().unwrap());
    let (frames, share, shoal) = (number("FRAMES", 0.0) as usize, number("SHARE", 1.0), number("SHOAL", 0.0) > 0.0);
    fs::create_dir_all(&out).unwrap();
    shuffle(1); // for the creatures to be the same every time
    let (device, queue) = device();
    let chip = Chip::new(device.clone(), queue.clone(), TextureFormat::Rgba8Unorm);
    let yacht = yacht::build();

    let mut ready: Option<([&str; 2], Renderer, Place, World)> = None;
    for line in include_str!("../../tools/pictures.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let [name, id, quality, w, h, scene, az, el, zoom] = line.split_whitespace().collect::<Vec<_>>().try_into().unwrap();
        if !names.is_empty() && !names.iter().any(|n| name.starts_with(n)) {
            continue;
        }
        let start = Instant::now();
        let cube = CUBES.iter().find(|c| c.id == id).unwrap();
        let q = match quality {
            "high" => Quality::High,
            "medium" => Quality::Medium,
            _ => Quality::Low,
        };
        if ready.as_ref().is_none_or(|r| r.0 != [id, quality]) {
            let ground = Rc::new(Job::new(bake(q.fineness().terrain, cube.ground)).finish());
            let life = cube.fill.map(|fill| fill(ground.clone(), q, q.fineness().error).finish());
            let renderer = Renderer::new(chip.clone(), q, &yacht, yacht::field(&yacht));
            let kinds = life.as_ref().map_or(&[][..], |l| l.kinds());
            let known = kinds.iter().take_while(|k| shoal || k.shoal.is_none()).count();
            let place = renderer.place(cube, &ground, &kinds[..known]);
            ready = Some(([id, quality], renderer, place, World::new(cube, life, q.fineness().waves())));
        }
        let (_, renderer, place, world) = ready.as_mut().unwrap();
        let [w, h, az, el, zoom] = [w, h, az, el, zoom].map(|v| v.parse::<f64>().unwrap());

        shuffle(9);
        *world = World::new(cube, world.life.take(), q.fineness().waves());
        world.reset();
        renderer.enter(place);
        renderer.resize(w as u32, h as u32, share);
        let mut camera = Camera::default();
        camera.show(cube.base, cube.peak);
        camera.layout(w, h, Margins { left: 28.0, right: 28.0, top: 40.0, bottom: 26.0 });
        camera.look([az, el], zoom);

        world.set_sea(if scene == "storm" { 1.0 } else { cube.sea }, true);
        for _ in 0..20 {
            world.advance(1.0 / 20.0);
        }
        match scene {
            "arrive" => world.arrive(),
            "lean" => world.set_lean(0.8, -0.5),
            "lift" => {
                let at = world.boat.pos;
                world.grab_boat(at);
                world.drag_boat(at + V3::Y * 1.5);
                play(world, renderer, place, 50);
                world.drop_boat();
            }
            _ => {}
        }
        play(world, renderer, place, match scene {
            "arrive" => 110,
            "storm" => 100,
            "lift" => 22,
            _ => 60,
        });
        let size = Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 };
        let picture = device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let into = picture.create_view(&Default::default());
        renderer.draw(place, world, &camera.now(), None, 0.0, &into);
        save(&device, &queue, &picture, &format!("{out}/{name}.png"));
        if frames == 0 {
            println!("{name} {:.1} s", start.elapsed().as_secs_f64());
            continue;
        }
        let mut times = vec![];
        for _ in 0..frames {
            let start = Instant::now();
            renderer.draw(place, world, &camera.now(), None, 0.0, &into);
            device.poll(PollType::wait_indefinitely()).unwrap();
            times.push(start.elapsed().as_millis());
        }
        times.sort();
        println!("{name} {} ms a frame", times[frames / 2]);
    }
}
