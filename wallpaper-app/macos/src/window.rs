//! One scene in a window, or behind the icons on the desktop.
use crate::{files, folder, panel::{Chosen, News, Panel, EXTRAS}, Options, Scene};
use objc2::{rc::{autoreleasepool, Retained}, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_quartz_core::CAMetalLayer;
use shell::{abi::{BAKED, GSR2, HDR, METALFX, RAYS}, player::Player, window::Window};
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

pub fn play(scene: &Scene, o: &Options) -> bool {
    let Some(main) = MainThreadMarker::new() else { return false };
    let app = NSApplication::sharedApplication(main);
    app.setActivationPolicy(if o.desktop { NSApplicationActivationPolicy::Accessory } else { NSApplicationActivationPolicy::Regular });
    app.finishLaunching();

    let [w, h] = o.size.unwrap_or([1280, 800]).map(f64::from);
    let screen = NSScreen::mainScreen(main);
    let fastest = screen.as_ref().map_or(60, |s| s.maximumFramesPerSecond()) as f32;
    let frame = screen.map(|s| s.frame()).filter(|_| o.desktop).unwrap_or(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h)));
    let style = if o.desktop { NSWindowStyleMask::Borderless } else { NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable | NSWindowStyleMask::Resizable };
    let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(main), frame, style, NSBackingStoreType::Buffered, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str(&scene.name));
    let Some(view) = window.contentView() else { return false };
    // a view with a layer of its own must not have others in it, so the scene and the controls lie side by side in the window's
    let picture = NSView::initWithFrame(NSView::alloc(main), view.bounds());
    picture.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable);
    let layer = CAMetalLayer::new();
    picture.setLayer(Some(&layer));
    picture.setWantsLayer(true);
    view.addSubview(&picture);
    if o.desktop {
        window.setLevel(DESKTOP);
        window.setIgnoresMouseEvents(true);
        window.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
        window.orderFrontRegardless();
    } else {
        window.center();
        window.makeKeyAndOrderFront(None);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }

    let mut chosen = Chosen::new(scene, o);
    let mut told_chosen = chosen.clone();
    let mut panel = (!o.desktop && !o.bare).then(|| Panel::new(scene, &chosen, &view, main));
    let player = Player::new(scene.library(), scene.color, files());
    chosen.tell(&player, None, fastest);
    player.screen(fastest);
    if !o.desktop && !scene.hands.is_empty() { player.control(false); window.setAcceptsMouseMovedEvents(true); }
    player.watch(true);
    let (start, mut told, mut size, mut told_problem) = (Instant::now(), Instant::now(), [0, 0], None);
    let (mut well, mut asked, mut front) = (true, false, false);
    // the button went down on the controls; or on the scene, where and when; and when the mouse was last seen there
    let (mut theirs, mut pressed, mut moved) = (false, None, Instant::now());
    loop {
        // the window as it is now; the drawing thread rests while nobody can see it
        let (points, scale) = (view.bounds().size, window.backingScaleFactor());
        let now = [points.width, points.height].map(|v| (v * scale).round() as u32);
        if now != size && !window.inLiveResize() {
            size = now;
            layer.setContentsScale(scale);
            player.window(Some(Window { raw: Retained::as_ptr(&layer) as *mut _, width: size[0], height: size[1], density: scale as f32 }));
        }
        // nobody tells when keys are let go in another window
        if !window.isKeyWindow() && std::mem::take(&mut front) { player.hands(|h| h.let_go()); }
        front |= window.isKeyWindow();
        // it changes with how bright the screen is set, and grows only once a window asks for it
        let headroom = window.screen().map_or(1.0, |s| s.maximumExtendedDynamicRangeColorComponentValue()) as f32;
        player.headroom(headroom);
        player.show(window.occlusionState().contains(NSWindowOcclusionState::Visible));

        let mut end = !window.isVisible() && !window.isMiniaturized();
        autoreleasepool(|_| {
            let until = NSDate::dateWithTimeIntervalSinceNow(0.1);
            // Safety: a constant of the system.
            while let Some(e) = app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) {
                // here, and not only once nothing happens any more, so that the scene follows a slider while it is held
                listen(&mut panel, &mut chosen, scene, &window);
                if chosen != told_chosen { chosen.tell(&player, Some(&told_chosen), fastest); told_chosen = chosen.clone(); }
                match e.r#type() {
                    kind @ (NSEventType::KeyDown | NSEventType::KeyUp) => {
                        let (code, first, down) = (e.keyCode(), kind == NSEventType::KeyDown && !e.isARepeat(), kind == NSEventType::KeyDown);
                        if e.modifierFlags().contains(NSEventModifierFlags::Command) {
                            end |= down && [12, 13].contains(&code); // Q and W
                            continue;
                        }
                        if let Some(p) = panel.as_ref().filter(|p| p.takes(code, &window)) {
                            if code == 48 { p.keyboard(&window, true); }
                            app.sendEvent(&e);
                            continue;
                        }
                        if let Some(name) = name(code) { player.hands(|h| h.key(name, down)); }
                        if !first { continue; }
                        match code {
                            53 => match &panel { Some(p) if !p.aside => p.toggle(&window), _ => end = true }, // Escape
                            4 => if let Some(p) = &panel { p.toggle(&window) }, // H
                            49 => drop(player.hands(|h| h.pause = !h.pause)), // Space
                            3 => window.toggleFullScreen(None),
                            _ => {}
                        }
                        for (_, extra) in SWITCHES.iter().filter(|(key, _)| *key == code) { chosen.switch(scene, *extra, chosen.look.extras & extra == 0); }
                        // 1 to 9: the first setting that is a choice, which is the place or the view in most scenes
                        if let (Some(n), Some(i)) = (DIGITS.iter().position(|d| *d == code), scene.settings.iter().position(|s| s.choices > 0)) {
                            if n < scene.settings[i].choices { chosen.look.settings[i] = n as f32; }
                        }
                        continue;
                    }
                    NSEventType::FlagsChanged => {
                        let on = e.modifierFlags().contains(NSEventModifierFlags::Shift);
                        player.hands(|h| h.key("ShiftLeft", on));
                    }
                    NSEventType::ScrollWheel | NSEventType::Magnify if panel.as_ref().is_some_and(|p| { let at = place(&view, &e); p.on(at.x, at.y) }) => {}
                    NSEventType::ScrollWheel => {
                        // a trackpad counts in points, a wheel in lines
                        let down = -e.scrollingDeltaY() * if e.hasPreciseScrollingDeltas() { 1.0 } else { 16.0 };
                        player.hands(|h| h.wheel(down as f32));
                    }
                    NSEventType::Magnify => { player.hands(|h| h.pinch(1.0 + e.magnification() as f32)); }
                    kind @ (NSEventType::LeftMouseDown | NSEventType::LeftMouseDragged | NSEventType::LeftMouseUp | NSEventType::RightMouseDown | NSEventType::RightMouseDragged | NSEventType::RightMouseUp | NSEventType::MouseMoved) => {
                        let NSPoint { x, y } = place(&view, &e);
                        let inside = x >= 0.0 && y >= 0.0 && x < points.width && y < points.height;
                        let phase = match kind { NSEventType::LeftMouseDown | NSEventType::RightMouseDown => Phase::Down, NSEventType::LeftMouseUp | NSEventType::RightMouseUp => Phase::Up, _ => Phase::Move };
                        let right = matches!(kind, NSEventType::RightMouseDown | NSEventType::RightMouseDragged | NSEventType::RightMouseUp);
                        let over = panel.as_ref().is_some_and(|p| p.on(x, y));
                        if phase == Phase::Down { theirs = over; }
                        // what begins on the controls stays theirs
                        if if kind == NSEventType::MouseMoved { over } else { theirs } { app.sendEvent(&e); continue; }
                        if let Some(p) = &panel {
                            match kind {
                                NSEventType::LeftMouseDown if inside => { p.keyboard(&window, false); pressed = Some((x, y, e.timestamp())); }
                                NSEventType::LeftMouseUp => if pressed.take().is_some_and(|(a, b, t)| e.timestamp() - t < CLICK.0 && (x - a).hypot(y - b) < CLICK.1) { p.run("controls.tapped()"); },
                                // the way back to the controls fades, and comes again
                                NSEventType::MouseMoved if p.aside && moved.elapsed().as_secs_f32() > 1.0 => { moved = Instant::now(); p.run("dispatchEvent(new Event('pointermove'))"); }
                                _ => {}
                            }
                        }
                        let by_hand = player.hands(|h| {
                            h.resize(points.width as f32, points.height as f32);
                            let at = [x as f32, y as f32];
                            if kind == NSEventType::MouseMoved { if inside { h.hover(at); } }
                            // the title bar is for moving the window
                            else if phase != Phase::Down || inside { h.finger(right as u32, if right { By::OtherButton } else { By::Mouse }, phase, at, e.timestamp() * 1e3); }
                        });
                        if by_hand.is_none() && !right && kind != NSEventType::MouseMoved {
                            player.touch((x / points.width).clamp(0.0, 1.0) as f32, (y / points.height).clamp(0.0, 1.0) as f32, phase != Phase::Up && y >= 0.0);
                        }
                    }
                    _ => {}
                }
                app.sendEvent(&e);
                if end { break; }
            }
        });
        listen(&mut panel, &mut chosen, scene, &window);

        if let Some(can) = player.extras().filter(|_| !asked) {
            asked = true;
            for (.., why) in EXTRAS.iter().filter(|(extra, ..)| chosen.look.extras & !can & extra != 0) { eprintln!("{why}"); }
            chosen.can(can);
        }
        // The scene is made again for other extras, which takes some seconds the first time
        if chosen != told_chosen { chosen.tell(&player, Some(&told_chosen), fastest); told_chosen = chosen.clone(); }
        if let Some(p) = &mut panel { p.show(chosen.state(scene)); }

        let problem = player.problem();
        if problem != told_problem { if let Some(p) = &problem { eprintln!("{p}"); well = false; } told_problem = problem; }
        if told.elapsed().as_secs_f32() >= 2.0 {
            told = Instant::now();
            let s = player.speed();
            let with: String = [(RAYS, ", rays"), (BAKED, ", baked light"), (GSR2, ", GSR 2"), (METALFX, ", MetalFX")].into_iter().filter(|(extra, _)| chosen.look.extras & extra != 0).map(|(_, name)| name).collect();
            let with = if chosen.look.extras & HDR != 0 { format!("{with}, HDR up to {headroom:.1} times white") } else { with };
            let line = format!("{:.0} fps, longest {:.0} ms, gpu {:.1} ms, cpu {:.1} ms, {}x{}{with}", s.fps, s.longest, s.gpu, s.cpu, s.width, s.height);
            window.setTitle(&NSString::from_str(&format!("{}: {line}", scene.name)));
            if let Some(p) = &panel { p.run(&format!("controls.info('speed', '{line}')")); }
            println!("{line}");
        }
        if end || o.seconds.is_some_and(|s| start.elapsed().as_secs_f32() >= s) { break; }
    }
    drop(player); // lets go of the layer
    well
}

/// Does what the controls ask for.
fn listen(panel: &mut Option<Panel>, chosen: &mut Chosen, scene: &Scene, window: &NSWindow) {
    let Some(p) = panel else { return };
    match p.news() {
        Ok(all) => for n in all {
            match n {
                News::Set(id, v) => chosen.set(scene, &id, v),
                News::Aside => p.keyboard(window, false),
                News::Act(what) => if what == "license" {
                    let file = folder().join("gsr2-license.txt");
                    NSWorkspace::sharedWorkspace().openURL(&NSURL::fileURLWithPath(&NSString::from_str(&file.to_string_lossy())));
                },
            }
        },
        Err(why) => { eprintln!("{why} The keys still work."); *panel = None; }
    }
}

/// Where the mouse is, counted from the upper left.
fn place(view: &NSView, e: &NSEvent) -> NSPoint {
    let at = view.convertPoint_fromView(e.locationInWindow(), None);
    NSPoint::new(at.x, view.bounds().size.height - at.y)
}
