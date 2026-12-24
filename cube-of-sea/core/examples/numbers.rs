//! cargo run --release --example numbers -- <output folder> [part ...]
//!
//! Writes down what the core works out, in the same way as tools/numbers.mjs does for the original.

use std::rc::Rc;
use std::{env, fs};

use cube_of_sea::camera::{Camera, Margins};
use cube_of_sea::cubes::CUBES;
use cube_of_sea::math::{V3, shuffle, v3};
use cube_of_sea::pick::{Hit, level, pick};
use cube_of_sea::reach::Ray;
use cube_of_sea::shape::Model;
use cube_of_sea::terrain::bake;
use cube_of_sea::things::Rig;
use cube_of_sea::work::Job;
use cube_of_sea::world::{Heading, World};
use cube_of_sea::yacht::{self, Field};
use cube_of_sea::Quality;

struct Out(String);
impl Out {
    fn write<T: bytemuck::Pod>(&self, name: &str, list: &[T]) {
        fs::write(format!("{}/{name}.{}.f32", self.0, size_of::<T>() / 4), bytemuck::cast_slice(list)).unwrap();
    }
    fn bytes(&self, name: &str, list: &[[u8; 4]]) {
        self.write(name, &list.iter().map(|c| c.map(f32::from)).collect::<Vec<_>>());
    }
    fn index(&self, name: &str, list: &[u32]) {
        self.write(name, &list.chunks_exact(3).map(|t| [t[0], t[1], t[2]].map(|i| i as f32)).collect::<Vec<_>>());
    }
    fn model(&self, name: &str, m: &Model) {
        self.write(&format!("{name}-position"), &m.position);
        self.write(&format!("{name}-normal"), &m.normal);
        self.bytes(&format!("{name}-paint"), &m.paint);
        self.write(&format!("{name}-rig"), &m.rig);
        self.index(&format!("{name}-index"), &[&m.index[..], &m.thin].concat());
    }
}

/// What is seen of the world at every frame of a scene.
#[derive(Default)]
struct Record {
    rows: Vec<[f32; 29]>,
    copies: Vec<[f32; 21]>,
}
impl Record {
    fn frames(&mut self, world: &mut World, n: usize, mut each: impl FnMut(&mut World, f64)) {
        for i in 0..n {
            each(world, i as f64);
            world.advance(1.0 / 60.0);
            let b = &world.boat;
            let mut row = vec![world.time];
            for v in [b.pos, b.v, b.w, b.r.x_axis, b.r.y_axis, b.r.z_axis] {
                row.extend(v.to_array());
            }
            row.extend([b.afloat, b.throttle, b.rudder, world.wash, world.lean[0], world.lean[1], world.height_at(0.3, -2.0), world.height_at(-3.0, 3.0)]);
            let mut drops = vec![];
            world.spray.pack(&mut drops);
            row.extend([drops.len() as f64, world.splashes.len() as f64]);
            self.rows.push(row.iter().map(|v| *v as f32).collect::<Vec<_>>().try_into().unwrap());
            world.splashes.clear();
            if i % 10 == 0 {
                let copies = world.with_life(|life, world| {
                    life.show(world, 0.004);
                    life.kinds().iter().enumerate().flat_map(|(j, kind)| kind.copies.iter().map(move |c| copy(j, c))).collect::<Vec<_>>()
                });
                self.copies.extend(copies.unwrap_or_default());
            }
        }
    }
    fn write(self, out: &Out, name: &str) {
        out.write(name, &self.rows);
        if !self.copies.is_empty() {
            out.write(&format!("{name}-copies"), &self.copies);
        }
    }
}
fn copy(j: usize, c: &[[f32; 4]; 5]) -> [f32; 21] {
    let mut row = [j as f32; 21];
    row[1..].copy_from_slice(c.as_flattened());
    row
}

