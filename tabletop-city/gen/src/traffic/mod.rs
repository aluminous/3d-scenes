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
pub const VEHICLE: [P3; 4] = [[5.4, 2.3, 1.0], [6.4, 1.9, 0.94], [13.2, 1.25, 0.86], [10.0, 1.35, 0.86]];
const BUS: usize = 2;
const LORRY: usize = 3;
/// Length of one step of the simulation, in seconds.
pub const TICK: f64 = 0.1;

#[derive(Clone, Debug, Default)]
pub struct Traffic {
    /// number of vehicles
    pub n: usize,
    pub kind: Vec<u8>,
    /// length
    pub l: Vec<f32>,
    pub v: Vec<f32>,
    /// the track it is on, and how far along
    pub tr: Vec<i32>,
    pub s: Vec<f32>,
    pub brake: Vec<u8>,
    /// -1 left, 1 right
    pub blink: Vec<i8>,
    pub wait: Vec<f32>,
    /// for each cell of the zebra crossings: how many vehicles and how many people hold it
    pub cell_car: Vec<u8>,
    pub cell_ped: Vec<u8>,
    /// for each zebra crossing: when somebody last wanted to walk, and when a vehicle last insisted on going first
    pub want: Vec<f32>,
    pub held: Vec<f32>,
    /// for each junction, the lights of the main road and the side road: 2 green, 1 amber, 0 red
    pub sig: Vec<u8>,
    /// time of the last step
    pub time: f64,
    /// the share of the current step that has passed, and the time shown
    pub f: f64,
    pub now: f64,
    /// how each vehicle came to where it is
    pub trail: Vec<Trail>,
    drivers: Vec<Driver>,
    /// for each track the vehicles on it
    rows: Vec<Row>,
    /// for each junction whose turn it is, on the main road and on the side road
    claims: Vec<Claim>,
    /// for each cell the number of its zebra crossing
    zebra_of: Vec<u32>,
    /// the part of the usual traffic that is out
    share: f64,
    rng: Rng,
    /// seconds since the last step, and number of steps so far
    rest: f64,
    ticks: usize,
}
/// What is needed to draw a vehicle between two steps, with its rear end still on the track it comes from.
#[derive(Clone, Copy, Debug)]
pub struct Trail {
    /// speed before the last step, and how far it went in it
    pub v0: f32,
    pub ds: f32,
    /// the last two tracks it was on, the latest first; -1 for none
    pub was: [i32; 2],
    /// how far its new lane lies beside the old one after overtaking, and the time since then
    pub lat: f32,
    pub lat_t: f32,
}
/// What a driver has in mind. All numbers of tracks and vehicles are -1 for none.
#[derive(Clone, Debug)]
struct Driver {
    /// how hard it speeds up, and how fast it goes compared with others
    pull: f32,
    pace: f32,
    /// the track that it takes next
    next: i32,
    /// its neighbours in the row
    ahead: i32,
    behind: i32,
    /// how many stages of the junction ahead it may enter
    granted: u8,
    /// the lane that it left last, the way that it took there, and how far it has gone since
    left: i32,
    way: i32,
    since: f32,
    /// the vehicle that left that lane just before it
    lead: i32,
    /// zebra crossings that are kept free for it
    crossings: [Kept; 4],
    /// the lane whose bus stop it has called at, and how long it has stood at the one here
    called: i32,
    dwell: f32,
}
/// Cells of a zebra crossing, written as in `RoadNet::zi`, and how much further a vehicle has to go until it leaves them.
#[derive(Clone, Copy, Debug)]
struct Kept {
    cells: i32,
    dist: f32,
}
/// The vehicles on a track.
#[derive(Clone, Debug)]
struct Row {
    /// the one that came last and the one that leads
    first: i32,
    last: i32,
    count: u16,
    /// number of those that may enter but have not come yet
    due: u16,
    /// room that is promised to vehicles on their way through the junction before it
    promised: f32,
    /// the one that has left it last
    gone: i32,
    /// the one for whom a place is kept free
    kept_for: i32,
}
/// A vehicle whose turn it is, and the way that it wants to take.
#[derive(Clone, Copy, Debug)]
struct Claim {
    by: i32,
    way: i32,
}

