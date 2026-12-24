//! People: where they walk, how they cross, what they wear.

use crate::draw::*;
use crate::prelude::*;
use crate::roads::*;
use crate::street::Kit;
use crate::traffic::Traffic;
use crate::walks::*;

/// Somebody who sits or stands about.
#[derive(Clone, Copy, Debug)]
pub struct Folk {
    pub p: P3,
    /// heading on the plan
    pub h: P2,
    /// see `Figure`: -1 and below for those who sit
    pub gait: f64,
    /// number of their clothes
    pub look: usize,
    pub size: f64,
}

/// Shape of a person; `fine` for close by.
pub fn person(fine: bool) -> Buf {
    let _ = fine;
    unported!("personGeometry", Buf::default())
}
pub fn dog() -> Buf {
    unported!("dogGeometry", Buf::default())
}

pub struct People {
    /// number of those who walk
    pub n: usize,
    /// all of them, with the dogs' owners' companions and those who sit
    pub figures: usize,
    pub sets: PeopleSets,
}
/// Shapes for close by and for further away, and dogs.
pub struct PeopleSets {
    pub fine: Crowd<Figure>,
    pub plain: Crowd<Figure>,
    pub dog: Crowd<Figure>,
}

impl People {
    /// `share` is the part of the usual number of people.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        city: &City,
        cx: &Ctx,
        net: &RoadNet,
        ways: &Ways,
        roofs: &Roofs,
        traffic: &mut Traffic,
        kit: &Kit,
        share: f64,
        seed: f64,
    ) -> Self {
        let _ = (city, cx, net, ways, roofs, traffic, share, seed);
        let set = |n| Crowd::new(Buf::default(), n);
        let sets = PeopleSets { fine: set(900), plain: set(9000), dog: set(60) };
        unported!("makePeople", Self { n: 0, figures: kit.folk.len(), sets })
    }
    /// Lets `dt` seconds pass and lists all who are in view.
    pub fn update(&mut self, net: &RoadNet, ways: &Ways, traffic: &mut Traffic, eye: &Eye, dt: f64) {
        let _ = (net, ways, traffic, eye, dt);
    }
}
