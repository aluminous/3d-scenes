//! Everpane.app: a page with all scenes, a scene with its controls, and the benchmark, one at a time in one window. What is saved here is what the wallpaper goes by, see ../settings and ../extension.
use crate::{bench::Page as Bench, fail, find, hour, read, scenes, web::{fill, Web}, window::{events, front, window, Show, FRAMED}, Options};
use objc2::{define_class, msg_send, rc::Retained, runtime::{AnyObject, NSObject, Sel}, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{ns_string, NSData, NSDataBase64EncodingOptions, NSPoint, NSRect, NSSize, NSString, NSURL};
use scenes_settings::{file, Chosen, Scene, KEPT, NEWS, WALLPAPER, WINDOW};
use serde_json::{json, Value};
use shell::{abi::HDR, player::Files};
use std::{cell::{Cell, RefCell}, collections::BTreeSet, ffi::{c_char, CString}, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant, SystemTime}};

/// wallpaper-app/privacy.html, as the site has it.
const PRIVACY: &str = "https://aluminous.github.io/everpane/privacy/";
const SYSTEM: &str = "x-apple.systempreferences:com.apple.Wallpaper-Settings.extension";
/// The id of the extension, see extension/Info.plist.
const PROVIDER: &str = "us.alumino.everpane.wallpaper";
/// A scene that is new to its extras has to draw so many frames before they count as safe.
const ENOUGH: u64 = 300;
/// What counts for all scenes, in KEPT.
const GENERAL: &str = "app.json";

extern "C" {
    fn notify_post(name: *const c_char) -> u32;
    fn _exit(code: i32) -> !;
}

/// There for as long as a scene is new to its extras: a graphics driver that fails at them can take the app with it, and would do so again each time that the scene is opened.
static TRIAL: Mutex<Option<PathBuf>> = Mutex::new(None);
fn trial(file: Option<PathBuf>) {
    let mut now = TRIAL.lock().unwrap_or_else(|e| e.into_inner());
    if *now == file { return; }
    if let Some(f) = now.take() { let _ = std::fs::remove_file(f); }
    if let Some(f) = &file { let _ = std::fs::File::create(f).and_then(|f| f.sync_all()); }
    *now = file;
}

/// What the menu asks for, and what it can offer now.
#[derive(Default)]
struct Asked { acts: RefCell<Vec<&'static str>>, back: Cell<bool>, save: Cell<bool> }
define_class!(
    // Safety: NSObject has no rules for its subclasses.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Asked]
    struct Boss;
    impl Boss {
        #[unsafe(method(save:))]
        fn save(&self, _: Option<&AnyObject>) { self.ivars().acts.borrow_mut().push("use"); }
        #[unsafe(method(back:))]
        fn back(&self, _: Option<&AnyObject>) { self.ivars().acts.borrow_mut().push("back"); }
        #[unsafe(method(validateMenuItem:))]
        fn validate(&self, item: &NSMenuItem) -> bool {
            let it = item.action();
            if it == Some(sel!(save:)) { self.ivars().save.get() } else if it == Some(sel!(back:)) { self.ivars().back.get() } else { true }
        }
        /// Everything is in its file by now. The scene's own threads still draw, so nothing is taken apart under them.
        #[unsafe(method(applicationWillTerminate:))]
        fn ends(&self, _: &AnyObject) {
            trial(None);
            // Safety: nothing follows.
            unsafe { _exit(0) }
        }
    }
);

fn menu(app: &NSApplication, boss: &Boss, main: MainThreadMarker) {
    let bar = NSMenu::new(main);
    let menu = |title: &str| {
        let (item, menu) = (NSMenuItem::new(main), NSMenu::initWithTitle(NSMenu::alloc(main), &NSString::from_str(title)));
        item.setSubmenu(Some(&menu));
        bar.addItem(&item);
        menu
    };
    let to: &AnyObject = boss;
    let add = |menu: &NSMenu, title: &str, what: Sel, key: &str, target: Option<&AnyObject>, with: NSEventModifierFlags| {
        // Safety: the selectors are those of AppKit, or of Boss.
        unsafe {
            let item = NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(main), &NSString::from_str(title), Some(what), &NSString::from_str(key));
            item.setTarget(target);
            item.setKeyEquivalentModifierMask(NSEventModifierFlags::Command | with);
            menu.addItem(&item);
        }
    };
    let (line, no) = (|menu: &NSMenu| menu.addItem(&NSMenuItem::separatorItem(main)), NSEventModifierFlags::empty());
    let own = menu("Everpane");
    add(&own, "About Everpane", sel!(orderFrontStandardAboutPanel:), "", None, no);
    line(&own);
    add(&own, "Hide Everpane", sel!(hide:), "h", None, no);
    add(&own, "Hide Others", sel!(hideOtherApplications:), "h", None, NSEventModifierFlags::Option);
    add(&own, "Show All", sel!(unhideAllApplications:), "", None, no);
    line(&own);
    add(&own, "Quit Everpane", sel!(terminate:), "q", None, no);
    let file = menu("File");
    add(&file, "Save Settings", sel!(save:), "s", Some(to), no);
    line(&file);
    add(&file, "Close", sel!(performClose:), "w", None, no);
    let view = menu("View");
    add(&view, "All Scenes", sel!(back:), "[", Some(to), no);
    line(&view);
    add(&view, "Enter Full Screen", sel!(toggleFullScreen:), "f", None, NSEventModifierFlags::Control);
    let windows = menu("Window");
    add(&windows, "Minimize", sel!(performMiniaturize:), "m", None, no);
    add(&windows, "Zoom", sel!(performZoom:), "", None, no);
    app.setWindowsMenu(Some(&windows));
    app.setMainMenu(Some(&bar));
}

