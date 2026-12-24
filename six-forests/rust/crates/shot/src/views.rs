//! Descriptions of the frames to draw.
use forest::{
    camera::Lens,
    engine::{Engine, Pose},
    state::{Air, Weather},
};
use glam::{DVec2, DVec3, dvec2};
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
pub struct View {
    pub name: String,
    pub pos: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub focal: f64,
    pub f: f64,
    pub focus: f64,
    pub hour: f64,
    pub weather: String,
    /// Cover, fog density, fog height, mist, haze, rain, snow, wind.
    pub w: [f64; 8],
    pub wet: f64,
    pub pool: f64,
    pub snow: f64,
    pub ev: f64,
    pub time: f64,
    pub gust: [f64; 3],
    pub jit: u32,
    pub flown: f64,
    pub drift: [f64; 2],
    pub shut: f64,
    /// How many frames to play, and the seconds between them.
    pub frames: u32,
    pub dt: f64,
    /// How the camera moves meanwhile: metres and radians per second.
    #[serde(default)]
    pub walk: [f64; 3],
    #[serde(default)]
    pub turn: f64,
}

impl View {
    /// Take the engine to the moment before the first of the view's frames.
    pub fn apply(&self, engine: &mut Engine) {
        let weather = Weather::from_id(&self.weather);
        engine.pose(&Pose {
            pos: DVec3::from(self.pos),
            yaw: self.yaw,
            pitch: self.pitch,
            lens: Lens { focal: self.focal, f: self.f },
            focus: self.focus,
            hour: self.hour,
            weather: weather.unwrap_or_else(|| panic!("{}: there is no weather called {}", self.name, self.weather)),
            air: Air::from(self.w),
            wet: self.wet,
            pool: self.pool,
            snow: self.snow,
            ev: self.ev,
            time: self.time,
            gust: dvec2(self.gust[0], self.gust[2]),
            jit: self.jit,
            flown: self.flown,
            drift: DVec2::from(self.drift),
            shut: self.shut,
        });
    }

    /// Move the camera to where it is in a frame.
    pub fn go_on(&self, engine: &mut Engine, frame: u32) {
        let time = f64::from(frame) * self.dt;
        let (pos, yaw) = (DVec3::from(self.pos) + DVec3::from(self.walk) * time, self.yaw + self.turn * time);
        engine.rig.hold(pos, yaw, self.pitch, Lens { focal: self.focal, f: self.f }, self.focus);
    }
}

pub fn read(path: &Path) -> Vec<View> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
