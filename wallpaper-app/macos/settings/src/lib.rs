//! What the app and the wallpaper on a Mac both know: a scene, from its scene.json, and what is chosen for it, which they pass to each other in a file.
use serde_json::{json, Map, Value};
use shell::{abi::{BAKED, EXTRAS, GSR2, HDR, MAX_SETTINGS, METALFX, RAYS}, bench::{NO_METALFX, NO_RAYS}, player::{Look, Player}};
use std::{io::Write, path::{Path, PathBuf}};

/// Where the files are, in somebody's home folder. The extension may read `WALLPAPER` in there, see extension/Wallpaper.entitlements.
pub const KEPT: &str = "Library/Application Support/us.alumino.everpane";
/// What is chosen in the app's window just now, and what the wallpaper goes by. A file per scene.
pub const WINDOW: &str = "window";
pub const WALLPAPER: &str = "wallpaper";
/// Said through the system when a file in `WALLPAPER` is new.
pub const NEWS: &str = "us.alumino.everpane.settings";

pub struct Setting { pub id: String, pub name: String, pub from: f32, pub to: f32, pub choices: usize, pub default: f32 }
/// `json`: all of its scene.json. `extras`: those that the scene can do on some graphics chips. `hands`: what can be done by hand, in the words of scene.json.
pub struct Scene { pub id: String, pub name: String, pub color: [f32; 3], pub settings: Vec<Setting>, pub extras: u32, pub hands: Vec<String>, pub json: Value, pub library: PathBuf }
impl Scene {
    /// `id`: the scene's folder, which its files here are named after, and not the id in scene.json.
    pub fn read(id: &str, json: &Path, library: PathBuf) -> Result<Self, String> {
        let wrong = |e: &dyn std::fmt::Display| format!("{}: {e}", json.display());
        let text = std::fs::read_to_string(json).map_err(|e| wrong(&e))?;
        Ok(Self::new(id, serde_json::from_str(&text).map_err(|e| wrong(&e))?, library))
    }
    pub fn new(id: &str, j: Value, library: PathBuf) -> Self {
        let number = |v: &Value| v.as_f64().unwrap_or(0.0) as f32;
        let color = j["color"].as_str().and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok()).unwrap_or(0);
        let settings = j["settings"].as_array().into_iter().flatten().take(MAX_SETTINGS).map(|s| Setting {
            id: s["id"].as_str().unwrap_or("?").into(), name: s["name"].as_str().unwrap_or("?").into(), from: number(&s["from"]), to: number(&s["to"]), choices: s["choices"].as_array().map_or(0, Vec::len), default: number(&s["default"]),
        }).collect();
        let uses = |name: &str| j["uses"].as_array().is_some_and(|u| u.iter().any(|v| v == name));
        // MetalFX is there for every scene, see Core::EXTRAS in adapter.rs
        let extras = EXTRAS.iter().filter(|(name, _)| uses(name)).fold(METALFX, |all, (_, extra)| all | extra);
        let hands = ["look", "zoom", "walk", "fly"].into_iter().filter(|w| uses(w)).map(String::from).collect();
        Scene { id: id.into(), name: j["name"].as_str().unwrap_or(id).into(), color: [16, 8, 0].map(|b| (color >> b & 255) as f32 / 255.0), settings, extras, hands, json: j, library }
    }
    /// Whether its scene.json names this input.
    pub fn uses(&self, name: &str) -> bool { self.json["uses"].as_array().is_some_and(|u| u.iter().any(|v| v == name)) }
    pub fn about(&self) -> &str { self.json["about"].as_str().unwrap_or("") }
    /// For how many seconds it draws itself until its picture is complete.
    pub fn begins(&self) -> f32 { self.json["begins"].as_f64().unwrap_or(0.0).clamp(0.0, 60.0) as f32 }
    /// What can be done by hand, in words.
    pub fn by_hand(&self) -> String {
        let can = |w: &str| self.hands.iter().any(|h| h == w);
        let all = [("look", "Drag to look around."), ("zoom", "Scroll or pinch to come closer."), ("walk", "W A S D move."), ("fly", "E and Q go up and down.")];
        all.into_iter().filter(|(w, _)| can(w)).map(|(_, s)| s).chain(["H puts the controls aside."]).collect::<Vec<_>>().join(" ")
    }
    pub fn defaults(&self) -> [f32; MAX_SETTINGS] { std::array::from_fn(|i| self.settings.get(i).map_or(0.0, |s| s.default)) }
}

/// The extras: each with its id in the controls, and what to say where it can't be had.
pub const SWITCHED: [(u32, &str, &str); 5] = [(RAYS, "rays", NO_RAYS), (BAKED, "baked", NO_RAYS), (GSR2, "gsr2", "GSR 2 is not to be had."), (METALFX, "metalfx", NO_METALFX), (HDR, "hdr", "HDR is not to be had.")];
/// The day: as the clock has it, at one hour, or in ten minutes.
pub const REAL: u32 = 0;
pub const FIXED: u32 = 1;
pub const FAST: u32 = 2;
const FAST_DAY: f32 = 600.0;

