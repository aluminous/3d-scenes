//! The scenes on a Mac: the same scene libraries and drawing thread as in the Android app, with wgpu on Metal.
//! A trial, to see which scenes run and how fast. In a window they have the common controls.
#[cfg(target_os = "macos")]
mod check;
#[cfg(target_os = "macos")]
mod panel;
#[cfg(target_os = "macos")]
mod window;

#[cfg(target_os = "macos")]
const HELP: &str = "\
scenes list                        the scenes
scenes play SCENE [NAME=VALUE...]  in a window, with its speed in the title
scenes check [SCENE...]            draws each scene in several ways, out of sight, and tells what goes wrong. Pictures go to pictures/
scenes controls [SCENE...]         opens the controls of each scene out of sight, presses all of them, and tells which don't work. Pictures as above
scenes bench [SCENE...]            how long a frame takes at each quality, out of sight and as fast as it can
  resolution=0.5   play and check: the share of the window's resolution to draw at, along an edge. What the chip manages if left out
  size=1280x800    in points for play, in pixels for the rest
  quality=2        0 low, 1 medium, 2 high
  hour=12          time of day; play follows the clock if there is none
  settings=1,0.5   in the order of the scene's .json
  rays=1           traces rays. check and bench then take only the scenes that can
  baked=1          traces rays only now and then, for the light that stays, in the scenes that can
  gsr2=1           draws fewer pixels and fills in the others with Qualcomm's GSR 2, in the scenes that can
  metalfx=1        the same with Apple's MetalFX, in every scene
  hdr=1            the sun and lamps can be brighter than white, in the scenes that can and as far as the screen goes
  fps=60           play: how often to draw. As often as the screen can if left out
  format=rgb10     what the layer holds: bgra8 (as if left out), or rgb10 for 10 bits a color. With hdr=1 it is always halves
  frames=40        check: how many to draw before the picture, 30 to a second. The unfinished city takes its time: 900
  headroom=4       check: how many times brighter than white the screen is taken to be, for hdr=1. 1 if left out
  only=night       check: just the cases with this in their name
  controls=0       play: without the controls over the scene
  desktop=1        play: behind the icons on the desktop, as wallpaper. Ctrl-C ends it
  seconds=10       play: end after this long. bench: how long to measure each quality

In the window: drag or left and right arrows to look around, W A S D or up and down arrows to move, E and Q for up and down, Shift to
hurry, scroll or pinch to come closer, Space to pause, 1 to 9 for the places, F for the full screen, R for rays,
L for baked light, G for GSR 2, M for MetalFX and B for HDR, which is brighter than white. H or a click on the scene puts the controls aside, and H
brings them back. Tab, the arrows and Space work in them. Escape puts them aside, too, and then ends it.";

#[cfg(not(target_os = "macos"))]
fn main() { eprintln!("This one is for macOS."); }

#[cfg(target_os = "macos")]
fn main() {
    let (named, rest): (Vec<_>, Vec<_>) = std::env::args().skip(1).partition(|a| !a.contains('='));
    let options = match Options::read(&rest) { Ok(o) => o, Err(e) => fail(&e) };
    let all = scenes();
    let Some((command, names)) = named.split_first() else { fail(HELP) };
    if let Some(n) = names.iter().find(|n| !all.contains(n)) { fail(&format!("No scene {n} here. There are: {}", all.join(", "))) }
    let can = |s: &String| Scene::read(s).extras & options.extras == options.extras;
    if let Some(n) = names.iter().find(|n| !can(n)) { fail(&format!("{n} cannot do that. There are: {}", all.iter().filter(|s| can(s)).cloned().collect::<Vec<_>>().join(", "))) }
    let some: Vec<_> = if names.is_empty() { all.iter().filter(|s| can(s)).cloned().collect() } else { names.to_vec() };
    let well = match command.as_str() {
        "list" => { for s in &all { println!("{s:16} {}", Scene::read(s).name); } true }
        "play" => match names { [one] => window::play(&Scene::read(one), &options), _ => fail("Name one scene to play.") },
        "check" => each(&some, "check-one", &rest),
        "bench" => { println!("{:16} quality  {:>11}  {:>9}  {:>5}  {:>9}  {:>6}", "scene", "drawn at", "ms/frame", "fps", "cpu ms", "load s"); each(&some, "bench-one", &rest) }
        "controls" => each(&some, "controls-one", &rest),
        "controls-one" => panel::check(&Scene::read(&names[0]), &options),
        "check-one" => check::check(&Scene::read(&names[0]), &options),
        "bench-one" => check::bench(&Scene::read(&names[0]), &options),
        _ => fail(HELP),
    };
    std::process::exit(!well as i32);
}

