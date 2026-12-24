//! Packs what takes long to make into bytes, so that it can be made elsewhere and sent over, as by a worker of a browser.

use crate::body::Net;
use crate::builder::Chunk;
use bytemuck::Pod;

impl Chunk {
    pub fn pack(&self) -> Vec<u8> {
        let mut to = Vec::with_capacity(size_of_val(&self.verts[..]) + 100_000);
        put(&mut to, &[self.solid]);
        put(&mut to, &[self.min, self.max]);
        put(&mut to, &self.verts);
        put(&mut to, &self.lights);
        put(&mut to, &self.props);
        put(&mut to, &self.folk);
        put(&mut to, &self.ways);
        put(&mut to, &self.fountains);
        to
    }

    pub fn unpack(bytes: &[u8]) -> Self {
        let from = &mut { bytes };
        let solid = get(from)[0];
        let [min, max] = get(from)[..] else { panic!("this is not a stretch of the city") };
        Self {
            solid,
            min,
            max,
            verts: get(from),
            lights: get(from),
            props: get(from),
            folk: get(from),
            ways: get(from),
            fountains: get(from),
        }
    }
}

pub fn pack_crowd(crowd: &[Vec<Net>]) -> Vec<u8> {
    let mut to = Vec::new();
    put(&mut to, &crowd.iter().map(|levels| levels.len() as u32).collect::<Vec<_>>());
    for net in crowd.iter().flatten() {
        put(&mut to, &net.verts);
        put(&mut to, &net.index);
    }
    to
}

pub fn unpack_crowd(bytes: &[u8]) -> Vec<Vec<Net>> {
    let from = &mut { bytes };
    let levels: Vec<u32> = get(from);
    levels.into_iter().map(|n| (0..n).map(|_| Net { verts: get(from), index: get(from) }).collect()).collect()
}

/// How many there are, then all of them.
fn put<T: Pod>(to: &mut Vec<u8>, list: &[T]) {
    to.extend((list.len() as u32).to_le_bytes());
    to.extend(bytemuck::cast_slice::<T, u8>(list));
}

fn get<T: Pod>(from: &mut &[u8]) -> Vec<T> {
    let (count, rest) = from.split_first_chunk().expect("a list");
    let (list, rest) = rest.split_at(u32::from_le_bytes(*count) as usize * size_of::<T>());
    *from = rest;
    bytemuck::pod_collect_to_vec(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::{Light, Vertex, Way};

    #[test]
    fn comes_out_as_it_went_in() {
        let vertex = Vertex { pos: [1., 2., 3.], ..bytemuck::Zeroable::zeroed() };
        let there = Chunk {
            verts: vec![vertex; 5],
            solid: 4,
            min: [-1.; 3],
            max: [7.; 3],
            lights: vec![Light { radius: 3., ..Default::default() }],
            ways: vec![Way { gap: 0.1, ..Default::default() }],
            fountains: vec![[4., 5., 6.]],
            ..Default::default()
        };
        let here = Chunk::unpack(&there.pack());
        assert_eq!((here.solid, here.min, here.max), (there.solid, there.min, there.max));
        assert_eq!(here.verts, there.verts);
        assert_eq!(here.lights, there.lights);
        assert_eq!(here.ways, there.ways);
        assert_eq!(here.fountains, there.fountains);
        assert!(here.props.is_empty() && here.folk.is_empty());

        let crowd = vec![vec![Net { verts: vec![bytemuck::cast(vertex); 3], index: vec![0, 1, 2] }], vec![]];
        let back = unpack_crowd(&pack_crowd(&crowd));
        assert_eq!(back.len(), 2);
        assert_eq!((back[0][0].verts.len(), &back[0][0].index[..]), (3, &[0, 1, 2][..]));
    }
}
