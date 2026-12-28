//! Long work that no picture has to wait for: it stops now and then, and whoever wants it done goes on with it when there is
//! time.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// So much work is one piece, which takes about 0.2 ms.
pub const STOP: u32 = 256;

/// Counts what has been done since the last stop.
#[derive(Default)]
pub struct Work {
    since: u32,
}

impl Work {
    /// So much has been done. Stops once for each piece that this makes.
    pub async fn step(&mut self, much: u32) {
        self.since += much;
        while self.since >= STOP {
            let rest = self.since - STOP;
            self.stop().await;
            self.since = rest;
        }
    }

    /// Stops for once.
    pub async fn stop(&mut self) {
        self.since = 0;
        let mut again = false;
        let once = |_: &mut Context| if std::mem::replace(&mut again, true) { Poll::Ready(()) } else { Poll::Pending };
        std::future::poll_fn(once).await;
    }
}

/// Something that is made bit by bit.
pub struct Bits<T, F: ?Sized + Future<Output = T> = dyn Future<Output = T>>(Pin<Box<F>>);

/// The same, but any processor may go on with it.
pub type Anywhere<T> = Bits<T, dyn Future<Output = T> + Send>;

impl<T> Bits<T> {
    pub fn new(work: impl Future<Output = T> + 'static) -> Self {
        Self(Box::pin(work))
    }
}

impl<T> Anywhere<T> {
    pub fn anywhere(work: impl Future<Output = T> + Send + 'static) -> Self {
        Self(Box::pin(work))
    }
}

impl<T, F: ?Sized + Future<Output = T>> Bits<T, F> {
    /// Goes on up to so many stops (`Work`). What it was for, once it is done.
    pub fn go_on(&mut self, pieces: usize) -> Option<T> {
        let mut context = Context::from_waker(Waker::noop());
        (0..pieces).find_map(|_| match self.0.as_mut().poll(&mut context) {
            Poll::Ready(made) => Some(made),
            Poll::Pending => None,
        })
    }

    /// Does all the rest.
    pub fn finish(mut self) -> T {
        self.go_on(usize::MAX).expect("it ends at some time")
    }
}

/// Does work that could stop at once.
pub fn now<T>(work: impl Future<Output = T>) -> T {
    let mut work = std::pin::pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(made) = work.as_mut().poll(&mut context) {
            return made;
        }
    }
}