#[cfg(target_os = "macos")]
use mac::*;
#[cfg(target_os = "macos")]
mod mac {
    use shell::{abi::{EXTRAS, MAX_SETTINGS, METALFX}, player::Files};
    use std::path::PathBuf;

    pub fn fail(why: &str) -> ! { eprintln!("{why}"); std::process::exit(2) }

    /// The scenes lie next to the program.
    pub fn folder() -> PathBuf { std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).and_then(|p| Some(p.parent()?.to_path_buf())).unwrap_or_default() }
    pub fn scenes() -> Vec<String> {
        let files = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|f| f.path());
        let mut all: Vec<_> = files.filter(|f| f.extension().is_some_and(|e| e == "dylib")).filter_map(|f| Some(f.file_stem()?.to_str()?.to_string())).collect();
        all.sort();
        all
    }
    /// Each scene in a process of its own, as one that panics takes the whole process with it.
    pub fn each(scenes: &[String], command: &str, rest: &[String]) -> bool {
        let me = std::env::current_exe().unwrap_or_else(|e| fail(&e.to_string()));
        let mut well = true;
        for s in scenes {
            match std::process::Command::new(&me).arg(command).arg(s).args(rest).status() {
                Ok(r) if r.success() => {}
                Ok(r) => { println!("{s:16} FAILED ({r})"); well = false; }
                Err(e) => fail(&e.to_string()),
            }
        }
        well
    }

    pub struct Setting { pub id: String, pub name: String, pub from: f32, pub to: f32, pub choices: usize, pub default: f32 }
    /// `json`: all of its scene.json. `extras`: those that the scene can do on some graphics chips. `hands`: what can be done by hand, in the words of scene.json.
    pub struct Scene { pub id: String, pub name: String, pub color: [f32; 3], pub settings: Vec<Setting>, pub extras: u32, pub hands: Vec<String>, pub json: serde_json::Value }
    impl Scene {
        pub fn read(id: &str) -> Self {
            let file = folder().join(format!("{id}.json"));
            let text = std::fs::read_to_string(&file).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            let j: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| fail(&format!("{}: {e}", file.display())));
            let number = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
            let color = j["color"].as_str().and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok()).unwrap_or(0);
            let settings = j["settings"].as_array().into_iter().flatten().take(MAX_SETTINGS).map(|s| Setting {
                id: s["id"].as_str().unwrap_or("?").into(), name: s["name"].as_str().unwrap_or("?").into(), from: number(&s["from"]), to: number(&s["to"]), choices: s["choices"].as_array().map_or(0, Vec::len), default: number(&s["default"]),
            });
            let uses = |name: &str| j["uses"].as_array().is_some_and(|u| u.iter().any(|v| v == name));
            // MetalFX is there for every scene, see Core::EXTRAS in adapter.rs
            let extras = EXTRAS.iter().filter(|(name, _)| uses(name)).fold(METALFX, |all, (_, extra)| all | extra);
            let hands = ["look", "zoom", "walk", "fly"].into_iter().filter(|w| uses(w)).map(String::from).collect();
            Scene { id: id.into(), name: j["name"].as_str().unwrap_or(id).into(), color: [16, 8, 0].map(|b| (color >> b & 255) as f32 / 255.0), settings: settings.collect(), extras, hands, json: j }
        }
        /// Whether its scene.json names this input.
        pub fn uses(&self, name: &str) -> bool { self.json["uses"].as_array().is_some_and(|u| u.iter().any(|v| v == name)) }
        /// What can be done by hand, in words.
        pub fn by_hand(&self) -> String {
            let can = |w: &str| self.hands.iter().any(|h| h == w);
            let all = [("look", "Drag to look around."), ("zoom", "Scroll or pinch to come closer."), ("walk", "W A S D move."), ("fly", "E and Q go up and down.")];
            all.into_iter().filter(|(w, _)| can(w)).map(|(_, s)| s).chain(["H puts the controls aside."]).collect::<Vec<_>>().join(" ")
        }
        pub fn library(&self) -> String { folder().join(format!("{}.dylib", self.id)).to_string_lossy().into_owned() }
        pub fn defaults(&self) -> [f32; MAX_SETTINGS] { std::array::from_fn(|i| self.settings.get(i).map_or(0.0, |s| s.default)) }
    }

    #[derive(Default)]
    pub struct Options { pub size: Option<[u32; 2]>, pub quality: Option<u32>, pub hour: Option<f32>, pub settings: Vec<f32>, pub extras: u32, pub fps: Option<f32>, pub resolution: Option<f32>, pub frames: Option<u32>, pub only: Option<String>, pub headroom: Option<f32>, pub desktop: bool, pub bare: bool, pub seconds: Option<f32> }
    impl Options {
        pub fn read(all: &[String]) -> Result<Self, String> {
            let mut o = Options::default();
            for a in all {
                let (name, value) = a.split_once('=').unwrap_or((a, ""));
                let bad = || format!("{a}: what does that mean?");
                let number = || value.parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0).ok_or_else(bad);
                if let Some((_, extra)) = EXTRAS.iter().find(|(n, _)| *n == name) {
                    if number()? > 0.0 { o.extras |= extra; } else { o.extras &= !extra; }
                    continue;
                }
                match name {
                    "size" => {
                        let (w, h) = value.split_once('x').ok_or_else(bad)?;
                        let side = |s: &str| s.parse().ok().filter(|v| (16..=8192).contains(v)).ok_or_else(bad);
                        o.size = Some([side(w)?, side(h)?]);
                    }
                    "quality" => o.quality = Some((number()? as u32).min(2)),
                    "hour" => o.hour = Some(number()? % 24.0),
                    "settings" => o.settings = value.split(',').map(|v| v.parse().map_err(|_| bad())).collect::<Result<_, _>>()?,
                    "fps" => o.fps = Some(number()?.clamp(1.0, 240.0)),
                    "resolution" => o.resolution = Some(number()?.min(1.0)),
                    "frames" => o.frames = Some(number()? as u32),
                    "headroom" => o.headroom = Some(number()?.max(1.0)),
                    "only" => o.only = Some(value.into()),
                    "desktop" => o.desktop = number()? > 0.0,
                    "controls" => o.bare = number()? == 0.0,
                    // for the scene libraries, before the first of them starts
                    "format" if ["bgra8", "rgb10"].contains(&value) => std::env::set_var("SCENES_FORMAT", value),
                    "seconds" => o.seconds = Some(number()?),
                    _ => return Err(bad()),
                }
            }
            Ok(o)
        }
        pub fn settings(&self, scene: &Scene) -> [f32; MAX_SETTINGS] {
            let mut all = scene.defaults();
            for (a, s) in all.iter_mut().zip(&self.settings) { *a = *s; }
            all
        }
    }
    pub fn files() -> Files { Files::default() }
    /// The time of day here.
    pub fn hour() -> f32 {
        use objc2_foundation::{NSCalendar, NSCalendarUnit, NSDate};
        let c = NSCalendar::currentCalendar().components_fromDate(NSCalendarUnit::Hour | NSCalendarUnit::Minute, &NSDate::now());
        c.hour() as f32 + c.minute() as f32 / 60.0
    }
}
