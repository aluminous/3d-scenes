//! What every scene has in common, wherever it runs: how fingers, mouse, keys and game controllers move the
//! visitor, and how the picture is kept smooth. Nothing in here knows of a browser, a phone or a graphics card.
#![allow(clippy::needless_range_loop)] // right and down, side by side

mod beat;
mod hands;
mod pace;
mod panel;

pub use beat::Beat;
pub use hands::{By, Hands, Moves, Phase, drag_length};
pub use pace::{Change, Pace, detail, guess};
pub use panel::{Panel, setting_ids};

/// Gives a scene's class on a web page the calls that `controls/web/hands.js` makes: `page_hands!(Stage, hands);`, where
/// `hands` is its field of the type `Hands`. Needs `wasm_bindgen::prelude::*` in scope.
#[macro_export]
macro_rules! page_hands {
    ($class:ident, $hands:ident) => {
        #[wasm_bindgen]
        impl $class {
            /// The size of the page, in the pixels that the places below count in.
            pub fn hand_size(&mut self, width: f32, height: f32) {
                self.$hands.resize(width, height);
            }
            pub fn finger(&mut self, id: u32, by: u32, phase: u32, x: f32, y: f32, ms: f64) {
                self.$hands.finger(id, by.into(), phase.into(), [x, y], ms);
            }
            pub fn hover(&mut self, x: f32, y: f32) {
                self.$hands.hover([x, y]);
            }
            pub fn key(&mut self, code: &str, down: bool) -> bool {
                self.$hands.key(code, down)
            }
            pub fn wheel(&mut self, down: f32) {
                self.$hands.wheel(down);
            }
            pub fn sticks(&mut self, x: f32, y: f32, across: f32, down: f32, rise: f32) {
                self.$hands.sticks([x, y], [across, down], rise);
            }
            pub fn lift(&mut self, by: f32) {
                self.$hands.lift(by);
            }
            pub fn let_go(&mut self) {
                self.$hands.let_go();
            }
            /// The middle of the thumb stick, and how far it is pushed to the right and down. Empty while there is none.
            pub fn thumb(&self) -> Vec<f32> {
                self.$hands.stick().map_or(vec![], |(at, by)| vec![at[0], at[1], by[0], by[1]])
            }
        }
    };
}
