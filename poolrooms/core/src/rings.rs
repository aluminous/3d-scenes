//! Rings on the water: from whoever moves in it, from what falls into it, and from fingers. How they look: `ring` in `scene.wgsl`.

use crate::math::*;

/// So many at once.
pub const RINGS: usize = 12;
/// How much of one is gone after a second (`ring` in `scene.wgsl`), and after how many of them nothing is to be seen any more.
pub const FADES: f64 = 0.7;
const LASTS: f64 = 7.;

#[derive(Clone, Copy, Debug)]
struct Ring {
    at: [f64; 2],
    born: f64,
    much: f64,
}
impl Ring {
    fn left(&self, now: f64) -> f64 {
        self.much * (-(now - self.born) * FADES).exp()
    }
}

#[derive(Default)]
pub struct Rings {
    all: Vec<Ring>,
}

impl Rings {
    /// Something touches the water at a place, x and z. `much`: 0.1 for a drop, 1 for somebody who falls in. `now`: in seconds.
    pub fn add(&mut self, at: [f64; 2], much: f64, now: f64) {
        // some are still to come
        self.all.retain(|r| (-LASTS..LASTS).contains(&(now - r.born)));
        if self.all.len() == RINGS {
            let weakest = (0..RINGS).min_by(|&a, &b| self.all[a].left(now).total_cmp(&self.all[b].left(now)));
            self.all.swap_remove(weakest.unwrap_or(0));
        }
        self.all.push(Ring { at, born: now, much: clamp(much, 0.05, 1.) });
    }
    pub fn forget(&mut self) {
        self.all.clear();
    }
    /// `Rings` in `scene.wgsl`: where they are, seen from `base`, how old, and how strong; and at the end how many there are.
    pub fn list(&self, base: [f64; 2], now: f64) -> [[f32; 4]; RINGS + 1] {
        let mut list = [[0.; 4]; RINGS + 1];
        let mut count = 0;
        for r in self.all.iter().filter(|r| (0. ..LASTS).contains(&(now - r.born))) {
            list[count] = [r.at[0] - base[0], r.at[1] - base[1], now - r.born, r.much].map(|v| v as f32);
            count += 1;
        }
        list[RINGS][0] = count as f32;
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::QUALITIES;
    use crate::shaders::{self, tests::fields};

    #[test]
    fn shaders_know_as_many() {
        let (_, size) = fields(&shaders::scene(QUALITIES[0]), "Rings");
        assert_eq!(size, size_of_val(&Rings::default().list([0.; 2], 0.)));
    }

    #[test]
    fn a_new_ring_takes_the_place_of_the_weakest() {
        let mut rings = Rings::default();
        for i in 0..RINGS {
            rings.add([i as f64, 0.], if i == 4 { 0.1 } else { 0.5 }, 0.1 * i as f64);
        }
        rings.add([99., 0.], 0.3, 2.);
        let list = rings.list([0.; 2], 2.);
        assert_eq!(list[RINGS][0], RINGS as f32);
        let there = |x: f32| list[..RINGS].iter().any(|r| r[0] == x);
        assert!(there(99.) && there(0.) && !there(4.));
        // and all are gone after a while
        assert_eq!(rings.list([0.; 2], 20.)[RINGS][0], 0.);
        rings.add([1., 1.], 0.3, 20.);
        assert_eq!(rings.list([0.; 2], 20.)[RINGS][0], 1.);
    }
}
