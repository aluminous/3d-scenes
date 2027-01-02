//! The drawing thread against a pretend scene that checks the rules written at `Api`, and against the real test scene.
use shell::{abi::*, bench::*, player::*, window::Window};
use std::ffi::{c_char, c_void};
use std::sync::{atomic::{AtomicU32, AtomicU64, Ordering::SeqCst}, Mutex, MutexGuard};
use std::time::{Duration, Instant};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
static OPEN: AtomicU32 = AtomicU32::new(0);
static LOADS: AtomicU32 = AtomicU32::new(0);
static LEFT: AtomicU32 = AtomicU32::new(0); // whether a scene has left something for the next
static TAKEN: AtomicU32 = AtomicU32::new(0); // how often one went on with that
static COVERS: AtomicU32 = AtomicU32::new(0);
static LOAD_MS: AtomicU64 = AtomicU64::new(0);
static BAD: AtomicU32 = AtomicU32::new(0); // whether loading fails
static ATTACHED: AtomicU32 = AtomicU32::new(0); // the width of the window in use
static ALSO: AtomicU32 = AtomicU32::new(0); // the widths of all further windows
static ANSWER: AtomicU32 = AtomicU32::new(DRAWN);
static BUSY: AtomicU32 = AtomicU32::new(0); // whether it leaves out every frame
static FRAME_MS: AtomicU64 = AtomicU64::new(0);
static EXTRAS: AtomicU32 = AtomicU32::new(0); // that the scene was opened with
static STILL: AtomicU32 = AtomicU32::new(0); // frames with no time passed
static COVER: AtomicU32 = AtomicU32::new(0); // pixels of the picture shown while it loads
static WATCHED: AtomicU32 = AtomicU32::new(0);
static ASKED: AtomicU32 = AtomicU32::new(0); // frames since the last wait
static SEEN: Mutex<Option<Input>> = Mutex::new(None);
static BROKEN: Mutex<Option<&str>> = Mutex::new(None);

