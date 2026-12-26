//! Looks once whether the graphics card worked out the lists of hidden.rs as it should, and draws from them. A driver has been
//! seen that did not and said nothing. The city was just missing.

use super::gpu::Gpu;
use super::hidden::Part;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use wgpu::*;

/// What the card needs for a call, as numbers of 4 bytes.
const CALL: usize = 5;
/// What is counted: pixels of the depth that comes first, drawn from the lists; the same drawn directly, to compare; and pixels
/// of the picture drawn from the lists.
pub const COUNTS: usize = 3;
/// The corners of a face, as two triangles.
const QUAD: [u32; 6] = [2, 0, 1, 3, 0, 2];

/// What is odd although it works, or else why it does not.
pub type Verdict = Result<String, String>;

/// A copy of what was worked out for one frame.
pub struct Proof {
    copy: Buffer,
    /// Where the counts are put on their way into the copy.
    counts: Buffer,
    parts: Vec<Part>,
    corners: usize,
    ranges: bool,
    /// 0 until the copy has been asked for, then 1, 2 when it is there, and 3 if it does not come.
    state: Arc<AtomicU32>,
}

impl Proof {
    /// `corners`: how many places there are for corners. `tiles`: bytes of the distances. `ranges`: there is no list of corners,
    /// only calls.
    pub fn new(gpu: &Gpu, parts: &[Part], corners: u32, tiles: u64, ranges: bool) -> Self {
        let counts = (COUNTS * 8) as u64;
        let calls = (parts.len() * CALL * 4) as u64;
        let size = counts + calls * 2 + u64::from(corners) * 4 + tiles;
        Self {
            copy: gpu.buffer("proof", BufferUsages::MAP_READ, size),
            counts: gpu.buffer("counts", BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, counts),
            parts: parts.to_vec(),
            corners: corners as usize,
            ranges,
            state: Arc::default(),
        }
    }

    /// Bytes of all calls, and where the first list of them begins in the copy.
    fn calls(&self) -> [u64; 2] {
        [(self.parts.len() * CALL * 4) as u64, self.counts.size()]
    }

    /// After the list of what was seen in the frame before.
    pub fn note_known(&self, encoder: &mut CommandEncoder, calls: &Buffer) {
        let [size, at] = self.calls();
        encoder.copy_buffer_to_buffer(calls, 0, &self.copy, at, size);
    }

    /// After the list of all that is seen.
    pub fn note_seen(&self, encoder: &mut CommandEncoder, calls: &Buffer, corners: &Buffer, tiles: &Buffer) {
        let [size, first] = self.calls();
        let mut at = first + size;
        for (buffer, size) in [(calls, size), (corners, self.corners as u64 * 4), (tiles, tiles.size())] {
            encoder.copy_buffer_to_buffer(buffer, 0, &self.copy, at, size);
            at += size;
        }
    }

    /// After everything has been drawn.
    pub fn note_counts(&self, encoder: &mut CommandEncoder, counts: &QuerySet) {
        encoder.resolve_query_set(counts, 0..COUNTS as u32, &self.counts, 0);
        encoder.copy_buffer_to_buffer(&self.counts, 0, &self.copy, 0, self.counts.size());
    }

    /// To be called once a frame, after the one that was copied. The verdict, as soon as there is one.
    pub fn verdict(&self) -> Option<Verdict> {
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
                let calls = self.parts.len() * CALL;
                let (counts, rest) = numbers.split_at(COUNTS * 2);
                let counts = std::array::from_fn(|i| counts[i * 2] | counts[i * 2 + 1]);
                let (known, rest) = rest.split_at(calls);
                let (calls, rest) = rest.split_at(calls);
                let (corners, tiles) = rest.split_at(self.corners);
                Some(judge(&self.parts, counts, [known, calls], (!self.ranges).then_some(corners), tiles))
            }
            _ => Some(Ok("nobody could look".into())),
        }
    }
}

