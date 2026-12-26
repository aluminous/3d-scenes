//! One scene in a window, or behind the icons on the desktop.
use crate::{files, Options, Scene};
use objc2::{rc::{autoreleasepool, Retained}, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::CAMetalLayer;
use shell::{abi::{GSR2, RAYS}, bench::NO_RAYS, player::{Look, Player}, window::Window};
use std::time::Instant;

/// Just above the system's own wallpaper, and below the icons: kCGDesktopWindowLevel.
const DESKTOP: isize = i32::MIN as isize + 25;
/// The switches: which extra, its key, its name in the title bar, and what to say where it can't be had.
const SWITCHES: [(u32, &str, &str, &str); 2] = [(RAYS, "r", "Ray tracing", NO_RAYS), (GSR2, "g", "GSR 2", "GSR 2 is not to be had.")];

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
    let layer = CAMetalLayer::new();
    view.setLayer(Some(&layer));
    view.setWantsLayer(true);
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

    let switches = if o.desktop { vec![] } else { switches(&window, scene.extras, o.extras, main) };
    let player = Player::new(scene.library(), scene.color, files());
    let mut look = Look { quality: o.quality.unwrap_or(2), fps: o.fps.unwrap_or(fastest), settings: o.settings(scene), extras: o.extras };
    player.look(look);
    match o.hour { Some(h) => player.clock(h, 0.0), None => player.clock(hour(), 1.0 / 3600.0) }
    player.watch(true);
    let (start, mut told, mut size, mut told_problem) = (Instant::now(), Instant::now(), [0, 0], None);
    let (mut well, mut asked) = (true, false);
    loop {
        // the window as it is now; the drawing thread rests while nobody can see it
        let (points, scale) = (view.bounds().size, window.backingScaleFactor());
        let now = [points.width, points.height].map(|v| (v * scale).round() as u32);
        if now != size && !window.inLiveResize() {
            size = now;
            layer.setContentsScale(scale);
            player.window(Some(Window { raw: Retained::as_ptr(&layer) as *mut _, width: size[0], height: size[1], density: scale as f32 }));
        }
        player.show(window.occlusionState().contains(NSWindowOcclusionState::Visible));

        let mut end = !window.isVisible() && !window.isMiniaturized();
        autoreleasepool(|_| {
            let until = NSDate::dateWithTimeIntervalSinceNow(0.1);
            // Safety: a constant of the system.
            while let Some(e) = app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), unsafe { NSDefaultRunLoopMode }, true) {
                match e.r#type() {
                    NSEventType::KeyDown => {
                        let key = e.charactersIgnoringModifiers().map_or(String::new(), |c| c.to_string());
                        end |= matches!(key.as_str(), "q" | "\u{1b}");
                        for (.., b) in switches.iter().filter(|((_, k, ..), b)| *k == key && b.isEnabled() && !e.isARepeat()) { b.setState(1 - b.state()); }
                        continue;
                    }
                    kind @ (NSEventType::LeftMouseDown | NSEventType::LeftMouseDragged | NSEventType::LeftMouseUp) => {
                        let at = view.convertPoint_fromView(e.locationInWindow(), None);
                        let (x, y) = (at.x / points.width, 1.0 - at.y / points.height);
                        player.touch(x.clamp(0.0, 1.0) as f32, y.clamp(0.0, 1.0) as f32, kind != NSEventType::LeftMouseUp && y >= 0.0);
                    }
                    _ => {}
                }
                app.sendEvent(&e);
                if end { break; }
            }
        });

        // the switches say what to draw. The scene is made again for it, which takes some seconds the first time
        if !switches.is_empty() {
            let extras = switches.iter().filter(|(_, b)| b.state() == NSControlStateValueOn).map(|((extra, ..), _)| extra).sum();
            if extras != look.extras { look.extras = extras; player.look(look); }
        }
        if let Some(can) = player.extras().filter(|_| !asked) {
            asked = true;
            for (_, _, _, why) in SWITCHES.iter().filter(|(extra, ..)| look.extras & !can & extra != 0) { eprintln!("{why}"); }
            for ((.., why), b) in switches.iter().filter(|((extra, ..), _)| can & extra == 0) { b.setState(NSControlStateValueOff); b.setEnabled(false); b.setToolTip(Some(&NSString::from_str(why))); }
        }

        let problem = player.problem();
        if problem != told_problem { if let Some(p) = &problem { eprintln!("{p}"); well = false; } told_problem = problem; }
        if told.elapsed().as_secs_f32() >= 2.0 {
            told = Instant::now();
            let s = player.speed();
            let with: String = [(RAYS, ", rays"), (GSR2, ", GSR 2")].into_iter().filter(|(extra, _)| look.extras & extra != 0).map(|(_, name)| name).collect();
            let line = format!("{:.0} fps, longest {:.0} ms, gpu {:.1} ms, cpu {:.1} ms, {}x{}{with}", s.fps, s.longest, s.gpu, s.cpu, s.width, s.height);
            window.setTitle(&NSString::from_str(&format!("{}: {line}", scene.name)));
            println!("{line}");
        }
        if end || o.seconds.is_some_and(|s| start.elapsed().as_secs_f32() >= s) { break; }
    }
    drop(player); // lets go of the layer
    well
}

/// A box to tick at the right end of the title bar for each extra that the scene can do. Nothing is called on a click: the loop looks at them.
fn switches(window: &NSWindow, can: u32, on: u32, main: MainThreadMarker) -> Vec<((u32, &'static str, &'static str, &'static str), Retained<NSButton>)> {
    let all: Vec<_> = SWITCHES.into_iter().filter(|(extra, ..)| can & extra != 0).map(|s| {
        // Safety: there is nobody to call.
        let b = unsafe { NSButton::checkboxWithTitle_target_action(&NSString::from_str(s.2), None, None, main) };
        b.setState(if on & s.0 != 0 { NSControlStateValueOn } else { NSControlStateValueOff });
        b.setRefusesFirstResponder(true); // keys are for the loop
        b.sizeToFit();
        (s, b)
    }).collect();
    if all.is_empty() { return all; }
    // the row has its size before anything is in it, or the boxes move along when it grows
    let (high, gap) = (28.0, 12.0);
    let wide = all.iter().map(|(_, b)| b.frame().size.width + gap).sum();
    let (row, mut x) = (NSView::initWithFrame(NSView::alloc(main), NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(wide, high))), 0.0);
    for (_, b) in &all {
        let size = b.frame().size;
        b.setFrameOrigin(NSPoint::new(x, ((high - size.height) / 2.0).round()));
        b.setAutoresizingMask(NSAutoresizingMaskOptions::ViewMinYMargin | NSAutoresizingMaskOptions::ViewMaxYMargin);
        row.addSubview(b);
        x += size.width + gap;
    }
    let bar = NSTitlebarAccessoryViewController::new(main);
    bar.setView(&row);
    bar.setLayoutAttribute(NSLayoutAttribute::Trailing);
    window.addTitlebarAccessoryViewController(&bar);
    all
}

/// The time of day here.
fn hour() -> f32 {
    use objc2_foundation::{NSCalendar, NSCalendarUnit};
    let c = NSCalendar::currentCalendar().components_fromDate(NSCalendarUnit::Hour | NSCalendarUnit::Minute, &NSDate::now());
    c.hour() as f32 + c.minute() as f32 / 60.0
}