/// The camera under a few drags, and what lies under a grid of points on the screen.
fn looks(out: &Out, id: &str, world: &World, field: &Field) {
    let cube = CUBES.iter().find(|c| c.id == id).unwrap();
    let (mut views, mut picks) = (vec![], vec![]);
    let mut camera = Camera::default();
    camera.show(cube.base, cube.peak);
    let mut look = |camera: &mut Camera, n: usize, dx: f64, dy: f64| {
        for _ in 0..n {
            camera.held = dx != 0.0 || dy != 0.0;
            if camera.held {
                camera.drag(dx, dy);
            }
            camera.update(1.0 / 60.0);
            let view = camera.now();
            let mut row = view.eye.to_array().to_vec();
            row.extend(view.clip.to_cols_array().iter().enumerate().filter(|(i, _)| i % 4 != 2).map(|(_, v)| v));
            row.push(camera.moving as u8 as f64);
            row.extend(camera.flat(0.6, -0.8));
            row.extend(camera.screen(0.6, -0.8));
            views.push(<[f32; 20]>::try_from(row.iter().map(|v| *v as f32).collect::<Vec<_>>()).unwrap());
        }
        let ([w, h], back) = (camera.size(), world.matrix(0.0).inverse());
        for i in 0..24 * 24 {
            let ray = camera.ray(w * ((i % 24) as f64 + 0.5) / 24.0, h * ((i / 24) as f64 + 0.5) / 24.0);
            let ray = Ray { from: back.transform_point3(ray.from), to: back.transform_vector3(ray.to) };
            let (kind, at) = match pick(world, field, &ray, 0.05) {
                Some(Hit::Yacht(p)) => (1.0, p),
                Some(Hit::Water(p)) => (2.0, p),
                None => (0.0, V3::ZERO),
            };
            let (at, level) = (at.as_vec3(), level(&ray, 0.2).as_vec3());
            let found = world.life.as_ref().and_then(|l| l.find(world, &ray)).is_some() as u8 as f32;
            picks.push([kind, at.x, at.y, at.z, level.x, level.y, level.z, found]);
        }
    };
    for (w, h, margins) in [(1280.0, 800.0, [28.0, 28.0, 40.0, 26.0]), (390.0, 844.0, [12.0, 12.0, 190.0, 260.0])] {
        let [left, right, top, bottom] = margins;
        camera.home();
        camera.layout(w, h, Margins { left, right, top, bottom });
        look(&mut camera, 1, 0.0, 0.0);
        look(&mut camera, 12, 6.0, 4.0);
        camera.zoom(1.8);
        look(&mut camera, 40, 0.0, 0.0);
        look(&mut camera, 20, -20.0, 14.0);
        look(&mut camera, 30, 0.0, 0.0);
        look(&mut camera, 30, 0.0, -40.0);
        look(&mut camera, 20, 0.0, 0.0);
    }
    out.write(&format!("{id}-views"), &views);
    out.write(&format!("{id}-picks"), &picks);
}

