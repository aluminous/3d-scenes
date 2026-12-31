//! What the graphics card gets to know about everything that moves.

use crate::clips::Clip;
use crate::kinds::Kind;
use crate::math::*;
use bytemuck::{Pod, Zeroable};

/// Bits for the lights of a vehicle.
pub mod lights {
    pub const BRAKES: u8 = 1;
    pub const LEFT: u8 = 2;
    pub const RIGHT: u8 = 4;
    /// Inside a bus.
    pub const SALOON: u8 = 8;
    /// None of the lamps.
    pub const PARKED: u8 = 32;
}

/// A vehicle, a boat or somebody on foot. Places are relative to the camera.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Mover {
    /// The number of a [`Kind`]. For people it is below zero: -1 for the first figure, -2 for the second.
    kind: f32,
    /// What somebody has with them, a set of the bits in `people::item`. The fraction says how far an umbrella is
    /// closed.
    items: f32,
    at: [f32; 3],
    yaw: f32,
    size: f32,
    /// A random number, for colors and small differences.
    seed: f32,
    /// How much longer than wide somebody is.
    tall: f32,
    /// Vehicles: the meters they have rolled. People: which part of a stride they are in, 0 to 1.
    phase: f32,
    /// Light from the sky and from lamps. A sky below zero: as it is at this place in the street.
    light: [f32; 2],
    /// How much there is to see of it, 0 to 1.
    shown: f32,
    pitch: f32,
    /// How far it has come since the frame before, and how far the phase has.
    moved: [f32; 3],
    turned: f32,
    /// Vehicles: how far the front wheels are turned, how far the nose is down, how far it leans, and the [`lights`]
    /// that are on, with the doors as a fraction. People: how they walk, how they stand, how much of the latter there
    /// is, and how far the head is turned.
    pose: [f32; 4],
}

impl Mover {
    pub fn at(&self) -> Vec3 {
        Vec3::from_array(self.at.map(f64::from))
    }

    /// The number of its [`Kind`], if it is not a person.
    pub fn kind(&self) -> Option<usize> {
        (self.kind >= 0.).then_some(self.kind as usize)
    }

    /// Which figure, if it is a person.
    pub fn who(&self) -> usize {
        (-1. - self.kind) as usize
    }

    pub fn items(&self) -> f32 {
        self.items
    }

    pub fn shown(&self) -> f64 {
        f64::from(self.shown)
    }

    /// Everything but the first two numbers, which only say what to draw.
    pub fn instance(&self) -> &[f32; 20] {
        bytemuck::cast_ref::<_, [f32; 22]>(self).last_chunk().expect("22 numbers")
    }
}

/// The headlights of a car, as one lamp in front of it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Beam {
    at: [f32; 3],
    pub radius: f32,
    pub color: [f32; 3],
    /// 4, and which way it shines as a fraction: 0 to 1 all the way round.
    pub kind: f32,
}

impl Beam {
    pub fn at(&self) -> Vec3 {
        Vec3::from_array(self.at.map(f64::from))
    }
}

/// No more headlights than this are lit at a time.
const BEAMS: usize = 48;

/// What there is to see of something, before it is seen from the camera. The members mean the same as in [`Mover`].
#[derive(Clone, Copy, Debug)]
pub(super) struct Sight {
    pub at: Vec3,
    pub yaw: f64,
    pub pitch: f64,
    pub size: f64,
    pub seed: f64,
    pub tall: f64,
    pub phase: f64,
    pub light: [f64; 2],
    pub shown: f64,
    pub moved: Vec3,
    pub turned: f64,
    pub pose: [f64; 4],
}

/// Out in the open, where the light is that of the street.
pub(super) const OUTSIDE: [f64; 2] = [-1., 0.];

/// Something that stands still in the open.
pub(super) const SIGHT: Sight = Sight {
    at: Vec3::ZERO,
    yaw: 0.,
    pitch: 0.,
    size: 1.,
    seed: 0.,
    tall: 1.,
    phase: 0.,
    light: OUTSIDE,
    shown: 1.,
    moved: Vec3::ZERO,
    turned: 0.,
    pose: [0.; 4],
};

/// How somebody holds themselves: how they walk and how they stand or sit, how much of the latter there is, 0 to 1,
/// and how far the head is turned to the left.
pub(super) fn pose(walks: Clip, stands: Clip, still: f64, look: f64) -> [f64; 4] {
    [f64::from(walks as u8), f64::from(stands as u8), still, look]
}

/// The records of one frame.
#[derive(Clone, Debug, Default)]
pub(super) struct Records {
    /// Where the camera is.
    pub eye: Vec3,
    pub movers: Vec<Mover>,
    pub beams: Vec<Beam>,
}

impl Records {
    pub fn begin(&mut self, eye: Vec3) {
        self.eye = eye;
        self.movers.clear();
        self.beams.clear();
    }

    pub fn thing(&mut self, kind: Kind, s: &Sight) {
        self.put(f64::from(kind as u8), 0., s);
    }

    /// `items`: see [`Mover::items`].
    pub fn person(&mut self, who: usize, items: f64, s: &Sight) {
        self.put(-1. - who as f64, items, s);
    }

    fn put(&mut self, kind: f64, items: f64, s: &Sight) {
        if s.shown <= 0.01 {
            return;
        }
        self.movers.push(Mover {
            kind: kind as f32,
            items: items as f32,
            at: three(s.at - self.eye),
            yaw: s.yaw as f32,
            size: s.size as f32,
            seed: s.seed as f32,
            tall: s.tall as f32,
            phase: s.phase as f32,
            light: s.light.map(|v| v as f32),
            shown: s.shown as f32,
            pitch: s.pitch as f32,
            moved: three(s.moved),
            turned: s.turned as f32,
            pose: s.pose.map(|v| v as f32),
        });
    }

    /// The headlights of a car whose nose is at `nose`.
    pub fn beam(&mut self, nose: Vec3, yaw: f64) {
        if self.beams.len() == BEAMS {
            return;
        }
        let ahead = v3(yaw.sin(), 0., yaw.cos()) * 7.6;
        self.beams.push(Beam {
            at: three(nose + ahead - self.eye),
            radius: 9.6,
            color: [176., 146., 104.],
            kind: (4. + modulo(yaw / TAU, 1.) * 0.99) as f32,
        });
    }
}

fn three(v: Vec3) -> [f32; 3] {
    v.to_array().map(|v| v as f32)
}