/// Everything that can be chosen while a scene plays.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    pub look: Look,
    /// Frames a second, 0 for as many as the screen shows.
    pub rate: f32,
    pub day: u32,
    pub hour: f32,
    /// The extras that the graphics chip can do, once that is known.
    can: Option<u32>,
}
impl Chosen {
    /// As it is before anybody has chosen anything, the same as on Android.
    pub fn first(scene: &Scene) -> Self { Self::new(Look { fps: 0.0, settings: scene.defaults(), ..Look::default() }, 30.0, None) }
    pub fn new(look: Look, rate: f32, hour: Option<f32>) -> Self {
        let mut c = Chosen { look, rate, day: hour.map_or(REAL, |_| FIXED), hour: hour.unwrap_or(12.0), can: None };
        if c.look.extras & METALFX != 0 { c.look.extras &= !GSR2; }
        if c.look.extras & RAYS != 0 { c.look.extras &= !BAKED; }
        c
    }
    /// How all of it stands, by the ids of the controls. What is not in here is not shown.
    pub fn state(&self, scene: &Scene) -> Value {
        let (mut v, mut no) = (self.values(scene), Map::new());
        if self.day != FIXED { v.remove("hour"); }
        for (_, id, why) in SWITCHED.into_iter().filter(|(extra, ..)| scene.extras & extra != 0 && self.can.is_some_and(|can| can & extra == 0)) { no.insert(id.into(), json!(why)); }
        if scene.extras & GSR2 != 0 { v.insert("license".into(), json!(1)); }
        json!({ "values": v, "refuses": no })
    }
    /// The same for a file: also what does not count just now.
    pub fn values(&self, scene: &Scene) -> Map<String, Value> {
        let mut v = Map::new();
        for (s, now) in scene.settings.iter().zip(self.look.settings) { v.insert(s.id.clone(), json!(now)); }
        if scene.uses("hour") { v.insert("day".into(), json!(self.day)); v.insert("hour".into(), json!(self.hour)); }
        v.insert("quality".into(), json!(self.look.quality));
        v.insert("rate".into(), json!(self.rate));
        if scene.uses("resolution") { v.insert("resolution".into(), json!(self.look.resolution)); }
        for (extra, id, _) in SWITCHED.into_iter().filter(|(extra, ..)| scene.extras & extra != 0) { v.insert(id.into(), json!((self.look.extras & extra != 0) as u32)); }
        v
    }
    /// Nothing but what the scene can take gets in, as a file may say anything.
    pub fn set(&mut self, scene: &Scene, id: &str, v: f32) {
        if !v.is_finite() { return; }
        match id {
            "day" => self.day = (v.max(0.0) as u32).min(FAST),
            "hour" => self.hour = v.clamp(0.0, 23.99),
            "quality" => self.look.quality = (v.max(0.0) as u32).min(2),
            "rate" => self.rate = v.clamp(0.0, 240.0),
            "resolution" => self.look.resolution = v.clamp(0.0, 1.0),
            _ => if let Some((extra, ..)) = SWITCHED.iter().find(|(_, name, _)| *name == id) { self.switch(scene, *extra, v > 0.5) }
                 else if let Some((i, s)) = scene.settings.iter().enumerate().find(|(_, s)| s.id == id) {
                     self.look.settings[i] = if s.choices > 0 { v.round().clamp(0.0, (s.choices - 1) as f32) } else { v.clamp(s.from.min(s.to), s.to.max(s.from)) };
                 }
        }
    }
    pub fn switch(&mut self, scene: &Scene, extra: u32, on: bool) {
        if !on { self.look.extras &= !extra; return; }
        if scene.extras & self.can.unwrap_or(!0) & extra == 0 { return; }
        // GSR 2 and MetalFX do the same, and so do rays and baked light: the one that was switched on last does it
        for pair in [GSR2 | METALFX, RAYS | BAKED] { if extra & pair != 0 { self.look.extras &= !pair; } }
        self.look.extras |= extra;
    }
    /// It has turned out what the graphics chip can do.
    pub fn can(&mut self, can: u32) { self.can = Some(can); self.look.extras &= can; }
    /// Whether the wallpaper would look the same.
    pub fn alike(&self, other: &Chosen, scene: &Scene) -> bool { self.for_wallpaper().values(scene) == other.for_wallpaper().values(scene) }
    /// Without what only a window can do: nobody has seen yet whether the system shows HDR in a wallpaper.
    pub fn for_wallpaper(&self) -> Chosen { let mut c = self.clone(); c.look.extras &= !HDR; c }

    /// Tells the scene what is another way than it `was`. `fastest`: what the screen can show. `hour`: the time of day here.
    pub fn tell(&self, player: &Player, was: Option<&Chosen>, fastest: f32, hour: f32) {
        let look = self.look(fastest);
        if was.map(|w| w.look(fastest)) != Some(look) { player.look(look); }
        if was.map(|w| (w.day, w.hour)) != Some((self.day, self.hour)) { self.clock(player, hour); }
    }
    pub fn look(&self, fastest: f32) -> Look { Look { fps: if self.rate > 0.0 { self.rate } else { fastest }, ..self.look } }
    pub fn clock(&self, player: &Player, hour: f32) {
        match self.day { FIXED => player.clock(self.hour, 0.0), FAST => player.clock(hour, 24.0 / FAST_DAY), _ => player.clock(hour, 1.0 / 3600.0) }
    }