/// Whether the lists make sense and something was drawn from them. `corners`: none if the calls are for ranges of all faces.
fn judge(
    parts: &[Part],
    [first, direct, drawn]: [u32; COUNTS],
    [known, calls]: [&[u32]; 2],
    corners: Option<&[u32]>,
    tiles: &[u32],
) -> Verdict {
    let known: u64 = known.as_chunks::<CALL>().0.iter().map(|call| u64::from(call[0] / 6)).sum();
    let mut listed = 0;
    let mut wrong = None;
    for (part, call) in parts.iter().zip(calls.as_chunks::<CALL>().0) {
        let good = match corners {
            Some(corners) => is_list(part, call, corners),
            None => is_range(part, call),
        };
        if good {
            listed += call[0] / 6;
        } else {
            wrong = wrong.or(Some(format!("call {call:?} of {part:?}")));
        }
    }
    let depths = tiles.iter().map(|t| f32::from_bits(*t));
    let near = depths.clone().filter(|d| d.is_nan() || *d <= 0.).count();
    let far = depths.filter(|d| *d >= 1.).count();
    let state = format!(
        "known {known}, listed {listed} in {} parts, drawn {first} {direct} {drawn}, tiles {near} near {far} far of {}",
        parts.len(),
        tiles.len()
    );
    match wrong {
        Some(wrong) => Err(format!("wrong lists; {state}; {wrong}")),
        None if listed == 0 && !parts.is_empty() => Err(format!("nothing listed; {state}")),
        None if drawn == 0 => Err(format!("nothing drawn; {state}")),
        // near ones would hide what is seen
        None if near > tiles.len() / 2 => Err(format!("wrong distances; {state}")),
        // all is there, but less is found to be hidden
        None if known == 0 || first == 0 || direct == 0 || far == tiles.len() => Ok(format!("hides little; {state}")),
        None => Ok(String::new()),
    }
}

/// Whether a call draws from a list with faces of its part, each at most once, in order, and with the right corners.
fn is_list(part: &Part, call: &[u32; CALL], corners: &[u32]) -> bool {
    let [count, rest @ ..] = *call;
    let list = corners.get(part.first_corner as usize..).and_then(|c| c.get(..count as usize));
    let fits = rest == [1, part.first_corner, 0, 0] && count % 6 == 0 && count <= part.faces * 6;
    let mut next = part.first_face;
    list.filter(|_| fits).is_some_and(|list| {
        list.as_chunks::<6>().0.iter().all(|face| {
            let number = face[1] / 4;
            let good = number >= next && number < part.first_face + part.faces;
            next = number + 1;
            good && *face == QUAD.map(|q| number * 4 + q)
        })
    })
}

/// Whether a call draws only faces of its part.
fn is_range(part: &Part, call: &[u32; CALL]) -> bool {
    let [count, instances, first, vertex, instance] = *call;
    let end = first.checked_add(count);
    let inside = first >= part.first_face * 6 && end.is_some_and(|end| end <= (part.first_face + part.faces) * 6);
    inside && [instances, vertex, instance] == [1, 0, 0] && count % 6 == 0 && first % 6 == 0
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
        let says =
            |calls: &[u32], corners: &[u32], tiles: &[u32]| judge(&parts, [1; 3], [calls; 2], Some(corners), tiles);
        assert_eq!(says(&calls, &corners, &tiles), Ok(String::new()));
        let drawn = |counts: [u32; COUNTS]| judge(&parts, counts, [&calls; 2], Some(&corners), &tiles);
        assert!(drawn([1, 1, 0]).unwrap_err().starts_with("nothing drawn"));
        assert!(drawn([0, 1, 1]).unwrap().starts_with("hides little"));
        assert!(judge(&parts, [1; 3], [&[0; 10], &calls], Some(&corners), &tiles).unwrap().contains("known 0"));
        assert!(says(&[0; 10], &corners, &tiles).is_err(), "no calls at all");
        assert!(says(&[0, 1, 0, 0, 0, 0, 1, 18, 0, 0], &corners, &tiles).unwrap_err().starts_with("nothing listed"));
        assert!(says(&calls, &[0; 36], &tiles).is_err(), "no corners");
        assert!(says(&calls, &corners, &[0, 0]).unwrap_err().starts_with("wrong distances"));
        let range = |calls: &[u32]| judge(&parts, [1; 3], [calls; 2], None, &tiles);
        assert_eq!(range(&[6, 1, 12, 0, 0, 18, 1, 18, 0, 0]), Ok(String::new()));
        assert!(range(&[6, 1, 18, 0, 0, 18, 1, 18, 0, 0]).is_err(), "a face of the next part");
        assert!(says(&[600, 1, 0, 0, 0, 0, 1, 18, 0, 0], &corners, &tiles).is_err(), "more than there is");
    }
}
