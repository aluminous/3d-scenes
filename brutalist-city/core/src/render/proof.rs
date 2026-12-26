//! Looks once whether the graphics card worked out the lists of hidden.rs as it should. Drivers have been seen that take a
//! shader without a word and then do something else. The city would just be missing.

use super::gpu::Gpu;
use super::hidden::Part;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use wgpu::*;

/// What the card needs for a call, as numbers of 4 bytes.
const CALL: usize = 5;
/// The corners of a face, as two triangles.
const QUAD: [u32; 6] = [2, 0, 1, 3, 0, 2];

/// A copy of what was worked out for one frame.
pub struct Proof {
    copy: Buffer,
    parts: Vec<Part>,
    corners: usize,
    /// 0 until the copy has been asked for, then 1, 2 when it is there, and 3 if it does not come.
    state: Arc<AtomicU32>,
}

impl Proof {
    /// Copies the lists. `corners`: how many places there are for corners.
    pub fn new(gpu: &Gpu, encoder: &mut CommandEncoder, parts: &[Part], corners: u32, from: [&Buffer; 3]) -> Self {
        let sizes = [(parts.len() * CALL) as u64 * 4, u64::from(corners) * 4, from[2].size()];
        let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let copy = gpu.buffer("proof", usage, sizes.iter().sum());
        let mut at = 0;
        for (buffer, size) in from.iter().zip(sizes) {
            encoder.copy_buffer_to_buffer(buffer, 0, &copy, at, size);
            at += size;
        }
        Self { copy, parts: parts.to_vec(), corners: corners as usize, state: Arc::default() }
    }

    /// To be called once a frame, after the one that was copied. The verdict, as soon as there is one.
    pub fn verdict(&self) -> Option<Result<(), String>> {
        match self.state.load(SeqCst) {
            0 => {
                self.state.store(1, SeqCst);
                let state = self.state.clone();
                self.copy.map_async(MapMode::Read, .., move |r| state.store(if r.is_ok() { 2 } else { 3 }, SeqCst));
                None
            }
            1 => None,
            2 => {
                let bytes = self.copy.get_mapped_range(..).ok()?;
                let numbers: Vec<u32> = bytemuck::pod_collect_to_vec(&bytes);
                let (calls, rest) = numbers.split_at(self.parts.len() * CALL);
                let (corners, tiles) = rest.split_at(self.corners);
                Some(judge(&self.parts, calls, corners, tiles))
            }
            _ => Some(Ok(())),
        }
    }
}

/// Whether the lists make sense. If not, what is wrong with them.
fn judge(parts: &[Part], calls: &[u32], corners: &[u32], tiles: &[u32]) -> Result<(), String> {
    let mut listed = 0;
    let mut wrong = None;
    for (part, call) in parts.iter().zip(calls.as_chunks::<CALL>().0) {
        let [count, rest @ ..] = *call;
        let list = corners.get(part.first_corner as usize..).and_then(|c| c.get(..count as usize));
        let fits = rest == [1, part.first_corner, 0, 0] && count % 6 == 0 && count <= part.faces * 6;
        let list = list.filter(|_| fits).unwrap_or(&[]);
        // every face at most once, in order, and with the right corners
        let mut next = part.first_face;
        let good = list.as_chunks::<6>().0.iter().all(|face| {
            let number = face[1] / 4;
            let good = number >= next && number < part.first_face + part.faces;
            next = number + 1;
            good && *face == QUAD.map(|q| number * 4 + q)
        });
        if !fits || !good {
            wrong = wrong.or(Some(format!("call {call:?} of {part:?}, list {:?}", &list[..list.len().min(12)])));
        }
        listed += list.len() / 6;
    }
    let depths = tiles.iter().map(|t| f32::from_bits(*t));
    let near = depths.clone().filter(|d| d.is_nan() || *d <= 0.).count();
    let far = depths.filter(|d| *d >= 1.).count();
    let state = format!("{listed} faces in {} parts, {near} near and {far} far of {} tiles", parts.len(), tiles.len());
    match wrong {
        Some(wrong) => Err(format!("{state}; {wrong}")),
        None if listed == 0 && !parts.is_empty() => Err(format!("nothing listed; {state}")),
        None if near > tiles.len() / 2 => Err(format!("no distances; {state}")),
        None if listed > 1000 && far == tiles.len() => Err(format!("nothing drawn; {state}")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_good_lists_from_bad_ones() {
        let part = |first_corner, first_face| Part { first_corner, first_face, faces: 3, pieces: 1, ..Part::default() };
        let parts = [part(0, 0), part(18, 3)];
        let calls = [12, 1, 0, 0, 0, 0, 1, 18, 0, 0];
        let mut corners = [0; 36];
        corners[..12].copy_from_slice(&[2, 0, 1, 3, 0, 2, 10, 8, 9, 11, 8, 10]);
        let tiles = [0.5_f32, 1.].map(f32::to_bits);
        let says = |calls: &[u32], corners: &[u32], tiles: &[u32]| judge(&parts, calls, corners, tiles);
        assert_eq!(says(&calls, &corners, &tiles), Ok(()));
        assert!(says(&[0; 10], &corners, &tiles).is_err(), "no calls at all");
        assert!(says(&[0, 1, 0, 0, 0, 0, 1, 18, 0, 0], &corners, &tiles).unwrap_err().starts_with("nothing listed"));
        assert!(says(&calls, &[0; 36], &tiles).is_err(), "no corners");
        assert!(says(&calls, &corners, &[0, 0]).unwrap_err().starts_with("no distances"));
        assert!(says(&[600, 1, 0, 0, 0, 0, 1, 18, 0, 0], &corners, &tiles).is_err(), "more than there is");
    }
}
