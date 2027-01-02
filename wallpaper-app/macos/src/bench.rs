//! The benchmark of the app, as in android/java/app/scenes/BenchPage.java: bench.html decides what to measure, and a process of its own for each scene does it, so that one that fails does not take the app along.
use crate::{fail, find, read, web::{fill, Web}, Options};
use objc2::{rc::Retained, MainThreadMarker};
use objc2_app_kit::*;
use objc2_foundation::NSString;
use scenes_settings::{file, Chosen, Scene, FIXED, WALLPAPER, WINDOW};
use serde_json::{json, Value};
use shell::{abi::{EXTRAS, GSR2, MAX_SETTINGS, METALFX, PARTS, RAYS, TRACED}, bench::{Bench, Case}, player::Files};
use std::{io::{BufRead, BufReader, Write}, path::Path, process::{Child, ChildStdin, Command, Stdio}, sync::mpsc::{channel, Receiver, TryRecvError}};

/// `scenes measure SCENE size=WxH`: reads a case in each line, and answers each with a line.
pub fn measure(names: &[String], o: &Options) -> ! {
    let [id] = names else { fail("Name one scene to measure.") };
    let scene = read(id);
    let [w, h] = o.size.unwrap_or([2560, 1600]);
    let mut bench = Bench::open(&scene.library.to_string_lossy(), Files::default(), w, h, 2.0);
    for line in std::io::stdin().lines().map_while(Result::ok) {
        let c: Value = serde_json::from_str(&line).unwrap_or_default();
        let number = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
        let case = Case { quality: (number(&c["quality"]) as u32).min(2), hour: number(&c["hour"]), settings: std::array::from_fn::<_, MAX_SETTINGS, _>(|i| number(&c["settings"][i])), extras: number(&c["extras"]) as u32 };
        let answer = match &mut bench {
            Err(e) => json!({ "problem": e }),
            Ok(b) => match b.measure(&case, number(&c["seconds"]).clamp(0.2, 10.0)) {
                Ok(f) => json!({ "frame": f.frame, "cpu": f.cpu, "width": f.width, "height": f.height, "load": f.load, "chip": b.chip(), "note": b.note() }),
                Err(e) => json!({ "problem": e }),
            },
        };
        println!("{answer}");
    }
    std::process::exit(0)
}

