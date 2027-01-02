//! The controls of a scene, in sections, as on its web page and in the Android app: controls/web/panel.js in a web view that lies over the scene and is clear where it has nothing to show.
//! The page is android/panel.html, with phone.js in place of the phone. build.sh puts it beside the program, and it loads nothing else.
use crate::{fail, find, web::{fill, Web}, Options};
use block2::RcBlock;
use objc2::{class, msg_send, rc::Retained, runtime::{AnyObject, NSObject}, AnyThread, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSDictionary, NSPoint, NSRect, NSRunLoop, NSSize};
use scenes_settings::{Chosen, Scene, FIXED};
use serde_json::{json, Value};
use shell::abi::{BAKED, GSR2, METALFX, RAYS};
use std::{cell::{Cell, RefCell}, collections::BTreeSet, rc::Rc, time::Instant};

/// What the window has to do about it.
pub enum News { Set(String, f32), Act(String), Aside }

pub struct Panel {
    pub web: Web,
    /// The controls are put aside.
    pub aside: bool,
    /// The last of the choices that has arrived.
    count: u64,
    told: Value,
}
impl Panel {
    /// `state`: as `Chosen::state`, and what the app adds to it, see `app.rs`.
    pub fn new(scene: &Scene, state: &Value, on: &NSView, main: MainThreadMarker) -> Self {
        let mut about = scene.json.clone();
        about["hands"] = json!(format!("{} {}", scene.about(), scene.by_hand()));
        let page = std::fs::read_to_string(find("panel.html")).unwrap_or_else(|e| fail(&format!("panel.html: {e}")));
        Panel { web: Web::new(&fill(&page, &json!({ "about": about, "is": state })), vec![], on, main), aside: false, count: 0, told: Value::Null }
    }
    pub fn run(&self, script: &str) { self.web.run(script); }
    /// Whether this place, counted from the upper left, belongs to the controls.
    pub fn on(&self, x: f64, y: f64) -> bool { self.web.on(x, y) }
    /// Whether a key, by its place on the keyboard, is for the page: those that move a slider or press a button that has been chosen, and the one that goes on to the next.
    pub fn takes(&self, code: u16, window: &NSWindow) -> bool {
        if !self.web.ready || self.aside { return false; }
        if code == 48 { return true; } // Tab
        self.web.first(window) && match code { 123..=126 => self.web.focus == 2, 49 | 36 => self.web.focus > 0, _ => false }
    }
    pub fn keyboard(&self, window: &NSWindow, on: bool) { self.web.keyboard(window, on); }
    /// Puts the controls aside, or brings them back to where one was.
    pub fn toggle(&self, window: &NSWindow) {
        if self.aside { self.keyboard(window, true); }
        self.run("controls.toggle()");
    }
    /// What has been said since this was last asked. An error if there can be no controls any more.
    pub fn news(&mut self) -> Result<Vec<News>, String> {
        let mut all = vec![];
        for v in self.web.news().map_err(|e| format!("There are no controls any more. {e}"))? {
            let word = |i: usize| v[i].as_str().unwrap_or("").to_string();
            match v[0].as_str() {
                Some("set") => { self.count = v[3].as_u64().unwrap_or(0); all.push(News::Set(word(1), v[2].as_f64().unwrap_or(0.0) as f32)); }
                Some("act") => all.push(News::Act(word(1))),
                Some("aside") => { self.aside = v[1] == true; if self.aside { all.push(News::Aside); } }
                _ => {}
            }
        }
        Ok(all)
    }
    /// Shows how everything stands, if that is news.
    pub fn show(&mut self, state: Value) {
        let now = json!([state, self.count]);
        if !self.web.ready || now == self.told { return; }
        self.run(&format!("Phone.now({state}, {})", self.count));
        self.told = now;
    }
}