fn rule(ok: bool, text: &'static str) { if !ok { *BROKEN.lock().unwrap() = Some(text); } }
unsafe extern "C" fn open(_: *const c_char, _: *const c_char, extras: u32) -> *mut c_void { rule(OPEN.fetch_add(1, SeqCst) == 0, "opened twice"); EXTRAS.store(extras, SeqCst); 8 as _ }
unsafe extern "C" fn cover(_: *mut c_void, _: *mut c_void, _: u32, _: u32, _: *const f32, rgba: *const u8, w: u32, h: u32) { COVERS.fetch_add(1, SeqCst); COVER.store(if rgba.is_null() { 0 } else { w * h }, SeqCst) }
unsafe extern "C" fn load(_: *mut c_void, _: u32, i: *const Input) -> bool {
    rule((*i).extras == EXTRAS.load(SeqCst), "loaded with other extras");
    rule(ATTACHED.load(SeqCst) == 0, "loading with a window");
    TAKEN.fetch_add(LEFT.swap(0, SeqCst), SeqCst);
    LOADS.fetch_add(1, SeqCst);
    std::thread::sleep(Duration::from_millis(LOAD_MS.load(SeqCst)));
    BAD.load(SeqCst) == 0
}
unsafe extern "C" fn attach(_: *mut c_void, _: *mut c_void, w: u32, _: u32, _: f32, _: u32) -> bool { rule(ATTACHED.swap(w, SeqCst) == 0, "attached twice"); true }
unsafe extern "C" fn also(_: *mut c_void, _: *mut c_void, w: u32, _: u32) -> bool { rule(ATTACHED.load(SeqCst) != 0, "a further window without a first"); ALSO.fetch_add(w, SeqCst); true }
unsafe extern "C" fn detach(_: *mut c_void) { rule(ATTACHED.swap(0, SeqCst) != 0, "detached twice"); ALSO.store(0, SeqCst) }
unsafe extern "C" fn frame(_: *mut c_void, i: *const Input) -> u32 {
    rule(ATTACHED.load(SeqCst) != 0, "drew without a window");
    if (*i).extras != EXTRAS.load(SeqCst) { return RENEW; }
    *SEEN.lock().unwrap() = Some(*i);
    ASKED.fetch_add(1, SeqCst);
    if (*i).dt == 0.0 { STILL.fetch_add(1, SeqCst); }
    std::thread::sleep(Duration::from_millis(FRAME_MS.load(SeqCst)));
    if BUSY.load(SeqCst) != 0 { return SKIPPED; }
    ANSWER.swap(DRAWN, SeqCst)
}
unsafe extern "C" fn picture(_: *mut c_void, i: *const Input, _: u32, _: u32, _: *mut u8) -> bool { rule((*i).dt > 0.0, "a picture to keep must not jump"); true }
unsafe extern "C" fn leave(_: *mut c_void) { rule(ATTACHED.load(SeqCst) == 0, "left with a window"); LEFT.store(1, SeqCst) }
unsafe extern "C" fn close(_: *mut c_void) { rule(ATTACHED.load(SeqCst) == 0, "closed with a window"); OPEN.fetch_sub(1, SeqCst); }
unsafe extern "C" fn watch(_: *mut c_void, on: bool) { WATCHED.store(on as u32, SeqCst) }
unsafe extern "C" fn cost(_: *mut c_void, c: *mut Cost) { *c = Cost { cpu: 2.0, gpu: if WATCHED.load(SeqCst) == 1 { 5.0 } else { 0.0 }, width: ATTACHED.load(SeqCst), height: 100 } }
/// The pretend graphics chip needs 4 ms for each frame, and 10 more before anyone hears of it.
unsafe extern "C" fn wait_for_all(_: *mut c_void) { std::thread::sleep(Duration::from_millis(4 * ASKED.swap(0, SeqCst) as u64 + 10)) }
unsafe extern "C" fn extras(_: *mut c_void) -> u32 { RAYS }
unsafe extern "C" fn chip(_: *mut c_void, text: *mut c_char, size: usize) { let s = b"Pretend\0"; assert!(size >= s.len()); std::ptr::copy_nonoverlapping(s.as_ptr() as _, text, s.len()) }
unsafe extern "C" fn why(text: *mut c_char, size: usize) { let s = WHY.lock().unwrap(); assert!(size > s.len()); std::ptr::copy_nonoverlapping(s.as_ptr() as _, text, s.len()); *text.add(s.len()) = 0; }
static WHY: Mutex<&str> = Mutex::new("");
static PRETEND: Api = Api { abi: ABI, open, cover, load, attach, also, detach, frame, picture, leave, close, watch, cost, wait: wait_for_all, extras, chip, why };

fn begin(load_ms: u64) -> (MutexGuard<'static, ()>, Player) {
    let g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    LOADS.store(0, SeqCst);
    STILL.store(0, SeqCst);
    LOAD_MS.store(load_ms, SeqCst);
    BUSY.store(0, SeqCst);
    ANSWER.store(DRAWN, SeqCst); // a test that failed may have left another
    FRAME_MS.store(0, SeqCst);
    BAD.store(0, SeqCst);
    *BROKEN.lock().unwrap() = None;
    (g, Player::start([0.0; 3], Files::default(), || Ok(&PRETEND)))
}
fn end(p: Player) {
    drop(p);
    assert_eq!(ATTACHED.load(SeqCst), 0, "the window is free at once");
    let t = Instant::now();
    while OPEN.load(SeqCst) != 0 && t.elapsed() < Duration::from_secs(2) { wait(5); }
    assert_eq!(*BROKEN.lock().unwrap(), None);
    assert_eq!((OPEN.load(SeqCst), ATTACHED.load(SeqCst)), (0, 0));
}
fn window(width: u32) -> Option<Window> { Some(Window { raw: std::ptr::null_mut(), width, height: 100, density: 1.0 }) }
fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }
/// Until it is so. A busy computer may take a while, but not as long as the pause for a scene that keeps failing, which is 4 seconds or more.
fn until(it_is_so: impl Fn() -> bool) { let t = Instant::now(); while !it_is_so() { assert!(t.elapsed() < Duration::from_secs(3), "it did not come to that"); wait(5); } }

