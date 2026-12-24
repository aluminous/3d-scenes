//! The people. Bodies, clothes, heads and hair are described as smooth solids that melt into one another; nets are then
//! drawn tight over them, fine ones for close by and coarse ones for far off. Every point of a net knows the two bones
//! that carry it.
//!
//! Everything is in meters, with y up, z forward and x to the person's left.

mod build;
mod collar;
mod hair;
mod hand;
mod head;
mod hold;
mod legs;
mod net;
mod paint;
mod person;
mod sheet;
mod shoe;
mod solid;
mod things;
mod top;
mod who;
mod wrap;

use bytemuck::{Pod, Zeroable};
use net::{Detail, Draft};
use person::Person;
use things::Thing;
use who::{WHO, Who};

/// A net for the graphics card. Every three numbers of `index` are a triangle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net {
    pub verts: Vec<Vertex>,
    pub index: Vec<u32>,
}

/// A point of a net, laid out in memory like `builder::Vertex`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub pos: [f32; 3],
    /// Which way the surface faces, from -127 to 127.
    pub normal: [i8; 3],
    /// How open to the light it is, from 0 to 127.
    pub open: u8,
    pub uv: [f32; 2],
    /// One more thing that the painter has to know. On a top: 1 if a knitted collar shows in its neck, 2 on its own
    /// collar. On legs and skirts: which top is worn above. On a head: how much hair there is, 1 beneath a cap, 3 if it
    /// is thin, else 2.
    pub tag: f32,
    /// Always 1.
    pub one: f32,
    /// Always `M::Body`.
    pub mat: u8,
    /// What it is: skin, a top, shoes and so on, see `Look::numbers` in body/paint.rs.
    pub part: u8,
    /// From 0 to 255. On a top: how far it is past the seam of the sleeve. On a finger: how far it goes with the grip.
    pub bend: u8,
    /// Which kind of skin, of top, of shoes and so on.
    pub style: u8,
    /// The two bones that carry it, and how much of it the second one has, from 0 to 255.
    pub bones: [u8; 2],
    pub share: u8,
    pub unused: u8,
}

/// Everybody and everything: for each figure its four levels of detail, then for each thing people carry its three.
pub fn crowd() -> Vec<Vec<Net>> {
    WHO.iter().map(figure).chain(Thing::ALL.into_iter().map(thing)).collect()
}

fn figure(who: &Who) -> Vec<Net> {
    let person = Person::new(who);
    let draw = |detail| {
        let mut draft = Draft::new(detail);
        person.draw(&mut draft);
        draft.finish()
    };
    Detail::ALL.map(draw).into()
}

fn thing(thing: Thing) -> Vec<Net> {
    let draw = |detail| {
        let mut draft = Draft::new(detail);
        thing.draw(&mut draft);
        draft.finish()
    };
    [Detail::Fine, Detail::Medium, Detail::Coarse].map(draw).into()
}