/// The scenes of ours that the system has as its wallpaper, by what it has written down. Nothing here ever writes to that file.
pub struct Wallpaper { file: PathBuf, when: Option<SystemTime>, pub now: BTreeSet<String> }
impl Wallpaper {
    fn new(home: &Path) -> Self { Wallpaper { file: home.join("Library/Application Support/com.apple.wallpaper/Store/Index.plist"), when: None, now: BTreeSet::new() } }
    /// Looks again. True if that is news.
    fn look(&mut self) -> bool {
        let when = self.file.metadata().and_then(|m| m.modified()).ok();
        if when == self.when { return false; }
        self.when = when;
        let new = std::process::Command::new("/usr/bin/plutil").args(["-convert", "xml1", "-o", "-"]).arg(&self.file).output().map(|o| chosen(&String::from_utf8_lossy(&o.stdout))).unwrap_or_default();
        new != std::mem::replace(&mut self.now, new.clone())
    }
}
/// From the system's list as XML: each choice is a dictionary with the provider's id and, in Base64, what the provider knows it by, which is the scene's id.
fn chosen(list: &str) -> BTreeSet<String> {
    let value = |of: &str, key: &str, kind: &str| -> Option<String> {
        let rest = of.split_once(&format!("<key>{key}</key>"))?.1.trim_start().strip_prefix(&format!("<{kind}>"))?;
        Some(rest.split_once(&format!("</{kind}>"))?.0.split_whitespace().collect())
    };
    // what is in no dictionary of its own belongs to the choice
    list.split("<dict>").filter(|d| value(d, "Provider", "string").as_deref() == Some(PROVIDER)).filter_map(|d| {
        let data = NSData::initWithBase64EncodedString_options(NSData::alloc(), &NSString::from_str(&value(d, "Configuration", "data")?), objc2_foundation::NSDataBase64DecodingOptions(0))?;
        String::from_utf8(data.to_vec()).ok()
    }).collect()
}

