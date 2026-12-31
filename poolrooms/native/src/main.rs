use native::*;
use poolrooms::bake::{Care, Sun};
use poolrooms::finish::*;
use poolrooms::math::*;
use poolrooms::near::Maze;
use poolrooms::scene::{Eye, Scene};
use poolrooms::site::{Frame, Works};
use poolrooms::tiles::*;
use std::time::Instant;

struct Hall;
impl Maze for Hall {
    fn build(&self, at: [i32; 2]) -> Works {
        let mut works = Works::new(at.map(|n| n * CHUNK));
        let (frame, _) = Frame::of([-50, -40, 62, 60], 0, false);
        let mut s = works.site(frame, paint(Theme::White, 0));
        // a hall, 112 x 100 tiles
        s.carve([0, 1, 0], [112, 38, 100]);
        // its pool
        s.carve([20, -10, 20], [92, 1, 80]);
        s.stairs([20, 92], 74, [-10, -1], [1, 2]);
        for i in 0..4 {
            for v in [20., 50.] {
                s.column([26. + 20. * f64::from(i), v], 2.6, [-10, 38], Role::Wall);
            }
        }
        // light from above
        s.skylight([44, 32], [68, 56], 38, 8, SKY);
        // arches into a side room
        let mut side = s.from(0, 104);
        side.carve([0, -2, 0], [112, 22, 24]);
        side.vault([0, 112], 90, [0, 1], Role::Ceiling);
        for i in 0..5 {
            let u = 10 + i * 20;
            s.arch([u, u + 12], [1, 10], [100, 104], [Some(0), Some(0)]);
        }
        // windows in the wall at the left
        let mut left = s.turned(3);
        for i in 0..4 {
            let u = -30 - i * 18;
            left.light([u, 10, -1], [u + 10, 28, 0], PANE);
        }
        s.lamp([19.9 + 72., -5., 50.], [-1., 0., 0.], 0.9, LAMP);
        s.lamp([19.9 + 72., -5., 30.], [-1., 0., 0.], 0.9, LAMP);
        works
    }
    fn sun(&self) -> Option<Sun> {
        Some(Sun { to: norm([0.35, 1., 0.22]), light: [13., 11.5, 9.5] })
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = &args[0];
    let start = Instant::now();
    let (gpu, card) = open();
    let size = [1280, 720];
    let eyes = [
        Eye::looking([-30., 11.8, 48.], [10., 2., 0.], 1.1),
        Eye::looking([40., 11.8, 40.], [-20., 0., -10.], 1.1),
        Eye::looking([0., 11.8, 74.], [4., 6., 20.], 1.2),
        Eye::looking([5., 30., 50.], [5., -5., 10.], 1.2),
    ];
    let care = Care { side: 192, spacing: 1., rays: 128, spread: 48 };
    let mut scene = Scene::new(gpu, FORMAT, care, size, eyes[0]);
    wait(&scene.gpu.device);
    println!("{card}: loaded in {:.1} s", start.elapsed().as_secs_f64());
    let start = Instant::now();
    let mut steps = 0;
    while scene.prepare(&Hall, 4e6) {
        wait(&scene.gpu.device);
        steps += 1;
        if steps % 40 == 0 {
            println!("{steps} steps {:.1} s, ready {:.2}", start.elapsed().as_secs_f64(), scene.near.ready([0., 0.], 60.));
        }
        if scene.near.ready([0., 0.], 60.) >= 1. {
            break;
        }
    }
    println!("built in {:.1} s, {steps} steps", start.elapsed().as_secs_f64());
    for (i, eye) in eyes.into_iter().enumerate() {
        scene.eye = eye;
        scene.time = 3.;
        let target = canvas(&scene.gpu.device, size);
        let view = target.create_view(&Default::default());
        let start = Instant::now();
        scene.draw(&view, Hall.sun());
        wait(&scene.gpu.device);
        println!("{i}: {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
        save(&format!("{out}/hall{i}.png"), &scene.gpu, &target);
    }
}
