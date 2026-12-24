//! Everybody on foot, and what they are up to.

use super::stops::StopId;
use crate::clips::Clip;
use crate::math::*;
use std::ops::{Index, IndexMut};

/// Somebody on foot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Walker {
    /// Which figure, how they walk, how they stand and what they have with them.
    pub who: usize,
    pub clip: Clip,
    pub stance: Clip,
    pub items: u8,
    pub size: f64,
    /// Random numbers from 0 to 1 that stay with them: for many small things, for who stays at home when fewer are
    /// about, for who takes an umbrella, and for which part of the footway they like.
    pub seed: f64,
    pub rank: f64,
    pub luck: f64,
    pub lane: f64,

    /// Which side of the street they are on, and which way along it they go: 1 or -1.
    pub side: f64,
    pub way: f64,
    /// Meters from the middle of the street, and along it.
    pub off: f64,
    pub z: f64,
    /// Whether they keep to the path in the middle of the gardens.
    pub garden: bool,

    /// Meters a second: what they like, what they do, and that as a direction, across the street and along it.
    pub pace: f64,
    pub speed: f64,
    pub motion: Vec2,
    /// Which part of a stride they are in, and how much they stand rather than walk.
    pub phase: f64,
    pub still: f64,
    /// Which way they face, and how far the head is turned from that.
    pub yaw: Option<f64>,
    pub look: f64,
    /// How much there is to see of them, 0 to 1.
    pub shown: f64,

    pub doing: Doing,
    /// The last bus stop and the last crossing they made up their mind about.
    pub stop_seen: Option<StopId>,
    pub crossing_seen: Option<i32>,

    pub course: Course,
    pub umbrella: Umbrella,

    /// Of two who walk together, one leads the way and knows the other, who follows and knows the one who leads.
    pub mate: Option<Mate>,
    pub lead: Option<Id>,
    /// How much two who walk together go one behind the other, 0 to 1.
    pub file: f64,

    pub drawn: Option<Drawn>,
}

/// What somebody is doing. Points are meters from the middle of the street, and along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Doing {
    Walking,
    /// On the way to a place in the queue for the bus, and there.
    ToQueue {
        stop: StopId,
        slot: usize,
        to: Vec2,
    },
    Queuing {
        stop: StopId,
        slot: usize,
        face: f64,
    },
    /// First to the curb, then through the door.
    Boarding {
        stop: StopId,
        curb: Option<Vec2>,
        door: Vec2,
    },
    /// On the bus. Whoever is gone fades away.
    Gone,
    /// Off the bus, to the footway.
    Alighting {
        to: Vec2,
    },
    /// On the way to a crossing, waiting there, and going over.
    ToCurb {
        crossing: i32,
        slot: usize,
        to: Vec2,
    },
    AtCurb {
        crossing: i32,
        slot: usize,
        waited: f64,
        patience: f64,
    },
    Crossing {
        crossing: i32,
        to: Vec2,
    },
}

/// The line that somebody takes along the footway: meters from the middle of it, outwards.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Course {
    /// Where they are.
    pub now: Option<f64>,
    /// Where they are heading, if they walk along, and that again without jumps.
    pub aim: Option<f64>,
    pub smooth_aim: f64,
    /// Seconds until they look again how to get past the others.
    pub think: f64,
    /// How fast they get on behind somebody who is in the way.
    pub held_up: Option<f64>,
    /// Whether two who walk together would rather go one behind the other here.
    pub in_file: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Umbrella {
    /// 1 is open, or not there at all.
    pub open: f64,
    /// For how many seconds they have wanted to put it up or away.
    pub urge: f64,
    /// How they walked before, with what, and how fast.
    pub before: Option<(Clip, u8, f64)>,
}

/// Whoever walks along with somebody.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mate {
    pub id: Id,
    /// How many meters to the side of the other they walk, to the right if below zero.
    pub beside: f64,
}

/// How somebody was drawn in the frame before.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn {
    pub at: Vec3,
    pub phase: f64,
}

impl Walker {
    /// Somebody average who walks along, for now in the middle of the street.
    pub fn new(side: f64, way: f64, z: f64) -> Self {
        Self {
            who: 0,
            clip: Clip::Walk,
            stance: Clip::Stand,
            items: 0,
            size: 1.,
            seed: 0.5,
            rank: 0.,
            luck: 0.5,
            lane: 0.5,
            side,
            way,
            off: 0.,
            z,
            garden: false,
            pace: 0.,
            speed: 0.,
            motion: Vec2::ZERO,
            phase: 0.,
            still: 0.,
            yaw: None,
            look: 0.,
            shown: 1.,
            doing: Doing::Walking,
            stop_seen: None,
            crossing_seen: None,
            course: Course::default(),
            umbrella: Umbrella { open: 1., urge: 0., before: None },
            mate: None,
            lead: None,
            file: 0.,
            drawn: None,
        }
    }

    pub fn is_walking(&self) -> bool {
        matches!(self.doing, Doing::Walking)
    }

    pub fn is_gone(&self) -> bool {
        matches!(self.doing, Doing::Gone)
    }
}