/// A scene in the app, and its two files.
struct Opened {
    show: Show,
    window: PathBuf,
    wallpaper: PathBuf,
    /// What is in `window`, and since when something else is chosen.
    kept: Chosen,
    since: Option<Instant>,
    /// What is in `wallpaper`, or what it goes by without that file.
    saved: Chosen,
    /// Whether there is that file, and whether it was written just now.
    has: bool,
    just: bool,
    /// What there is to know.
    note: String,
    /// The extras that are on trial, and since which frame.
    trial: (u32, u64),
    told: Instant,
}
impl Opened {
    fn new(id: &str, home: &Path, speed: bool, window: &Retained<NSWindow>, main: MainThreadMarker) -> Option<Self> {
        let scene = read(id);
        let (at, wallpaper) = (file(home, WINDOW, id), file(home, WALLPAPER, id));
        let _ = std::fs::create_dir_all(at.parent()?);
        let first = Chosen::first(&scene);
        let saved = Chosen::load(&scene, &wallpaper);
        let mut now = Chosen::load(&scene, &at).or(saved.clone()).unwrap_or(first.clone());
        let mut note = String::new();
        if std::fs::remove_file(at.with_extension("trial")).is_ok() && now.look.extras != 0 {
            now.look.extras = 0;
            let _ = now.save(&scene, &at);
            note = "Ray tracing, baked light and the like are off: the app ended with them last time".into();
        }
        let crash = CString::new(at.with_extension("crash").to_string_lossy().as_bytes()).unwrap_or_default();
        let (has, saved) = (saved.is_some(), saved.unwrap_or(first));
        let state = state(&now.state(&scene), speed, false, "", "");
        if now.look.extras & !HDR != 0 { trial(Some(at.with_extension("trial"))); } // before the scene starts
        let show = Show::new(scene, now.clone(), Files { crash, keep: CString::default() }, Some(&state), true, window, main)?;
        show.player.watch(true);
        window.setTitle(&NSString::from_str(&show.scene.name));
        Some(Opened { trial: (now.look.extras, 0), kept: now, show, window: at, wallpaper, since: None, saved, has, just: false, note, told: Instant::now() })
    }
    fn fresh(&self) -> bool { !self.show.chosen.alike(&self.saved, &self.show.scene) }
    fn save(&mut self, current: bool) {
        if !self.fresh() && self.has { return; }
        let new = self.show.chosen.for_wallpaper();
        match new.save(&self.show.scene, &self.wallpaper) {
            Ok(()) => {
                // Safety: a text that ends in 0.
                unsafe { notify_post(CString::new(NEWS).unwrap_or_default().as_ptr()); }
                (self.saved, self.has, self.just) = (new, true, true);
                self.note = if current { String::new() } else { "Choose it in System Settings, under Wallpaper".into() };
            }
            Err(e) => self.note = format!("Could not be saved: {e}"),
        }
    }
    /// After each turn of the loop.
    fn after(&mut self, speed: bool, current: bool) {
        self.show.listen();
        let c = &self.show.chosen;
        // kept as one goes, but not at each step of a slider
        if c.alike(&self.kept, &self.show.scene) && c.look.extras == self.kept.look.extras { self.since = None; }
        else if self.since.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(400) { self.keep(); }
        let (extras, frames) = (self.show.chosen.look.extras & !HDR, self.show.player.frames());
        if extras != self.trial.0 & !HDR { self.trial = (extras, frames); }
        trial((extras != 0 && frames < self.trial.1 + ENOUGH).then(|| self.window.with_extension("trial")));
        let fresh = self.fresh();
        if fresh && self.just { (self.just, self.note) = (false, String::new()); }
        if current && self.just { self.note = String::new(); }
        let text = if fresh || !self.has { "Save settings" } else { "Saved" };
        self.show.tell(state(&self.show.chosen.state(&self.show.scene), speed, fresh, text, &self.note));
        if self.told.elapsed().as_secs_f32() >= 1.0 {
            self.told = Instant::now();
            let s = self.show.player.speed();
            let line = format!("{:.0} frames a second, longest gap {:.0} ms, graphics {:.1} ms, processor {:.1} ms, picture {} x {}", s.fps, s.longest, s.gpu, s.cpu, s.width, s.height);
            self.show.run(&format!("controls.info('speed', {}); Phone.speed({})", json!(line), json!(if speed { line.replace(", ", "\n") } else { String::new() })));
        }
    }
    fn keep(&mut self) {
        if let Err(e) = self.show.chosen.save(&self.show.scene, &self.window) { eprintln!("{}: {e}", self.window.display()); }
        (self.kept, self.since) = (self.show.chosen.clone(), None);
    }
}
impl Drop for Opened { fn drop(&mut self) { if self.since.is_some() || self.show.chosen != self.kept { self.keep(); } trial(None); } }
/// What the app adds to how a scene stands.
fn state(scene: &Value, speed: bool, save: bool, text: &str, note: &str) -> Value {
    let mut all = scene.clone();
    all["values"]["overlay"] = json!(speed as u32);
    all["values"]["benchmark"] = json!(1);
    all["save"] = json!({ "on": save, "text": if text.is_empty() { "Save settings" } else { text }, "note": note });
    all
}