#[test]
fn draws_only_while_shown_and_at_the_asked_pace() {
    let (_g, p) = begin(0);
    p.window(window(50));
    wait(50);
    assert_eq!((p.frames(), LOADS.load(SeqCst)), (0, 0), "hidden");
    p.look(Look { fps: 60.0, ..Default::default() });
    p.show(true);
    wait(1000);
    let n = p.frames();
    assert!((50..=62).contains(&n), "{n} frames in a second at 60");
    p.show(false);
    wait(50);
    let n = p.frames();
    wait(300);
    assert_eq!(p.frames(), n, "hidden again");
    p.show(true);
    wait(50);
    assert!(SEEN.lock().unwrap().unwrap().dt < 0.05, "time spent hidden is not counted");
    assert_eq!(STILL.load(SeqCst), 2, "the first frame each time it is shown");
    end(p);
}
#[test]
fn a_home_screen_comes_to_life() {
    let (_g, p) = begin(0);
    p.window(window(50));
    p.show_as(true, false);
    wait(850);
    let n = p.frames();
    assert!((10..=17).contains(&n), "a still picture needs few frames: {n}");
    wait(400);
    let s = SEEN.lock().unwrap().unwrap();
    assert!(s.dt > 0.0 && s.dt < 0.02 && s.share == 1.0, "{s:?}");
    assert_eq!(STILL.load(SeqCst), 1, "only the first frame has no time in it");
    wait(2800);
    until(|| SEEN.lock().unwrap().unwrap().dt > 0.03); // a single frame may come a little early
    end(p);
}
#[test]
fn less_work_behind_the_drawer() {
    let (_g, p) = begin(0);
    p.look(Look { fps: 60.0, ..Default::default() });
    p.window(window(100));
    p.show(true);
    until(|| p.frames() > 5);
    p.cover(true);
    wait(400);
    let i = SEEN.lock().unwrap().unwrap();
    assert!((i.share, ATTACHED.load(SeqCst)) == (0.4, 100) && i.dt > 0.035, "as fast as ever, in the same window: {i:?}");
    let n = p.frames();
    wait(1000);
    assert!((17..=21).contains(&(p.frames() - n)), "{} frames", p.frames() - n);
    p.cover(false);
    wait(400);
    assert_eq!(SEEN.lock().unwrap().unwrap().share, 1.0, "all of it at once");
    assert_eq!((ATTACHED.load(SeqCst), STILL.load(SeqCst), LOADS.load(SeqCst)), (100, 1, 1), "it neither jumps nor loads");
    end(p);
}
#[test]
fn from_one_screen_to_another_it_may_jump() {
    let (_g, p) = begin(0);
    p.window(window(50));
    p.show(true);
    until(|| p.frames() > 5);
    p.show(false);
    p.window(window(60));
    p.show(true);
    until(|| ATTACHED.load(SeqCst) == 60 && STILL.load(SeqCst) == 2);
    assert_eq!(LOADS.load(SeqCst), 1);
    end(p);
}
#[test]
fn from_one_screen_to_another_it_can_go_on() {
    let (_g, p) = begin(0);
    p.window(window(50));
    p.show(true);
    until(|| p.frames() > 5);
    p.window(window(60)); // the other screen comes before this one goes
    until(|| ATTACHED.load(SeqCst) == 60);
    p.show(false); // or after
    wait(100);
    p.window(window(70));
    p.go_on();
    let n = p.frames();
    until(|| ATTACHED.load(SeqCst) == 70 && p.frames() > n + 3);
    assert_eq!(STILL.load(SeqCst), 1, "only the very first frame may jump");
    assert!(SEEN.lock().unwrap().unwrap().dt > 0.02, "at full speed");
    end(p);
}
#[test]
fn the_last_picture_is_shown_while_it_loads() {
    let base = std::env::temp_dir().join(format!("still_{}", std::process::id()));
    let (g, p) = begin(0);
    COVER.store(0, SeqCst);
    p.still(Some(base.clone()));
    p.look(Look { fps: 200.0, ..Default::default() });
    p.window(window(50));
    p.show(true);
    until(|| p.frames() > 100);
    assert_eq!(COVER.load(SeqCst), 0, "there is none yet");
    p.show(false);
    wait(100);
    p.trim();
    until(|| OPEN.load(SeqCst) == 0);
    p.show(true);
    until(|| COVER.load(SeqCst) == 50 * 100);
    end(p);
    drop(g);
    std::fs::remove_file(format!("{}_10.bin", base.display())).unwrap();
}
#[test]
fn a_window_can_go_while_the_scene_loads() {
    let (_g, p) = begin(600);
    p.show(true);
    p.window(window(50));
    wait(100);
    let t = Instant::now();
    p.window(None);
    assert!(t.elapsed() < Duration::from_millis(50), "{:?}", t.elapsed());
    p.window(window(70));
    wait(700);
    assert_eq!((ATTACHED.load(SeqCst), LOADS.load(SeqCst)), (70, 1));
    end(p);
}
#[test]
fn closing_does_not_wait_for_a_load() {
    let (_g, p) = begin(600);
    p.show(true);
    p.window(window(50));
    wait(100);
    let t = Instant::now();
    drop(p);
    assert!(t.elapsed() < Duration::from_millis(50), "{:?}", t.elapsed());
    while OPEN.load(SeqCst) != 0 { assert!(t.elapsed() < Duration::from_secs(2)); wait(5); }
    assert_eq!(*BROKEN.lock().unwrap(), None);
}
#[test]
fn windows_come_and_go() {
    let (_g, p) = begin(0);
    p.show(true);
    for i in 1..200 {
        p.window(window(i));
        if i % 3 == 0 { wait(3); }
        p.window(None);
        assert_eq!(ATTACHED.load(SeqCst), 0, "still in use after it was taken away");
    }
    p.window(window(90));
    p.look(Look { quality: 2, ..Default::default() });
    wait(100);
    assert_eq!((ATTACHED.load(SeqCst), LOADS.load(SeqCst)), (90, 1));
    end(p);
}
#[test]
fn a_lost_device_and_short_memory_load_it_again() {
    let (_g, p) = begin(0);
    p.show(true);
    p.window(window(50));
    until(|| p.frames() > 0);
    ANSWER.store(LOST, SeqCst);
    until(|| LOADS.load(SeqCst) == 2);
    for i in 3..6 { ANSWER.store(RENEW, SeqCst); until(|| LOADS.load(SeqCst) == i); } // made again at once for a new quality
    LOADS.store(2, SeqCst);
    for _ in 0..3 { ANSWER.store(LOST, SeqCst); wait(150); }
    assert_eq!(LOADS.load(SeqCst), 2, "one that keeps failing gets a pause");
    drop(p);
    while OPEN.load(SeqCst) != 0 { wait(5); }
    ANSWER.store(DRAWN, SeqCst);
    LOADS.store(1, SeqCst);
    let p = Player::start([0.0; 3], Files::default(), || Ok(&PRETEND));
    p.show(true);
    p.window(window(50));
    wait(100);
    p.trim();
    wait(50);
    assert_eq!((LOADS.load(SeqCst), OPEN.load(SeqCst)), (2, 1), "kept while shown");
    p.show(false);
    p.trim();
    wait(50);
    assert_eq!(OPEN.load(SeqCst), 0);
    p.show(true);
    wait(100);
    assert_eq!(LOADS.load(SeqCst), 3);
    end(p);
}
#[test]
fn a_scene_made_again_on_purpose_goes_on_where_it_was() {
    let (_g, p) = begin(0);
    let (taken, covers) = (TAKEN.load(SeqCst), COVERS.load(SeqCst));
    let so_far = || (LOADS.load(SeqCst), TAKEN.load(SeqCst) - taken, COVERS.load(SeqCst) - covers);
    p.show(true);
    p.window(window(50));
    until(|| p.frames() > 0);
    assert_eq!(so_far(), (1, 0, 1));
    p.look(Look { extras: RAYS, ..Default::default() });
    until(|| SEEN.lock().unwrap().is_some_and(|i| i.extras == RAYS));
    assert_eq!(so_far(), (2, 1, 1), "and the last picture stays");
    ANSWER.store(LOST, SeqCst);
    until(|| LOADS.load(SeqCst) == 3);
    assert_eq!(so_far(), (3, 1, 2), "what broke is not gone on with");
    end(p);
}
#[test]
fn a_loss_is_told_and_leaves_time_to_switch_an_extra_off() {
    let (_g, p) = begin(0);
    let plays = |loads: u32, extras: u32| until(|| LOADS.load(SeqCst) == loads && SEEN.lock().unwrap().is_some_and(|i| i.extras == extras));
    p.show(true);
    p.window(window(50));
    until(|| p.frames() > 0);
    ANSWER.store(RENEW, SeqCst);
    plays(2, 0);
    assert_eq!(p.loss(), None, "made again on purpose");
    p.look(Look { extras: RAYS, ..Default::default() });
    plays(3, RAYS);
    *WHY.lock().unwrap() = "The chip hangs";
    ANSWER.store(LOST, SeqCst);
    until(|| p.loss().as_deref() == Some("The chip hangs"));
    wait(1000);
    assert_eq!((p.loss(), LOADS.load(SeqCst)), (None, 3), "told once, and not tried again yet");
    p.look(Look::default());
    let t = Instant::now();
    plays(4, 0);
    assert!(t.elapsed() < Duration::from_millis(500), "without the extra it goes on at once");
    // the extra is switched off while a frame with it goes wrong
    p.look(Look { extras: RAYS, ..Default::default() });
    plays(5, RAYS);
    FRAME_MS.store(300, SeqCst);
    ASKED.store(0, SeqCst);
    until(|| ASKED.load(SeqCst) > 1);
    ANSWER.store(LOST, SeqCst);
    p.look(Look::default());
    FRAME_MS.store(0, SeqCst);
    plays(6, 0);
    *WHY.lock().unwrap() = "";
    assert_eq!(p.loss(), None, "nobody needs to know any more");
    end(p);
}
#[test]
fn an_extra_is_not_to_blame_if_nothing_works() {
    let (_g, p) = begin(0);
    let rays = Look { extras: RAYS, ..Default::default() };
    BAD.store(1, SeqCst);
    p.show(true);
    p.window(window(50));
    until(|| p.problem().is_some());
    p.look(rays);
    until(|| LOADS.load(SeqCst) == 2);
    wait(100);
    assert_eq!((p.frames(), p.loss()), (0, None), "it does not start without rays either");
    BAD.store(0, SeqCst);
    p.look(Look::default());
    until(|| p.frames() > 0);
    BAD.store(1, SeqCst);
    p.look(rays);
    until(|| p.loss().is_some());
    end(p);
}
#[test]
fn an_extra_makes_the_scene_again() {
    let (_g, p) = begin(0);
    assert_eq!(p.extras(), None, "nobody knows yet");
    p.show(true);
    p.window(window(50));
    until(|| p.frames() > 0);
    assert_eq!((p.extras(), EXTRAS.load(SeqCst), LOADS.load(SeqCst)), (Some(RAYS), 0, 1), "it can, but only if that is switched on");
    for (extras, loads) in [(RAYS, 2), (RAYS, 2), (0, 3)] {
        p.look(Look { extras, ..Default::default() });
        until(|| SEEN.lock().unwrap().is_some_and(|i| i.extras == extras));
        wait(100); // so that one time too many would show
        assert_eq!((EXTRAS.load(SeqCst), LOADS.load(SeqCst), SEEN.lock().unwrap().unwrap().extras), (extras, loads, extras));
    }
    end(p);
}
#[test]
fn inputs_arrive() {
    let (_g, p) = begin(0);
    p.show(true);
    p.clock(23.9999, 3600.0 / 3600.0);
    p.page(2.0);
    p.touch(0.25, 0.75, true);
    p.sense([0.5, 1.0, 0.0]);
    let mut settings = [0.0; MAX_SETTINGS];
    settings[3] = 7.0;
    p.look(Look { settings, ..Default::default() });
    p.window(window(50));
    wait(200);
    let i = SEEN.lock().unwrap().unwrap();
    assert!(i.hour < 1.0, "{}", i.hour);
    assert_eq!((i.page, i.touch, i.down, i.settings[3]), (1.0, [0.25, 0.75, 1.0], [-0.5, -1.0, 0.0], 7.0));
    p.show(false);
    p.show(true);
    wait(100);
    assert_eq!(SEEN.lock().unwrap().unwrap().touch[2], 0.0, "a finger does not stay down");
    end(p);
}
#[test]
fn hands_arrive_and_nothing_is_lost() {
    use shell::controls::{By, Phase};
    let (_g, p) = begin(0);
    p.look(Look { fps: 60.0, resolution: 0.5, ..Default::default() });
    p.window(window(50));
    p.show(true);
    until(|| SEEN.lock().unwrap().is_some());
    assert_eq!((SEEN.lock().unwrap().unwrap().moves.on, p.hands(|_| ())), (0, None), "it only plays");
    p.control(true);
    // the scene leaves out some frames, and is told later what happened meanwhile
    BUSY.store(1, SeqCst);
    wait(60);
    p.hands(|h| { h.resize(1000.0, 500.0); h.key("KeyW", true); h.finger(1, By::Mouse, Phase::Down, [500.0, 100.0], 0.0); h.finger(1, By::Mouse, Phase::Move, [600.0, 100.0], 9.0); });
    wait(150);
    let i = SEEN.lock().unwrap().unwrap();
    assert_eq!((i.moves.on, i.moves.walk, i.moves.look, i.share, i.native), (1, [0.0, 1.0], [-0.2, 0.0], 0.5, true));
    BUSY.store(0, SeqCst);
    wait(150);
    assert_eq!(SEEN.lock().unwrap().unwrap().moves.look, [0.0; 2], "told only once");
    end(p);
}
#[test]
fn frames_are_measured_on_request() {
    let (_g, p) = begin(0);
    p.look(Look { fps: 60.0, ..Default::default() });
    p.window(window(50));
    p.show(true);
    wait(200);
    assert_eq!((WATCHED.load(SeqCst), p.speed().cpu), (0, 0.0));
    p.watch(true);
    wait(500);
    let s = p.speed();
    assert!((50.0..=63.0).contains(&s.fps) && (15.0..40.0).contains(&s.longest), "{s:?}");
    assert_eq!((s.cpu, s.gpu, s.width, s.height), (2.0, 5.0, 50, 100));
    ANSWER.store(LOST, SeqCst);
    WATCHED.store(0, SeqCst);
    wait(300);
    assert_eq!(WATCHED.load(SeqCst), 1, "still measured after the scene was made again");
    p.watch(false);
    wait(50);
    assert_eq!(WATCHED.load(SeqCst), 0);
    end(p);
}
#[test]
fn the_benchmark_leaves_out_the_wait() {
    let (_g, p) = begin(300);
    end(p);
    let mut b = Bench::with(&PRETEND, Files::default(), 50, 100, 1.0);
    let mut case = Case { quality: 1, hour: 3.0, settings: [0.5; MAX_SETTINGS], extras: 0 };
    let f = b.measure(&case, 0.5).unwrap();
    assert!((3.8..4.6).contains(&f.frame) && f.cpu < 0.5 && f.load > 0.3, "{f:?}");
    assert_eq!((f.width, f.height, b.chip().as_str()), (50, 100, "Pretend"));
    let i = SEEN.lock().unwrap().unwrap();
    assert_eq!((i.hour, i.settings[15]), (3.0, 0.5));
    let loads = LOADS.load(SeqCst);
    assert_eq!(b.measure(&case, 0.1).unwrap().load, 0.0, "already there");
    case.quality = 2;
    ANSWER.store(RENEW, SeqCst);
    assert!(b.measure(&case, 0.1).unwrap().load > 0.3);
    assert_eq!(LOADS.load(SeqCst), loads + 1, "made again for another quality");
    case.extras = RAYS;
    assert!(b.measure(&case, 0.1).unwrap().load > 0.3);
    assert_eq!((LOADS.load(SeqCst), SEEN.lock().unwrap().unwrap().extras), (loads + 2, RAYS), "and for an extra");
    case.extras = RAYS | 1 << 31;
    assert_eq!(b.measure(&case, 0.1).unwrap_err(), NO_RAYS);
    case.extras = 0;
    ANSWER.store(LOST, SeqCst);
    *WHY.lock().unwrap() = "It broke";
    assert_eq!(b.measure(&case, 0.1).unwrap_err(), "It broke");
    *WHY.lock().unwrap() = "";
    drop(b);
    assert_eq!((*BROKEN.lock().unwrap(), OPEN.load(SeqCst), ATTACHED.load(SeqCst)), (None, 0, 0));
}
#[test]
fn what_is_missing_is_told_while_it_plays() {
    let (_g, p) = begin(0);
    *WHY.lock().unwrap() = "No clouds";
    p.show(true);
    p.window(window(50));
    wait(150);
    assert!(p.frames() > 0);
    assert_eq!(p.problem().as_deref(), Some("No clouds"));
    *WHY.lock().unwrap() = "";
    end(p);
}
#[test]
fn what_turns_out_later_is_told_too() {
    let (_g, p) = begin(0);
    p.show(true);
    p.window(window(50));
    wait(150);
    assert!(p.frames() > 0);
    assert_eq!(p.problem(), None);
    *WHY.lock().unwrap() = "Something else\nThe graphics driver muddled it";
    let start = std::time::Instant::now();
    let mut told = None;
    while told.is_none() && start.elapsed().as_secs() < 10 { wait(50); told = p.problem(); }
    assert_eq!(told.as_deref(), Some("The graphics driver muddled it"));
    *WHY.lock().unwrap() = "";
    end(p);
}
#[test]
fn a_missing_library_is_reported() {
    let p = Player::new("libscene_none.so".into(), [0.0; 3], Files::default());
    p.window(window(50));
    p.show(true);
    wait(100);
    p.window(None);
    assert!(p.problem().unwrap().contains("libscene_none"));
}
#[test]
fn the_test_scene_plays() {
    let file = std::env::current_exe().unwrap().parent().unwrap().parent().unwrap().join(format!("libscene_test{}", std::env::consts::DLL_SUFFIX));
    if !file.exists() { eprintln!("skipped: build scene-test first"); return; }
    let p = Player::new(file.to_str().unwrap().into(), [0.2, 0.4, 0.6], Files::default());
    p.show(true);
    p.window(Some(Window { raw: std::ptr::null_mut(), width: 270, height: 480, density: 1.0 }));
    let t = Instant::now();
    while p.frames() < 10 { assert!(t.elapsed() < Duration::from_secs(20), "{:?}", p.problem()); wait(20); }
    p.window(None);
    p.window(Some(Window { raw: std::ptr::null_mut(), width: 480, height: 270, density: 1.0 }));
    let n = p.frames();
    p.watch(true);
    wait(1000);
    assert!(p.frames() > n);
    let s = p.speed();
    assert!(s.fps > 0.0 && s.cpu > 0.0 && s.gpu > 0.0 && s.width * s.height > 0, "{s:?}");
    p.look(Look { resolution: 0.5, ..Default::default() });
    wait(300);
    p.speed();
    wait(200);
    let s = p.speed();
    assert_eq!((s.width, s.height), (240, 135), "half the window");
    drop(p);
    let mut b = Bench::open(file.to_str().unwrap(), Files::default(), 270, 480, 1.0).unwrap();
    for quality in [0, 2] {
        let f = b.measure(&Case { quality, hour: 12.0, settings: [0.0; MAX_SETTINGS], extras: 0 }, 1.0).unwrap();
        println!("{quality}: {f:?} on {}", b.chip());
        assert!(f.frame > 0.0 && f.width > 0 && !b.chip().is_empty());
    }
}
#[test]
fn it_comes_to_rest_on_a_desktop_and_still_gives_pictures() {
    let (_g, p) = begin(0);
    p.window(window(50));
    let dt = || SEEN.lock().unwrap().unwrap().dt;
    p.present(true);
    until(|| p.frames() > 3);
    assert!(dt() < 0.01, "slow at first on the lock screen");
    until(|| dt() > 0.02);
    p.present(false);
    wait(3500);
    let n = p.frames();
    wait(500);
    assert_eq!(p.frames(), n, "nothing is drawn at rest");
    assert_eq!(p.picture(4, 2, Duration::from_secs(1)).map(|p| p.len()), Some(32), "a picture at rest");
    p.window(window(60));
    until(|| p.frames() > n && ATTACHED.load(SeqCst) == 60);
    p.show(false);
    wait(50);
    assert!(p.picture(4, 2, Duration::from_secs(1)).is_some(), "a picture out of sight");
    let n = p.frames();
    p.present(true);
    until(|| p.frames() > n + 3);
    assert!(dt() < 0.01, "slow at first when the display wakes");
    until(|| dt() > 0.02);
    p.show(false);
    let n = p.frames();
    p.present(true);
    until(|| p.frames() > n + 3);
    assert!(dt() < 0.01, "the same after it went dark in full motion");
    assert_eq!((STILL.load(SeqCst), LOADS.load(SeqCst)), (1, 1), "only the very first frame may jump");
    end(p);
    let (_g, p) = (_g, Player::start([0.0; 3], Files::default(), || Ok(&PRETEND)));
    assert!(p.picture(4, 2, Duration::from_millis(50)).is_none(), "nothing to show yet, and nobody waits for it");
    end(p);
}
#[test]
fn several_windows_share_one_scene() {
    let (_g, p) = begin(0);
    let other = |width| window(width).unwrap();
    p.windows(window(50), vec![other(3), other(4)]);
    p.present(true);
    until(|| p.frames() > 3);
    assert_eq!((ATTACHED.load(SeqCst), ALSO.load(SeqCst)), (50, 7));
    p.windows(window(60), vec![other(5)]);
    until(|| (ATTACHED.load(SeqCst), ALSO.load(SeqCst)) == (60, 5));
    p.window(window(70));
    until(|| (ATTACHED.load(SeqCst), ALSO.load(SeqCst)) == (70, 0));
    assert_eq!((LOADS.load(SeqCst), STILL.load(SeqCst)), (1, 1), "the scene stays, and goes on without a jump");
    end(p);
}
#[test]
fn it_dozes_without_its_scene_until_it_has_to_move() {
    let (_g, p) = begin(0);
    (LEFT.store(0, SeqCst), TAKEN.store(0, SeqCst));
    p.window(window(50));
    p.present(false);
    until(|| p.frames() > 3);
    p.doze();
    until(|| OPEN.load(SeqCst) == 0);
    assert_eq!(ATTACHED.load(SeqCst), 0, "the window is free");
    let n = p.frames();
    p.present(false);
    p.show(false);
    p.present(false);
    wait(100);
    assert_eq!((p.frames(), OPEN.load(SeqCst), LOADS.load(SeqCst)), (n, 0, 1), "nothing of that needs the scene");
    p.window(window(60));
    p.present(true);
    until(|| p.frames() > n + 3);
    assert_eq!((LOADS.load(SeqCst), TAKEN.load(SeqCst), ATTACHED.load(SeqCst)), (2, 1, 60), "it goes on where it was");
    p.present(false);
    p.doze();
    until(|| OPEN.load(SeqCst) == 0);
    let n = p.frames();
    p.wake();
    until(|| p.frames() > n);
    wait(600);
    let n = p.frames();
    wait(100);
    assert_eq!((p.frames(), OPEN.load(SeqCst)), (n, 1), "awake, but still at rest");
    end(p);
}
#[test]
fn a_scene_that_draws_itself_finishes_before_it_rests() {
    let (_g, p) = begin(0);
    p.begins(0.5);
    p.window(window(50));
    p.present(false);
    until(|| p.frames() > 0);
    wait(300);
    assert!(!p.rests() && SEEN.lock().unwrap().unwrap().dt > 0.01, "it goes on at full speed");
    wait(3300);
    let n = p.frames();
    wait(100);
    assert!(p.rests() && p.frames() == n, "and then comes to rest");
    // once more for other settings
    p.doze();
    until(|| OPEN.load(SeqCst) == 0);
    p.wake();
    assert!(!p.rests(), "not while it loads");
    until(|| p.frames() > n);
    wait(300);
    assert!(!p.rests() && SEEN.lock().unwrap().unwrap().dt > 0.01, "again from the start");
    p.show(false);
    assert!(p.rests(), "nobody sees it");
    end(p);
}
#[test]
fn one_that_moves_again_at_once_is_there_again() {
    let (_g, p) = begin(20);
    p.window(window(50));
    for _ in 0..20 { p.present(true); wait(7); p.present(false); p.doze(); wait(3); }
    p.present(true);
    let n = p.frames();
    until(|| p.frames() > n + 3);
    end(p);
}
