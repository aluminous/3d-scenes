//! What there is along the streets, and all that sets one kind of thing apart from another.

use super::shapes::Shape;
use super::{Kit, Prop};
use crate::prelude::*;
use crate::vehicles::{ESTATE, SALOON, VAN};

/// Kinds of things. A new one only has to be added here and to `facts`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PropKind {
    Lamp,
    /// a lamp with a banner
    Banner,
    /// hangs over a lane
    Lantern,
    /// a lamp on a low post
    Post,
    /// signals on an arm above the road, and on a long one
    Mast,
    LongMast,
    /// a signal for people on foot
    Stand,
    Cafe,
    Kiosk,
    Stop,
    Bench,
    Bike,
    /// parked along the kerb
    Saloon,
    Estate,
    Van,
    /// parked by a place itself: along the canals, at the airport
    LotSaloon,
    LotEstate,
}

#[derive(Clone, Copy)]
pub(super) enum Look {
    Own(fn(&mut Shape)),
    /// see `vehicle`
    Vehicle(usize),
}
/// A pool of light: how far from the foot of the lamp, how wide, and how bright.
#[derive(Clone, Copy)]
pub(super) struct Shine {
    pub out: f64,
    pub wide: f64,
    pub light: f64,
}
#[derive(Clone, Copy)]
pub struct Facts {
    pub(super) look: Look,
    /// up to which distance the fine shape is drawn, and up to which any
    pub(super) reach: P2,
    /// people have to walk round it: half its width and half its length
    pub solid: Option<P2>,
    pub(super) shine: Option<Shine>,
    /// what it is worth to look at from close by
    pub(super) lively: Option<f64>,
}
impl Facts {
    fn new(look: fn(&mut Shape), fine: f64, any: f64) -> Self {
        Self { look: Look::Own(look), reach: [fine, any], solid: None, shine: None, lively: None }
    }
    fn vehicle(kind: usize, any: f64) -> Self {
        Self { look: Look::Vehicle(kind), reach: [170.0, any], solid: None, shine: None, lively: None }
    }
    fn solid(self, wide: f64, long: f64) -> Self {
        Self { solid: Some([wide, long]), ..self }
    }
    fn shine(self, out: f64, wide: f64, light: f64) -> Self {
        Self { shine: Some(Shine { out, wide, light }), ..self }
    }
    fn lively(self, worth: f64) -> Self {
        Self { lively: Some(worth), ..self }
    }
}

impl PropKind {
    pub fn facts(self) -> Facts {
        use PropKind::*;
        let new = Facts::new;
        match self {
            Lamp => new(|s| s.lamp(), 95.0, 720.0).solid(0.12, 0.12).shine(2.2, 4.6, 1.0),
            Banner => new(|s| s.lamp_with_banner(), 95.0, 720.0).solid(0.12, 0.12).shine(2.2, 4.6, 1.0),
            Lantern => new(|s| s.lantern(), 95.0, 460.0).shine(0.0, 4.0, 0.9),
            Post => new(|s| s.post(), 95.0, 1900.0).solid(0.12, 0.12).shine(0.0, 3.8, 0.95),
            Mast => new(|s| s.mast(5.6, &[5.25]), 95.0, 760.0).solid(0.16, 0.16),
            LongMast => new(|s| s.mast(8.2, &[4.45, 7.75]), 95.0, 760.0).solid(0.16, 0.16),
            Stand => new(|s| s.stand(), 95.0, 420.0).solid(0.1, 0.1),
            Cafe => new(|s| s.cafe(), 95.0, 460.0).solid(1.1, 1.1).lively(3.0),
            Kiosk => new(|s| s.kiosk(), 95.0, 620.0).solid(1.6, 1.6).shine(0.0, 3.6, 0.9).lively(5.0),
            Stop => new(|s| s.bus_stop(), 95.0, 560.0).solid(0.75, 2.1).shine(0.0, 2.6, 0.8).lively(0.0),
            Bench => new(|s| s.bench(), 95.0, 260.0).solid(0.45, 0.95).lively(-1.0),
            Bike => new(|s| s.bike(), f64::INFINITY, 170.0),
            Saloon => Facts::vehicle(SALOON, 1150.0),
            Estate => Facts::vehicle(ESTATE, 1150.0),
            Van => Facts::vehicle(VAN, 1150.0),
            LotSaloon => Facts::vehicle(SALOON, 2700.0),
            LotEstate => Facts::vehicle(ESTATE, 2700.0),
        }
    }
    /// It is a parked car.
    pub(super) fn parked(self) -> bool {
        matches!(self.facts().look, Look::Vehicle(_))
    }
}

impl Kit {
    /// All things about which `what` tells something, kind by kind.
    pub fn with<T: Copy>(&self, what: impl Fn(Facts) -> Option<T>) -> impl Iterator<Item = (T, &Prop)> {
        let mut kinds: Vec<_> = self.list.iter().filter_map(|(k, all)| Some((*k, what(k.facts())?, all))).collect();
        kinds.sort_by_key(|&(k, ..)| k);
        kinds.into_iter().flat_map(|(_, fact, all)| all.iter().map(move |o| (fact, o)))
    }
}
