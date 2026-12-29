//! The controls of a scene, in sections, as on its web page and in the Android app: controls/web/panel.js in a web view that lies over the scene and is clear where it has nothing to show.
//! The page is android/panel.html, with phone.js in place of the phone. It loads nothing else.
use crate::{hour, Options, Scene};
use block2::{DynBlock, RcBlock};
use objc2::{class, define_class, msg_send, rc::{Allocated, Retained}, runtime::{AnyObject, NSObject}, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{ns_string, NSDate, NSDefaultRunLoopMode, NSDictionary, NSNumber, NSPoint, NSRect, NSRunLoop, NSSize, NSString, NSURL};
use serde_json::{json, Map, Value};
use shell::{abi::{GSR2, HDR, METALFX, RAYS}, bench::{NO_METALFX, NO_RAYS}, player::{Look, Player}};
use std::{cell::{Cell, RefCell}, collections::BTreeSet, rc::Rc, time::{Duration, Instant}};

#[link(name = "WebKit", kind = "framework")]
extern "C" {}

/// The extras: each with its id in the controls, and what to say where it can't be had.
pub const EXTRAS: [(u32, &str, &str); 4] = [(RAYS, "rays", NO_RAYS), (GSR2, "gsr2", "GSR 2 is not to be had."), (METALFX, "metalfx", NO_METALFX), (HDR, "hdr", "HDR is not to be had.")];
/// The day: as the clock has it, at one hour, or in ten minutes.
const FIXED: u32 = 1;
const FAST: u32 = 2;
const FAST_DAY: f32 = 600.0;
/// How long the page may take to come up.
const PATIENCE: Duration = Duration::from_secs(8);

/// Everything that can be chosen while a scene plays.
#[derive(Clone, PartialEq)]
pub struct Chosen {
    pub look: Look,
    /// Frames a second, 0 for as many as the screen shows.
    rate: f32,
    day: u32,
    hour: f32,
    /// The extras that the graphics chip can do, once that is known.
    can: Option<u32>,
}
impl Chosen {
    pub fn new(scene: &Scene, o: &Options) -> Self {
        let look = Look { quality: o.quality.unwrap_or(2), fps: 0.0, settings: o.settings(scene), extras: o.extras, resolution: o.resolution.unwrap_or(0.0), most: 1.0 };
        let mut c = Chosen { look, rate: o.fps.unwrap_or(0.0), day: o.hour.map_or(0, |_| FIXED), hour: o.hour.unwrap_or(12.0), can: None };
        if c.look.extras & METALFX != 0 { c.look.extras &= !GSR2; }
        c
    }
    /// How all of it stands, by the ids of the controls. What is not in here is not shown.
    pub fn state(&self, scene: &Scene) -> Value {
        let (mut v, mut no) = (Map::new(), Map::new());
        for (s, now) in scene.settings.iter().zip(self.look.settings) { v.insert(s.id.clone(), json!(now)); }
        if scene.uses("hour") {
            v.insert("day".into(), json!(self.day));
            if self.day == FIXED { v.insert("hour".into(), json!(self.hour)); }
        }
        v.insert("quality".into(), json!(self.look.quality));
        v.insert("rate".into(), json!(self.rate));
        if scene.uses("resolution") { v.insert("resolution".into(), json!(self.look.resolution)); }
        for (extra, id, why) in EXTRAS.into_iter().filter(|(extra, ..)| scene.extras & extra != 0) {
            v.insert(id.into(), json!((self.look.extras & extra != 0) as u32));
            if self.can.is_some_and(|can| can & extra == 0) { no.insert(id.into(), json!(why)); }
        }
        if scene.extras & GSR2 != 0 { v.insert("license".into(), json!(1)); }
        json!({ "values": v, "refuses": no })
    }
    pub fn set(&mut self, scene: &Scene, id: &str, v: f32) {
        match id {
            "day" => self.day = v as u32,
            "hour" => self.hour = v.clamp(0.0, 23.99),
            "quality" => self.look.quality = (v as u32).min(2),
            "rate" => self.rate = v,
            "resolution" => self.look.resolution = v.clamp(0.0, 1.0),
            _ => if let Some((extra, ..)) = EXTRAS.iter().find(|(_, name, _)| *name == id) { self.switch(scene, *extra, v > 0.5) }
                 else if let Some(i) = scene.settings.iter().position(|s| s.id == id) { self.look.settings[i] = v; }
        }
    }
    pub fn switch(&mut self, scene: &Scene, extra: u32, on: bool) {
        if !on { self.look.extras &= !extra; return; }
        if scene.extras & self.can.unwrap_or(!0) & extra == 0 { return; }
        // GSR 2 and MetalFX do the same: the one that was switched on last does it
        if extra & (GSR2 | METALFX) != 0 { self.look.extras &= !(GSR2 | METALFX); }
        self.look.extras |= extra;
    }
    /// It has turned out what the graphics chip can do.
    pub fn can(&mut self, can: u32) { self.can = Some(can); self.look.extras &= can; }
    /// Tells the scene what is another way than it `was`. `fastest`: what the screen can show.
    pub fn tell(&self, player: &Player, was: Option<&Chosen>, fastest: f32) {
        let look = |c: &Chosen| Look { fps: if c.rate > 0.0 { c.rate } else { fastest }, ..c.look };
        if was.map(look) != Some(look(self)) { player.look(look(self)); }
        if was.map(|w| (w.day, w.hour)) == Some((self.day, self.hour)) { return; }
        match self.day { FIXED => player.clock(self.hour, 0.0), FAST => player.clock(hour(), 24.0 / FAST_DAY), _ => player.clock(hour(), 1.0 / 3600.0) }
    }
}

/// What the page has said.
#[derive(Default)]
struct Heard { regions: RefCell<Vec<f64>>, news: RefCell<Vec<Value>>, stopped: Cell<bool> }

define_class!(
    // Safety: NSView has no rules for its subclasses that this one breaks.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Rc<Heard>]
    struct Over;
    impl Over {
        /// Beside the controls it is as if nothing were there.
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, at: NSPoint) -> Option<Retained<NSView>> {
            let (x, y) = (at.x, self.frame().size.height - at.y);
            // Safety: the same call to NSView.
            if inside(&self.ivars().regions.borrow(), x, y) { unsafe { msg_send![super(self), hitTest: at] } } else { None }
        }
    }
);
define_class!(
    // Safety: NSObject has no rules for its subclasses.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Rc<Heard>]
    struct Ear;
    impl Ear {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn message(&self, _: &AnyObject, message: &AnyObject) {
            // Safety: phone.js sends only texts.
            let body: Retained<NSString> = unsafe { msg_send![message, body] };
            if let Ok(v) = serde_json::from_str(&body.to_string()) { self.ivars().news.borrow_mut().push(v); }
        }
        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn stopped(&self, _: &AnyObject) { self.ivars().stopped.set(true); }
    }
);
fn inside(regions: &[f64], x: f64, y: f64) -> bool { regions.chunks_exact(4).any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]) }

