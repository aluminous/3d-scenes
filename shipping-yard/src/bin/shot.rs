//! Headless renderer for checking pictures without a browser.
//! shot [key=value ...]  e.g.  shot view=2 hour=17.2 size=960x540 frames=24 out=a.png
use overgrown_yard::app::App;
use overgrown_yard::render::{FrameIn, Quality, Renderer, gpu::Gpu};
use overgrown_yard::scene::Builder;
use overgrown_yard::world::*;
use std::collections::HashMap;
use wgpu::*;

fn main() {
    let args: HashMap<String, String> =
        std::env::args().skip(1).filter_map(|a| a.split_once('=').map(|(k, v)| (k.into(), v.into()))).collect();
    let get = |k: &str, d: f32| args.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (w, h): (u32, u32) = args
        .get("size")
        .and_then(|s| s.split_once('x'))
        .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
        .unwrap_or((640u32, 360u32));
    let frames = get("frames", 16.0) as u32;
    let out = args.get("out").cloned().unwrap_or("shot.png".into());

    let instance = Instance::new(InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).expect("adapter");
    let (dev, q) = pollster::block_on(
        adapter.request_device(&DeviceDescriptor { required_limits: Limits::default(), ..Default::default() }),
    )
    .expect("device");
    dev.on_uncaptured_error(std::sync::Arc::new(|e| {
        let s = format!("{e}");
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) > 6 {
            return;
        }
        eprintln!("GPU ERROR {}", s.lines().take(14).collect::<Vec<_>>().join("\n  "));
    }));
    let gpu = Gpu { dev: dev.clone(), q: q.clone() };

    let q = Quality::tier(get("q", 2.0) as usize);
    if let Some(names) = args.get("spec") {
        return specimens(gpu, names, &get, q, (w, h), frames, &out);
    }
    let t0 = std::time::Instant::now();
    let mut app = App::new(Builder::new(q.detail < 0.5).finish());
    let wd = &app.yard.world;
    println!(
        "yard {:?}  verts hard {} leaf {}  objs {}  boxes {} blobs {} lamps {} solids {}",
        t0.elapsed(),
        wd.bank.hv.len(),
        wd.bank.fv.len(),
        wd.objs.len(),
        wd.gi_boxes.len(),
        wd.gi_blobs.len(),
        wd.lamps.len(),
        wd.solids.len()
    );
    if let Some(h) = args.get("hour") {
        app.hour_to = h.parse().unwrap();
        app.own_time = false;
    }
    app.aspect = w as f32 / h as f32;
    app.raining = get("rain", 0.0) > 0.5;
    app.windy = get("wind", 0.55);
    app.exposure = get("ev", 0.0);
    app.lift = get("lift", 1.0);
    app.settle();
    // let doors, leaves and birds find their places
    for _ in 0..get("pre", 200.0) as u32 {
        app.update(0.05);
    }
    app.settle();
    let fmt = TextureFormat::Rgba8Unorm;
    let t0 = std::time::Instant::now();
    let mut r = Renderer::new(gpu, &app.yard.world, (w, h), get("scale", 1.0), fmt, q);
    println!("renderer {:?}", t0.elapsed());
    let target = r.gpu.target("shot", w, h, fmt);
    // either named views, or free poses: "x,y,z,yaw,pitch,fov,hour;..."
    let poses: Vec<Vec<f32>> = args
        .get("poses")
        .map(|s| s.split(';').map(|p| p.split(',').map(|v| v.parse().unwrap()).collect()).collect())
        .unwrap_or_default();
    let list = args.get("views").or(args.get("view")).cloned().unwrap_or("0".into());
    let list: Vec<String> = if poses.is_empty() {
        list.split(',').map(String::from).collect()
    } else {
        (0..poses.len()).map(|k| k.to_string()).collect()
    };
    for (n, v) in list.iter().enumerate() {
        if let Some(p) = poses.get(n) {
            app.hour_to = p[6];
            app.own_time = false;
            app.pose(glam::vec3(p[0], p[1], p[2]), p[3].to_radians(), p[4].to_radians(), p[5].to_radians());
        } else {
            app.place(v.parse().unwrap());
        }
        app.settle();
        if args.contains_key("x") {
            let a = |k: &str, d: f32| get(k, d).to_radians();
            app.pose(
                glam::vec3(get("x", 0.0), get("y", 1.7), get("z", 0.0)),
                a("yaw", 0.0),
                a("pitch", 0.0),
                a("fov", 62.0),
            );
        }
        if let Some((x, y)) = args.get("tap").and_then(|s| s.split_once(',')) {
            println!("{:?}", app.tap(glam::vec2(x.parse().unwrap(), y.parse().unwrap()), false));
        }
        let t0 = std::time::Instant::now();
        // probes settle during the first view and stay valid for the rest
        let frames = if n == 0 { frames + get("warm", 0.0) as u32 } else { frames };
        for _ in 0..frames {
            let f = app.update(get("dt", 1.0 / 60.0));
            r.frame(&app.yard.world, &f, &target.v);
            dev.poll(PollType::wait_indefinitely()).unwrap();
        }
        println!("view {v}: {frames} frames {:?}  {:?}", t0.elapsed(), r.stats);
        let path = if list.len() > 1 { out.replace(".png", &format!("{v}.png")) } else { out.clone() };
        save(&dev, &r.gpu.q, &target.t, w, h, &path);
    }
}