    /// What a file says, over what there is before anybody has chosen. None without a file that can be read.
    pub fn load(scene: &Scene, file: &Path) -> Option<Self> {
        let all: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
        let mut c = Self::first(scene);
        for (id, v) in all["values"].as_object()? { if let Some(v) = v.as_f64() { c.set(scene, id, v as f32); } }
        Some(c)
    }
    /// Puts a new file in the place of the old one, so that nobody ever reads half of it.
    pub fn save(&self, scene: &Scene, file: &Path) -> std::io::Result<()> {
        if let Some(folder) = file.parent() { std::fs::create_dir_all(folder)?; }
        let new = file.with_extension("new");
        let mut f = std::fs::File::create(&new)?;
        f.write_all(json!({ "values": self.values(scene) }).to_string().as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&new, file)
    }
}
/// The file of a scene in `home`. `whose`: WINDOW or WALLPAPER.
pub fn file(home: &Path, whose: &str, scene: &str) -> PathBuf { home.join(KEPT).join(whose).join(format!("{scene}.json")) }

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Scene {
        Scene::new("a-scene", json!({ "id": "a_scene", "name": "A scene", "color": "#ff8000", "uses": ["hour", "resolution", "rays", "baked", "gsr2", "hdr"], "settings": [
            { "id": "place", "name": "Place", "choices": ["One", "Two", "Three"], "default": 1 }, { "id": "wind", "name": "Wind", "from": 0, "to": 2, "default": 0.5 },
        ] }), PathBuf::new())
    }
    fn folder(name: &str) -> PathBuf { let f = std::env::temp_dir().join(format!("scenes-settings-{}-{name}", std::process::id())); let _ = std::fs::remove_dir_all(&f); f }

    #[test]
    fn what_is_saved_comes_back() {
        let (s, home) = (scene(), folder("back"));
        let at = file(&home, WALLPAPER, &s.id);
        let mut c = Chosen::first(&s);
        for (id, v) in [("place", 2.0), ("wind", 1.5), ("day", 2.0), ("hour", 7.5), ("quality", 2.0), ("rate", 60.0), ("resolution", 0.5), ("baked", 1.0), ("metalfx", 1.0), ("hdr", 1.0)] { c.set(&s, id, v); }
        assert!(Chosen::load(&s, &at).is_none());
        c.save(&s, &at).unwrap();
        assert_eq!(Chosen::load(&s, &at), Some(c.clone()));
        c.set(&s, "wind", 0.25);
        c.save(&s, &at).unwrap(); // over the old one
        assert_eq!(Chosen::load(&s, &at), Some(c));
        assert_eq!(std::fs::read_dir(at.parent().unwrap()).unwrap().count(), 1);
        std::fs::remove_dir_all(home).unwrap();
    }
    #[test]
    fn a_file_can_do_no_harm() {
        let (s, home) = (scene(), folder("harm"));
        let at = file(&home, WINDOW, &s.id);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        for bad in ["", "{", "[]", "{\"values\": 3}", "\u{0}"] { std::fs::write(&at, bad).unwrap(); assert!(Chosen::load(&s, &at).is_none(), "{bad}"); }
        std::fs::write(&at, r#"{"values": {"place": 99, "wind": -8, "hour": 1e300, "day": 7, "quality": -3, "rate": 1e9, "resolution": 40, "else": 1, "rays": "yes", "baked": 1, "gsr2": 1, "metalfx": 1}}"#).unwrap();
        let c = Chosen::load(&s, &at).unwrap();
        assert_eq!((c.look.settings[0], c.look.settings[1], c.hour, c.day, c.look.quality, c.rate, c.look.resolution), (2.0, 0.0, 12.0, 2, 0, 240.0, 1.0));
        assert_eq!(c.look.extras & (RAYS | BAKED), BAKED);
        assert_eq!((c.look.extras & (GSR2 | METALFX)).count_ones(), 1);
        std::fs::remove_dir_all(home).unwrap();
    }
    #[test]
    fn hdr_is_for_the_window_alone() {
        let s = scene();
        let (a, mut b) = (Chosen::first(&s), Chosen::first(&s));
        b.set(&s, "hdr", 1.0);
        assert!(a != b && a.alike(&b, &s));
        b.set(&s, "wind", 1.0);
        assert!(!a.alike(&b, &s));
    }
    #[test]
    fn the_hour_shows_only_when_it_is_fixed() {
        let s = scene();
        let mut c = Chosen::first(&s);
        assert!(c.state(&s)["values"].get("hour").is_none());
        c.set(&s, "day", 1.0);
        assert_eq!(c.state(&s)["values"]["hour"], 12.0);
        c.can(0);
        assert!(c.state(&s)["refuses"]["rays"].is_string());
    }
}
