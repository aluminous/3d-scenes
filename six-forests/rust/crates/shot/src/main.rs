//! Draws the scene without a window: `shot <assets> <views.json> <out dir> [options]`.
//!
//! Each view in the JSON names a camera pose, a time, a weather and how far everything had moved. The program plays a
//! few frames from there, saves the last one as `<out dir>/<name>.png` and reports how long the frames took. Options:
//!
//! - `--only a,b`: only the views of these names
//! - `--size 480x270`: of the pictures
//! - `--tier low`, `medium` or `high`: a level of detail as people see it, and not the mix of the reference pictures
//! - `--scale 0.5`: of the scene compared to the picture, see `Quality::scale`
//! - `--squeeze bc` or `astc`: compress textures into this format
//! - `--bright`: draw for a screen that can be brighter than white, see `Canvas::save` for what is saved then
//! - `--parts`: also tell which part of a frame took how long
//! - `--all`: save every frame, with its number behind the name
mod assets;
mod device;
mod views;

use forest::{
    gpu::{
        kit::Gpu,
        textures::{BARK, GROUND, LEAF},
    },
    scene::{Loader, Options, Scene, Stage},
    state::{Quality, Tier},
};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};
use views::View;
use wgpu::{Features, TextureFormat};

fn main() {
    let args = Args::parse();
    let views = views::read(&args.views);
    let quality = args.tier.map_or_else(reference_quality, Tier::quality);
    let mut scene = load(
        &args.assets,
        device::open(args.squeeze),
        Quality { scale: args.scale.unwrap_or(quality.scale), ..quality },
        args.format,
    );
    let canvas = device::Canvas::new(scene.gpu(), args.size, args.format);
    std::fs::create_dir_all(&args.out).expect("the output folder cannot be made");
    for view in views.iter().filter(|v| args.only.is_empty() || args.only.contains(&v.name)) {
        let Played { frames, parts } = play(&mut scene, view, &args, &canvas);
        canvas.save(scene.gpu(), &args.out, &view.name);
        println!("{:14} {frames:?} ms", view.name);
        if args.parts {
            parts.iter().for_each(|(part, ms)| println!("    {part:14} {ms:8.1}"));
        }
    }
}

/// The settings the reference pictures were made with: every detail of the high tier, but the smaller maps of the low
/// one.
fn reference_quality() -> Quality {
    let low = Tier::Low.quality();
    Quality {
        shadow_size: low.shadow_size,
        cloud_size: low.cloud_size,
        texture_size: low.texture_size,
        effects: low.effects,
        ..Tier::High.quality()
    }
}

fn load(folder: &Path, gpu: Gpu, quality: Quality, format: TextureFormat) -> Scene {
    let start = Instant::now();
    let log = |what: &str| eprintln!("{:6.2} s  {what}", start.elapsed().as_secs_f64());
    let options = Options { seed: 42, chance: 42, tier: Tier::High, quality, format, squeeze: true };
    let mut loader = Loader::new(gpu, options);
    for atlas in [LEAF, BARK, GROUND] {
        let sources = assets::atlas(loader.gpu(), folder, atlas);
        loader.atlas(atlas, &sources);
        log(atlas.name);
    }
    let models = std::fs::read_to_string(folder.join("models.json")).expect("models.json");
    loader.models(&models).expect("models.json");
    loop {
        match loader.step() {
            Stage::Working(label, _) => log(&label),
            Stage::Waiting => unreachable!("all assets were handed over"),
            Stage::Ready => break,
        }
    }
    let scene = loader.finish();
    device::finish(scene.gpu());
    log("ready");
    scene
}

/// How long everything took, in milliseconds.
struct Played {
    frames: Vec<u64>,
    /// The parts of a frame, averaged over all but the first one, which has more to do.
    parts: Vec<(&'static str, f64)>,
}

/// Play the frames of a view, waiting for each to be drawn.
fn play(scene: &mut Scene, view: &View, args: &Args, canvas: &device::Canvas) -> Played {
    view.apply(&mut scene.engine);
    let mut played = Played { frames: Vec::new(), parts: Vec::new() };
    for i in 0..view.frames {
        view.go_on(&mut scene.engine, i);
        let start = Instant::now();
        scene.frame(view.dt, &canvas.view);
        device::finish(scene.gpu());
        played.frames.push(start.elapsed().as_millis() as u64);
        eprintln!("    frame {} of {}: {} ms", i + 1, view.frames, played.frames[i as usize]);
        if args.all {
            canvas.save(scene.gpu(), &args.out, &format!("{}_{i:03}", view.name));
        }
        let parts = scene.gpu().clock.as_ref().map(|clock| clock.read(&scene.gpu().device)).unwrap_or_default();
        for (part, ms) in parts.into_iter().filter(|_| i > 0) {
            let share = ms / f64::from(view.frames - 1);
            match played.parts.iter_mut().find(|(name, _)| *name == part) {
                Some((_, sum)) => *sum += share,
                None => played.parts.push((part, share)),
            }
        }
    }
    played
}

struct Args {
    assets: PathBuf,
    views: PathBuf,
    out: PathBuf,
    /// Names of the views to draw; empty for all.
    only: Vec<String>,
    size: (u32, u32),
    tier: Option<Tier>,
    scale: Option<f64>,
    squeeze: Features,
    format: TextureFormat,
    parts: bool,
    all: bool,
}

impl Args {
    fn parse() -> Self {
        let (mut plain, mut only, mut size) = (Vec::new(), Vec::new(), (480, 270));
        let (mut format, mut parts, mut all) = (device::PLAIN, false, false);
        let (mut tier, mut scale, mut squeeze) = (None, None, Features::empty());
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            let mut value = || args.next().unwrap_or_else(|| usage(&format!("{arg} needs a value")));
            match arg.as_str() {
                "--only" => only = value().split(',').map(String::from).collect(),
                "--size" => size = parse_size(&value()).unwrap_or_else(|| usage("--size looks like 480x270")),
                "--scale" => scale = Some(value().parse().unwrap_or_else(|_| usage("--scale is a number"))),
                "--tier" => {
                    tier = Some(match value().as_str() {
                        "low" => Tier::Low,
                        "medium" => Tier::Medium,
                        "high" => Tier::High,
                        _ => usage("--tier is low, medium or high"),
                    });
                }
                "--squeeze" => {
                    squeeze = match value().as_str() {
                        "bc" => Features::TEXTURE_COMPRESSION_BC,
                        "astc" => Features::TEXTURE_COMPRESSION_ASTC,
                        _ => usage("--squeeze is bc or astc"),
                    };
                }
                "--bright" => format = device::BRIGHT,
                "--parts" => parts = true,
                "--all" => all = true,
                _ => plain.push(PathBuf::from(arg)),
            }
        }
        let [assets, views, out] = plain.try_into().unwrap_or_else(|_| usage("three paths are needed"));
        Args { assets, views, out, only, size, tier, scale, squeeze, format, parts, all }
    }
}

fn parse_size(text: &str) -> Option<(u32, u32)> {
    let (width, height) = text.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

fn usage(problem: &str) -> ! {
    eprintln!(
        "{problem}\nusage: shot <assets> <views.json> <out dir> [--only a,b] [--size 480x270] [--tier low|medium|high] \
         [--scale 0.5] [--squeeze bc|astc] [--bright] [--parts] [--all]"
    );
    std::process::exit(2);
}
