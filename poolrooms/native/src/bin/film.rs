//! Lets the scene play without a window, as fast as it can, and keeps some of its pictures.
//!
//!     film OUT_FOLDER key=value ...
//!
//! The keys, all of them optional:
//!
//!     show=stroll                stroll, pictures or hand
//!     luck=0                     where it begins, 0 for the usual place
//!     seconds=40  keep=4         how long it plays, and how many seconds lie between two pictures that are kept
//!     rate=15                    steps in a second
//!     size=640x360  quality=0
//!     each=12                    seconds for each picture of the slideshow
//!     walk=0/1  look=0/0  from=5 what a hand does, from this second on: see `controls::Moves`
//!     deep=6                     in this second one goes to another level
//!     touch=0.5/0.7              where a finger rests on the picture, from its upper left
use controls::Moves;
use native::*;
use poolrooms::scene::QUALITIES;
use poolrooms::stage::{Now, Show, Stage};
use std::collections::HashMap;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (out, keys) = args.split_first().expect("where should the pictures go?");
    let keys: HashMap<_, _> = keys.iter().map(|a| a.split_once('=').expect("key=value")).collect();
    let word = |name: &str, default: &'static str| keys.get(name).copied().unwrap_or(default).to_string();
    let number = |name: &str, default: &'static str| word(name, default).parse::<f64>().expect("a number");
    let two = |name: &str, between: char, default: &'static str| {
        let word = word(name, default);
        let (a, b) = word.split_once(between).expect("two numbers");
        [a, b].map(|v| v.parse::<f32>().expect("a number"))
    };
    let show = match word("show", "stroll").as_str() {
        "stroll" => Show::Stroll,
        "pictures" => Show::Pictures,
        "hand" => Show::Hand,
        other => panic!("{other}: no such show"),
    };
    let size = two("size", 'x', "640x360").map(|n| n as u32);
    let (gpu, _) = open();
    let start = Instant::now();
    let quality = QUALITIES[number("quality", "0") as usize];
    let mut stage = Stage::new(gpu, FORMAT, quality, size, number("luck", "0") as u64, show);
    stage.wishes.every = number("each", "12");
    while stage.load(4e6) < 1. {
        wait(&stage.scene.gpu.device);
    }
    println!("loaded in {:.1} s", start.elapsed().as_secs_f64());

    let target = canvas(&stage.scene.gpu.device, size);
    let view = target.create_view(&Default::default());
    let (rate, keep) = (number("rate", "15"), number("keep", "4"));
    let (from, deep) = (number("from", "5"), number("deep", "-1"));
    let steps = (number("seconds", "40") * rate) as usize;
    let touch = keys.contains_key("touch").then(|| two("touch", '/', "0/0").map(f64::from));
    let (mut kept, mut longest) = (0, 0f64);
    for i in 0..=steps {
        let time = i as f64 / rate;
        let mut moves = Moves::default();
        if show == Show::Hand && time >= from {
            (moves.on, moves.walk) = (1, two("walk", '/', "0/1"));
            moves.look = two("look", '/', "0/0").map(|v| v / rate as f32);
        }
        if (deep * rate) as usize == i && deep >= 0. {
            stage.elsewhere(1);
        }
        let start = Instant::now();
        stage.pass(&Now { dt: 1. / rate, moves: &moves, aside: [0.; 2], touch });
        let took = start.elapsed().as_secs_f64() * 1e3;
        if took > longest {
            println!("{time:.1} s: a step of {took:.0} ms");
            longest = took;
        }
        wait(&stage.scene.gpu.device);
        if time >= kept as f64 * keep || i == steps {
            // the light meter has missed what was not drawn
            stage.scene.ease = 1.;
            stage.draw(&view);
            wait(&stage.scene.gpu.device);
            save(&format!("{out}/film{kept:02}.png"), &stage.scene.gpu, &target);
            let at = stage.eye().at.map(|v| v.round());
            println!("film{kept:02}: {time:.1} s, at {at:?}, {}", stage.about());
            kept += 1;
        }
    }
    println!("played in {:.1} s, at most {longest:.0} ms for a step", start.elapsed().as_secs_f64());
}
