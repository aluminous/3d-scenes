//! Certain places and hours at which the port is compared with the original: the lines of tools/shots.txt.

use crate::env::Weather;
use crate::math::{Vec3, v3};
use crate::path::cam_at;
use crate::render::Camera;
use crate::scene::Scene;

pub struct Pose {
    pub name: String,
    /// Meters along the avenue.
    pub z: f64,
    pub hour: f64,
    /// A place in `Weather::ALL`.
    pub weather: usize,
    pub how: How,
    /// Frames before the picture is taken, a thirtieth of a second each.
    pub ticks: usize,
    pub size: [u32; 2],
}

pub enum How {
    Fly,
    /// On this side of the street.
    Walk(f64),
    /// Beside the camera's flight, at this height, turned away from the avenue and up or down.
    Stand([f64; 4]),
}

impl Pose {
    pub fn parse(line: &str) -> Option<Self> {
        let mut words = line.split_whitespace();
        let mut next = || words.next();
        let numbers = |w: &str, by: char| w.split(by).map(|v| v.parse().ok()).collect::<Option<Vec<f64>>>();
        Some(Self {
            name: next()?.to_string(),
            z: next()?.parse().ok()?,
            hour: next()?.parse().ok()?,
            weather: next().and_then(|name| Weather::ALL.iter().position(|w| w.0 == name))?,
            how: match next()? {
                "fly" => How::Fly,
                "walk+" => How::Walk(1.),
                "walk-" => How::Walk(-1.),
                at => How::Stand(numbers(at, ',')?.try_into().ok()?),
            },
            ticks: next()?.parse().ok()?,
            size: numbers(next()?, 'x')?.iter().map(|v| *v as u32).collect::<Vec<_>>().try_into().ok()?,
        })
    }

    /// Takes the scene there. What is still missing of the city has to be added before the first frame.
    pub fn take(&self, scene: &mut Scene) {
        scene.renderer.resize(self.size, self.size);
        scene.begin_again();
        scene.z = self.z;
        scene.hour = self.hour;
        scene.hour_runs = false;
        scene.climate.changes = false;
        scene.climate.jump(self.weather);
        scene.climate.lightning = Default::default();
        match self.how {
            How::Fly => {}
            How::Walk(side) => scene.land(Some(side)),
            How::Stand(at) => {
                scene.tripod = Some(stand(self.z, at));
                (scene.speed, scene.wanted_speed) = (0., 0.);
            }
        }
    }
}

fn stand(z: f64, [x, y, yaw, pitch]: [f64; 4]) -> Camera {
    let on = cam_at(z);
    let ((sy, cy), (sp, cp)) = ((on.heading + yaw).sin_cos(), pitch.sin_cos());
    let at = v3(on.x + x, if y == 0. { on.y } else { y }, on.z);
    Camera { at, ahead: v3(sy * cp, sp, cy * cp), up: Vec3::Y, velocity: Vec3::ZERO, angle: 0. }
}
