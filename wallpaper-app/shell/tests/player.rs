//! The drawing thread against a pretend scene that checks the rules written at `Api`, and against the real test scene.
use shell::{abi::*, player::*, window::Window};
use std::ffi::{c_char, c_void, CString};
use std::sync::{atomic::{AtomicU32, AtomicU64, Ordering::SeqCst}, Mutex, MutexGuard};
use std::time::{Duration, Instant};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
static OPEN: AtomicU32 = AtomicU32::new(0);
static LOADS: AtomicU32 = AtomicU32::new(0);
static LOAD_MS: AtomicU64 = AtomicU64::new(0);
static ATTACHED: AtomicU32 = AtomicU32::new(0); // the width of the window in use
static ANSWER: AtomicU32 = AtomicU32::new(DRAWN);
static STILL: AtomicU32 = AtomicU32::new(0); // frames with no time passed
static SEEN: Mutex<Option<Input>> = Mutex::new(None);
static BROKEN: Mutex<Option<&str>> = Mutex::new(None);

fn rule(ok: bool, text: &'static str) { if !ok { *BROKEN.lock().unwrap() = Some(text); } }
unsafe extern "C" fn open(_: *const c_char) -> *mut c_void { rule(OPEN.fetch_add(1, SeqCst) == 0, "opened twice"); 8 as _ }
unsafe extern "C" fn cover(_: *mut c_void, _: *mut c_void, _: u32, _: u32, _: *const f32) {}
unsafe extern "C" fn load(_: *mut c_void, _: u32, _: *const Input) -> bool {
    rule(ATTACHED.load(SeqCst) == 0, "loading with a window");
    LOADS.fetch_add(1, SeqCst);
    std::thread::sleep(Duration::from_millis(LOAD_MS.load(SeqCst)));
    true
}
unsafe extern "C" fn attach(_: *mut c_void, _: *mut c_void, w: u32, _: u32, _: f32, _: u32) -> bool { rule(ATTACHED.swap(w, SeqCst) == 0, "attached twice"); true }
unsafe extern "C" fn detach(_: *mut c_void) { rule(ATTACHED.swap(0, SeqCst) != 0, "detached twice") }
unsafe extern "C" fn frame(_: *mut c_void, i: *const Input) -> u32 {
    rule(ATTACHED.load(SeqCst) != 0, "drew without a window");
    *SEEN.lock().unwrap() = Some(*i);
    if (*i).dt == 0.0 { STILL.fetch_add(1, SeqCst); }
    ANSWER.swap(DRAWN, SeqCst)
}
unsafe extern "C" fn picture(_: *mut c_void, _: *const Input, _: u32, _: u32, _: *mut u8) -> bool { false }
unsafe extern "C" fn close(_: *mut c_void) { rule(ATTACHED.load(SeqCst) == 0, "closed with a window"); OPEN.fetch_sub(1, SeqCst); }
static PRETEND: Api = Api { abi: ABI, open, cover, load, attach, detach, frame, picture, close };

fn begin(load_ms: u64) -> (MutexGuard<'static, ()>, Player) {
    let g = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    LOADS.store(0, SeqCst);
    STILL.store(0, SeqCst);
    LOAD_MS.store(load_ms, SeqCst);
    *BROKEN.lock().unwrap() = None;
    (g, Player::start([0.0; 3], CString::default(), || Ok(&PRETEND)))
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
    wait(100);
    ANSWER.store(LOST, SeqCst);
    wait(150);
    assert_eq!(LOADS.load(SeqCst), 2);
    for i in 3..6 { ANSWER.store(RENEW, SeqCst); wait(150); assert_eq!(LOADS.load(SeqCst), i, "made again at once for a new quality"); }
    LOADS.store(2, SeqCst);
    for _ in 0..3 { ANSWER.store(LOST, SeqCst); wait(150); }
    assert_eq!(LOADS.load(SeqCst), 2, "one that keeps failing gets a pause");
    drop(p);
    while OPEN.load(SeqCst) != 0 { wait(5); }
    ANSWER.store(DRAWN, SeqCst);
    LOADS.store(1, SeqCst);
    let p = Player::start([0.0; 3], CString::default(), || Ok(&PRETEND));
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
fn a_missing_library_is_reported() {
    let p = Player::new("libscene_none.so".into(), [0.0; 3], CString::default());
    p.window(window(50));
    p.show(true);
    wait(100);
    p.window(None);
    assert!(p.problem().unwrap().contains("libscene_none"));
}
#[test]
fn the_test_scene_plays() {
    let file = std::env::current_exe().unwrap().parent().unwrap().parent().unwrap().join("libscene_test.so");
    if !file.exists() { eprintln!("skipped: build scene-test first"); return; }
    let p = Player::new(file.to_str().unwrap().into(), [0.2, 0.4, 0.6], CString::default());
    p.show(true);
    p.window(Some(Window { raw: std::ptr::null_mut(), width: 270, height: 480, density: 1.0 }));
    let t = Instant::now();
    while p.frames() < 10 { assert!(t.elapsed() < Duration::from_secs(20), "{:?}", p.problem()); wait(20); }
    p.window(None);
    p.window(Some(Window { raw: std::ptr::null_mut(), width: 480, height: 270, density: 1.0 }));
    let n = p.frames();
    wait(500);
    assert!(p.frames() > n);
}