/// Where in the crowd somebody is kept. It stays the same until they leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Id(usize);

#[derive(Clone, Debug, Default)]
pub(super) struct Crowd {
    /// Those who have left keep their place until somebody new gets it.
    places: Vec<Walker>,
    free: Vec<Id>,
    /// Everybody who is there, in the order of `z` since the last call of `line_up`. New ones come at the end.
    row: Vec<Id>,
}

impl Index<Id> for Crowd {
    type Output = Walker;

    fn index(&self, id: Id) -> &Walker {
        &self.places[id.0]
    }
}

impl IndexMut<Id> for Crowd {
    fn index_mut(&mut self, id: Id) -> &mut Walker {
        &mut self.places[id.0]
    }
}

impl Crowd {
    pub fn clear(&mut self) {
        self.places.clear();
        self.free.clear();
        self.row.clear();
    }

    pub fn len(&self) -> usize {
        self.row.len()
    }

    pub fn add(&mut self, walker: Walker) -> Id {
        let id = if let Some(id) = self.free.pop() {
            self[id] = walker;
            id
        } else {
            self.places.push(walker);
            Id(self.places.len() - 1)
        };
        self.row.push(id);
        id
    }

    /// Two who walk together come and go together: `leaves` is asked about the one who leads.
    pub fn remove(&mut self, leaves: impl Fn(Id, &Walker) -> bool) {
        let Self { places, free, row } = self;
        row.retain(|&id| {
            let judged = places[id.0].lead.unwrap_or(id);
            let stays = !leaves(judged, &places[judged.0]);
            if !stays {
                free.push(id);
            }
            stays
        });
    }

    pub fn line_up(&mut self) {
        let Self { places, row, .. } = self;
        settle(row, |id| places[id.0].z);
    }

    /// Who is at place `i` in the row.
    pub fn at(&self, i: usize) -> Id {
        self.row[i]
    }

    pub fn ids(&self) -> impl Iterator<Item = Id> {
        self.row.iter().copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Walker> {
        self.ids().map(|id| &self[id])
    }

    /// Everybody but those who follow somebody.
    pub fn leaders(&self) -> impl Iterator<Item = &Walker> {
        self.iter().filter(|w| w.lead.is_none())
    }

    /// Whoever is not further than `reach` meters along the street from `z`, the place of number `i` in the row: first
    /// those before them in the row, then those after them.
    pub fn around(&self, i: usize, z: f64, reach: f64) -> impl Iterator<Item = (Id, &Walker)> {
        let near = move |id: &Id| (self[*id].z - z).abs() <= reach;
        let before = self.row[..i].iter().rev().copied().take_while(near);
        let after = self.row[i + 1..].iter().copied().take_while(near);
        before.chain(after).map(|id| (id, &self[id]))
    }
}

/// Puts a list in order that nearly is so already. What is equal keeps its order.
pub(super) fn settle<T>(list: &mut [T], key: impl Fn(&T) -> f64) {
    for i in 1..list.len() {
        let mut j = i;
        while j > 0 && key(&list[j - 1]) > key(&list[j]) {
            list.swap(j - 1, j);
            j -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn somebody(z: f64) -> Walker {
        Walker::new(1., 1., z)
    }

    fn row(crowd: &Crowd) -> Vec<f64> {
        crowd.iter().map(|w| w.z).collect()
    }

    #[test]
    fn ids_stay_valid_when_others_come_and_go() {
        let mut crowd = Crowd::default();
        let ids = [50., 40., 30., 20., 10.].map(|z| crowd.add(somebody(z)));
        crowd.line_up();
        assert_eq!(row(&crowd), [10., 20., 30., 40., 50.]);
        crowd.remove(|id, _| id == ids[1] || id == ids[3]);
        assert_eq!([crowd[ids[0]].z, crowd[ids[2]].z, crowd[ids[4]].z], [50., 30., 10.]);
        // a new one may get the place of one who has left, but nobody else's
        let new = crowd.add(somebody(35.));
        assert!(![ids[0], ids[2], ids[4]].contains(&new));
        crowd.line_up();
        assert_eq!(row(&crowd), [10., 30., 35., 50.]);
    }

    #[test]
    fn two_who_walk_together_leave_together() {
        let mut crowd = Crowd::default();
        let lead = crowd.add(somebody(10.));
        let id = crowd.add(Walker { lead: Some(lead), ..somebody(90.) });
        crowd[lead].mate = Some(Mate { id, beside: 0.6 });
        let other = crowd.add(somebody(20.));
        // where the second one is does not matter
        crowd.remove(|_, w| w.z > 80.);
        assert_eq!(crowd.len(), 3);
        crowd.remove(|_, w| w.z < 15.);
        assert_eq!(crowd.ids().collect::<Vec<_>>(), [other]);
    }

    #[test]
    fn what_is_equal_keeps_its_order() {
        let mut list = [(2., 'a'), (1., 'b'), (2., 'c'), (1., 'd')];
        settle(&mut list, |v| v.0);
        assert_eq!(list.map(|v| v.1), ['b', 'd', 'a', 'c']);
    }
}
