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

/// Names the settings of a wallpaper: `settings!(Setting: place, wind);` makes `Setting::place`, for reading them with
/// `all.get(Setting::place as usize)`. They come as plain numbers in the order of the scene's `scene.json`, so the names
/// are the `id`s from there, in that order. A test holds the two together:
/// `assert_eq!(Setting::IDS, controls::setting_ids(include_str!("scene.json")));`
#[macro_export]
macro_rules! settings {
    ($name:ident: $($id:ident),+ $(,)?) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug)]
        enum $name { $($id),+ }
        impl $name {
            #[allow(dead_code)] // only the test asks
            const IDS: &[&str] = &[$(stringify!($id)),+];
        }
    };
}

/// The `id`s of the settings in a `scene.json`, in their order. For tests: it trusts the file to be proper JSON.
pub fn setting_ids(json: &str) -> Vec<&str> {
    let (mut ids, mut key, mut word) = (vec![], "", "");
    let (mut depth, mut within, mut value) = (0, false, false);
    let mut rest = json;
    while let Some(at) = rest.find(['"', ':', '{', '[', '}', ']', ',']) {
        let sign = rest.as_bytes()[at];
        rest = &rest[at + 1..];
        match sign {
            b'"' => {
                let mut end = 0;
                while rest.as_bytes()[end] != b'"' {
                    end += if rest.as_bytes()[end] == b'\\' { 2 } else { 1 };
                }
                (word, rest) = (&rest[..end], &rest[end + 1..]);
                if value && within && depth == 3 && key == "id" {
                    ids.push(word);
                }
            }
            b'{' | b'[' => {
                within |= value && depth == 1 && key == "settings";
                depth += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                within &= depth > 1;
            }
            _ => {}
        }
        value = sign == b':';
        if value {
            key = word;
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    settings!(Setting: place, wind);

    #[test]
    fn settings_are_found_in_a_scene_json() {
        let json = r#"{
            "id": "hill", "name": "a \"settings\": [{", "live": [{ "id": "sound" }],
            "settings": [
                { "id": "place", "choices": ["id", "On, or: {off]"], "more": { "id": "inner" }, "default": 1 },
                { "name": "\u00fcber \\", "id": "wind", "from": 0, "to": 1 }
            ],
            "sections": [{ "id": "late", "settings": [{ "id": "deep" }] }]
        }"#;
        assert_eq!(setting_ids(json), Setting::IDS);
        assert_eq!((Setting::place as usize, Setting::wind as usize), (0, 1));
        assert!(setting_ids("{}").is_empty());
    }
}
