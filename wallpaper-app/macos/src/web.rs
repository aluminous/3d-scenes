//! A page in a web view, which talks with the program in short texts. It loads nothing from anywhere: all of it comes in one piece.
use block2::DynBlock;
use objc2::{class, define_class, msg_send, rc::{Allocated, Retained}, runtime::{AnyObject, NSObject}, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{ns_string, NSNumber, NSPoint, NSRect, NSString, NSURL};
use serde_json::Value;
use std::{cell::{Cell, RefCell}, rc::Rc, time::{Duration, Instant}};

#[link(name = "WebKit", kind = "framework")]
extern "C" {}

/// How long a page may take to come up.
const PATIENCE: Duration = Duration::from_secs(8);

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
            // Safety: the pages send only texts.
            let body: Retained<NSString> = unsafe { msg_send![message, body] };
            if let Ok(v) = serde_json::from_str(&body.to_string()) { self.ivars().news.borrow_mut().push(v); }
        }
        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn stopped(&self, _: &AnyObject) { self.ivars().stopped.set(true); }
    }
);
fn inside(regions: &[f64], x: f64, y: f64) -> bool { regions.chunks_exact(4).any(|r| x >= r[0] && x < r[2] && y >= r[1] && y < r[3]) }

pub struct Web {
    over: Retained<Over>,
    pub view: Retained<NSView>,
    _ear: Retained<Ear>, // the web view does not keep it
    heard: Rc<Heard>,
    begun: Instant,
    pub ready: bool,
    /// What has the keyboard within the page, see phone.js.
    pub focus: u64,
    /// Errors of the page.
    pub faults: Vec<String>,
}
impl Web {
    /// `regions`: the places that are the page's own, as left, top, right and bottom of each. All else goes to what lies below. The page can say others.
    pub fn new(page: &str, regions: Vec<f64>, on: &NSView, main: MainThreadMarker) -> Self {
        let heard = Rc::new(Heard { regions: RefCell::new(regions), ..Default::default() });
        let frame = NSRect::new(NSPoint::new(0.0, 0.0), on.bounds().size);
        let ear = Ear::alloc(main).set_ivars(heard.clone());
        let over = Over::alloc(main).set_ivars(heard.clone());
        // Safety: the calls are as WebKit declares them, on the main thread.
        let (ear, over, view) = unsafe {
            let ear: Retained<Ear> = msg_send![super(ear), init];
            let over: Retained<Over> = msg_send![super(over), initWithFrame: frame];
            let how: Retained<NSObject> = msg_send![class!(WKWebViewConfiguration), new];
            let scripts: Retained<NSObject> = msg_send![&*how, userContentController];
            let _: () = msg_send![&*scripts, addScriptMessageHandler: &*ear, name: ns_string!("scene")];
            let view: Allocated<NSView> = msg_send![class!(WKWebView), alloc];
            let view: Retained<NSView> = msg_send![view, initWithFrame: frame, configuration: &*how];
            let _: () = msg_send![&*view, setNavigationDelegate: &*ear];
            // there is no other way to make it clear
            let _: () = msg_send![&*view, setValue: &*NSNumber::new_bool(false), forKey: ns_string!("drawsBackground")];
            let base = NSURL::URLWithString(ns_string!("https://scenes.invalid/"));
            let _: Option<Retained<NSObject>> = msg_send![&*view, loadHTMLString: &*NSString::from_str(page), baseURL: base.as_deref()];
            (ear, over, view)
        };
        let whole = NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable;
        view.setAutoresizingMask(whole);
        over.setAutoresizingMask(whole);
        over.addSubview(&view);
        on.addSubview(&over);
        Web { over, view, _ear: ear, heard, begun: Instant::now(), ready: false, focus: 0, faults: vec![] }
    }
    pub fn run(&self, script: &str) {
        // Safety: as WebKit declares it. Nobody waits for the answer.
        if self.ready { unsafe { let _: () = msg_send![&*self.view, evaluateJavaScript: &*NSString::from_str(script), completionHandler: None::<&DynBlock<dyn Fn(*mut AnyObject, *mut AnyObject)>>]; } }
    }
    /// Whether this place, counted from the upper left, belongs to the page.
    pub fn on(&self, x: f64, y: f64) -> bool { inside(&self.heard.regions.borrow(), x, y) }
    pub fn hide(&self, on: bool) { self.over.setHidden(on); }
    /// Whether it has the keyboard.
    pub fn first(&self, window: &NSWindow) -> bool { window.firstResponder().is_some_and(|r| std::ptr::addr_eq(Retained::as_ptr(&r), Retained::as_ptr(&self.view))) }
    /// The page gets the keyboard, or gives it back.
    pub fn keyboard(&self, window: &NSWindow, on: bool) { let view: &NSResponder = &self.view; window.makeFirstResponder(on.then_some(view)); }
    /// What has been said since this was last asked, each a list that begins with a word. An error if the page is no use any more.
    pub fn news(&mut self) -> Result<Vec<Value>, String> {
        if self.heard.stopped.get() { return Err("The page stopped.".into()); }
        if !self.ready && self.begun.elapsed() > PATIENCE { return Err("The page did not come up.".into()); }
        let mut all = vec![];
        for v in self.heard.news.take() {
            match v[0].as_str() {
                Some("focus") => self.focus = v[1].as_u64().unwrap_or(0),
                Some("regions") => *self.heard.regions.borrow_mut() = v[1].as_array().into_iter().flatten().filter_map(Value::as_f64).collect(),
                Some("ready") => self.ready = true,
                Some("fail") => {
                    let why = v[1].as_str().unwrap_or("").to_string();
                    if !self.ready { return Err(why); }
                    eprintln!("The page: {why}");
                    self.faults.push(why);
                }
                _ => all.push(v),
            }
        }
        Ok(all)
    }
}
impl Drop for Web { fn drop(&mut self) { self.over.removeFromSuperview(); } }

/// Puts something into a page's script.
pub fn fill(page: &str, now: &Value) -> String { page.replace("/*now*/", &now.to_string().replace('<', "\\u003c")) } // a < could end the script