/// The process for one scene.
struct Meter { scene: String, child: Child, to: ChildStdin, from: Receiver<String> }
impl Meter {
    fn new(scene: &str, [w, h]: [u32; 2]) -> std::io::Result<Self> {
        let mut child = Command::new(std::env::current_exe()?).args(["measure", scene, &format!("size={w}x{h}")]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (to, out) = (child.stdin.take(), child.stdout.take());
        let (said, from) = channel();
        if let Some(out) = out { std::thread::spawn(move || { for line in BufReader::new(out).lines().map_while(Result::ok) { if said.send(line).is_err() { break; } } }); }
        Ok(Meter { scene: scene.into(), child, to: to.ok_or(std::io::ErrorKind::BrokenPipe)?, from })
    }
}
impl Drop for Meter { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

pub struct Page {
    pub web: Web,
    pub scene: String,
    size: [u32; 2],
    meter: Option<Meter>,
    /// The page waits for an answer.
    waits: bool,
    /// It may be out of sight, for the check, and how many answers there were.
    pub hidden: bool,
    pub done: u32,
}
impl Page {
    pub fn new(id: &str, all: &[Scene], home: &Path, hour: f32, window: &Retained<NSWindow>, main: MainThreadMarker) -> Self {
        // as large as the whole screen, which is what the wallpaper has to fill
        let size = window.screen().map_or([2560, 1600], |s| { let (r, k) = (s.frame().size, s.backingScaleFactor()); [r.width * k, r.height * k].map(|v| v as u32) });
        let scenes: Vec<_> = all.iter().map(|s| {
            let c = Chosen::load(s, &file(home, WINDOW, &s.id)).or_else(|| Chosen::load(s, &file(home, WALLPAPER, &s.id))).unwrap_or_else(|| Chosen::first(s));
            json!({
                "id": s.id, "name": s.name, "settings": s.json["settings"], "values": c.look.settings[..s.settings.len()], "quality": c.look.quality, "extras": c.look.extras & (TRACED | GSR2 | METALFX),
                "can": s.extras & (TRACED | GSR2 | METALFX), "hour": if c.day == FIXED { c.hour } else { hour }, "day": s.uses("hour"), "trials": trials(&s.json["benchmark"]),
            })
        }).collect();
        let name = all.iter().find(|s| s.id == id).map_or("", |s| &s.name);
        window.setTitle(&NSString::from_str(&format!("Benchmark: {name}")));
        let page = std::fs::read_to_string(find("bench.html")).unwrap_or_else(|e| fail(&format!("bench.html: {e}")));
        let bits: Value = EXTRAS.iter().map(|(n, b)| (n.to_string(), json!(b))).collect::<serde_json::Map<_, _>>().into();
        let Some(view) = window.contentView() else { fail("There is no window.") };
        let web = Web::new(&fill(&page, &json!({ "id": id, "scenes": scenes, "bits": bits, "size": size })), vec![0.0, 0.0, f64::INFINITY, f64::INFINITY], &view, main);
        web.keyboard(window, true);
        Page { web, scene: id.into(), size, meter: None, waits: false, hidden: false, done: 0 }
    }
    /// What the page asks of the app.
    pub fn turn(&mut self, window: &NSWindow) -> Vec<String> {
        let mut acts = vec![];
        match self.web.news() {
            Err(e) => { eprintln!("The benchmark: {e}"); acts.push("back".into()); }
            Ok(all) => for n in all {
                match n[0].as_str() {
                    Some("measure") => self.measure(&n[1]),
                    Some("stop") => (self.meter, self.waits) = (None, false),
                    Some("copy") => {
                        let board = NSPasteboard::generalPasteboard();
                        board.clearContents();
                        // Safety: a constant of the system.
                        board.setString_forType(&NSString::from_str(n[1].as_str().unwrap_or("")), unsafe { NSPasteboardTypeString });
                    }
                    Some(a) => acts.push(a.into()),
                    None => {}
                }
            },
        }
        if let (true, Some(m)) = (self.waits, &mut self.meter) {
            match m.from.try_recv() {
                Ok(line) => self.answer(&line),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    let how = m.child.wait().map_or(String::new(), |s| format!(" ({s})"));
                    self.meter = None;
                    self.answer(&json!({ "problem": format!("The scene ended unexpectedly{how}.") }).to_string());
                }
            }
        }
        // one behind another window or a dark screen is not drawn at full speed
        if self.waits && !self.hidden && !window.occlusionState().contains(NSWindowOcclusionState::Visible) { (self.meter, self.waits) = (None, false); self.web.run("left()"); }
        acts
    }
    fn measure(&mut self, case: &Value) {
        let id = case["scene"].as_str().unwrap_or("");
        if self.meter.as_ref().is_none_or(|m| m.scene != id) {
            self.meter = None; // ends before the next one starts
            match Meter::new(id, self.size) { Ok(m) => self.meter = Some(m), Err(e) => return self.answer(&json!({ "problem": e.to_string() }).to_string()) }
        }
        self.waits = true;
        if let Some(m) = &mut self.meter { let _ = writeln!(m.to, "{case}"); } // if it has ended, `turn` finds out
    }
    fn answer(&mut self, line: &str) {
        self.waits = false;
        self.done += 1;
        let found: Value = serde_json::from_str(line).unwrap_or_else(|_| json!({ "problem": line }));
        self.web.run(&format!("answer({found})"));
    }
}

/// A scene's own cases, from its scene.json: each with some of its parts traced, and the others not.
fn trials(b: &Value) -> Value {
    let parts: Vec<_> = b["parts"].as_array().into_iter().flatten().collect();
    let cases: Vec<_> = b["cases"].as_array().into_iter().flatten().map(|c| {
        let extras = c["with"].as_array().map_or(0, |with| parts.iter().enumerate().filter(|(_, p)| !with.contains(p)).fold(RAYS, |all, (i, _)| all | 1 << (PARTS + i as u32)));
        json!({ "name": c["name"], "hour": c["hour"], "extras": extras })
    }).collect();
    if cases.is_empty() { Value::Null } else { json!({ "name": b["name"], "cases": cases }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_trial_leaves_out_the_parts_that_it_does_not_name() {
        let t = trials(&json!({ "name": "Rays", "parts": ["a", "b", "c"], "cases": [{ "name": "none" }, { "name": "b", "hour": 9, "with": ["b"] }] }));
        assert_eq!((t["cases"][0]["extras"].as_u64(), t["cases"][1]["extras"].as_u64()), (Some(0), Some((RAYS | 1 << PARTS | 1 << (PARTS + 2)) as u64)));
        assert!(trials(&Value::Null).is_null());
    }
}