fn main() {
    let mut args = env::args().skip(1);
    let out = Out(args.next().expect("where to?"));
    fs::create_dir_all(&out.0).unwrap();
    let parts: Vec<_> = args.collect();
    let wanted = |part: &str| parts.is_empty() || parts.iter().any(|p| p == part);

    shuffle(1);
    let yacht = yacht::build();
    let field = yacht::field(&yacht);
    if wanted("yacht") {
        out.write("yacht-position", &yacht.position);
        out.write("yacht-normal", &yacht.normal);
        out.write("yacht-paint", &yacht.paint.iter().map(|p| *p as f32).collect::<Vec<_>>());
        out.index("yacht-index", &yacht.index);
        out.write("field", &field.data);
        out.write("field-box", &[field.dim.map(|n| n as f32), field.min.as_vec3().to_array(), field.size.as_vec3().to_array()]);
    }

    let quality = match env::var("QUALITY").as_deref() {
        Ok("high") => Quality::High,
        Ok("low") => Quality::Low,
        _ => Quality::Medium,
    };
    for cube in &CUBES {
        let id = cube.id;
        if !wanted(id) {
            continue;
        }
        let name = |what: &str| format!("{id}-{what}");
        shuffle(5);
        let ground = Rc::new(Job::new(bake(quality.fineness().terrain, cube.ground)).finish());
        out.write(&name("ground"), &ground.data);
        if let Some(tint) = &ground.tint {
            out.bytes(&name("tint"), tint);
        }
        let life = cube.fill.map(|fill| fill(ground.clone(), quality, 0.0).finish());
        for (i, kind) in life.iter().flat_map(|l| l.kinds()).enumerate() {
            out.model(&name(&format!("kind{i}")), &kind.model);
        }
        let mut world = World::new(cube, life, quality.fineness().waves());

        world.set_sea(cube.sea, true);
        for _ in 0..20 {
            world.advance(1.0 / 20.0);
        }
        let mut scene = Record::default();
        world.arrive();
        scene.frames(&mut world, 480, |_, _| {});
        scene.write(&out, &name("arrive"));
        looks(&out, id, &world, &field);
        world.ocean.pack(0.004);
        out.write(&name("tank"), &world.ocean.tank);
        out.write(&name("sea-a"), &world.ocean.bands[0].out);
        out.write(&name("sea-b"), &world.ocean.bands[1].out);
        out.write(&name("flow"), &world.flow.0);

        shuffle(6);
        world.reset();
        let mut scene = Record::default();
        let w = &mut world;
        w.touch(1, -2.0, 1.0);
        scene.frames(w, 40, |w, i| w.drag(1, -2.0 + 0.08 * i, 1.0 + 0.6 * (i / 6.0).sin()));
        w.lift(1);
        w.set_lean(0.7, -0.4);
        scene.frames(w, 80, |_, _| {});
        w.set_lean(0.0, 0.0);
        scene.frames(w, 20, |_, _| {});
        w.grab_boat(w.boat.pos);
        w.drag_boat(v3(0.5, 1.6, -1.0));
        scene.frames(w, 60, |_, _| {});
        w.drop_boat();
        scene.frames(w, 60, |_, _| {});
        w.keys = [1.0, 0.4];
        scene.frames(w, 80, |_, _| {});
        w.keys = [0.0, 0.0];
        w.set_sea(0.8, false);
        w.shake(0.7);
        w.set_pull(0.1, -0.05);
        scene.frames(w, 60, |_, _| {});
        w.set_pull(0.0, 0.0);
        w.heading = Some(Heading { dir: [0.6, -0.8], power: 0.9 });
        scene.frames(w, 80, |_, _| {});
        w.heading = None;
        scene.frames(w, 240, |_, _| {});
        scene.write(&out, &name("play"));

        if world.life.is_none() {
            continue;
        }
        shuffle(7);
        world.reset();
        let mut scene = Record::default();
        let w = &mut world;
        let mut found = vec![];
        let mut poke = |scene: &mut Record, w: &mut World, x: f64, z: f64| {
            let ray = Ray { from: v3(x, 8.0, z), to: v3(0.001, -1.0, 0.0007).normalize() }; // from right above
            let it = w.with_life(|life, world| {
                let it = life.find(world, &ray);
                if let Some(it) = it {
                    life.poke(world, it);
                }
                it
            });
            found.push(if it.flatten().is_some() { 1f32 } else { 0.0 });
            scene.frames(w, 30, |_, _| {});
        };
        scene.frames(w, 10, |_, _| {});
        let kinds = w.life.as_ref().unwrap().kinds().len();
        for k in 0..kinds {
            for c in 0..2 {
                let kind = &w.life.as_ref().unwrap().kinds()[k];
                let Some(copy) = kind.copies.get(c) else { break };
                let [x, z] = match kind.rig {
                    Rig::Still => continue,
                    Rig::Solid(_) => [copy[0][3], copy[2][3]],
                    Rig::Spine { .. } => [copy[1][0], copy[1][2]],
                };
                poke(&mut scene, w, x.into(), z.into());
            }
        }
        for i in 0..16 {
            poke(&mut scene, w, -3.6 + 2.4 * (i % 4) as f64, -3.5 + 2.3 * (i / 4) as f64);
        }
        for [x, z] in [[2.2, 2.4], [-1.0, 3.0], [3.2, -1.5], [-2.9, 1.7]] {
            w.touch(2, x, z); // takes hold of a floe, if there is one
            scene.frames(w, 50, |w, i| w.drag(2, x + 0.02 * i, z));
            w.lift(2);
            scene.frames(w, 20, |_, _| {});
        }
        scene.write(&out, &name("poke"));
        out.write(&name("found"), &found);
    }
}