/// Line up plants on plain ground to judge them one by one.
fn specimens(
    gpu: Gpu,
    names: &str,
    get: &dyn Fn(&str, f32) -> f32,
    q: Quality,
    size: (u32, u32),
    frames: u32,
    out: &str,
) {
    let mut world = World::default();
    let (c, half) = specimen_world(&mut world, names, get("lod", -1.0));
    let fmt = TextureFormat::Rgba8Unorm;
    let mut r = Renderer::new(gpu, &world, size, 1.0, fmt, q);
    let target = r.gpu.target("shot", size.0, size.1, fmt);
    let sun = glam::vec3(0.45, 0.62, -0.64).normalize();
    let asp = size.0 as f32 / size.1 as f32;
    let fov = get("fov", 30.0).to_radians();
    let d = (half.x / asp).max(half.y) * 1.08 / (fov * 0.5).tan();
    let pitch = get("pitch", -9.0).to_radians();
    let mut f = FrameIn {
        pos: c + glam::vec3(0.0, -pitch.sin() * d, pitch.cos() * d),
        yaw: 0.0,
        pitch,
        fov,
        t: 10.0,
        dt: 1.0 / 60.0,
        sun,
        key: sun,
        key_col: overgrown_yard::render::sky::sun_light(sun, overgrown_yard::render::HAZE),
        disc: 0.0,
        open: Default::default(),
        penumbra: 0.02,
        cover: 0.45,
        wind: glam::vec4(0.8, 0.6, 0.5, 0.0),
        fog: glam::vec4(0.0, 0.25, 0.0, 0.7),
        wet: 0.0,
        rain: 0.0,
        night: 0.0,
        lamps: 0.0,
        lamp_col: glam::vec3(3.0, 1.8, 0.7),
        ambient: 1.0,
        exposure: get("ev", 0.0),
        player: glam::vec4(0.0, -10.0, 0.0, 0.5),
        touches: [glam::vec4(0.0, 0.0, 0.0, -1.0); 4],
        grade: [0.05, 0.2, 0.0, 0.5, 1.14, 1.08, 1.0, 0.0],
        cut: true,
    };
    for _ in 0..frames {
        r.frame(&world, &f, &target.v);
        r.gpu.dev.poll(PollType::wait_indefinitely()).unwrap();
        f.cut = false;
        f.t += f.dt;
    }
    save(&r.gpu.dev, &r.gpu.q, &target.t, size.0, size.1, out);
}

