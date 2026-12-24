//! Traffic.
//!
//! Every vehicle follows the one ahead of it. Before a junction it asks for its turn: that needs a green light, a path
//! that nobody else is using, a crossing without people on it, and room to leave on the other side. Nothing ever
//! appears or disappears in view.
//!
//! All that vehicles remember from step to step is kept in single precision, but reckoned with in double precision.

mod drive;
mod start;
mod turns;

use crate::prelude::*;
use crate::roads::*;

/// Length, pull and pace of cars, vans, buses and lorries.
const VEHICLE: [P3; 4] = [[5.4, 2.3, 1.0], [6.4, 1.9, 0.94], [13.2, 1.25, 0.86], [10.0, 1.35, 0.86]];
const BUS: u8 = 2;
const LORRY: u8 = 3;
/// Length of one step of the simulation, in seconds.
pub const TICK: f64 = 0.1;

#[derive(Clone, Debug, Default)]
pub struct Traffic {
    pub vehicles: Vec<Vehicle>,
    /// how each of them came to where it is
    pub trail: Vec<Trail>,
    /// for each cell of the zebra crossings: how many vehicles and how many people hold it
    pub cell_car: Vec<u8>,
    pub cell_ped: Vec<u8>,
    /// for each zebra crossing: when somebody last wanted to walk, and when a vehicle last insisted on going first
    pub want: Vec<f64>,
    pub held: Vec<f64>,
    /// for each junction, the lights of the main road and the side road: 2 green, 1 amber, 0 red
    pub sig: Vec<u8>,
    /// time of the last step
    pub time: f64,
    /// the share of the current step that has passed
    pub f: f64,
    drivers: Vec<Driver>,
    /// for each track the vehicles on it
    rows: Vec<Row>,
    /// for each junction whose turn it is, on the main road and on the side road
    claims: Vec<Claim>,
    /// for each cell the number of its zebra crossing
    zebra_of: Vec<u32>,
    /// the zebra crossings that are kept free for somebody
    kept: Vec<Kept>,
    /// the part of the usual traffic that is out
    share: f64,
    rng: Rng,
    /// seconds since the last step, and number of steps so far
    rest: f64,
    ticks: usize,
}
/// A vehicle as others see it.
#[derive(Clone, Copy, Debug)]
pub struct Vehicle {
    /// the track it is on, and how far along
    pub track: u32,
    pub s: f32,
    /// speed
    pub v: f32,
    /// how long it has been waiting
    pub wait: f32,
    /// 0 car, 1 van, 2 bus, 3 lorry
    pub kind: u8,
    pub brake: bool,
    /// -1 left, 1 right
    pub blink: i8,
    /// how many stages of the way ahead it may enter
    pub granted: u8,
}
impl Vehicle {
    pub fn length(&self) -> f64 {
        const LENGTH: [f32; 4] =
            [VEHICLE[0][0] as f32, VEHICLE[1][0] as f32, VEHICLE[2][0] as f32, VEHICLE[3][0] as f32];
        LENGTH[self.kind as usize] as f64
    }
    /// How far its rear end is along its track.
    fn rear(&self) -> f64 {
        self.s as f64 - self.length()
    }
}
/// What is needed to draw a vehicle between two steps, with its rear end still on the track it comes from.
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    /// speed before the last step, and how far it went in it
    pub v0: f32,
    pub ds: f32,
    /// the last two tracks it was on, the latest first
    pub was: [Id; 2],
    /// how far its new lane lies beside the old one after overtaking, and the time since then
    pub lat: f32,
    pub lat_t: f32,
}
/// What a driver has in mind.
#[derive(Clone, Debug, Default)]
struct Driver {
    /// how hard it speeds up, and how fast it goes compared with others
    pull: f32,
    pace: f32,
    /// the track that it takes next
    next: Id,
    /// its neighbours in the row
    ahead: Id,
    behind: Id,
    /// the lane that it left last, the way that it took there, and how far it has gone since
    left: Id,
    way: Id,
    since: f32,
    /// the vehicle that left that lane just before it
    lead: Id,
    /// the lane whose bus stop it has called at, and how long it has stood at the one here
    called: Id,
    dwell: f32,
}
/// Cells of a zebra crossing that a vehicle needs, and how much further it has to go until it leaves them.
#[derive(Clone, Copy, Debug)]
struct Kept {
    by: u32,
    cells: Span,
    dist: f32,
}
/// The vehicles on a track.
#[derive(Clone, Debug, Default)]
struct Row {
    /// the one that came last and the one that leads
    first: Id,
    last: Id,
    count: u16,
    /// number of those that may enter but have not come yet
    due: u16,
    /// room that is promised to vehicles on their way through the junction before it
    promised: f32,
    /// the one that has left it last
    gone: Id,
    /// the one for whom a place is kept free
    kept_for: Id,
}
/// A vehicle whose turn it is, and the way that it wants to take.
#[derive(Clone, Copy, Debug, Default)]
struct Claim {
    by: Id,
    way: Id,
}

fn add(x: &mut f32, d: f64) {
    *x = (*x as f64 + d) as f32;
}

