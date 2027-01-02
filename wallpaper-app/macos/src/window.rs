//! One scene in a window, with its controls. `play` has nothing but that, in a window or behind the icons on the desktop; app.rs has more.
use crate::{find, hour, panel::{News, Panel}, Options};
use objc2::{rc::{autoreleasepool, Retained}, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_quartz_core::CAMetalLayer;
use scenes_settings::{Chosen, Scene, SWITCHED};
use serde_json::Value;
use shell::{abi::{BAKED, GSR2, HDR, METALFX, RAYS}, player::{Files, Player}, window::Window};
use shell::controls::{By, Phase};
use std::time::Instant;

/// Just above the system's own wallpaper, and below the icons: kCGDesktopWindowLevel.
const DESKTOP: isize = i32::MIN as isize + 25;
/// The keys R, L, G, M and B, by their places on the keyboard, and the extras that they switch on and off.
const SWITCHES: [(u16, u32); 5] = [(15, RAYS), (37, BAKED), (5, GSR2), (46, METALFX), (11, HDR)];
/// A press that is shorter and moves less than this, in seconds and points, is a click.
const CLICK: (f64, f64) = (0.4, 9.0);
/// The places of the keys 1 to 9.
const DIGITS: [u16; 9] = [18, 19, 20, 21, 23, 22, 26, 28, 25];
/// The keys that move the visitor, by their places on the keyboard, as browsers name them.
fn name(code: u16) -> Option<&'static str> {
    Some(match code { 13 => "KeyW", 0 => "KeyA", 1 => "KeyS", 2 => "KeyD", 14 => "KeyE", 12 => "KeyQ", 123 => "ArrowLeft", 124 => "ArrowRight", 125 => "ArrowDown", 126 => "ArrowUp", _ => return None })
}

pub fn play(scene: Scene, o: &Options) -> bool {
    let Some(main) = MainThreadMarker::new() else { return false };
    let app = NSApplication::sharedApplication(main);
    app.setActivationPolicy(if o.desktop { NSApplicationActivationPolicy::Accessory } else { NSApplicationActivationPolicy::Regular });
    app.finishLaunching();
    let [w, h] = o.size.unwrap_or([1280, 800]).map(f64::from);
    let frame = NSScreen::mainScreen(main).map(|s| s.frame()).filter(|_| o.desktop).unwrap_or(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h)));
    let window = window(main, frame, if o.desktop { NSWindowStyleMask::Borderless } else { FRAMED });
    if o.desktop {
        window.setLevel(DESKTOP);
        window.setIgnoresMouseEvents(true);
        window.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
        window.orderFrontRegardless();
    } else {
        window.center();
        front(&app, &window);
    }
    let chosen = o.chosen(&scene);
    let name = scene.name.clone();
    window.setTitle(&NSString::from_str(&name));
    let state = (!o.desktop && !o.bare).then(|| chosen.state(&scene));
    let Some(mut show) = Show::new(scene, chosen, Files::default(), state.as_ref(), !o.desktop, &window, main) else { return false };
    show.player.watch(true);
    let (start, mut told) = (Instant::now(), Instant::now());
    loop {
        show.before();
        let mut end = !window.isVisible() && !window.isMiniaturized();
        events(&app, |e| {
            show.listen();
            if e.r#type() == NSEventType::KeyDown && e.modifierFlags().contains(NSEventModifierFlags::Command) { end |= [12, 13].contains(&e.keyCode()); } // Q and W
            if show.event(e) { app.sendEvent(e); }
            end |= show.leave;
            !end
        });
        show.listen();
        show.tell(show.chosen.state(&show.scene));
        if told.elapsed().as_secs_f32() >= 2.0 {
            told = Instant::now();
            let s = show.player.speed();
            let line = format!("{:.0} fps, longest {:.0} ms, gpu {:.1} ms, cpu {:.1} ms, {}x{}{}", s.fps, s.longest, s.gpu, s.cpu, s.width, s.height, show.with());
            window.setTitle(&NSString::from_str(&format!("{name}: {line}")));
            show.run(&format!("controls.info('speed', '{line}')"));
            println!("{line}");
        }
        if end || o.seconds.is_some_and(|s| start.elapsed().as_secs_f32() >= s) { break; }
    }
    show.well
}