/// The picture of a file, for a page.
fn picture(file: &Path) -> String {
    let data = std::fs::read(file).unwrap_or_default();
    format!("data:image/webp;base64,{}", NSData::with_bytes(&data).base64EncodedStringWithOptions(NSDataBase64EncodingOptions(0)))
}
/// Scenes that ended the app the last time, in words. Each is told once.
fn fallen(home: &Path, all: &[Scene]) -> String {
    all.iter().filter_map(|s| {
        let f = file(home, WINDOW, &s.id).with_extension("crash");
        let why = std::fs::read_to_string(&f).ok()?;
        let _ = std::fs::remove_file(f);
        Some(format!("{} ended the app last time: {}", s.name, why.trim()))
    }).collect::<Vec<_>>().join(" ")
}

enum Page { Grid, Scene(Box<Opened>), Bench(Box<Bench>) }

struct App {
    app: Retained<NSApplication>,
    main: MainThreadMarker,
    boss: Retained<Boss>,
    window: Retained<NSWindow>,
    home: PathBuf,
    all: Vec<Scene>,
    /// The speed is shown over every scene.
    speed: bool,
    grid: Web,
    at: Page,
    wallpaper: Wallpaper,
    looked: Option<Instant>,
    /// What the grid shows as the wallpaper.
    ticked: Option<BTreeSet<String>>,
}
impl App {
    fn new(home: PathBuf, o: &Options, main: MainThreadMarker) -> Self {
        let app = NSApplication::sharedApplication(main);
        let boss = Boss::alloc(main).set_ivars(Asked::default());
        // Safety: the plain init of NSObject. The app does not keep its delegate, but this stays until the end.
        let boss: Retained<Boss> = unsafe { msg_send![super(boss), init] };
        unsafe { let _: () = msg_send![&*app, setDelegate: &*boss]; }
        menu(&app, &boss, main);
        app.finishLaunching();

        let all: Vec<Scene> = scenes().iter().filter(|s| *s != "test").map(|s| read(s)).collect();
        let speed = std::fs::read_to_string(home.join(KEPT).join(GENERAL)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).is_some_and(|v| v["speed"] == 1);
        let [w, h] = o.size.unwrap_or([1100, 760]).map(f64::from);
        let window = window(main, NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h)), FRAMED);
        window.setContentMinSize(NSSize::new(520.0, 420.0));
        window.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(22.0 / 255.0, 27.0 / 255.0, 61.0 / 255.0, 1.0)));
        window.setTitle(ns_string!("Everpane"));
        let Some(view) = window.contentView() else { fail("There is no window.") };
        let cards: Vec<_> = all.iter().map(|s| json!({ "id": s.id, "name": s.name, "color": s.json["color"], "picture": picture(&find(&format!("{}.webp", s.id))) })).collect();
        let page = std::fs::read_to_string(find("grid.html")).unwrap_or_else(|e| fail(&format!("grid.html: {e}")));
        let grid = Web::new(&fill(&page, &json!({ "scenes": cards, "word": fallen(&home, &all) })), vec![0.0, 0.0, f64::INFINITY, f64::INFINITY], &view, main);
        App { app, main, boss, window, wallpaper: Wallpaper::new(&home), home, all, speed, grid, at: Page::Grid, looked: None, ticked: None }
    }
    /// A tenth of a second, or until something is asked for.
    fn turn(&mut self) {
        let App { app, main, boss, window, home, all, speed, grid, at, wallpaper, looked, ticked } = self;
        if let Page::Scene(s) = at { s.show.before(); }
        let mut escape = false;
        events(app, |e| {
            if e.r#type() == NSEventType::KeyDown && e.keyCode() == 53 && !matches!(at, Page::Grid) {
                // in the full screen it is the way out of that
                if window.styleMask().contains(NSWindowStyleMask::FullScreen) { window.toggleFullScreen(None); } else { escape = true; }
                return true;
            }
            let pass = if let Page::Scene(s) = at { s.show.listen(); s.show.event(e) } else { true };
            if pass { app.sendEvent(e); }
            window.isVisible() && boss.ivars().acts.borrow().is_empty()
        });
        if looked.is_none_or(|t| t.elapsed().as_secs_f32() > 2.0) { *looked = Some(Instant::now()); wallpaper.look(); }
        if grid.ready && ticked.as_ref() != Some(&wallpaper.now) { *ticked = Some(wallpaper.now.clone()); grid.run(&format!("now({})", json!(wallpaper.now))); }

        // what is asked for: by the menu, by the grid, by a scene's controls, or by the benchmark
        let mut acts: Vec<(String, f32)> = boss.ivars().acts.take().into_iter().map(|a| (a.to_string(), 1.0)).collect();
        if escape { acts.push(("back".into(), 1.0)); }
        let mut open = None;
        match grid.news() {
            Ok(news) => for n in news {
                match n[0].as_str() { Some("open") => open = n[1].as_str().map(String::from), Some(a) => acts.push((a.into(), 1.0)), None => {} }
            },
            Err(e) => fail(&format!("The page with the scenes does not work. {e}")),
        }
        match at {
            Page::Scene(s) => { s.after(*speed, wallpaper.now.contains(&s.show.scene.id)); acts.append(&mut s.show.acts); }
            Page::Bench(b) => acts.extend(b.turn(window).into_iter().map(|a| (a, 1.0))),
            Page::Grid => {}
        }
        for (what, v) in acts {
            match (what.as_str(), &mut *at) {
                ("use", Page::Scene(s)) => { wallpaper.look(); s.save(wallpaper.now.contains(&s.show.scene.id)); }
                ("overlay", _) => {
                    *speed = v > 0.5;
                    let folder = home.join(KEPT);
                    let _ = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(folder.join(GENERAL), json!({ "speed": *speed as u32 }).to_string()));
                }
                ("benchmark", Page::Scene(s)) => {
                    let id = s.show.scene.id.clone();
                    drop(std::mem::replace(at, Page::Grid)); // or the scene would take its part of the graphics chip
                    *at = Page::Bench(Box::new(Bench::new(&id, all, home, hour(), window, *main)));
                }
                ("back", Page::Bench(b)) => open = Some(b.scene.clone()),
                ("back", Page::Scene(_)) => {
                    *at = Page::Grid;
                    window.setTitle(ns_string!("Everpane"));
                    grid.hide(false);
                    grid.keyboard(window, true);
                }
                ("settings" | "privacy", _) => if let Some(url) = NSURL::URLWithString(&NSString::from_str(if what == "privacy" { PRIVACY } else { SYSTEM })) { NSWorkspace::sharedWorkspace().openURL(&url); },
                _ => {}
            }
        }
        if let Some(id) = open.filter(|id| all.iter().any(|s| s.id == *id)) {
            *at = Page::Grid;
            grid.keyboard(window, false);
            if let Some(s) = Opened::new(&id, home, *speed, window, *main) { *at = Page::Scene(Box::new(s)); grid.hide(true); }
        }
        boss.ivars().back.set(!matches!(at, Page::Grid));
        boss.ivars().save.set(if let Page::Scene(s) = at { s.fresh() } else { false });
    }
}

