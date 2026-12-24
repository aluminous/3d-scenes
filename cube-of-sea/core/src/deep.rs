//! The deep: open water over an old lava ridge, far below. A humpback whale, a pod of dolphins and a shoal of small fish pass
//! through it.

use std::f64::consts::TAU;
use std::rc::Rc;

use crate::Quality;
use crate::dolphins::Pod;
use crate::fish;
use crate::humpback::Whale;
use crate::math::{V3, mix, mix3, smooth, v3};
use crate::ocean::{GRAVITY, HALF, Ocean};
use crate::reach::Ray;
use crate::shape::Fine;
use crate::terrain::{Baked, Spot, fbm, noise, soft_min};
use crate::things::{Kind, Rig, Shoal, Skin, row};
use crate::whales;
use crate::work::Job;
use crate::world::{Found, Life, World};

fn ridged(mut x: f64, mut z: f64) -> f64 {
    let (mut sum, mut a) = (0.0, 1.0);
    for _ in 0..4 {
        sum += a * (1.0 - 2.2 * noise(x, z).abs());
        x = x * 2.1 + 7.7;
        z = z * 2.1 - 3.1;
        a *= 0.48;
    }
    sum
}

pub fn height(x: f64, z: f64) -> f64 {
    let d = soft_min(z + HALF, x + HALF, 3.4) + 0.7 * noise(x * 0.4 + 3.0, z * 0.4 + 12.0);
    let mud = -8.95 + 0.34 * noise(x * 0.24 + 6.0, z * 0.24) + 0.10 * noise(x * 0.8, z * 0.8 + 21.0);
    let rock = -6.75 - 0.66 * d + 0.62 * ridged(x * 0.42 + 4.0, z * 0.42 + 1.0) + 0.9 * smooth(0.12, 0.5, noise(x * 0.33 + 50.0, z * 0.33 + 9.0));
    -soft_min(-mud, -rock, 0.4)
}
/// Where the rock is too steep for the mud: 1.
fn bare(x: f64, z: f64, slope: f64) -> f64 {
    smooth(0.35, 0.8, slope + 0.35 * noise(x * 1.7 + 11.0, z * 1.7))
}
pub fn relief(x: f64, z: f64, _h: f64, slope: f64) -> f64 {
    bare(x, z, slope) * 0.07 * fbm(x * 3.1, z * 3.1, 3, 0.5) + 0.012 * noise(x * 6.0, z * 6.0)
}
pub fn tint(x: f64, z: f64, spot: &Spot) -> [f64; 4] {
    let light = mix(0.4, 1.0, spot.open) * (1.0 + 0.5 * noise(x * 1.3 + 90.0, z * 1.3));
    let [r, g, b] = mix3([0.30, 0.28, 0.25], [0.125, 0.135, 0.15], bare(x, z, spot.slope)).map(|c| c * light);
    [r, g, b, 1.0]
}

struct Deep {
    /// The whale, the dolphins and, unless everything is to be as in the original, the shoal.
    kinds: Vec<Kind>,
    whale: Whale,
    pod: Pod,
    /// Points along the spine of the whale after the last step.
    bones: [V3; 7],
}

impl Life for Deep {
    fn kinds(&self) -> &[Kind] {
        &self.kinds
    }
    fn reset(&mut self) {
        self.whale = Whale::default();
        self.pod = Pod::new(self.pod.size());
        self.bones = self.whale.bones();
    }

    /// The yacht is no match for a whale's back.
    fn feel(&mut self, world: &mut World, dt: f64) {
        for q in self.bones.iter().filter(|q| q.y >= -0.9) {
            let (gap, away) = (world.off_yacht(*q) - 0.42, (world.boat.pos - *q).with_y(0.0).normalize_or_zero());
            world.boat.v += away * ((-gap).clamp(0.0, 0.5) * 30.0 * dt);
        }
    }
    fn press(&self, ocean: &mut Ocean) {
        for q in &self.bones {
            let s = smooth(-1.1, -0.25, q.y) * smooth(0.5, 0.1, q.y) * self.whale.drive();
            if s > 0.01 {
                ocean.push(q.x, q.z, 0.42, -GRAVITY * 0.07 * s * TAU * 0.42 * 0.42);
            }
        }
    }

    fn live(&mut self, world: &mut World, dt: f64) {
        let n = (dt * 60.0 - 1e-6).ceil();
        for _ in 0..n as usize {
            self.whale.live(world, dt / n);
            self.bones = self.whale.bones();
            self.pod.live(world, dt / n, &self.bones);
        }
    }
    fn show(&mut self, world: &World, ahead: f64) {
        let [big, small, rest @ ..] = &mut self.kinds[..] else { return };
        self.whale.show(big, ahead);
        self.pod.show(small, world.time, ahead);
        if let [Kind { shoal: Some(shoal), .. }] = rest {
            let threats = self.bones.iter().map(|q| row(*q, 1.5)).chain(self.pod.heads().map(|q| row(q, 0.9)));
            let threats = threats.chain(world.fingers.iter().map(|f| row(v3(f.x, -0.6, f.z), 2.4)));
            shoal.threats.clear();
            shoal.threats.extend(threats);
        }
    }

    /// The whale, or nothing.
    fn find(&self, _world: &World, ray: &Ray) -> Option<Found> {
        let meets = |ray: Ray| self.bones.iter().map(|q| ray.past(*q)).any(|(t, gap)| t > 0.0 && gap < 0.5);
        (meets(*ray) || ray.into_water().is_some_and(meets)).then_some(Found::Animal(0))
    }
    fn poke(&mut self, _world: &mut World, _found: Found) {
        self.whale.rouse();
    }
}

/// Builds everything that lives there.
pub fn fill(_ground: Rc<Baked>, quality: Quality, error: f64) -> Job<Box<dyn Life>> {
    let (fine, dolphins) = if quality == Quality::Low { (1.35, 4) } else { (1.0, 5) };
    Job::new(async move {
        let big = whales::whale(0.0078 * fine).await.lighten(error / 4.4).await;
        let small = whales::dolphin(0.0110 * fine).await.lighten(error).await;
        let mut kinds = vec![
            Kind::new(big, Rig::Spine { lag: 2.2, sideways: false }, Skin::Whale, [0.7, 0.3, 0.0]),
            Kind::new(small, Rig::Spine { lag: 2.6, sideways: false }, Skin::Plain, [0.7, 0.24, 0.0]),
        ];
        if error > 0.0 {
            const SIZE: f64 = 0.15;
            let model = fish::build(&fish::SLIM, Fine::Rough);
            let shoal = Shoal { count: quality.fineness().shoal, size: SIZE, floor: -5.2, rates: [0.22, 0.61, 0.53, 0.47], threats: vec![] };
            kinds.push(Kind { over: false, shoal: Some(shoal), ..Kind::new(model, Rig::Spine { lag: 3.4, sideways: true }, Skin::Fish, [1.2, 0.3, 0.1]) });
        }
        let (whale, pod) = (Whale::default(), Pod::new(dolphins));
        Box::new(Deep { kinds, bones: whale.bones(), whale, pod }) as Box<dyn Life>
    })
}
