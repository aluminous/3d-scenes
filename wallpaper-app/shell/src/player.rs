//! One running copy of a scene. A thread of its own does all the drawing, and sleeps while there is nothing to show.
use crate::abi::*;
use crate::motion::Motion;
use crate::still::{self, Still};
use crate::share::{Share, COVERED_FPS};
use crate::tempo::{even, Tempo};
use crate::window::Window;
use controls::Hands;
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::path::PathBuf;
use std::sync::{mpsc::{channel, Sender}, Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How the scene should look and move, apart from what changes every frame. `resolution` is a share of the window's, or 0 for as much as the chip can do in time but no more than `most` of what the scene has by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look { pub quality: u32, pub fps: f32, pub settings: [f32; MAX_SETTINGS], pub extras: u32, pub resolution: f32, pub most: f32 }
impl Default for Look { fn default() -> Self { Look { quality: 1, fps: 30.0, settings: [0.0; MAX_SETTINGS], extras: 0, resolution: 0.0, most: 1.0 } } }

/// The time of day at one moment, and how many hours pass in a second.
#[derive(Clone, Copy)]
pub struct Clock { pub hour: f32, pub rate: f32, pub at: Instant }
impl Clock {
    fn now(&self) -> f32 { ((self.hour as f64 + self.at.elapsed().as_secs_f64() * self.rate as f64).rem_euclid(24.0) as f32).min(23.999998) }
}

/// How the frames went since this was last asked. Times in milliseconds, 0 when not known.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Speed {
    pub fps: f32,
    /// The longest time from one frame to the next.
    pub longest: f32,
    pub cpu: f32,
    pub gpu: f32,
    pub width: u32,
    pub height: u32,
}
/// What `Speed` is worked out from.
struct Tally { since: Instant, frames: u32, longest: f32, cpu: f32, gpu: f32, timed: u32, width: u32, height: u32 }
impl Tally {
    fn new() -> Self { Tally { since: Instant::now(), frames: 0, longest: 0.0, cpu: 0.0, gpu: 0.0, timed: 0, width: 0, height: 0 } }
    fn add(&mut self, c: &Cost, gap: f32) {
        self.frames += 1;
        self.longest = self.longest.max(gap);
        self.cpu += c.cpu;
        if c.gpu > 0.0 { self.gpu += c.gpu; self.timed += 1; }
        (self.width, self.height) = (c.width, c.height);
    }
    fn speed(&self) -> Speed {
        let n = self.frames.max(1) as f32;
        Speed { fps: self.frames as f32 / self.since.elapsed().as_secs_f32().max(1e-3), longest: self.longest, cpu: self.cpu / n, gpu: self.gpu / self.timed.max(1) as f32, width: self.width, height: self.height }
    }
}

struct State {
    window: Option<Arc<Window>>,
    id: u64,   // a new number for each window
    held: u64, // the window the drawing thread may be using, 0 for none
    visible: bool,
    fresh: bool, // has come into sight since the last frame
    resumed: bool, // the same, but goes on where it was
    tempo: Tempo,
    begins: f32, // seconds that the scene takes until its picture is complete
    young: f32, // how many of them are left
    covered: bool, // behind something blurred, such as the app drawer
    still: Option<PathBuf>, // where to keep the last picture
    quit: bool,
    rest: bool, // free the scene's memory once out of sight
    dozing: bool, // do without the scene, though in sight, until it has to move
    look: Look,
    clock: Clock,
    motion: Motion,
    sensed: Instant,
    page: f32,
    touch: [f32; 3],
    screen: f32, // pictures a second that the display shows just now
    headroom: f32, // how many times brighter than a white page it can be
    hands: Option<Hands>, // none where the scene only plays
    frames: u64,
    watch: bool, // measure the frames
    tally: Tally,
    extras: Option<u32>, // that the scene can do here, once that is known
    problem: Option<String>,
    loss: Option<String>, // why the graphics device was lost or did not start, until somebody asks
    wanted: Vec<Wanted>,
    others: Vec<Arc<Window>>, // further ones that show the same as `window`
}
/// Somebody waits for a picture of this size, but not for ever.
struct Wanted { width: u32, height: u32, until: Instant, to: Sender<Vec<u8>> }
struct Shared { state: Mutex<State>, wake: Condvar }
impl Shared { fn lock(&self) -> MutexGuard<'_, State> { self.state.lock().unwrap_or_else(|e| e.into_inner()) } }

pub struct Player { shared: Arc<Shared> }

/// The calls of a scene library, by its file name.
pub fn library(name: &str) -> Result<&'static Api, String> {
    // Safety: only the app's own scene libraries are named here, and each exports ENTRY as declared. It is never unloaded.
    let api = unsafe {
        let library: &'static libloading::Library = Box::leak(Box::new(libloading::Library::new(name).map_err(|e| e.to_string())?));
        let entry: libloading::Symbol<unsafe extern "C" fn() -> *const Api> = library.get(ENTRY).map_err(|e| e.to_string())?;
        &*entry()
    };
    if api.abi == ABI { Ok(api) } else { Err(format!("The scene speaks version {} of the interface, the app version {ABI}.", api.abi)) }
}