pub fn run(o: &Options) -> ! {
    let Some(main) = MainThreadMarker::new() else { fail("This is not the main thread.") };
    NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let mut a = App::new(PathBuf::from(std::env::var_os("HOME").unwrap_or_default()), o, main);
    // its size and place from the last time
    if o.size.is_some() || !a.window.setFrameUsingName(ns_string!("Everpane")) { a.window.center(); }
    if o.size.is_none() { a.window.setFrameAutosaveName(ns_string!("Everpane")); }
    front(&a.app, &a.window);
    a.grid.keyboard(&a.window, true);
    let start = Instant::now();
    while (a.window.isVisible() || a.window.isMiniaturized() || a.app.isHidden()) && o.seconds.is_none_or(|s| start.elapsed().as_secs_f32() < s) { a.turn(); }
    drop(a);
    std::process::exit(0)
}

/// Goes through the app out of sight, with a home folder of its own: from scene to scene, with settings that are kept and saved, and the benchmark. Pictures go to pictures/.
pub fn check(ids: &[String], o: &Options) -> bool {
    let Some(main) = MainThreadMarker::new() else { return false };
    NSApplication::sharedApplication(main).setActivationPolicy(NSApplicationActivationPolicy::Prohibited);
    let home = std::env::temp_dir().join(format!("everpane-check-{}", std::process::id()));
    let list = home.join("Library/Application Support/com.apple.wallpaper/Store/Index.plist");
    let (first, other) = (ids[0].clone(), ids.get(1).unwrap_or(&ids[0]).clone());
    let mut well = std::fs::create_dir_all(list.parent().unwrap_or(&home)).and_then(|_| std::fs::create_dir_all("pictures")).is_ok();
    // the other one is the wallpaper
    let data = NSData::with_bytes(other.as_bytes()).base64EncodedStringWithOptions(NSDataBase64EncodingOptions(0));
    let xml = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>Choices</key><array><dict><key>Configuration</key><data>{data}</data><key>Provider</key><string>{PROVIDER}</string></dict></array></dict></plist>");
    well &= std::fs::write(&list, xml).is_ok();
    let mut test = |what: &str, ok: bool| { println!("{} {what}", if ok { "ok    " } else { "FAILED" }); well &= ok; };
    fn wait(a: &mut App, seconds: f32, until: impl Fn(&App) -> bool) -> bool {
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < seconds { a.turn(); if until(a) { return true; } }
        false
    }
    fn scene(a: &App) -> Option<&Opened> { if let Page::Scene(s) = &a.at { Some(s) } else { None } }
    let js = |a: &App, script: &str| match &a.at { Page::Grid => a.grid.run(script), Page::Scene(s) => s.show.run(script), Page::Bench(b) => b.web.run(script) };
    let shot = |a: &App, name: &str| { let view = match &a.at { Page::Grid => Some(&a.grid.view), Page::Scene(s) => s.show.page(), Page::Bench(b) => Some(&b.web.view) }; if let Some(v) = view { if let Err(e) = crate::panel::picture(v, &format!("pictures/app-{name}.png")) { eprintln!("{e}"); } } };
    let open = |a: &mut App, id: &str| { a.grid.run(&format!("tell('open', '{id}')")); wait(a, 15.0, |a| scene(a).is_some_and(|s| s.show.scene.id == id && s.show.ready())) };

    let mut a = App::new(home.clone(), o, main);
    test("the page with the scenes comes up", wait(&mut a, 10.0, |a| a.grid.ready && a.ticked.is_some()));
    test(&format!("the wallpaper is {other}"), a.ticked.as_ref().is_some_and(|t| t.len() == 1 && t.contains(&other)));
    wait(&mut a, 1.0, |_| false);
    shot(&a, "scenes");
    a.grid.run("for (const [i, c] of cards.entries()) for (const d of cards.slice(i + 1)) { const [a, b] = [c, d].map((e) => e.getBoundingClientRect()); if (a.right > b.left && b.right > a.left && a.bottom > b.top && b.bottom > a.top) tell('fail', 'the pictures overlap'); }");
    wait(&mut a, 0.3, |_| false);
    test("its pictures lie side by side", a.grid.faults.is_empty());
    a.grid.run("document.querySelectorAll('.card')[0].click()");
    test("a click on a picture opens its scene", wait(&mut a, 15.0, |a| scene(a).is_some_and(|s| s.show.scene.id == a.all[0].id)));
    a.boss.ivars().acts.borrow_mut().push("back");
    test("and the menu leads back", wait(&mut a, 2.0, |a| matches!(a.at, Page::Grid)));

    test(&format!("{first} opens"), open(&mut a, &first));
    test("there is nothing to save at first", scene(&a).is_some_and(|s| !s.fresh() && !s.has) && !a.boss.ivars().save.get());
    shot(&a, "scene");
    js(&a, "document.querySelector('[data-id=quality] button').click()"); // low
    test("a choice is kept", wait(&mut a, 3.0, |a| std::fs::read_to_string(file(&home, WINDOW, &first)).is_ok_and(|t| t.contains("\"quality\":0")) && a.boss.ivars().save.get()));
    test("but is not the wallpaper's yet", !file(&home, WALLPAPER, &first).exists());
    js(&a, "document.querySelector('#use').click()");
    test("the button saves it", wait(&mut a, 3.0, |_| Chosen::load(&read(&first), &file(&home, WALLPAPER, &first)).is_some_and(|c| c.look.quality == 0)));
    test("and tells where to choose it", wait(&mut a, 1.0, |a| scene(a).is_some_and(|s| s.just && s.note.contains("System Settings"))));
    wait(&mut a, 0.5, |_| false);
    shot(&a, "saved");
    js(&a, "document.querySelector('[data-id=overlay] button:last-child').click()");
    test("the speed can be shown", wait(&mut a, 2.0, |a| a.speed));
    js(&a, "document.querySelector('#scenes').click()");
    test("the button leads back", wait(&mut a, 2.0, |a| matches!(a.at, Page::Grid)));

    test(&format!("{other} opens"), open(&mut a, &other));
    js(&a, "document.querySelector('[data-id=quality] button').click()");
    wait(&mut a, 2.0, |a| a.boss.ivars().save.get());
    a.boss.ivars().acts.borrow_mut().push("use");
    test("what is the wallpaper is saved without a word", wait(&mut a, 2.0, |a| scene(a).is_some_and(|s| s.just && s.note.is_empty() && s.saved.look.quality == 0)));
    js(&a, "document.querySelector('[data-id=quality] button:last-child').click()"); // high, and away at once
    wait(&mut a, 1.0, |a| scene(a).is_some_and(|s| s.show.chosen.look.quality == 2));
    js(&a, "document.querySelector('[data-id=tools] button').click()");
    test("the benchmark opens", wait(&mut a, 10.0, |a| matches!(&a.at, Page::Bench(b) if b.web.ready)));
    test("what was chosen just before is kept", Chosen::load(&read(&other), &file(&home, WINDOW, &other)).is_some_and(|c| c.look.quality == 2));
    if let Page::Bench(b) = &mut a.at { b.hidden = true; }
    js(&a, "$('#start').click()");
    test("it measures", wait(&mut a, 90.0, |a| matches!(&a.at, Page::Bench(b) if b.done > 0)));
    wait(&mut a, 0.3, |_| false);
    shot(&a, "benchmark");
    js(&a, "$('#start').click(); $('#back').click()");
    test("and leads back to the scene", wait(&mut a, 10.0, |a| scene(a).is_some_and(|s| s.show.scene.id == other)));
    drop(a);

    // as if the app had ended in the middle of it
    let at = file(&home, WINDOW, &first);
    let _ = std::fs::write(&at, r#"{"values": {"metalfx": 1, "quality": 0}}"#);
    let _ = std::fs::write(at.with_extension("trial"), "");
    let _ = std::fs::write(at.with_extension("crash"), "a reason");
    let mut a = App::new(home.clone(), o, main);
    test("the next start knows the speed and the reason", a.speed && !at.with_extension("crash").exists() && wait(&mut a, 10.0, |a| a.grid.ready));
    wait(&mut a, 1.0, |_| false);
    shot(&a, "after");
    test(&format!("{first} opens again"), open(&mut a, &first));
    test("without the extras that it ended with", scene(&a).is_some_and(|s| s.show.chosen.look.extras == 0 && s.show.chosen.look.quality == 0 && !s.note.is_empty()) && !at.with_extension("trial").exists());
    js(&a, "document.querySelector('[data-id=metalfx] button:last-child').click()");
    test("they are on trial once they are on again", wait(&mut a, 3.0, |_| at.with_extension("trial").exists()));
    drop(a);
    test("and that ends with the scene", !at.with_extension("trial").exists());
    let _ = std::fs::remove_dir_all(&home);
    well
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_our_scenes_in_the_systems_list() {
        let one = |provider: &str, data: &str| format!("<dict>\n<key>Configuration</key>\n<data>\n\t{data}\n</data>\n<key>Files</key>\n<array/>\n<key>Provider</key>\n<string>{provider}</string>\n</dict>");
        let list = format!("<plist><dict><key>AllSpacesAndDisplays</key><dict><key>Choices</key><array>{}</array></dict><key>x</key><array>{}{}</array></dict></plist>",
            one(PROVIDER, "cm9sbGluZy1kdW5lcw=="), one("com.apple.wallpaper.aerials", "cG9vbHJvb21z"), one(PROVIDER, ""));
        assert_eq!(chosen(&list).into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>(), ["rolling-dunes"]);
        assert!(chosen("").is_empty());
    }
}
