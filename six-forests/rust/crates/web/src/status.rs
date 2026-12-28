//! What the page shows, as plain values that JavaScript can read.
use forest::{
    camera::Mode,
    engine::{Engine, SoundMix},
    state::{Tier, Weather},
};
use grow::world::BIOMES;
use wasm_bindgen::prelude::*;

const MODES: [(&str, Mode); 3] = [("tour", Mode::Tour), ("walk", Mode::Walk), ("fly", Mode::Fly)];
const TIERS: [(&str, Tier); 3] = [("low", Tier::Low), ("medium", Tier::Medium), ("high", Tier::High)];

pub fn mode_from(name: &str) -> Mode {
    MODES.iter().find(|(n, _)| *n == name).map_or(Mode::Tour, |(_, mode)| *mode)
}

/// `None` for "auto".
pub fn tier_from(name: &str) -> Option<Tier> {
    TIERS.iter().find(|(n, _)| *n == name).map(|(_, tier)| *tier)
}

#[wasm_bindgen(getter_with_clone)]
pub struct Status {
    pub hour: f64,
    /// Whether time runs, and how many hours pass in a minute.
    pub running: bool,
    pub rate: f64,
    /// Place in `weather_names`; and whether it changes by itself.
    pub weather: usize,
    pub changeable: bool,
    /// It rains here in the valley, but where the camera is it snows.
    pub freezing: bool,
    pub mode: String,
    /// Country and shot, and the country's place in `biome_names`.
    pub place: String,
    pub biome: usize,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub focal: f64,
    pub aperture: f64,
    pub focus: f64,
    /// Someone chose the focus distance.
    pub held: bool,
    pub exposure: f64,
    pub detail: String,
    pub automatic: bool,
    pub fps: f64,
}

impl Status {
    /// `automatic`: the detail follows the speed of the machine, which takes `frame_ms` from one frame to the next.
    pub fn of(engine: &Engine, automatic: bool, frame_ms: f64) -> Self {
        let (s, rig) = (&engine.s, &engine.rig);
        let name = |list: &[(&str, Mode)]| list.iter().find(|(_, m)| *m == rig.mode).map(|(n, _)| n.to_string());
        Status {
            hour: s.hour,
            running: s.play,
            rate: s.rate,
            weather: Weather::ALL.iter().position(|w| *w == s.weather).unwrap_or(0),
            changeable: s.auto,
            freezing: s.air.rain > 0.12 && engine.chill() > 0.5,
            mode: name(&MODES).unwrap_or_default(),
            place: if rig.mode == Mode::Tour { rig.caption.clone() } else { BIOMES[s.biome].name.to_string() },
            biome: s.biome,
            x: rig.pos.x,
            y: rig.pos.y,
            z: rig.pos.z,
            yaw: rig.yaw,
            pitch: rig.pitch,
            focal: rig.focal,
            aperture: rig.f,
            focus: rig.focus,
            held: rig.manual_focus.is_some(),
            exposure: s.ev,
            detail: TIERS.iter().find(|(_, t)| *t == s.tier).map(|(n, _)| n.to_string()).unwrap_or_default(),
            automatic,
            fps: 1000.0 / frame_ms,
        }
    }
}

/// See `forest::engine::SoundMix`.
#[wasm_bindgen]
pub struct Sounds {
    pub wind: f64,
    pub gust: f64,
    pub rain: f64,
    pub snow: f64,
    pub wet: f64,
    pub day: f64,
    pub night: f64,
    pub morning: bool,
    pub water: f64,
}

impl From<SoundMix> for Sounds {
    fn from(mix: SoundMix) -> Self {
        let SoundMix { wind, gust, rain, snow, wet, day, night, morning, water } = mix;
        Sounds { wind, gust, rain, snow, wet, day, night, morning, water }
    }
}
