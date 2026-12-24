//! The city comes in stretches: the street near the camera with all its details, and towers in the distance. Each can be built at
//! any time and in any order, from its number alone.

use crate::builder::{Chunk, Vertex};
use crate::city;
use crate::path::{L, chunk};
use crate::render::{PAINTERS, painter};

/// Which stretch it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A part of the street with all its details.
    Near(i32),
    /// Towers in the distance.
    Far(i32),
}

impl Key {
    /// Where along the avenue it begins, in meters.
    pub fn begins(self) -> f64 {
        match self {
            Key::Near(i) => f64::from(i) * L,
            Key::Far(i) => f64::from(i) * city::FAR,
        }
    }

    pub fn is_far(self) -> bool {
        matches!(self, Key::Far(_))
    }

    /// This takes a while, so better do it out of the way.
    pub fn build(self) -> Chunk {
        let mut chunk = match self {
            Key::Near(i) => city::build_chunk(i),
            Key::Far(i) => city::build_far(i),
        };
        chunk.verts = by_painter(&chunk.verts, chunk.solid as usize);
        chunk
    }
}

/// Solid faces in the order of who paints them, and then the others.
fn by_painter(verts: &[Vertex], solid: usize) -> Vec<Vertex> {
    let (faces, others) = verts.split_at(solid);
    let mut sorted = Vec::with_capacity(verts.len());
    for one in 0..PAINTERS {
        for face in faces.chunks_exact(4).filter(|f| painter(f[0].mat) == one) {
            sorted.extend_from_slice(face);
        }
    }
    sorted.extend_from_slice(others);
    sorted
}

/// The stretches that are needed around `z`, the most urgent first. `ahead`: how many of the street lie in front of the camera.
pub fn wanted(z: f64, ahead: i32) -> impl Iterator<Item = Key> {
    let here = chunk(z);
    let street = (0..=ahead).flat_map(move |k| [Some(here + k), (1..=2).contains(&k).then_some(here - k)]);
    let there = (z / city::FAR).floor() as i32;
    street.flatten().map(Key::Near).chain((-1..=7).map(move |k| Key::Far(there + k)))
}

/// Whether a stretch is still good for something. Those behind the camera stay for a little longer than they are needed.
pub fn worth_keeping(key: Key, z: f64, ahead: i32) -> bool {
    match key {
        Key::Near(i) => (-3..=ahead).contains(&(i - chunk(z))),
        Key::Far(i) => (-1..=7).contains(&(i - (z / city::FAR).floor() as i32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_wanted_is_kept() {
        for z in [0., 95., 1000.5, -3.] {
            let keys: Vec<Key> = wanted(z, 15).collect();
            assert_eq!(keys.len(), 16 + 2 + 9);
            assert_eq!(keys[..4], [0, 1, -1, 2].map(|k| Key::Near(chunk(z) + k)));
            assert!(keys.iter().all(|k| worth_keeping(*k, z, 15)));
            assert!(!worth_keeping(Key::Near(chunk(z) - 4), z, 15));
        }
    }
}