impl Traffic {
    /// Lets `dt` seconds pass.
    pub fn step(&mut self, net: &RoadNet, dt: f64) {
        self.rest += dt;
        while self.rest >= TICK {
            self.tick(net);
            self.rest -= TICK;
        }
        self.f = self.rest / TICK;
    }
    /// Point and direction on the path of vehicle c, `back` metres behind its front bumper: x, y, z, direction x and z.
    /// It is shown a little behind the simulation, so that the motion is even.
    pub fn at(&self, net: &RoadNet, c: usize, back: f64) -> [f64; 5] {
        let (me, trail, f) = (&self.vehicles[c], &self.trail[c], self.f);
        let (a, b) = (trail.v0 as f64, me.v as f64);
        let part = if a + b > 1e-4 { (a * f + (b - a) * f * f / 2.0) / ((a + b) / 2.0) } else { f };
        let mut t = me.track as usize;
        let mut x = me.s as f64 - trail.ds as f64 * (1.0 - part) - back;
        for before in trail.was.into_iter().map_while(Id::get) {
            if x >= 0.0 {
                break;
            }
            t = before;
            x += net.tracks[t].len as f64;
        }
        let mut o = net.on_track(t, x.max(0.0));
        if x < 0.0 {
            o[0] += o[3] * x;
            o[2] += o[4] * x;
        }
        if trail.lat != 0.0 {
            let since = trail.lat_t as f64 - TICK * (1.0 - f) + if back < 2.0 { 0.28 } else { 0.0 };
            let w = trail.lat as f64 * (1.0 - smooth(0.0, 2.7, since));
            o[0] -= o[4] * w;
            o[2] += o[3] * w;
        }
        o
    }

    /// Puts vehicle c into the row of a track, between two others.
    fn enter(&mut self, c: usize, t: usize, behind: Id, ahead: Id) {
        let (drivers, row) = (&mut self.drivers, &mut self.rows[t]);
        (drivers[c].behind, drivers[c].ahead) = (behind, ahead);
        *ahead.get().map_or(&mut row.last, |a| &mut drivers[a].behind) = c.into();
        *behind.get().map_or(&mut row.first, |b| &mut drivers[b].ahead) = c.into();
        row.count += 1;
        self.vehicles[c].track = t as u32;
    }
    /// Takes it out of its row.
    fn leave(&mut self, c: usize) {
        let (drivers, row) = (&mut self.drivers, &mut self.rows[self.vehicles[c].track as usize]);
        let Driver { ahead, behind, .. } = drivers[c];
        *ahead.get().map_or(&mut row.last, |a| &mut drivers[a].behind) = behind;
        *behind.get().map_or(&mut row.first, |b| &mut drivers[b].ahead) = ahead;
        row.count -= 1;
    }
    /// Chooses the way at the end of the track. Lanes that are emptier than usual are taken more often, side streets
    /// hardly ever by buses and lorries.
    fn choose(&mut self, net: &RoadNet, c: usize) {
        let me = &self.vehicles[c];
        let track = &net.tracks[me.track as usize];
        if track.outs.is_empty() {
            self.drivers[c].next = track.next;
            return;
        }
        let long = me.kind >= BUS;
        let (mut sum, mut pick) = (0.0, Id::NONE);
        for &k in &net.outs[track.outs.range()] {
            let way = &net.tracks[k as usize];
            let Some(q) = way.to.get() else { continue };
            let lane = &net.tracks[q];
            let mut w = match way.turn {
                0 => 1.0,
                1 => 0.42,
                _ => 0.34,
            };
            if lane.dead {
                w = 1e-6;
            } else {
                let usual = lane.density as f64 * lane.len as f64 * self.share;
                let f = (usual + 0.5) / (self.rows[q].count as f64 + 0.5);
                w *= clamp(if f < 1.0 { f * f } else { f }, 0.02, 3.0);
                if long {
                    let fits = match lane.width {
                        Width::Wide => 1.0,
                        Width::Usual => 0.12,
                        Width::Narrow => 0.002,
                    };
                    w *= fits * if way.turn == 1 { 0.15 } else { 1.0 };
                }
            }
            sum += w;
            if self.rng.next() * sum < w {
                pick = (k as usize).into();
            }
        }
        self.drivers[c].next = pick;
    }
}
impl RoadNet {
    /// The spot of lane u beside the one x metres along lane t.
    fn beside(&self, t: usize, x: f64, u: usize) -> f64 {
        let y = x * self.tracks[u].len as f64 / self.tracks[t].len as f64;
        let (p, q) = (self.on_track(t, x), self.on_track(u, y));
        y + (p[0] - q[0]) * q[3] + (p[2] - q[2]) * q[4]
    }
    /// Point and direction x metres along a track: x, y, z, direction x and z.
    fn on_track(&self, t: usize, x: f64) -> [f64; 5] {
        let track = &self.tracks[t];
        let line = self.line(track);
        let m = line.len() - 1;
        let u = clamp(x / track.len as f64, 0.0, 1.0) * m as f64;
        let i = (u as usize).min(m - 1);
        let (p, q, f) = (&line[i], &line[i + 1], u - i as f64);
        let mix = |p: f32, q: f32| p as f64 + (q as f64 - p as f64) * f;
        [mix(p.p[0], q.p[0]), mix(p.p[1], q.p[1]), mix(p.p[2], q.p[2]), mix(p.d[0], q.d[0]), mix(p.d[1], q.d[1])]
    }
}
