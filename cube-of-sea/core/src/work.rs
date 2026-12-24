//! Long jobs are async functions that pause every so often. They can then run in one go, or in small slices
//! between frames, so that the scene keeps moving meanwhile.

use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

pub struct Job<T>(Pin<Box<dyn Future<Output = T>>>);

impl<T> Job<T> {
    pub fn new(work: impl Future<Output = T> + 'static) -> Self {
        Job(Box::pin(work))
    }
    /// Runs on to the next pause. Gives the result once it is there; do not call it again after that.
    pub fn step(&mut self) -> Option<T> {
        match self.0.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => Some(result),
            Poll::Pending => None,
        }
    }
    pub fn finish(mut self) -> T {
        loop {
            if let Some(result) = self.step() {
                return result;
            }
        }
    }
}

/// A place where a long job may be interrupted.
pub async fn pause() {
    let mut paused = false;
    poll_fn(|_| if std::mem::replace(&mut paused, true) { Poll::Ready(()) } else { Poll::Pending }).await
}