fn save(dev: &Device, q: &Queue, t: &Texture, w: u32, h: u32, path: &str) {
    let bpr = (w * 4).next_multiple_of(256);
    let b = dev.create_buffer(&BufferDescriptor {
        label: None,
        size: (bpr * h) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut e = dev.create_command_encoder(&Default::default());
    e.copy_texture_to_buffer(
        TexelCopyTextureInfo { texture: t, mip_level: 0, origin: Origin3d::ZERO, aspect: TextureAspect::All },
        TexelCopyBufferInfo {
            buffer: &b,
            layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: None },
        },
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    q.submit([e.finish()]);
    b.map_async(MapMode::Read, .., |r| r.unwrap());
    dev.poll(PollType::wait_indefinitely()).unwrap();
    let data = b.get_mapped_range(..).unwrap();
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let o = (y * bpr) as usize;
        px.extend_from_slice(&data[o..o + (w * 4) as usize]);
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut e = png::Encoder::new(file, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&px).unwrap();
    println!("wrote {path}");
}

/// Line up named species (all variants, or every detail level with lod=9).
fn specimen_world(w: &mut World, names: &str, lod: f32) -> (glam::Vec3, glam::Vec2) {
    use glam::*;
    use overgrown_yard::flora::{Flora, species};
    let mut fl = Flora::default();
    let want: Vec<&str> = names.split(',').collect();
    for s in species().iter().filter(|s| want.contains(&s.name)) {
        let t = std::time::Instant::now();
        fl.add(&mut w.bank, s, false);
        let d = w.bank.defs.last().unwrap();
        println!(
            "{:10} tris {:?} r {:.2} c {:.2} {:?}",
            s.name,
            d.lods.iter().map(|l| l.count / 3).collect::<Vec<_>>(),
            d.r,
            d.c.y,
            t.elapsed()
        );
    }
    let mut x = 0.0f32;
    let mut top = 0.0f32;
    let mut low = 0.0f32;
    let mut objs = vec![];
    for n in &want {
        for &id in fl.all(n) {
            let lods = if lod == 9.0 { vec![0usize, 1, 2, 3] } else { vec![lod.max(0.0) as usize] };
            for q in lods {
                let l = w.bank.defs[id as usize].lods[q];
                let vs = &w.bank.fv[l.base as usize..];
                let mut hi = Vec3::splat(-1e9);
                let mut lo = Vec3::splat(1e9);
                for k in w.bank.fi.of(&l) {
                    let p = Vec3::from(vs[k as usize].pos);
                    hi = hi.max(p);
                    lo = lo.min(p);
                }
                x -= lo.x;
                objs.push((id, q, vec3(x, 0.0, -(hi.z + lo.z) * 0.5), lo.y));
                x += hi.x + 0.12 * (hi.x - lo.x).max(0.3);
                top = top.max(hi.y);
                low = low.min(lo.y);
            }
        }
    }
    let lift = if low < -0.5 { -low } else { 0.0 };
    for (id, q, p, _) in objs {
        // pin the detail level by giving each its own mesh entry
        let d = &w.bank.defs[id as usize];
        let one =
            MeshDef { kind: d.kind, lods: vec![d.lods[q]], c: d.c, r: d.r, tall: d.tall, steps: [0.0; 3], fade: 0.0 };
        w.bank.defs.push(one);
        let mesh = w.bank.defs.len() as u32 - 1;
        w.place(
            mesh,
            &Affine3A::from_translation(p + vec3(-x * 0.5, lift, 0.0)),
            [p.x * 0.37 + 0.2, 0.15, 1.0, 1.0],
            [0.0; 4],
        );
    }
    flat_ground(w, 0.02);
    (vec3(0.0, (top + lift + low.min(0.0)) * 0.5, 0.0), vec2(x * 0.5, (top + lift) * 0.5 + 0.05))
}

fn flat_ground(w: &mut World, y: f32) {
    use glam::*;
    let n = 20;
    for j in 0..=n {
        for i in 0..=n {
            w.ground.v.push(GVert::new(
                vec3(-34.0 + 68.0 * i as f32 / n as f32, y, -44.0 + 78.0 * j as f32 / n as f32),
                Vec3::Y,
            ));
        }
    }
    for j in 0..n {
        for i in 0..n {
            let a = j * (n + 1) + i;
            w.ground.i.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]);
        }
    }
    w.ground.map = [0, 20, 0, 255].repeat(64 * 64);
    w.ground.map_size = (64, 64);
    w.gi_blobs.push(Blob { c: [0.0, -5.0, 0.0, 0.1], col: [0.05, 0.12, 0.03, 0.8] });
    w.gi_boxes.push(GiBox::new(&Obb::new(vec3(0.0, -9.0, 0.0), Vec3::splat(0.1), 0.0), Vec3::ONE));
}
