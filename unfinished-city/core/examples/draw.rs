//! Draws sheets without a window, to look at, to compare or to time.
//!
//!     cargo run --release --example draw -- FOLDER 390x720x2 0:14 5:14:n 8:0:d0.5
//!
//! The size is that of the page on its screen and the pixels to a point. A view is a sheet, the seconds spent on it, and perhaps `n` for
//! night and `d` with how far it is drawn. With MOVE=30 the picture is the last of so many frames in motion, and the time that each took
//! is printed. DETAIL=1.5 leaves out more small things, as on a phone, and FLOCKS=0 the birds that the first version did not have.
mod easel;
use easel::Easel;
use std::{env, fs, time::Instant};
use unfinished_city_core::stage::*;

fn number(name: &str) -> Option<f64> {
    env::var(name).ok()?.parse().ok()
}

fn main() {
    let mut args = env::args().skip(1);
    let (Some(folder), Some(size)) = (args.next(), args.next()) else { panic!("which folder, and which size?") };
    let views: Vec<String> = args.collect();
    let [w, h, dense]: [f64; 3] =
        size.split('x').map(|x| x.parse().unwrap()).collect::<Vec<_>>().try_into().expect("a size like 390x720x2");

    let mut easel = Easel::new().expect("no graphics card");
    println!("{}", easel.name);
    let begun = Instant::now();
    let mut stage = Stage::new(easel.device.clone(), easel.queue.clone(), Easel::FORMAT, 0, true);
    println!("city built in {:.0} ms", begun.elapsed().as_secs_f64() * 1e3);
    // the margins that the web page would choose
    let (unit, margin) = if w.min(h) < 560.0 {
        (0.82, [13.0, 92.0, 13.0, 44.0])
    } else {
        ((w / 1700.0).min(h / 1000.0).sqrt().max(1.0), [30.0, 66.0, 30.0, 30.0])
    };
    let pixels = [w, h].map(|x| (x * dense) as u32);
    let spare = number("DETAIL").unwrap_or(if w.min(h) < 560.0 { 1.5 } else { 1.0 });
    stage.resize(Fit { size: pixels, px: dense * unit, grain: dense * unit, margin: margin.map(|m| m / unit), spare });
    stage.set_flocks(number("FLOCKS") != Some(0.0));
    let to = easel.page(pixels);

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
            easel.wait();
        }
        if let Some(frames) = number("MOVE") {
            stage.holds = false;
            let begun = Instant::now();
            for _ in 0..frames as u32 {
                stage.step(1.0 / 30.0, &Stick::default());
                stage.draw(&to);
                easel.wait();
            }
            println!("{view}: {:.1} ms a frame", begun.elapsed().as_secs_f64() * 1e3 / frames);
        }
        println!("{view}: groups of faces, strokes, people, leaves: {:?}", stage.engine.groups());
        easel.save(format!("{folder}/{size}_{}.png", view.replace(':', "_")));
    }
}