/// Opens the controls out of sight and presses each of them once. Tells which are missing, and which say nothing or something wrong. The picture goes to pictures/.
pub fn check(scene: &Scene, o: &Options) -> bool {
    let Some(main) = MainThreadMarker::new() else { return false };
    NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    let [w, h] = o.size.unwrap_or([1280, 800]).map(f64::from);
    let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(main), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h)), NSWindowStyleMask::Borderless, NSBackingStoreType::Buffered, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    let Some(view) = window.contentView() else { return false };
    let mut chosen = o.chosen(scene);
    if scene.uses("hour") { chosen.day = FIXED; } // so that the hour is there
    // with all that the app adds
    let state = |c: &Chosen, speed: f32| {
        let mut s = c.state(scene);
        s["values"]["overlay"] = json!(speed);
        s["values"]["benchmark"] = json!(1);
        s["save"] = json!({ "on": true, "text": "Save settings", "note": "Choose it" });
        s
    };
    let speed = Cell::new(0.0);
    let mut panel = Panel::new(scene, &state(&chosen, 0.0), &view, main);
    let mut wrong = vec![];
    let (mut heard, mut acts) = (vec![], vec![]);
    let mut wait = |panel: &mut Panel, chosen: &mut Chosen, wrong: &mut Vec<String>, until: &dyn Fn(&Panel) -> bool, long: f32| {
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < long && !until(panel) {
            // Safety: a constant of the system.
            NSRunLoop::currentRunLoop().runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &NSDate::dateWithTimeIntervalSinceNow(0.02));
            match panel.news() {
                Ok(all) => for n in all { match n { News::Set(id, v) => { if id == "overlay" { speed.set(v); } else { chosen.set(scene, &id, v); } heard.push((id, v)); } News::Act(what) => acts.push(what), News::Aside => {} } },
                Err(e) => { wrong.push(e); return; }
            }
            panel.show(state(chosen, speed.get()));
        }
    };
    wait(&mut panel, &mut chosen, &mut wrong, &|p| p.web.ready && p.on(w / 2.0, h - 30.0), 9.0);
    if !panel.on(w / 2.0, h - 30.0) || panel.on(w / 2.0, 100.0) || !panel.on(w - 40.0, 30.0) || !panel.on(40.0, 30.0) { wrong.push("the places of the controls are not known".into()); }
    let _ = std::fs::create_dir_all("pictures");
    if let Err(e) = picture(&panel.web.view, &format!("pictures/{}-controls.png", scene.id)) { wrong.push(e); }

    let at_first = state(&chosen, 0.0);
    // out of sight the page would not look how things stand
    panel.run("Object.defineProperty(document, 'hidden', { value: false })");
    panel.run(include_str!("press.js"));
    wait(&mut panel, &mut chosen, &mut wrong, &|_| false, 2.5); // its clock goes only once a second there
    // both can't be on, and the page has to have seen that
    if chosen.look.extras & METALFX != 0 && scene.extras & GSR2 != 0 { panel.run("if (document.querySelector('[data-id=gsr2] [aria-pressed=true]').textContent !== 'Off') Phone.fail('GSR 2 is shown as on')"); }
    if chosen.look.extras & BAKED != 0 && scene.extras & RAYS != 0 { panel.run("if (document.querySelector('[data-id=rays] [aria-pressed=true]').textContent !== 'Off') Phone.fail('rays are shown as on')"); }
    if let Err(e) = picture(&panel.web.view, &format!("pictures/{}-controls-pressed.png", scene.id)) { wrong.push(e); }
    // back once, and forth again
    panel.run("controls.tapped()");
    wait(&mut panel, &mut chosen, &mut wrong, &|p| p.aside, 2.0);
    if !panel.aside { wrong.push("a tap does not put them aside".into()); }
    panel.run("controls.toggle()");
    wait(&mut panel, &mut chosen, &mut wrong, &|p| !p.aside, 2.0);
    if panel.aside { wrong.push("they do not come back".into()); }

    wrong.append(&mut panel.web.faults);
    let wanted: BTreeSet<String> = at_first["values"].as_object().into_iter().flat_map(|v| v.keys()).filter(|id| !["license", "benchmark"].contains(&id.as_str())).cloned().collect();
    let came: BTreeSet<String> = heard.iter().map(|(id, _)| id.clone()).collect();
    if wanted != came { wrong.push(format!("pressed {came:?}, but there should be {wanted:?}")); }
    acts.sort();
    let buttons: Vec<_> = ["back", "benchmark", "license", "settings", "use"].into_iter().filter(|b| *b != "license" || scene.extras & GSR2 != 0).collect();
    if acts != buttons { wrong.push(format!("the buttons {acts:?}, but there should be {buttons:?}")); }
    for id in &wanted {
        // each has to end up as it was pressed last; GSR 2 makes way for MetalFX, rays for baked light, and the hour is gone once the day goes on
        let (now, last) = (state(&chosen, speed.get())["values"][id].as_f64(), heard.iter().rev().find(|(i, _)| i == id).map(|(_, v)| *v as f64));
        let gone = id == "hour" || id == "gsr2" && chosen.look.extras & METALFX != 0 || id == "rays" && chosen.look.extras & BAKED != 0;
        if !gone && (now.is_none() || last.is_none() || (now.unwrap_or(0.0) - last.unwrap_or(0.0)).abs() > 1e-3) { wrong.push(format!("{id} is {now:?} after {last:?}")); }
    }
    println!("{:16} {} controls, {}", scene.id, wanted.len(), if wrong.is_empty() { "fine".into() } else { format!("WRONG: {}", wrong.join("; ")) });
    wrong.is_empty()
}

/// What a web view shows, as a file.
pub fn picture(web: &NSView, to: &str) -> Result<(), String> {
    let got: Rc<RefCell<Option<Retained<NSImage>>>> = Rc::default();
    // out of sight an answer may never come, but the next time it does
    for _ in 0..15 {
        let (g, done) = (got.clone(), Rc::new(Cell::new(false)));
        let d = done.clone();
        // Safety: WebKit gives an image or nil, and keeps the block until it has called it.
        let block = RcBlock::new(move |image: *mut NSImage, _: *mut AnyObject| { *g.borrow_mut() = unsafe { Retained::retain(image) }; d.set(true); });
        unsafe {
            let how: Retained<NSObject> = msg_send![class!(WKSnapshotConfiguration), new];
            let _: () = msg_send![&*how, setAfterScreenUpdates: false];
            let _: () = msg_send![web, takeSnapshotWithConfiguration: &*how, completionHandler: &*block];
        }
        let start = Instant::now();
        while !done.get() && start.elapsed().as_secs() < 2 { NSRunLoop::currentRunLoop().runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &NSDate::dateWithTimeIntervalSinceNow(0.02)); }
        if got.borrow().is_some() { break; }
    }
    let image = got.borrow_mut().take().ok_or("no picture of the controls")?;
    let bits = image.TIFFRepresentation().and_then(|t| NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &t)).ok_or("no picture of the controls")?;
    let png = unsafe { bits.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }.ok_or("no picture of the controls")?;
    std::fs::write(to, png.to_vec()).map_err(|e| format!("{to}: {e}"))
}