/// Files that a scene may write: the reason if it panics, and its compiled shaders. Empty for none.
#[derive(Clone, Default)]
pub struct Files { pub crash: CString, pub keep: CString }

/// Frames after which a scene is asked once more whether anything is wrong.
const LOOK_AGAIN: u32 = 90;
/// How long the app has to switch an extra off after the graphics device was lost with it. The scene does not try again before.
const SECOND_THOUGHTS: Duration = Duration::from_secs(2);

/// What went wrong last, in the scene's own words.
pub(crate) fn why(api: &Api, otherwise: &str) -> String {
    let s = text(|t, n| unsafe { (api.why)(t, n) });
    if s.is_empty() { otherwise.into() } else { s }
}
pub(crate) fn text(fill: impl FnOnce(*mut c_char, usize)) -> String {
    let mut text = [0 as c_char; 2048];
    fill(text.as_mut_ptr(), text.len());
    // Safety: every such call ends its text with a 0, and so does one that writes nothing.
    unsafe { CStr::from_ptr(text.as_ptr()) }.to_string_lossy().into_owned()
}

impl Player {
    /// Plays the scene in the library file `library`. `color` fills the window until it is ready.
    pub fn new(library: String, color: [f32; 3], files: Files) -> Self {
        Self::start(color, files, move || self::library(&library))
    }
    pub fn start(color: [f32; 3], files: Files, api: impl FnOnce() -> Result<&'static Api, String> + Send + 'static) -> Self {
        let now = Instant::now();
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                window: None, id: 0, held: 0, visible: false, fresh: false, resumed: false, tempo: Tempo::default(), begins: 0.0, young: 0.0, covered: false, still: None, quit: false, rest: false, dozing: false, look: Look::default(), clock: Clock { hour: 12.0, rate: 0.0, at: now },
                motion: Motion::default(), sensed: now, page: 0.5, touch: [0.0; 3], screen: f32::MAX, headroom: 1.0, hands: None, frames: 0, watch: false, tally: Tally::new(), extras: None, problem: None, loss: None, wanted: Vec::new(), others: Vec::new(),
            }),
            wake: Condvar::new(),
        });
        let s = shared.clone();
        let run = move || {
            #[cfg(target_os = "macos")]
            ahead();
            match api() {
                Ok(api) => draw(&s, api, color, &files),
                Err(e) => s.lock().problem = Some(e),
            }
        };
        if let Err(e) = std::thread::Builder::new().name("scene".into()).spawn(run) { shared.lock().problem = Some(e.to_string()); }
        Player { shared }
    }
    fn change(&self, f: impl FnOnce(&mut State)) { f(&mut self.shared.lock()); self.shared.wake.notify_all(); }

    /// Hands over a window or takes it away. On return, the old one is no longer in use: Android frees it right after.
    pub fn window(&self, window: Option<Window>) { self.windows(window, Vec::new()) }
    /// The same for several windows that show one picture, as on two displays. It is drawn for the first, and cut to the shape of the `others`.
    pub fn windows(&self, window: Option<Window>, others: Vec<Window>) {
        let mut s = self.shared.lock();
        (s.window, s.others) = (window.map(Arc::new), others.into_iter().map(Arc::new).collect());
        s.id += 1;
        self.shared.wake.notify_all();
        let current = s.id;
        while s.held != 0 && s.held != current { s = self.shared.wake.wait(s).unwrap_or_else(|e| e.into_inner()); }
    }
    pub fn show(&self, visible: bool) { self.show_as(visible, true) }
    /// The same, but not `at_once` it is a still picture at first, which comes to life by and by.
    pub fn show_as(&self, visible: bool, at_once: bool) { self.change(|s| { if visible && !s.visible { s.fresh = true; s.resumed = false; s.tempo = Tempo::new(at_once); s.motion.rest(); (s.rest, s.dozing) = (false, false); s.tally = Tally::new(); } s.visible = visible; if !visible { s.covered = false; s.touch[2] = 0.0; if let Some(h) = &mut s.hands { h.let_go(); } } }) }
    /// In sight, as a wallpaper on a Mac: `moving`, as on the lock screen, or coming to rest. It gets going and comes to rest by and by, and out of sight it has come to rest. Once at rest nothing is drawn. It goes on where it was, without a jump.
    pub fn present(&self, moving: bool) {
        self.change(|s| {
            if !s.visible { (s.resumed, s.visible, s.rest, s.tempo) = (true, true, false, Tempo::still()); }
            s.tempo.rest(!moving);
            if moving { s.dozing = false; }
        })
    }
    /// Lets go of the scene and all its memory, in sight or not, while somebody else shows the last picture. It loads again and goes on once it is to move, or on `wake`.
    pub fn doze(&self) { self.change(|s| s.dozing = true) }
    /// Loads the scene again, even if it is to be at rest, for example to draw in another size.
    pub fn wake(&self) { self.change(|s| { s.dozing = false; s.tempo.settle(); s.tempo.again(); }) }
    /// For a scene that draws itself before one's eyes: so many seconds after it has loaded it may come to rest, and not before.
    pub fn begins(&self, seconds: f32) { self.change(|s| s.begins = seconds) }
    /// Nothing is drawn, and the picture is complete, or nobody sees it.
    pub fn rests(&self) -> bool { let s = self.shared.lock(); s.frames > 0 && (!s.visible || s.young <= 0.0 && s.tempo.rests()) }
    /// The picture that it shows just now, `width` * `height` * 4 bytes, even while it is out of sight. None if that takes longer than `patience`, as while it loads.
    pub fn picture(&self, width: u32, height: u32, patience: Duration) -> Option<Vec<u8>> {
        let (to, from) = channel();
        self.change(|s| s.wanted.push(Wanted { width, height, until: Instant::now() + patience, to }));
        from.recv_timeout(patience).ok()
    }
    pub fn look(&self, look: Look) { self.change(|s| { if look != s.look { s.tempo.again(); } s.look = look; }) }
    pub fn clock(&self, hour: f32, rate: f32) { self.change(|s| s.clock = Clock { hour, rate, at: Instant::now() }) }
    pub fn page(&self, page: f32) {
        let (mut s, page) = (self.shared.lock(), page.clamp(0.0, 1.0));
        if (page - s.page).abs() > 1e-3 { s.tempo.hurry(); }
        s.page = page;
    }
    pub fn touch(&self, x: f32, y: f32, down: bool) {
        let mut s = self.shared.lock();
        s.touch = [x, y, down as u32 as f32];
        s.tempo.hurry();
    }
    /// Comes into sight as if it had never been out of it, for example in the window of another screen: no jump, and no still picture.
    pub fn go_on(&self) { self.change(|s| { (s.rest, s.dozing) = (false, false); s.resumed |= !s.visible; s.visible = true; }) }
    /// It shows only through something blurred: fewer and smaller pictures will do.
    pub fn cover(&self, covered: bool) { self.change(|s| s.covered = covered && s.visible) }
    /// Keeps the last picture in files whose names begin like this, to show while the scene loads the next time. None for no more of that.
    pub fn still(&self, base: Option<PathBuf>) { self.shared.lock().still = base; }
    /// How many pictures a second the display shows just now. A scene that aimed for more would take every frame for a late one.
    pub fn screen(&self, rate: f32) { if rate >= 1.0 { self.shared.lock().screen = rate; } }
    /// How many times brighter than a white page the display can be just now, for scenes with HDR switched on.
    pub fn headroom(&self, times: f32) { self.shared.lock().headroom = times.max(1.0); }
    /// From now on the scene can be controlled. `thumb`: a finger in the lower left holds a thumb stick, for scenes in which one can walk.
    pub fn control(&self, thumb: bool) { self.shared.lock().hands.get_or_insert_with(|| Hands::new(thumb)).thumb = thumb; }
    /// Tells the hands something, if the scene can be controlled.
    pub fn hands<R>(&self, f: impl FnOnce(&mut Hands) -> R) -> Option<R> { self.shared.lock().hands.as_mut().map(f) }
    /// See `Motion::feed`.
    pub fn sense(&self, a: [f32; 3]) {
        let mut s = self.shared.lock();
        let dt = s.sensed.elapsed().as_secs_f32().min(0.2);
        s.sensed = Instant::now();
        s.motion.feed(a, dt);
    }
    /// Memory is short: lets go of the scene if it is out of sight. It loads again when next shown.
    pub fn trim(&self) { self.change(|s| s.rest = !s.visible) }
    pub fn frames(&self) -> u64 { self.shared.lock().frames }
    /// Starts or stops measuring the frames.
    pub fn watch(&self, on: bool) { self.change(|s| { s.watch = on; s.tally = Tally::new(); }) }
    pub fn speed(&self) -> Speed { std::mem::replace(&mut self.shared.lock().tally, Tally::new()).speed() }
    /// The extras that the scene can do on this graphics chip. None until the device is open.
    pub fn extras(&self) -> Option<u32> { self.shared.lock().extras }
    pub fn problem(&self) -> Option<String> { self.shared.lock().problem.clone() }
    /// Why the graphics device was lost, or did not start, if that has happened since this was last asked. Not told if the scene fails without any extra, too.
    pub fn loss(&self) -> Option<String> { self.shared.lock().loss.take() }
}
impl Drop for Player {
    /// Waits only until the window is free. The thread may still be loading, so it finishes on its own.
    fn drop(&mut self) {
        self.change(|s| s.quit = true);
        self.window(None);
    }
}

