//! Whatever moves on a set route: cars on the flyovers, people in the galleries, boats. All of it follows from the time
//! alone.

use super::records::{SIGHT, Sight, pose};
use super::traffic::{all_but_buses, any_vehicle};
use super::{BOTH, Life};
use crate::builder::Way;
use crate::clips::Clip;
use crate::env::Env;
use crate::kinds::Kind;
use crate::math::*;
use crate::path::{L, Place, beside, chunk, path_dx, place};
use crate::people::dress;

/// The moment to show, and how long the frame before was ago.
#[derive(Clone, Copy, Debug)]
pub(super) struct Moment {
    pub time: f64,
    pub dt: f64,
}

/// A route between two points, seen from above.
struct Line {
    from: Vec3,
    along: Vec3,
    length: f64,
    yaw: f64,
}

impl Line {
    fn new(way: &Way, start: f64) -> Self {
        let from = Vec3::from_array(way.from);
        let along = Vec3::from_array(way.to) - from;
        Self { from: from + v3(0., 0., start), along, length: along.length(), yaw: along.x.atan2(along.z) }
    }

    /// The point after this share of the way.
    fn at(&self, share: f64) -> Vec3 {
        self.from + self.along * share
    }
}

impl Life {
    /// The routes of a stretch of the city that begins at `start`. `z`: where the middle of the window is.
    pub(super) fn show_routes(&mut self, ways: &[Way], start: f64, z: f64, now: Moment, env: &Env) {
        if start > z + 460. || start < z - 140. {
            return;
        }
        for way in ways {
            let line = Line::new(way, start);
            let ahead = line.from.z - z;
            if way.feet == 0. {
                self.show_flyover(way, &line, now, env);
            } else if ahead < 170. && ahead > -90. {
                self.show_strollers(way, &line, now);
            }
        }
    }

    fn show_flyover(&mut self, way: &Way, line: &Line, now: Moment, env: &Env) {
        let places = (line.length / way.gap).floor() as i32;
        let lap = f64::from(places) * way.gap;
        for k in 0..places {
            let chance = |scale: f64, of: i32| hash((f64::from(k) + way.seed * scale) as i32, of);
            if chance(1000., 37) > 0.74 {
                continue;
            }
            let start = f64::from(k) + hash(k, (way.seed * 100.) as i32) * 0.5;
            let meters = (start * way.gap + way.speed * now.time) % lap;
            let at = line.at(meters / line.length);
            let to_the_end = meters.min(line.length - meters);
            let sight = Sight {
                at,
                yaw: line.yaw,
                seed: chance(555., 9),
                phase: meters,
                shown: sat(to_the_end / 5.),
                moved: v3(line.along.x, 0., line.along.z) / line.length * way.speed * now.dt,
                turned: way.speed * now.dt,
                ..SIGHT
            };
            self.records.thing(any_vehicle(chance(333., 7), all_but_buses()).kind, &sight);
            if env.lamp > 0.2 {
                let nose = v3(line.yaw.sin() * 2.2, 0.66, line.yaw.cos() * 2.2);
                self.records.beam(at + nose, line.yaw);
            }
        }
    }

    /// People stroll to the end, turn about and come back.
    fn show_strollers(&mut self, way: &Way, line: &Line, now: Moment) {
        const TURN: f64 = 0.32;
        let lap = 2. * line.length + TAU * TURN;
        let places = (lap / way.gap).floor().max(1.) as i32;
        for k in 0..places {
            let chance = |scale: f64, of: i32| hash((f64::from(k) + way.seed * scale) as i32, of);
            if chance(1000., 37) > 0.60 {
                continue;
            }
            let start = f64::from(k) + hash(k, (way.seed * 100.) as i32) * 0.6;
            let meters = (start * lap / f64::from(places) + way.speed * now.time) % lap;
            let (there, is_back) = (meters % (lap / 2.), meters >= lap / 2.);
            // how far round they are at the end
            let turned = (there - line.length).max(0.) / TURN;
            let share = there.min(line.length) / line.length;
            let (share, back) = if is_back { (1. - share, PI) } else { (share, 0.) };
            let yaw = line.yaw + turned + back;
            let aside = v3(-yaw.cos(), 0., yaw.sin()) * TURN;
            let climb = if turned > 0. { 0. } else { line.along.y / line.length * if is_back { -1. } else { 1. } };
            let to_the_end = there.min(line.length - there).max(0.);
            let sight = Sight {
                at: line.at(share) + aside,
                yaw,
                pitch: climb * sat(to_the_end / 0.6),
                light: way.light,
                moved: v3(yaw.sin(), climb, yaw.cos()) * way.speed * now.dt,
                ..SIGHT
            };
            self.show_stroller(chance(777., 5), way.speed, &sight, now);
        }
    }

    /// `h`: a random number that says who it is.
    fn show_stroller(&mut self, h: f64, speed: f64, sight: &Sight, now: Moment) {
        let is_outside = sight.light[0] < 0.;
        let (who, clip, items) = dress(h, (h * 997.).fract(), is_outside && self.day.wet, self.day.cold);
        let size = 0.95 + 0.09 * (h * 313.).fract();
        let stride = clip.stride().0 * size;
        let look = 0.5 * (now.time * 0.3 + h * 90.).sin();
        let sight = Sight {
            size,
            seed: (h * 61.).fract(),
            phase: modulo(speed * now.time / stride + h * 40., 1.),
            turned: speed * now.dt / stride,
            pose: pose(clip, Clip::Stand, 0., look),
            ..*sight
        };
        self.records.person(who, f64::from(items), &sight);
    }

    /// Boats go up and down the canals, on their right side of the water, one every 150 m or so.
    pub(super) fn show_boats(&mut self, z: f64, now: Moment) {
        const APART: f64 = 150.;
        const SPEED: f64 = 1.7;
        for (way, luck) in BOTH.into_iter().zip([48, 46]) {
            let drift = way * SPEED * now.time;
            let first = ((z - 60. - drift) / APART).floor() as i32;
            let last = ((z + 330. - drift) / APART).ceil() as i32;
            for k in first..=last {
                let z = f64::from(k) * APART + drift + 40. * hash(k, 43);
                let left = water_left(z);
                if left < 0. || hash(k, luck) > 0.7 {
                    continue;
                }
                let at = beside(z, -way * 3.4);
                let (bob, nod) = ((now.time * 0.8 + f64::from(k)).sin(), (now.time * 0.7 + f64::from(k)).sin());
                let slope = path_dx(z);
                let sight = Sight {
                    at: v3(at.x, -1.62 + 0.03 * bob, at.y),
                    yaw: slope.atan() + if way < 0. { PI } else { 0. },
                    pitch: 0.004 * nod,
                    seed: hash(k, luck + 6),
                    shown: sat(left / 5.),
                    moved: v3(slope, 0., 1.) * way * SPEED * now.dt,
                    ..SIGHT
                };
                self.records.thing(Kind::Boat, &sight);
            }
        }
    }
}

/// How far a boat at `z` can still go before it has to be out of sight: that is a little before the end of the canal.
fn water_left(z: f64) -> f64 {
    let is_canal = |i| place(i) == Place::Canal;
    let i = chunk(z);
    if !is_canal(i) {
        return -1.;
    }
    let t = z - f64::from(i) * L;
    let behind = if is_canal(i - 1) { 99. } else { t };
    let ahead = if is_canal(i + 1) { 99. } else { L - t };
    behind.min(ahead) - 16.
}
