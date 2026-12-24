//! Lets the tools in `bin/numbers.rs` follow the generator step by step. Does nothing in a normal build.

#[cfg(feature = "tools")]
mod on {
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeSet, HashSet};

    /// The start of a step: how many random numbers were drawn and how many corners were built before it.
    #[derive(Clone, Debug)]
    pub struct Entry {
        pub name: String,
        pub draws: u64,
        pub corners: u64,
    }
    thread_local! {
        static DRAWS: Cell<u64> = const { Cell::new(0) };
        static CORNERS: Cell<u64> = const { Cell::new(0) };
        static TRACE: RefCell<Option<Vec<Entry>>> = const { RefCell::new(None) };
        static SKIP: RefCell<HashSet<String>> = RefCell::default();
        static MISSING: RefCell<BTreeSet<String>> = RefCell::default();
    }
    pub fn draw() {
        DRAWS.set(DRAWS.get() + 1);
    }
    pub fn corner() -> u64 {
        CORNERS.set(CORNERS.get() + 1);
        CORNERS.get()
    }
    /// Starts to follow; the steps in `skip` are left out.
    pub fn start(skip: &[String]) {
        DRAWS.set(0);
        CORNERS.set(0);
        TRACE.set(Some(Vec::new()));
        SKIP.set(skip.iter().cloned().collect());
        MISSING.set(BTreeSet::new());
    }
    pub fn take() -> (Vec<Entry>, Vec<String>) {
        (TRACE.take().unwrap_or_default(), MISSING.take().into_iter().collect())
    }
    pub fn enter(name: &str) -> bool {
        TRACE.with_borrow_mut(|t| {
            if let Some(t) = t {
                t.push(Entry { name: name.into(), draws: DRAWS.get(), corners: CORNERS.get() });
            }
        });
        SKIP.with_borrow(|s| s.contains(name))
    }
    pub fn missing(name: &str) {
        enter(name);
        MISSING.with_borrow_mut(|m| m.insert(name.into()));
    }
}
#[cfg(feature = "tools")]
pub use on::*;

#[cfg(not(feature = "tools"))]
pub fn missing(_name: &str) {}

/// Marks the start of a step that the original has under this name. The tools can leave it out on both sides:
/// it then returns at once, with the second argument if there is one.
#[macro_export]
macro_rules! step {
    ($name:literal) => {
        #[cfg(feature = "tools")]
        if $crate::probe::enter($name) {
            return;
        }
    };
    ($name:literal, $none:expr) => {
        #[cfg(feature = "tools")]
        if $crate::probe::enter($name) {
            return $none;
        }
    };
}
/// Stands in for a step that is not written yet; the tools leave it out of the original too.
#[macro_export]
macro_rules! unported {
    ($name:literal) => {
        $crate::probe::missing($name)
    };
    ($name:literal, $none:expr) => {{
        $crate::probe::missing($name);
        $none
    }};
}