pub const FRAMED: NSWindowStyleMask = NSWindowStyleMask(NSWindowStyleMask::Titled.0 | NSWindowStyleMask::Closable.0 | NSWindowStyleMask::Miniaturizable.0 | NSWindowStyleMask::Resizable.0);
pub fn window(main: MainThreadMarker, frame: NSRect, style: NSWindowStyleMask) -> Retained<NSWindow> {
    // Safety: it stays for as long as somebody has it, also once it is closed.
    unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(main), frame, style, NSBackingStoreType::Buffered, false);
        window.setReleasedWhenClosed(false);
        window
    }
}
pub fn front(app: &NSApplication, window: &NSWindow) {
    window.makeKeyAndOrderFront(None);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
}
/// Waits a tenth of a second, and hands over what happens meanwhile, until there is a false.
pub fn events(app: &NSApplication, mut each: impl FnMut(&NSEvent) -> bool) {
    autoreleasepool(|_| {
        let until = NSDate::dateWithTimeIntervalSinceNow(0.1);
        // Safety: a constant of the system.
        while let Some(e) = app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) { if !each(&e) { break; } }
    });
}

/// A scene that plays in a window, until this is dropped.
pub struct Show {
    pub scene: Scene,
    pub chosen: Chosen,
    told: Chosen,
    panel: Option<Panel>,
    pub player: Player,
    picture: Retained<NSView>,
    layer: Retained<CAMetalLayer>,
    view: Retained<NSView>,
    window: Retained<NSWindow>,
    size: [u32; 2],
    /// Frames a second that the screen can show, and how many times brighter than white it can be.
    fastest: f32,
    headroom: f32,
    asked: bool,
    front: bool,
    /// The button went down on the controls; or on the scene, where and when; and when the mouse was last seen there.
    theirs: bool,
    pressed: Option<(f64, f64, f64)>,
    moved: Instant,
    problem: Option<String>,
    /// Nothing has gone wrong so far.
    pub well: bool,
    /// Escape was pressed.
    pub leave: bool,
    /// What the controls ask for that is not about the scene: a word, and a number for what has been set.
    pub acts: Vec<(String, f32)>,
}
impl Show {
    /// `state`: how the controls stand, see Panel::new. None for no controls. `hands`: the mouse and the keys do something.
    pub fn new(scene: Scene, chosen: Chosen, files: Files, state: Option<&Value>, hands: bool, window: &Retained<NSWindow>, main: MainThreadMarker) -> Option<Self> {
        let view = window.contentView()?;
        // a view with a layer of its own must not have others in it, so the scene and the controls lie side by side in the window's
        let picture = NSView::initWithFrame(NSView::alloc(main), view.bounds());
        picture.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
        let layer = CAMetalLayer::new();
        picture.setLayer(Some(&layer));
        picture.setWantsLayer(true);
        view.addSubview(&picture);
        let panel = state.map(|s| Panel::new(&scene, s, &view, main));
        let player = Player::new(scene.library.to_string_lossy().into_owned(), scene.color, files);
        if hands && !scene.hands.is_empty() { player.control(false); window.setAcceptsMouseMovedEvents(true); }
        let fastest = fastest(window);
        chosen.tell(&player, None, fastest, hour());
        player.screen(fastest);
        Some(Show {
            told: chosen.clone(), window: window.clone(), scene, chosen, panel, player, picture, layer, view, fastest, size: [0, 0], headroom: 1.0, asked: false, front: false,
            theirs: false, pressed: None, moved: Instant::now(), problem: None, well: true, leave: false, acts: vec![],
        })
    }
    /// Looks at the window as it is now. The drawing thread rests while nobody can see it.
    pub fn before(&mut self) {
        let (points, scale) = (self.view.bounds().size, self.window.backingScaleFactor());
        let now = [points.width, points.height].map(|v| (v * scale).round() as u32);
        if now != self.size && !self.window.inLiveResize() {
            self.size = now;
            self.layer.setContentsScale(scale);
            self.player.window(Some(Window { raw: Retained::as_ptr(&self.layer) as *mut _, width: now[0], height: now[1], density: scale as f32 }));
        }
        let fastest = fastest(&self.window);
        if fastest != self.fastest { // on another screen
            self.fastest = fastest;
            self.player.screen(fastest);
            self.chosen.tell(&self.player, None, fastest, hour());
        }
        // nobody tells when keys are let go in another window
        let key = self.window.isKeyWindow();
        if !key && self.front { self.player.hands(|h| h.let_go()); }
        self.front = key;
        // it changes with how bright the screen is set, and grows only once a window asks for it
        self.headroom = self.window.screen().map_or(1.0, |s| s.maximumExtendedDynamicRangeColorComponentValue()) as f32;
        self.player.headroom(self.headroom);
        self.player.show(self.window.occlusionState().contains(NSWindowOcclusionState::Visible));
    }
    /// Does what the controls ask for. Also to be called while there is much going on, so that the scene follows a slider while it is held.
    pub fn listen(&mut self) {
        if let Some(p) = &mut self.panel {
            match p.news() {
                Ok(all) => for n in all {
                    match n {
                        News::Set(id, v) if id == "overlay" => self.acts.push((id, v)),
                        News::Set(id, v) => self.chosen.set(&self.scene, &id, v),
                        News::Aside => p.keyboard(&self.window, false),
                        News::Act(what) if what == "license" => { NSWorkspace::sharedWorkspace().openURL(&NSURL::fileURLWithPath(&NSString::from_str(&find("gsr2-license.txt").to_string_lossy()))); }
                        News::Act(what) => self.acts.push((what, 1.0)),
                    }
                },
                Err(why) => { eprintln!("{why} The keys still work."); self.panel = None; }
            }
        }
        // The scene is made again for other extras, which takes some seconds the first time
        if self.chosen != self.told { self.chosen.tell(&self.player, Some(&self.told), self.fastest, hour()); self.told = self.chosen.clone(); }
    }
    /// Shows the controls how everything stands, and tells of what goes wrong.
    pub fn tell(&mut self, state: Value) {
        if let Some(can) = self.player.extras().filter(|_| !self.asked) {
            self.asked = true;
            for (.., why) in SWITCHED.iter().filter(|(extra, ..)| self.chosen.look.extras & !can & extra != 0) { eprintln!("{why}"); }
            self.chosen.can(can);
        }
        if let Some(p) = &mut self.panel { p.show(state); }
        let problem = self.player.problem();
        if problem != self.problem { if let Some(p) = &problem { eprintln!("{p}"); self.well = false; } self.problem = problem; }
    }
    pub fn run(&self, script: &str) { if let Some(p) = &self.panel { p.run(script); } }
    /// The page with the controls, and whether it is there.
    pub fn page(&self) -> Option<&Retained<NSView>> { self.panel.as_ref().map(|p| &p.web.view) }
    pub fn ready(&self) -> bool { self.panel.as_ref().is_some_and(|p| p.web.ready) }
    /// The extras that are on, in words.
    pub fn with(&self) -> String {
        let on = |extra| self.chosen.look.extras & extra != 0;
        let with: String = [(RAYS, ", rays"), (BAKED, ", baked light"), (GSR2, ", GSR 2"), (METALFX, ", MetalFX")].into_iter().filter(|(extra, _)| on(*extra)).map(|(_, name)| name).collect();
        if on(HDR) { format!("{with}, HDR up to {:.1} times white", self.headroom) } else { with }
    }
    /// Something happened. True if the system is to have it, too.
    pub fn event(&mut self, e: &NSEvent) -> bool {
        let points = self.view.bounds().size;
        match e.r#type() {
            kind @ (NSEventType::KeyDown | NSEventType::KeyUp) => {
                let (code, first, down) = (e.keyCode(), kind == NSEventType::KeyDown && !e.isARepeat(), kind == NSEventType::KeyDown);
                if e.modifierFlags().contains(NSEventModifierFlags::Command) { return true; }
                if let Some(p) = self.panel.as_ref().filter(|p| p.takes(code, &self.window)) {
                    if code == 48 { p.keyboard(&self.window, true); }
                    return true;
                }
                if let Some(name) = name(code) { self.player.hands(|h| h.key(name, down)); }
                if !first { return false; }
                match code {
                    53 => match &self.panel { Some(p) if !p.aside => p.toggle(&self.window), _ => self.leave = true }, // Escape
                    4 => if let Some(p) = &self.panel { p.toggle(&self.window) }, // H
                    49 => drop(self.player.hands(|h| h.pause = !h.pause)), // Space
                    3 => self.window.toggleFullScreen(None),
                    _ => {}
                }
                for (_, extra) in SWITCHES.iter().filter(|(key, _)| *key == code) { self.chosen.switch(&self.scene, *extra, self.chosen.look.extras & extra == 0); }
                // 1 to 9: the first setting that is a choice, which is the place or the view in most scenes
                if let (Some(n), Some(i)) = (DIGITS.iter().position(|d| *d == code), self.scene.settings.iter().position(|s| s.choices > 0)) {
                    if n < self.scene.settings[i].choices { self.chosen.look.settings[i] = n as f32; }
                }
                return false;
            }
            NSEventType::FlagsChanged => {
                let on = e.modifierFlags().contains(NSEventModifierFlags::Shift);
                self.player.hands(|h| h.key("ShiftLeft", on));
            }
            NSEventType::ScrollWheel | NSEventType::Magnify if self.panel.as_ref().is_some_and(|p| { let at = place(&self.view, e); p.on(at.x, at.y) }) => {}
            NSEventType::ScrollWheel => {
                // a trackpad counts in points, a wheel in lines
                let down = -e.scrollingDeltaY() * if e.hasPreciseScrollingDeltas() { 1.0 } else { 16.0 };
                self.player.hands(|h| h.wheel(down as f32));
            }
            NSEventType::Magnify => { self.player.hands(|h| h.pinch(1.0 + e.magnification() as f32)); }
            kind @ (NSEventType::LeftMouseDown | NSEventType::LeftMouseDragged | NSEventType::LeftMouseUp | NSEventType::RightMouseDown | NSEventType::RightMouseDragged | NSEventType::RightMouseUp | NSEventType::MouseMoved) => {
                let NSPoint { x, y } = place(&self.view, e);
                let inside = x >= 0.0 && y >= 0.0 && x < points.width && y < points.height;
                let phase = match kind { NSEventType::LeftMouseDown | NSEventType::RightMouseDown => Phase::Down, NSEventType::LeftMouseUp | NSEventType::RightMouseUp => Phase::Up, _ => Phase::Move };
                let right = matches!(kind, NSEventType::RightMouseDown | NSEventType::RightMouseDragged | NSEventType::RightMouseUp);
                let over = self.panel.as_ref().is_some_and(|p| p.on(x, y));
                if phase == Phase::Down { self.theirs = over; }
                // what begins on the controls stays theirs
                if if kind == NSEventType::MouseMoved { over } else { self.theirs } { return true; }
                if let Some(p) = &self.panel {
                    match kind {
                        NSEventType::LeftMouseDown if inside => { p.keyboard(&self.window, false); self.pressed = Some((x, y, e.timestamp())); }
                        NSEventType::LeftMouseUp => if self.pressed.take().is_some_and(|(a, b, t)| e.timestamp() - t < CLICK.0 && (x - a).hypot(y - b) < CLICK.1) { p.run("controls.tapped()"); },
                        // the way back to the controls fades, and comes again
                        NSEventType::MouseMoved if p.aside && self.moved.elapsed().as_secs_f32() > 1.0 => { self.moved = Instant::now(); p.run("dispatchEvent(new Event('pointermove'))"); }
                        _ => {}
                    }
                }
                let by_hand = self.player.hands(|h| {
                    h.resize(points.width as f32, points.height as f32);
                    let at = [x as f32, y as f32];
                    if kind == NSEventType::MouseMoved { if inside { h.hover(at); } }
                    // the title bar is for moving the window
                    else if phase != Phase::Down || inside { h.finger(right as u32, if right { By::OtherButton } else { By::Mouse }, phase, at, e.timestamp() * 1e3); }
                });
                if by_hand.is_none() && !right && kind != NSEventType::MouseMoved {
                    self.player.touch((x / points.width).clamp(0.0, 1.0) as f32, (y / points.height).clamp(0.0, 1.0) as f32, phase != Phase::Up && y >= 0.0);
                }
            }
            _ => {}
        }
        true
    }
}
impl Drop for Show { fn drop(&mut self) { self.player.window(None); self.picture.removeFromSuperview(); } }

fn fastest(window: &NSWindow) -> f32 { window.screen().map_or(60, |s| s.maximumFramesPerSecond()).max(1) as f32 }

/// Where the mouse is, counted from the upper left.
fn place(view: &NSView, e: &NSEvent) -> NSPoint {
    let at = view.convertPoint_fromView(e.locationInWindow(), None);
    NSPoint::new(at.x, view.bounds().size.height - at.y)
}