/// What the window has to do about it.
pub enum News { Set(String, f32), Act(String), Aside }

pub struct Panel {
    over: Retained<Over>,
    web: Retained<NSView>,
    _ear: Retained<Ear>, // the web view does not keep it
    heard: Rc<Heard>,
    begun: Instant,
    ready: bool,
    /// Errors of the page.
    faults: Vec<String>,
    /// The controls are put aside.
    pub aside: bool,
    /// What has the keyboard within the page, see phone.js.
    focus: u64,
    /// The last of the choices that has arrived.
    count: u64,
    told: Value,
}
impl Panel {
    pub fn new(scene: &Scene, chosen: &Chosen, on: &NSView, main: MainThreadMarker) -> Self {
        let heard = Rc::new(Heard::default());
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), on.bounds().size);
        let ear = Ear::alloc(main).set_ivars(heard.clone());
        let over = Over::alloc(main).set_ivars(heard.clone());
        // Safety: the calls are as WebKit declares them, on the main thread.
        let (ear, over, web) = unsafe {
            let ear: Retained<Ear> = msg_send![super(ear), init];
            let over: Retained<Over> = msg_send![super(over), initWithFrame: frame];
            let how: Retained<NSObject> = msg_send![class!(WKWebViewConfiguration), new];
            let scripts: Retained<NSObject> = msg_send![&*how, userContentController];
            let _: () = msg_send![&*scripts, addScriptMessageHandler: &*ear, name: ns_string!("scene")];
            let web: Allocated<NSView> = msg_send![class!(WKWebView), alloc];
            let web: Retained<NSView> = msg_send![web, initWithFrame: frame, configuration: &*how];
            let _: () = msg_send![&*web, setNavigationDelegate: &*ear];
            // there is no other way to make it clear
            let _: () = msg_send![&*web, setValue: &*NSNumber::new_bool(false), forKey: ns_string!("drawsBackground")];
            let base = NSURL::URLWithString(ns_string!("https://scenes.invalid/"));
            let _: Option<Retained<NSObject>> = msg_send![&*web, loadHTMLString: &*NSString::from_str(&page(scene, chosen)), baseURL: base.as_deref()];
            (ear, over, web)
        };
        let whole = NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable;
        web.setAutoresizingMask(whole);
        over.setAutoresizingMask(whole);
        over.addSubview(&web);
        on.addSubview(&over);
        Panel { over, web, _ear: ear, heard, begun: Instant::now(), ready: false, faults: vec![], aside: false, focus: 0, count: 0, told: Value::Null }
    }
    pub fn run(&self, script: &str) {
        // Safety: as WebKit declares it. Nobody waits for the answer.
        if self.ready { unsafe { let _: () = msg_send![&*self.web, evaluateJavaScript: &*NSString::from_str(script), completionHandler: None::<&DynBlock<dyn Fn(*mut AnyObject, *mut AnyObject)>>]; } }
    }
    /// Whether this place, counted from the upper left, belongs to the controls.
    pub fn on(&self, x: f64, y: f64) -> bool { inside(&self.heard.regions.borrow(), x, y) }
    /// Whether a key, by its place on the keyboard, is for the page: those that move a slider or press a button that has been chosen, and the one that goes on to the next.
    pub fn takes(&self, code: u16, window: &NSWindow) -> bool {
        if !self.ready || self.aside { return false; }
        if code == 48 { return true; } // Tab
        let here = window.firstResponder().is_some_and(|r| std::ptr::addr_eq(Retained::as_ptr(&r), Retained::as_ptr(&self.web)));
        here && match code { 123..=126 => self.focus == 2, 49 | 36 => self.focus > 0, _ => false }
    }
    /// The page gets the keyboard, or gives it back.
    pub fn keyboard(&self, window: &NSWindow, on: bool) { let web: &NSResponder = &self.web; window.makeFirstResponder(on.then_some(web)); }
    /// Puts the controls aside, or brings them back to where one was.
    pub fn toggle(&self, window: &NSWindow) {
        if self.aside { self.keyboard(window, true); }
        self.run("controls.toggle()");
    }
    /// What has been said since this was last asked. An error if there can be no controls any more.
    pub fn news(&mut self) -> Result<Vec<News>, String> {
        if self.heard.stopped.get() { return Err("The controls stopped.".into()); }
        if !self.ready && self.begun.elapsed() > PATIENCE { return Err("The controls did not come up.".into()); }
        let mut all = vec![];
        for v in self.heard.news.take() {
            let word = |i: usize| v[i].as_str().unwrap_or("").to_string();
            match v[0].as_str() {
                Some("set") => { self.count = v[3].as_u64().unwrap_or(0); all.push(News::Set(word(1), v[2].as_f64().unwrap_or(0.0) as f32)); }
                Some("act") => all.push(News::Act(word(1))),
                Some("aside") => { self.aside = v[1] == true; if self.aside { all.push(News::Aside); } }
                Some("focus") => self.focus = v[1].as_u64().unwrap_or(0),
                Some("regions") => *self.heard.regions.borrow_mut() = v[1].as_array().into_iter().flatten().filter_map(Value::as_f64).collect(),
                Some("ready") => self.ready = true,
                Some("fail") if self.ready => { eprintln!("The controls: {}", word(1)); self.faults.push(word(1)); }
                _ => return Err(format!("There are no controls: {}", word(1))),
            }
        }
        Ok(all)
    }
    /// Shows how everything stands, if that is news.
    pub fn show(&mut self, state: Value) {
        let now = json!([state, self.count]);
        if !self.ready || now == self.told { return; }
        self.run(&format!("Phone.now({state}, {})", self.count));
        self.told = now;
    }
}
impl Drop for Panel { fn drop(&mut self) { self.over.removeFromSuperview(); } }

