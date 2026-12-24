//! Work that goes on while other work is done.
use std::thread::{Builder, JoinHandle};

/// Something that is being made on a thread of its own, or, where there are no threads, as on a web page, once it is asked for.
pub struct Underway<T> {
    make: fn() -> T,
    thread: Option<JoinHandle<T>>,
}
impl<T: Send + 'static> Underway<T> {
    pub fn new(make: fn() -> T) -> Self {
        Underway { make, thread: Builder::new().spawn(make).ok() }
    }
    pub fn done(self) -> T {
        self.thread.and_then(|t| t.join().ok()).unwrap_or_else(self.make)
    }
}
