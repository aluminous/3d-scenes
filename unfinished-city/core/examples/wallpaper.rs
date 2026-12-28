//! Draws what the live wallpaper shows, without a phone.
//!
//!     cargo run --release --example wallpaper -- FOLDER 1080x2340 "seconds=14 page=0" page=1 "hour=22 seconds=0"
//!
//! For every shot so many seconds go by, then a picture is saved. A shot names what changes from the shot before: `hour`, `page`,
//! `tilt=0.5,0`, `settings=1,0,1,0,0`, `quality` from 0 to 2, `density`, `share=0.4` of its resolution or `share=0.4,1` of
//! the window's, or `hidden=1` to come back from being out of sight.
mod easel;
use easel::Easel;
use std::{env, fs, time::Instant};
use unfinished_city_core::wallpaper::*;

fn main() {
    let mut args = env::args().skip(1);
    let (Some(folder), Some(size)) = (args.next(), args.next()) else { panic!("which folder, and which size?") };
    let [w, h]: [u32; 2] = size.split('x').map(|x| x.parse().unwrap()).collect::<Vec<_>>().try_into().expect("a size like 1080x2340");
    fs::create_dir_all(&folder).unwrap();

    let mut easel = Easel::new().expect("no graphics card");
    println!("{}", easel.name);
    let mut settings = vec![];
    let (mut hour, mut page, mut tilt, mut density, mut quality) = (12.0, 0.5, [0.0; 2], w as f32 / 411.0, 1);
    let mut share = (1.0, false);
    let mut city: Option<Wallpaper> = None;
    for (n, shot) in args.enumerate() {
        let (mut seconds, mut hidden) = (1.0_f32, false);
        for (name, value) in shot.split_whitespace().map(|x| x.split_once('=').expect("name=value")) {
            let v: Vec<f32> = value.split(',').map(|x| x.parse().expect("a number")).collect();
            match name {
                "seconds" => seconds = v[0],
                "hidden" => hidden = v[0] > 0.0,
                "hour" => hour = v[0],
                "page" => page = v[0],
                "tilt" => tilt = [v[0], v[1]],
                "density" => density = v[0],
                "quality" => quality = v[0] as u32,
                "share" => share = (v[0], v.len() > 1 && v[1] > 0.0),
                "settings" => settings = v,
                _ => panic!("what is {name}?"),
            }
        }
        let input = |dt| Input { dt, hour, settings: &settings, page, tilt, moves: Default::default() };
        let city =
            city.get_or_insert_with(|| Wallpaper::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, quality, &input(0.0)));
        // time goes by on a tiny page, as nobody looks
        city.scale(1.0, false);
        city.resize(w / 16, h / 16, density / 16.0, quality);
        let small = easel.page([w / 16, h / 16]);
        if hidden {
            city.frame(&small, &input(0.0));
        }
        for _ in 0..(seconds * 10.0) as usize {
            city.frame(&small, &input(0.1));
        }
        city.resize(w, h, density, quality);
        let (width, height) = city.scale(share.0, share.1);
        let real = easel.page([width, height]);
        let mut took = 0.0;
        for _ in 0..8 {
            let begun = Instant::now();
            city.frame(&real, &input(0.001));
            easel.wait();
            took = begun.elapsed().as_secs_f64() * 1e3;
        }
        println!("{n}: {shot}: {width} x {height}, {took:.0} ms");
        easel.save(format!("{folder}/{n}.png"));
    }
}