/// The page, all in one, as android/build.py puts it together.
fn page(scene: &Scene, chosen: &Chosen) -> String {
    // one script instead of modules, which a page without an address can't load
    let plain = |s: &str| s.lines().filter(|l| !l.starts_with("import ")).map(|l| l.strip_prefix("export ").unwrap_or(l)).collect::<Vec<_>>().join("\n");
    let mut about = scene.json.clone();
    about["hands"] = json!(format!("{} {}", scene.json["about"].as_str().unwrap_or(""), scene.by_hand()));
    // a < could end the script
    let now = json!({ "about": about, "is": chosen.state(scene) }).to_string().replace('<', "\\u003c");
    // the window's title has the name, and `desktop=1` makes a wallpaper
    let style = concat!(include_str!("../../../controls/web/panel.css"), "h1>span,#use{display:none!important}.word{top:12px}body{cursor:default}");
    let script = [include_str!("phone.js").replace("/*now*/", &now), plain(include_str!("../../../controls/web/hands.js")), plain(include_str!("../../../controls/web/panel.js"))].join("\n");
    include_str!("../../android/panel.html").replace("/*panel.css*/", style).replace("/*panel.js*/", &script)
}

/// Opens the controls out of sight and presses each of them once. Tells which are missing, and which say nothing or something wrong. The picture goes to pictures/.
pub fn check(scene: &Scene, o: &Options) -> bool {
    let Some(main) = MainThreadMarker::new() else { return false };
    NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    let [w, h] = o.size.unwrap_or([1280, 800]).map(f64::from);
    let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(main), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h)), NSWindowStyleMask::Borderless, NSBackingStoreType::Buffered, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    let Some(view) = window.contentView() else { return false };
    let mut chosen = Chosen::new(scene, o);
    chosen.day = if scene.uses("hour") { FIXED } else { 0 }; // so that the hour is there
    let mut panel = Panel::new(scene, &chosen, &view, main);
    let mut wrong = vec![];
    let (mut heard, mut acts) = (vec![], 0);
    let mut wait = |panel: &mut Panel, chosen: &mut Chosen, wrong: &mut Vec<String>, until: &dyn Fn(&Panel) -> bool, long: f32| {
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < long && !until(panel) {
            // Safety: a constant of the system.
            NSRunLoop::currentRunLoop().runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &NSDate::dateWithTimeIntervalSinceNow(0.02));
            match panel.news() {
                Ok(all) => for n in all { match n { News::Set(id, v) => { chosen.set(scene, &id, v); heard.push((id, v)); } News::Act(_) => acts += 1, News::Aside => {} } },
                Err(e) => { wrong.push(e); return; }
            }
            panel.show(chosen.state(scene));
        }
    };
    wait(&mut panel, &mut chosen, &mut wrong, &|p| p.ready && p.on(w / 2.0, h - 30.0), 9.0);
    if !panel.on(w / 2.0, h - 30.0) || panel.on(w / 2.0, 100.0) || panel.on(w - 40.0, 30.0) { wrong.push("the places of the controls are not known".into()); }
    let _ = std::fs::create_dir_all("pictures");
    if let Err(e) = picture(&panel.web, &format!("pictures/{}-controls.png", scene.id)) { wrong.push(e); }

    let at_first = chosen.state(scene);
    // out of sight the page would not look how things stand
    panel.run("Object.defineProperty(document, 'hidden', { value: false })");
    panel.run(include_str!("press.js"));
    wait(&mut panel, &mut chosen, &mut wrong, &|_| false, 2.5); // its clock goes only once a second there
    // both can't be on, and the page has to have seen that
    if chosen.look.extras & METALFX != 0 && scene.extras & GSR2 != 0 { panel.run("if (document.querySelector('[data-id=gsr2] [aria-pressed=true]').textContent !== 'Off') Phone.fail('GSR 2 is shown as on')"); }
    if let Err(e) = picture(&panel.web, &format!("pictures/{}-controls-pressed.png", scene.id)) { wrong.push(e); }
    // back once, and forth again
    panel.run("controls.tapped()");
    wait(&mut panel, &mut chosen, &mut wrong, &|p| p.aside, 2.0);
    if !panel.aside { wrong.push("a tap does not put them aside".into()); }
    panel.run("controls.toggle()");
    wait(&mut panel, &mut chosen, &mut wrong, &|p| !p.aside, 2.0);
    if panel.aside { wrong.push("they do not come back".into()); }

    wrong.append(&mut panel.faults);
    let wanted: BTreeSet<String> = at_first["values"].as_object().into_iter().flat_map(|v| v.keys()).filter(|id| *id != "license").cloned().collect();
    let came: BTreeSet<String> = heard.iter().map(|(id, _)| id.clone()).collect();
    if wanted != came { wrong.push(format!("pressed {came:?}, but there should be {wanted:?}")); }
    if acts != (scene.extras & GSR2 != 0) as u32 { wrong.push(format!("{acts} buttons for the license")); }
    for id in &wanted {
        // each has to end up as it was pressed last; GSR 2 makes way for MetalFX, and the hour is gone once the day goes on
        let (now, last) = (chosen.state(scene)["values"][id].as_f64(), heard.iter().rev().find(|(i, _)| i == id).map(|(_, v)| *v as f64));
        let gone = id == "hour" || id == "gsr2" && chosen.look.extras & METALFX != 0;
        if !gone && (now.is_none() || last.is_none() || (now.unwrap_or(0.0) - last.unwrap_or(0.0)).abs() > 1e-3) { wrong.push(format!("{id} is {now:?} after {last:?}")); }
    }
    println!("{:16} {} controls, {}", scene.id, wanted.len(), if wrong.is_empty() { "fine".into() } else { format!("WRONG: {}", wrong.join("; ")) });
    wrong.is_empty()
}