/// From a number in a list, where -1 stands for none.
fn some(i: i32) -> Option<usize> {
    usize::try_from(i).ok()
}
fn number(i: Option<usize>) -> i32 {
    i.map_or(-1, |i| i as i32)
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
        self.now = self.time - TICK + self.rest;
    }
    /// Point and direction on the path of vehicle c, `back` metres behind its front bumper: x, y, z, direction x and z.
    /// It is shown a little behind the simulation, so that the motion is even.
    pub fn at(&self, net: &RoadNet, c: usize, back: f64) -> [f64; 5] {
        let (trail, f) = (&self.trail[c], self.f);
        let (a, b) = (trail.v0 as f64, self.v[c] as f64);
        let part = if a + b > 1e-4 { (a * f + (b - a) * f * f / 2.0) / ((a + b) / 2.0) } else { f };
        let mut t = self.tr[c] as usize;
        let mut x = self.s[c] as f64 - trail.ds as f64 * (1.0 - part) - back;
        for before in trail.was.into_iter().map_while(some) {
            if x >= 0.0 {
                break;
            }
            t = before;
            x += net.len[t] as f64;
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

    /// Where the rear end of a vehicle is on its track.
    fn rear(&self, c: usize) -> f64 {
        self.s[c] as f64 - self.l[c] as f64
    }
    /// Puts vehicle c into the row of a track, between two others.
    fn enter(&mut self, c: usize, t: usize, behind: Option<usize>, ahead: Option<usize>) {
        let (drivers, row) = (&mut self.drivers, &mut self.rows[t]);
        (drivers[c].behind, drivers[c].ahead) = (number(behind), number(ahead));
        *ahead.map_or(&mut row.last, |a| &mut drivers[a].behind) = c as i32;
        *behind.map_or(&mut row.first, |b| &mut drivers[b].ahead) = c as i32;
        row.count += 1;
        self.tr[c] = t as i32;
    }
    /// Takes it out of its row.
    fn leave(&mut self, c: usize) {
        let (drivers, row) = (&mut self.drivers, &mut self.rows[self.tr[c] as usize]);
        let Driver { ahead, behind, .. } = drivers[c];
        *some(ahead).map_or(&mut row.last, |a| &mut drivers[a].behind) = behind;
        *some(behind).map_or(&mut row.first, |b| &mut drivers[b].ahead) = ahead;
        row.count -= 1;
    }
    /// Chooses the way at the end of the track. Lanes that are emptier than usual are taken more often, side streets
    /// hardly ever by buses and lorries.
    fn choose(&mut self, net: &RoadNet, c: usize) {
        let t = self.tr[c] as usize;
        let (from, n) = (net.out0[t] as usize, net.out_n[t] as usize);
        if n == 0 {
            self.drivers[c].next = net.next[t];
            return;
        }
        let long = self.kind[c] as usize >= BUS;
        let (mut sum, mut pick) = (0.0, -1);
        for &k in &net.outs[from..from + n] {
            let (q, turn) = (net.to[k as usize] as usize, net.turn[k as usize]);
            let mut w = match turn {
                0 => 1.0,
                1 => 0.42,
                _ => 0.34,
            };
            if net.dead[q] > 0 {
                w = 1e-6;
            } else {
                let usual = net.want[q] as f64 * net.len[q] as f64 * self.share;
                let f = (usual + 0.5) / (self.rows[q].count as f64 + 0.5);
                w *= clamp(if f < 1.0 { f * f } else { f }, 0.02, 3.0);
                if long {
                    let fits = match net.big[q] {
                        2 => 1.0,
                        0 => 0.002,
                        _ => 0.12,
                    };
                    w *= fits * if turn == 1 { 0.15 } else { 1.0 };
                }
            }
            sum += w;
            if self.rng.next() * sum < w {
                pick = k;
            }
        }
        self.drivers[c].next = pick;
    }
}
impl RoadNet {
    /// Point and direction x metres along a track: x, y, z, direction x and z.
    fn on_track(&self, t: usize, x: f64) -> [f64; 5] {
        let m = self.m[t] as usize;
        let u = clamp(x / self.len[t] as f64, 0.0, 1.0) * m as f64;
        let i = (u as usize).min(m - 1);
        let (f, a) = (u - i as f64, (self.p0[t] as usize + i) * 6);
        [0, 1, 2, 3, 5].map(|k| {
            let (p, q) = (self.pts[a + k] as f64, self.pts[a + 6 + k] as f64);
            p + (q - p) * f
        })
    }
}
