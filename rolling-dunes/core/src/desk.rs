//! Long work in which the processor and the graphics card take turns: the one works something out bit by bit (`work.rs`), and now
//! and then it has the other let the wind blow, some steps with each picture.

use crate::gpu::Gpu;
use crate::make::{Ground, Grown, Making};
use crate::terrain::{Base, Pace};
use crate::wind::Works;
use crate::work::{Bits, Work};
use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use wgpu::Texture;

/// What only the graphics card can do.
enum Order {
    All(Box<Making>),
    /// Gets to know all of a land, for finer squares in it.
    Lay(Rc<Base>),
    /// The wind is to go over a finer square; then it does.
    Begin(Ground),
    Blow,
}

/// Where both leave what they have for each other.
pub(crate) struct Desk {
    pub works: Rc<Works>,
    order: Option<Order>,
    done: Option<Ground>,
    grown: Option<Grown>,
}

pub(crate) type Shared = Rc<RefCell<Desk>>;

/// Waits until the graphics card has done it.
async fn done(desk: &Shared, order: Order) {
    desk.borrow_mut().order = Some(order);
    let mut work = Work::default();
    while desk.borrow().order.is_some() {
        work.stop().await;
    }
}

async fn ground(desk: &Shared, order: Order) -> Ground {
    done(desk, order).await;
    desk.borrow_mut().done.take().expect("what was made")
}

/// Has all of a land made.
pub(crate) async fn made(desk: &Shared, making: Making) -> Ground {
    ground(desk, Order::All(making.into())).await
}

/// Gets ready for finer squares in a land.
pub(crate) async fn laid(desk: &Shared, base: Rc<Base>) {
    done(desk, Order::Lay(base)).await;
}

/// Lets the wind blow over a finer square, which lies in the one before.
pub(crate) async fn blown(desk: &Shared, square: Ground) -> Ground {
    ground(desk, Order::Begin(square)).await
}

impl Desk {
    /// Goes on with what is asked for, for so many steps of wind.
    fn go_on(&mut self, gpu: &Gpu, steps: usize, pieces: usize) {
        self.order = match self.order.take() {
            None => None,
            Some(Order::All(mut making)) => {
                self.done = making.go_on(gpu, steps, pieces);
                self.done.is_none().then_some(Order::All(making))
            }
            Some(Order::Lay(base)) => match &mut self.grown {
                // one after the other: each takes a moment
                None => {
                    let (recipe, ground) = (base.recipe.clone(), base.ground.clone());
                    self.grown = Some(Grown::new(gpu, self.works.clone(), recipe, ground));
                    Some(Order::Lay(base))
                }
                Some(grown) => (!grown.lay(gpu, pieces)).then_some(Order::Lay(base)),
            },
            Some(Order::Begin(square)) => {
                self.grown.as_mut().expect("a land").begin(gpu, square);
                Some(Order::Blow)
            }
            Some(Order::Blow) => {
                let grown = self.grown.as_mut().expect("a land");
                self.done = grown.go_on(gpu, steps, pieces).then(|| grown.grounds().last().expect("a square").clone());
                self.done.is_none().then_some(Order::Blow)
            }
        };
    }

    /// What the finer squares needed takes much memory.
    pub fn clear(&mut self) {
        self.grown = None;
    }
}

/// Such work, until it is done.
pub(crate) struct Errand<T> {
    desk: Shared,
    pace: Pace,
    work: Bits<T>,
}

impl<T> Errand<T> {
    /// `pace`: what is known already of how quick the graphics card is.
    pub fn new<F: Future<Output = T> + 'static>(works: Rc<Works>, pace: Pace, work: impl FnOnce(Shared) -> F) -> Self {
        let desk = Rc::new(RefCell::new(Desk { works, order: None, done: None, grown: None }));
        Self { desk: desk.clone(), pace, work: Bits::new(work(desk)) }
    }

    /// Goes on beside a picture that comes `dt` seconds after the last one: `most` seconds of the graphics card at once, or so
    /// many pieces of 0.2 ms of the processor. What it was for, once it is done.
    pub fn go_on(&mut self, gpu: &Gpu, dt: f32, most: f32, pieces: usize) -> Option<T> {
        let steps = self.pace.next(gpu, dt, most);
        if self.desk.borrow().order.is_none() {
            return self.work.go_on(pieces);
        }
        if let Some(steps) = steps {
            let mut desk = self.desk.borrow_mut();
            desk.go_on(gpu, steps, pieces);
            self.pace.begun(gpu, &desk.works);
        }
        None
    }

    /// All of the land in which finer squares are made, once the graphics card knows it.
    pub fn land(&self) -> Option<Texture> {
        self.desk.borrow().grown.as_ref()?.land().cloned()
    }

    /// How much of the finer square is done over which the wind blows now, 0 to 1.
    pub fn share(&self) -> f32 {
        let desk = self.desk.borrow();
        match (&desk.order, &desk.grown) {
            (Some(Order::Blow), Some(grown)) => grown.share(),
            // done, but nobody has taken it yet
            _ if desk.done.is_some() => 1.,
            _ => 0.,
        }
    }
}