/// What a web view shows, as a file.
fn picture(web: &NSView, to: &str) -> Result<(), String> {
    let got: Rc<RefCell<Option<Retained<NSImage>>>> = Rc::default();
    let done = Rc::new(Cell::new(false));
    let (g, d) = (got.clone(), done.clone());
    // Safety: WebKit gives an image or nil, and keeps the block until it has called it.
    let block = RcBlock::new(move |image: *mut NSImage, _: *mut AnyObject| { *g.borrow_mut() = unsafe { Retained::retain(image) }; d.set(true); });
    unsafe { let _: () = msg_send![web, takeSnapshotWithConfiguration: None::<&NSObject>, completionHandler: &*block]; }
    let start = Instant::now();
    while !done.get() && start.elapsed().as_secs() < 5 { NSRunLoop::currentRunLoop().runMode_beforeDate(unsafe { NSDefaultRunLoopMode }, &NSDate::dateWithTimeIntervalSinceNow(0.02)); }
    let image = got.borrow_mut().take().ok_or("no picture of the controls")?;
    let bits = image.TIFFRepresentation().and_then(|t| NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &t)).ok_or("no picture of the controls")?;
    let png = unsafe { bits.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }.ok_or("no picture of the controls")?;
    std::fs::write(to, png.to_vec()).map_err(|e| format!("{to}: {e}"))
}
