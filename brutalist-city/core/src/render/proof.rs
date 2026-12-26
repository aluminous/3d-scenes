//! Looks once whether the graphics card worked out the lists of hidden.rs as it should, and draws from them. A driver has been
//! seen that did not and said nothing. The city was just missing.

use super::gpu::Gpu;
use super::hidden::Part;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use wgpu::*;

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
    /// 0 until the copy has been asked for, then 1, 2 when it is there, and 3 if it does not come.
    state: Arc<AtomicU32>,
}

impl Proof {
    /// `corners`: how many places there are for corners. `tiles`: bytes of the distances.
    pub fn new(gpu: &Gpu, parts: &[Part], corners: u32, tiles: u64) -> Self {
        let counts = (COUNTS * 8) as u64;
        Self {
            copy: gpu.buffer("proof", BufferUsages::MAP_READ, counts + u64::from(corners) * 8 + tiles),
            counts: gpu.buffer("counts", BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC, counts),
            parts: parts.to_vec(),
            corners: corners as usize,
            state: Arc::default(),
        }
    }

    /// After the lists of what was seen in the frame before.
    pub fn note_known(&self, encoder: &mut CommandEncoder, corners: &Buffer) {
        encoder.copy_buffer_to_buffer(corners, 0, &self.copy, self.counts.size(), self.corners as u64 * 4);
    }

    /// After the lists of all that is seen.
    pub fn note_seen(&self, encoder: &mut CommandEncoder, corners: &Buffer, tiles: &Buffer) {
        let size = self.corners as u64 * 4;
        let at = self.counts.size() + size;
        encoder.copy_buffer_to_buffer(corners, 0, &self.copy, at, size);
        encoder.copy_buffer_to_buffer(tiles, 0, &self.copy, at + size, tiles.size());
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
                let (counts, rest) = numbers.split_at(COUNTS * 2);
                let counts = std::array::from_fn(|i| counts[i * 2] | counts[i * 2 + 1]);
                let (known, rest) = rest.split_at(self.corners);
                let (seen, tiles) = rest.split_at(self.corners);
                Some(judge(&self.parts, counts, [known, seen], tiles))
            }
            _ => Some(Ok("nobody could look".into())),
        }
    }
}

/// Whether the lists make sense and something was drawn from them.
fn judge(parts: &[Part], [first, direct, drawn]: [u32; COUNTS], lists: [&[u32]; 2], tiles: &[u32]) -> Verdict {
    let mut wrong = None;
    let [known, listed] = lists.map(|corners| {
        let mut all = 0;
        for part in parts {
            match faces_on_list(part, corners) {
                Some(faces) => all += faces,
                None => wrong = wrong.or(Some(*part)),
            }
        }
        all
    });
    let depths = tiles.iter().map(|t| f32::from_bits(*t));
    let near = depths.clone().filter(|d| d.is_nan() || *d <= 0.).count();
    let far = depths.filter(|d| *d >= 1.).count();
    let state = format!(
        "known {known}, listed {listed} in {} parts, drawn {first} {direct} {drawn}, tiles {near} near {far} far of {}",
        parts.len(),
        tiles.len()
    );
    match wrong {
        Some(part) => Err(format!("wrong lists; {state}; {part:?}")),
        None if listed == 0 && !parts.is_empty() => Err(format!("nothing listed; {state}")),
        None if drawn == 0 => Err(format!("nothing drawn; {state}")),
        // near ones would hide what is seen
        None if near > tiles.len() / 2 => Err(format!("wrong distances; {state}")),
        // all is there, but less is found to be hidden
        None if known == 0 || first == 0 || direct == 0 || far == tiles.len() => Ok(format!("hides little; {state}")),
        None => Ok(String::new()),
    }
}

/// How many faces a list has, if they are faces of its part, each at most once, in order, and with the right corners, and the rest
/// of the list has no size.
fn faces_on_list(part: &Part, corners: &[u32]) -> Option<usize> {
    let list = corners.get(part.first_corner as usize..)?.get(..part.faces as usize * 6)?.as_chunks::<6>().0;
    let nothing = [part.first_face * 4; 6];
    let count = list.iter().position(|face| *face == nothing).unwrap_or(list.len());
    let (faces, rest) = list.split_at(count);
    let mut next = part.first_face;
    let good = faces.iter().all(|face| {
        let number = face[1] / 4;
        let good = number >= next && number < part.first_face + part.faces;
        next = number + 1;
        good && *face == QUAD.map(|q| number * 4 + q)
    });
    (good && rest.iter().all(|face| *face == nothing)).then_some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_good_lists_from_bad_ones() {
        let part = |first_corner, first_face| Part { first_corner, first_face, faces: 3, pieces: 1, ..Part::default() };
        let parts = [part(0, 0), part(18, 3)];
        let mut corners = [0; 36];
        corners[..12].copy_from_slice(&[2, 0, 1, 3, 0, 2, 10, 8, 9, 11, 8, 10]);
        corners[18..].fill(12);
        let none = std::array::from_fn::<_, 36, _>(|i| if i < 18 { 0 } else { 12 });
        let tiles = [0.5_f32, 1.].map(f32::to_bits);
        let says = |counts, known: &[u32], seen: &[u32]| judge(&parts, counts, [known, seen], &tiles);
        assert_eq!(says([1; 3], &corners, &corners), Ok(String::new()));
        assert!(says([1, 1, 0], &corners, &corners).unwrap_err().starts_with("nothing drawn"));
        assert!(says([0, 1, 1], &corners, &corners).unwrap().starts_with("hides little"));
        assert!(says([1; 3], &none, &corners).unwrap().contains("known 0, listed 2"));
        assert!(says([1; 3], &corners, &none).unwrap_err().starts_with("nothing listed"));
        assert!(judge(&parts, [1; 3], [&corners; 2], &[0, 0]).unwrap_err().starts_with("wrong distances"));
        let spoiled = |at: usize, corner| {
            let mut spoiled = corners;
            spoiled[at] = corner;
            says([1; 3], &corners, &spoiled).unwrap_err().starts_with("wrong lists")
        };
        assert!(spoiled(0, 3), "a wrong corner");
        assert!(spoiled(14, 1), "something behind the end");
        assert!(spoiled(20, 0), "a corner of another part");
        assert!(says([1; 3], &corners, &corners[..30]).is_err(), "a list that ends too early");
    }
}
