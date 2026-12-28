/// What the controls of a scene say to it, and it to them. Each goes by the `id` that it has in the scene's `scene.json`, or
/// by one of those that every scene knows: `hour`, `resolution`, `rate`, `gsr2`.
///
/// The scene has the last word: whoever shows the controls asks `get` again and again, and shows what comes back. So a
/// scene may change anything by itself, such as the hour while a day passes.
pub trait Panel {
    /// Somebody has chosen this. A slider gives its value, a choice its index, a switch 0 or 1. The same value may come once
    /// more: whoever presses the button of the place they are at wants to go there again. Ids that are not known are ignored.
    fn set(&mut self, id: &str, value: f32);

    /// Somebody has pressed a button that only does something. `luck`: a number between 0 and 1 by chance, as a scene has none.
    fn act(&mut self, _id: &str, _luck: f32) {}

    /// How it stands now. For a button of `act`: whether it would do anything, 1 or 0. `None`: not known here.
    fn get(&self, id: &str) -> Option<f32>;

    /// What is going on that one has to wait for, in words.
    fn news(&self) -> Option<String> {
        None
    }
}

/// Gives a scene's class on a web page the calls that `controls/web/panel.js` makes. The class has to be a `Panel`. Needs
/// `wasm_bindgen::prelude::*` in scope.
#[macro_export]
macro_rules! page_panel {
    ($class:ident) => {
        #[wasm_bindgen]
        impl $class {
            pub fn set_control(&mut self, id: &str, value: f32) {
                $crate::Panel::set(self, id, value);
            }
            pub fn act(&mut self, id: &str, luck: f32) {
                $crate::Panel::act(self, id, luck);
            }
            pub fn control(&self, id: &str) -> Option<f32> {
                $crate::Panel::get(self, id)
            }
            pub fn news(&self) -> Option<String> {
                $crate::Panel::news(self)
            }
        }
    };
}