/// The scene library's side of one running copy, closed when dropped.
pub(crate) struct Scene { pub api: &'static Api, pub p: *mut c_void, pub ready: bool }
impl Drop for Scene { fn drop(&mut self) { unsafe { (self.api.close)(self.p) } } }

/// Somebody waits for what this thread does, so on a Mac it goes before programs that work in the background. Otherwise a scene took half a minute to load beside them.
#[cfg(target_os = "macos")]
fn ahead() {
    extern "C" { fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32; }
    const USER_INITIATED: u32 = 0x19;
    // Safety: only changes how this thread is scheduled.
    unsafe { pthread_set_qos_class_self_np(USER_INITIATED, 0); }
}

fn now_less(by: Duration) -> Option<Instant> { Instant::now().checked_sub(by) }

struct Attached { id: u64, window: Arc<Window>, _others: Vec<Arc<Window>>, quality: u32, fps: f32, seen: Option<Seen> }
/// The last frame that was drawn to a window, and the file for its picture.
struct Seen { input: Input, still: PathBuf, covered: bool }
/// How long a kept picture is good enough, unless settings have changed since. Making one costs a frame, and phones are put away many times an hour.
const STILL_LASTS: Duration = Duration::from_secs(15 * 60);

// Safety of the calls into `api`: all from this thread, in the order Api asks for, and a window is only passed on while `held` keeps it alive.
fn draw(shared: &Shared, api: &'static Api, color: [f32; 3], files: &Files) {
    let mut scene: Option<Scene> = None;
    let mut on: Option<Attached> = None;
    let (mut failures, mut drawn) = (0u32, 0u32); // drawn: frames since the scene was made
    let pause = |failures: u32| Duration::from_secs(if failures < 2 { 0 } else { 1 << failures.min(6) });
    let (mut last, mut next) = (None::<Instant>, Instant::now()); // last: when the frame before was asked for, none if out of sight since
    let mut missing = None; // what the scene has to do without
    let mut tried = 0; // with which extras
    let mut hopeless = false; // it fails without any extra, too, so none is to blame
    let mut share = Share::default();
    let mut busy = None::<Instant>; // when the last frame began, if it was drawn and nothing else has happened since
    let mut missed = Moves::default(); // what was done by hand since the last frame that was drawn
    let mut kept = HashMap::<PathBuf, (Instant, [f32; MAX_SETTINGS])>::new(); // the last picture that was kept in each place
    let mut latest = None::<Input>; // what the scene was last drawn with
    let mut again = None; // the window that still shows the last picture of a scene that is made again on purpose
    let (mut watched, mut seen) = (false, None::<Instant>); // whether the scene measures its frames, and when it last drew one, none if out of sight since
    let release = |scene: &Option<Scene>, on: &mut Option<Attached>| {
        if let Some(old) = on.take() {
            if let Some(s) = scene { unsafe { (api.detach)(s.p) } }
            drop(old); // the window goes only after the scene has let go of it
            shared.lock().held = 0;
            shared.wake.notify_all();
        }
    };
    let mut s = shared.lock();
    loop {
        // what has changed
        if s.quit { drop(s); release(&scene, &mut on); return; }
        if let (Some(input), Some(x), false) = (latest, scene.as_ref().filter(|x| x.ready), s.wanted.is_empty()) {
            let all = std::mem::take(&mut s.wanted);
            drop(s);
            for w in all.into_iter().filter(|w| Instant::now() < w.until && w.width > 0 && w.height > 0) {
                let mut rgba = vec![0; w.width as usize * w.height as usize * 4];
                if unsafe { (api.picture)(x.p, &Input { dt: 1e-3, headroom: 1.0, moves: Moves::default(), ..input }, w.width, w.height, rgba.as_mut_ptr()) } { let _ = w.to.send(rgba); } // who asked may be gone
            }
            s = shared.lock();
            continue;
        }
        if let Some(o) = on.as_mut().filter(|o| !s.visible && o.id == s.id) {
            // out of sight, with the window still there: the moment to keep the last picture
            if let Some(Seen { input, still, .. }) = o.seen.take().filter(|n| !n.covered && drawn > LOOK_AGAIN && !kept.get(&n.still).is_some_and(|(at, set)| at.elapsed() < STILL_LASTS && *set == n.input.settings)) {
                let p = scene.as_ref().unwrap().p;
                drop(s);
                let mut size = Cost::default();
                unsafe { (api.cost)(p, &mut size) }
                let mut rgba = vec![0; size.width as usize * size.height as usize * 4];
                if !rgba.is_empty() && unsafe { (api.picture)(p, &Input { dt: 1e-3, headroom: 1.0, ..input }, size.width, size.height, rgba.as_mut_ptr()) } && still::save(&still, size.width, size.height, &rgba, input.hour, &input.settings).is_ok() {
                    kept.insert(still, (Instant::now(), input.settings));
                }
                s = shared.lock();
                continue;
            }
        }
        if on.as_ref().is_some_and(|o| o.id != s.id || o.quality != s.look.quality) { drop(s); release(&scene, &mut on); s = shared.lock(); continue; }
        if s.rest && scene.is_some() { s.rest = false; drop(s); release(&scene, &mut on); (scene, latest) = (None, None); s = shared.lock(); continue; }
        if s.dozing && scene.is_some() {
            drop(s);
            release(&scene, &mut on);
            if let Some(x) = scene.take() { unsafe { (api.leave)(x.p) } }
            latest = None;
            s = shared.lock();
            continue;
        }
        let Some(window) = s.window.clone().filter(|w| s.visible && !s.dozing && w.width > 0 && w.height > 0) else {
            s = shared.wake.wait(s).unwrap_or_else(|e| e.into_inner());
            (last, next, seen, busy, missed) = (None, Instant::now(), None, None, Moves::default());
            continue;
        };
        // from one window to another there may have been no time to notice that it was out of sight
        if std::mem::take(&mut s.fresh) { busy = None; (last, next, seen, missed) = (None, Instant::now(), None, Moves::default()); }
        if std::mem::take(&mut s.resumed) && last.is_none() && drawn > 0 { last = now_less(Duration::from_millis(16)); }
        let (id, mut look) = (s.id, s.look);
        if s.covered { look.fps = look.fps.min(COVERED_FPS); }
        let now = Instant::now();
        if look.extras != tried { (tried, failures, next) = (look.extras, 0, now); } // what failed with others may do well with these
        if now < next { s = shared.wake.wait_timeout(s, next - now).unwrap_or_else(|e| e.into_inner()).0; continue; }

        // first time, or the graphics device was lost: load it, holding no window meanwhile
        if !scene.as_ref().is_some_and(|x| x.ready) {
            let first = Input { dt: 0.0, hour: s.clock.now(), page: s.page, settings: look.settings, extras: look.extras, headroom: s.headroom, ..Default::default() };
            let still = s.still.clone();
            drop(s);
            let p = unsafe { (api.open)(files.crash.as_ptr(), files.keep.as_ptr(), look.extras) };
            if !p.is_null() {
                let mut x = Scene { api, p, ready: false };
                let extras = unsafe { (api.extras)(p) };
                s = shared.lock();
                s.extras = Some(extras);
                // the last picture stays until the new scene has one, so that both can be compared
                if s.id == id && again != Some(id) {
                    s.held = id;
                    drop(s);
                    let picture = still.and_then(|f| still::load(&f, window.width, window.height, first.hour, &first.settings));
                    let (rgba, w, h) = picture.as_ref().map_or((std::ptr::null(), 0, 0), |Still { width, height, rgba }| (rgba.as_ptr(), *width, *height));
                    unsafe { (api.cover)(p, window.raw, window.width, window.height, color.as_ptr(), rgba, w, h) }
                    s = shared.lock();
                    s.held = 0;
                    shared.wake.notify_all();
                }
                drop(s);
                drop(window);
                x.ready = unsafe { (api.load)(p, look.quality, &first) };
                again = None;
                if x.ready { scene = Some(x); missing = Some(why(api, "")).filter(|m| !m.is_empty()); }
            }
            s = shared.lock();
            (drawn, watched, seen, busy, latest) = (0, false, None, None, None);
            if scene.is_some() { (next, s.young) = (Instant::now(), s.begins); }
            else {
                failures += 1;
                hopeless |= tried == 0;
                s.problem = Some(why(api, "The graphics device did not start."));
                if s.look.extras == tried && !hopeless { s.loss = s.problem.clone(); }
                next = Instant::now() + pause(failures.max(2));
            }
            last = None;
            continue;
        }
        let p = scene.as_ref().unwrap().p;
        if on.is_none() {
            s.held = id;
            let others = if s.id == id { s.others.clone() } else { Vec::new() };
            drop(s);
            let ok = unsafe { (api.attach)(p, window.raw, window.width, window.height, window.density, look.quality) };
            if ok { for w in &others { unsafe { (api.also)(p, w.raw, w.width, w.height) }; } }
            on = Some(Attached { id, window, _others: others, quality: look.quality, fps: 0.0, seen: None });
            busy = None;
            if !ok { release(&scene, &mut on); next = Instant::now() + Duration::from_millis(200); }
            s = shared.lock();
            s.tempo.again();
            continue;
        }

        // one frame
        let dt = last.map_or(0.0, |t| (now - t).as_secs_f32().min(0.1));
        last = Some(now);
        let covered = s.covered;
        // while somebody moves around in it, it does as it is told
        if s.young > 0.0 { s.tempo.keep_going(); }
        let speed = if s.hands.is_some() { Some(1.0) } else { s.tempo.next(dt) };
        let fps = even(look.fps, s.screen).min(s.screen);
        let step = Duration::from_secs_f32(1.0 / fps);
        let Some(speed) = speed else {
            (next, busy) = ((next + step).max(now), None);
            if s.tempo.rests() { s = shared.wake.wait(s).unwrap_or_else(|e| e.into_inner()); } // until something changes
            continue;
        };
        if !covered { match busy { Some(t) => share.judge((now - t).as_secs_f32() * 1e3, fps), None => share.rest() } }
        let real = dt;
        // never 0 but for the first: see tempo.rs
        let dt = dt * speed;
        s.young = (s.young - dt).max(0.0);
        let (part, native) = share.next(look.resolution, look.most, covered);
        let (tilt, down) = s.motion.next(real);
        let moves = s.hands.as_mut().map_or(Moves::default(), |h| h.next(dt).after(&missed));
        let input = Input { dt, hour: s.clock.now(), page: s.page, tilt, down, touch: s.touch, settings: look.settings, extras: look.extras, share: part, native, headroom: s.headroom, moves };
        let still = s.still.clone();
        let watch = s.watch;
        drop(s);
        let o = on.as_mut().unwrap();
        if o.fps != look.fps { o.fps = look.fps; o.window.rate(look.fps); }
        if watch != watched { watched = watch; unsafe { (api.watch)(p, watch) } }
        let answer = unsafe { (api.frame)(p, &input) };
        missed = if answer == DRAWN { Moves::default() } else { moves };
        busy = (answer == DRAWN && !covered).then_some(now);
        if answer == DRAWN { latest = Some(input); o.seen = still.map(|still| Seen { input, still, covered }); }
        let mut cost = Cost::default();
        if watch && answer == DRAWN { unsafe { (api.cost)(p, &mut cost) } }
        if answer == LOST || answer == RENEW {
            release(&scene, &mut on);
            again = (answer == RENEW).then_some(id);
            if again.is_some() { unsafe { (api.leave)(p) } }
            (scene, latest) = (None, None);
            failures += (answer == LOST) as u32;
        }
        next = if answer == DRAWN { (next + step).max(Instant::now().checked_sub(step).unwrap_or(now)) } else { Instant::now() + Duration::from_millis(30) + if answer == LOST { pause(failures).max(if tried == 0 { Duration::ZERO } else { SECOND_THOUGHTS }) } else { Duration::ZERO } };
        let loss = (answer == LOST).then(|| why(api, "The graphics device stopped."));
        let mut trouble = loss.clone().filter(|_| drawn == 0);
        hopeless = answer != DRAWN && (hopeless || tried == 0 && trouble.is_some());
        if answer == DRAWN && drawn == LOOK_AGAIN {
            // some things turn out only while it plays
            let all: Vec<_> = why(api, "").lines().filter(|l| l.starts_with("The graphics driver")).map(str::to_string).collect();
            trouble = Some(all.join("\n")).filter(|t| !t.is_empty());
        }
        s = shared.lock();
        if trouble.is_some() { s.problem = trouble; }
        if loss.is_some() && s.look.extras == tried && !hopeless { s.loss = loss; } // others, switched on meanwhile, are not to blame
        if answer == DRAWN {
            s.frames += 1;
            let gap = seen.replace(now).map_or(0.0, |t| (now - t).as_secs_f32() * 1e3);
            if watch { s.tally.add(&cost, gap); }
            drawn = drawn.saturating_add(1);
            if drawn == 1 { s.problem = missing.clone(); }
            if drawn == 300 { failures = 0; } // it lasts; one that keeps failing is tried ever more rarely
        }
    }
}
