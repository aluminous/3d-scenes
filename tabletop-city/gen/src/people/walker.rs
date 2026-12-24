//! People on their way: along a line, through a gate to the next one, and at rest now and then.

use super::clothes::LOOKS;
use super::crossing::{free, Crossing};
use super::groups::{ALONE, GROUPS, TURNS, WITH_DOG};
use super::lines::Line;
use super::{narrow, wide};
use crate::prelude::*;
use crate::roads::*;
use crate::traffic::Traffic;
use crate::walks::*;

/// Random numbers from these limits on give the second to the fifth of the `GROUPS`.
const LIMITS: [f64; 4] = [0.6, 0.85, 0.92, 0.96];
/// Usual and highest pace, in metres a second.
const USUAL: f64 = 1.32;
const FASTEST: f64 = 2.3;

/// What people look at on their way, and the traffic that has to mind them.
pub struct Town<'a> {
    pub lines: &'a [Line],
    pub ways: &'a Ways,
    pub net: &'a RoadNet,
    pub traffic: &'a mut Traffic,
    pub rng: &'a mut Rng,
}

/// A step in time, and which part of what is left to its goal a figure covers in it.
#[derive(Clone, Copy, Debug)]
pub struct Tick {
    dt: f64,
    place: f64,
    height: f64,
    heading: f64,
}
impl Tick {
    pub fn new(dt: f64) -> Self {
        let part = |time: f64| 1.0 - exp(-dt / time);
        Self { dt, place: part(0.2), height: part(0.07), heading: part(0.13) }
    }
}

/// Some people who walk together.
#[derive(Clone, Debug)]
pub struct Walker {
    /// the line it is on, and its place in the list of people there
    pub line: usize,
    pub slot: usize,
    /// number in `GROUPS`, and of the clothes of the first of them
    pub group: usize,
    pub look: usize,
    /// where the figures are drawn, their heading, phase and length of their steps
    pub p: [f32; 3],
    pub h: [f32; 2],
    pub phase: f32,
    pub gait: f32,
    pub size: f32,
    /// how far along the line it is and how far to the right, and the piece of the line where that is
    s: f32,
    lat: f32,
    piece: usize,
    /// 1 along the line, -1 against it
    dir: i8,
    /// the gate ahead, and how far it is to there or to the end of the line
    next: Option<usize>,
    ahead: f32,
    pace: f32,
    /// how far from the middle of a line it keeps, as a share of half the width
    off: f32,
    /// seconds of rest that are left, and to which side it turns for them
    rest: f32,
    turn: i8,
    /// seconds between a green light and its first step
    react: f32,
    /// the gate that leads back, and until when it leaves that one alone
    back: Option<usize>,
    until: f32,
    crossing: Option<Crossing>,
}

/// Where somebody should be by now, whether it has to stand still there, and whether it has come to another line.
struct Progress {
    goal: P3,
    still: bool,
    arrived: bool,
}

/// Direction from one spot to another, if they are not too close together.
fn course(a: P3, b: P3) -> Option<P2> {
    let (x, z) = (b[0] - a[0], b[2] - a[2]);
    let l = hypot(x, z);
    (l >= 1.5).then(|| [x / l, z / l])
}
/// How far from the middle of a line a group likes to walk. Larger groups keep closer to it, or some of them would walk
/// in the walls of the houses.
fn aside(group: usize, off: f32, line: &Line) -> f64 {
    let more = GROUPS[group].wide - GROUPS[ALONE].wide;
    (line.half as f64 - more).max(0.0) * off as f64
}
/// The direction in which somebody goes on along a line that a gate leads to: away from the end of the line, or where
/// it takes the smaller turn, or away from a street right beside. `along` tells how well the course so far agrees with
/// the direction of the line.
fn onwards(there: &Line, gates: &[Gate], gate: &Gate, along: f64, rng: &mut Rng) -> i8 {
    let street = gates.iter().find(|g| g.p > 1.0 && (g.s - gate.ts).abs() < 1.0);
    let forth = if !there.closed && gate.ts < 0.5 {
        true
    } else if !there.closed && gate.ts > there.len as f64 - 0.5 {
        false
    } else if along.abs() > 0.35 {
        along > 0.0
    } else {
        street.map_or_else(|| rng.chance(0.5), |g| g.s < gate.ts)
    };
    if forth {
        1
    } else {
        -1
    }
}

impl Walker {
    /// Somebody new, last in the list of a line. Those with odd numbers turn to the right when they rest.
    pub fn new(number: usize, line: usize, lines: &[Line], ways: &Ways, rng: &mut Rng) -> Self {
        let here = &lines[line];
        let s = (rng.next() * here.len as f64) as f32;
        let dir = if rng.chance(0.5) { 1 } else { -1 };
        let off = rng.range(0.12, 1.0) as f32;
        let mut pace = rng.range(1.1, 1.62) as f32;
        let gait = (pace as f64 / USUAL) as f32;
        let size = (1.1 * rng.range(0.94, 1.05)) as f32;
        let phase = (rng.next() * TAU) as f32;
        let look = rng.int(0, LOOKS as i32 - 1) as usize;
        let react = rng.range(0.2, 1.7) as f32;
        let q = rng.next();
        let mut group = LIMITS.iter().filter(|&&limit| q >= limit).count();
        if group != ALONE {
            pace = (pace as f64 * 0.88) as f32;
        }
        if group == WITH_DOG && here.kind == WalkKind::Block && rng.chance(0.6) {
            group = ALONE;
        }
        let lat = (dir as f64 * aside(group, off, here)) as f32;
        let mut piece = 0;
        let spot = here.spot(s as f64, lat as f64, &mut piece);
        let mut new = Self {
            line,
            slot: here.people.len(),
            group,
            look,
            p: spot.p,
            h: spot.h.map(|h| h * dir as f32),
            phase,
            gait,
            size,
            s,
            lat,
            piece,
            dir,
            next: None,
            ahead: 0.0,
            pace,
            off,
            rest: 0.0,
            turn: if number % 2 == 1 { 1 } else { -1 },
            react,
            back: None,
            until: 0.0,
            crossing: None,
        };
        new.aim(here, &ways.w[line].gates, s as f64);
        new
    }

    /// Lets some time pass. Returns whether it has come to another line.
    pub fn step(&mut self, town: &mut Town, tick: &Tick) -> bool {
        let rests = self.crossing.is_none() && self.walk(town, tick.dt);
        let now = match self.crossing.take() {
            Some(way) => self.cross(way, town, tick.dt),
            None => {
                let spot = town.lines[self.line].spot(self.s as f64, self.lat as f64, &mut self.piece);
                Progress { goal: wide(spot.p), still: rests, arrived: false }
            }
        };
        let outlook = now.still.then(|| self.outlook(town));
        self.follow(now.goal, outlook, tick);
        now.arrived
    }
    /// Gets through its gate at once, because nobody looks any more. Returns whether it was on the way through one.
    pub fn finish(&mut self, town: &mut Town) -> bool {
        let Some(way) = self.crossing.take() else { return false };
        self.arrive(way, town);
        self.p = town.lines[self.line].spot(self.s as f64, self.lat as f64, &mut self.piece).p;
        true
    }

    /// Looks for the next gate beyond the spot d metres along the line, or else for the end of the line.
    fn aim(&mut self, line: &Line, gates: &[Gate], d: f64) {
        let (s, len, onwards) = (self.s as f64, line.len as f64, self.dir > 0);
        let beyond = if onwards {
            gates.iter().position(|g| g.s > d + 0.01)
        } else {
            gates.iter().rposition(|g| g.s < d - 0.01)
        };
        let (next, ahead) = match (beyond, onwards) {
            (Some(i), true) => (beyond, gates[i].s - s),
            (Some(i), false) => (beyond, s - gates[i].s),
            (None, true) if !line.closed => (None, len - s),
            (None, false) if !line.closed => (None, s),
            // round and round
            (None, _) if gates.is_empty() => (None, 1e6),
            (None, true) => (Some(0), gates[0].s + len - s),
            (None, false) => (Some(gates.len() - 1), s + len - gates[gates.len() - 1].s),
        };
        self.next = next;
        self.ahead = ahead as f32;
        if line.closed && next.is_some() {
            if self.ahead < -line.len / 2.0 {
                self.ahead += line.len;
            } else if self.ahead > line.len {
                self.ahead -= line.len;
            }
        }
    }
    /// Goes on along its line until it takes a gate, or rests. Returns whether it rests.
    fn walk(&mut self, town: &mut Town, dt: f64) -> bool {
        if self.rest > 0.0 {
            self.rest = (self.rest as f64 - dt) as f32;
            return true;
        }
        let (line, gates) = (&town.lines[self.line], &town.ways.w[self.line].gates);
        let (m, dir) = (self.pace as f64 * dt, self.dir as f64);
        let want = dir * aside(self.group, self.off, line);
        let aside = line.dodge(self.s as f64, dir, want, GROUPS[self.group].wide) - self.lat as f64;
        self.lat = (self.lat as f64 + clamp(aside, -m * 0.8, m * 0.8)) as f32;
        self.s = (self.s as f64 + dir * m) as f32;
        self.ahead = (self.ahead as f64 - m) as f32;

        let quay = line.kind == WalkKind::Quay;
        let often = match self.group {
            WITH_DOG => 0.03,
            _ if quay => 0.012,
            _ => 0.006,
        };
        if town.rng.next() < dt * often {
            self.rest = town.rng.range(2.0, if quay { 16.0 } else { 8.0 }) as f32;
        }

        for _ in 0..4 {
            let Some(number) = self.next.filter(|_| self.ahead <= 0.0) else { break };
            let gate = &gates[number];
            let h = line.spot(gate.s, 0.0, &mut self.piece).h;
            if self.takes(gate, wide(h), town) {
                self.crossing = Some(self.begin(number, town));
                break;
            }
            self.s = line.wrap(self.s);
            self.aim(line, gates, gate.s);
        }
        if self.crossing.is_none() && self.next.is_none() && self.ahead <= 0.0 {
            // the line ends here
            self.dir = -self.dir;
            self.s = clamp(self.s as f64, 0.0, line.len as f64) as f32;
            self.aim(line, gates, self.s as f64);
        }
        self.s = line.wrap(self.s);
        false
    }
    /// Whether it takes a gate that it has reached, where its line has the direction h. People would rather go
    /// straight on than turn round, and rather to where there is room.
    fn takes(&self, gate: &Gate, h: P2, town: &mut Town) -> bool {
        let there = &town.lines[gate.to];
        if !there.live || (self.back == Some(gate.id) && town.traffic.time < self.until as f64) {
            return false;
        }
        let p = gate.z.map_or(gate.p, |z| {
            let d = town.net.zebras[z].d;
            let straight = -gate.side * (d[0] * h[0] + d[1] * h[1]) * self.dir as f64;
            if straight > 0.5 {
                gate.p.max(0.52)
            } else if straight > -0.4 {
                0.27
            } else {
                0.03
            }
        });
        let room = (there.wish as f64 + 1.0) / (there.people.len() as f64 + 1.0);
        town.rng.next() < p * clamp(room, 0.3, 2.0)
    }

    /// Lays its way through a gate of its line.
    fn begin(&mut self, number: usize, town: &mut Town) -> Crossing {
        let gate = &town.ways.w[self.line].gates[number];
        let (here, there) = (&town.lines[self.line], &town.lines[gate.to]);
        let start = here.spot(gate.s, self.lat as f64, &mut self.piece);
        let middle = there.spot(gate.ts, 0.0, &mut 0);
        let from = wide(start.p);
        let zebra = gate.z.map(|z| &town.net.zebras[z]);
        let [cx, cz] = match zebra {
            Some(q) => q.d.map(|d| -gate.side * d),
            None => course(from, wide(middle.p)).unwrap_or(wide(start.h).map(|h| h * self.dir as f64)),
        };
        let [hx, hz] = wide(middle.h);
        let dir = onwards(there, &town.ways.w[gate.to].gates, gate, hx * cx + hz * cz, town.rng);
        let end = wide(there.spot(gate.ts, dir as f64 * aside(self.group, self.off, there), &mut 0).p);
        let (kerb, far) = match zebra {
            Some(q) => {
                // people use the whole width of a zebra crossing and wait somewhere behind the kerb; on lanes and bridges
                // they walk on the road itself
                let lat = (0.12 + 0.88 * self.off as f64) * (q.deep - 0.4);
                let on_road = |line: &Line| matches!(line.kind, WalkKind::Lane | WalkKind::Deck);
                let back = |line: &Line| q.half + if on_road(line) { -0.95 } else { 0.4 };
                let more = if on_road(here) { 0.0 } else { town.rng.next() * 1.5 };
                let (before, beyond) = (back(here) + more, back(there));
                let (x, z) = (q.x - cz * lat, q.z + cx * lat);
                let height = |line: &Line, y: f64| if on_road(line) { q.y + 0.05 } else { y };
                (
                    [x - cx * before, height(here, from[1]), z - cz * before],
                    [x + cx * beyond, height(there, end[1]), z + cz * beyond],
                )
            }
            None => (from, end),
        };
        Crossing::new(number, [from, kerb, far, end], dir)
    }
    /// Its pace over a road as wide as this, if it can go now. Vehicles are told that somebody wants to cross.
    fn may_go(&self, z: usize, side: f64, width: f64, town: &mut Town) -> Option<f32> {
        let q = &town.net.zebras[z];
        let (traffic, brisk) = (&mut *town.traffic, self.pace as f64 * 1.1);
        let now = traffic.time;
        if !q.sig {
            traffic.want[z] = now;
            let first = now - traffic.held[z] > 4.0;
            return (first && free(q, side, 0..q.m, traffic)).then_some(brisk.min(FASTEST) as f32);
        }
        let j = &town.net.junctions[q.junction];
        let (start, green) = if q.g == 0 { (j.ga + AMBER + CLEAR, j.gb) } else { (0.0, j.ga) };
        let pace = brisk.max(width / (green + 1.2)).min(FASTEST);
        // how long the light has been green
        let since = ((now - j.off) % CYCLE + CYCLE) % CYCLE - start;
        let nearly = if since > CYCLE - 1.5 {
            since - CYCLE
        } else if since < 1.5 - CYCLE {
            since + CYCLE
        } else {
            since
        };
        if nearly > -1.2 && nearly < 2.4 {
            traffic.want[z] = now;
        }
        let in_time = since > self.react as f64 && since < green && green - since + 3.4 > width / pace;
        (in_time && free(q, side, 0..1, traffic)).then_some(pace as f32)
    }
    /// Goes on through a gate: waits at the kerb for its turn, and on the road for vehicles that are in the way.
    fn cross(&mut self, mut way: Crossing, town: &mut Town, dt: f64) -> Progress {
        let gate = &town.ways.w[self.line].gates[way.gate];
        let zebra = gate.z.map(|z| &town.net.zebras[z]);
        let [kerb, far, end] = way.marks();
        let done = way.done as f64;
        let (mut pace, mut still) = (self.pace as f64, false);
        match (gate.z, way.pace) {
            (Some(z), None) if done >= kerb - 0.01 => {
                way.pace = self.may_go(z, gate.side, way.legs[1] as f64, town);
                if way.pace.is_none() {
                    (pace, still) = (0.0, true);
                }
            }
            (Some(_), None) if done + pace * dt > kerb => pace = (kerb - done) / dt,
            (_, Some(quick)) if done < far => pace = quick as f64,
            _ => {}
        }
        let mut now = done + pace * dt;
        if let (Some(q), Some(_)) = (zebra, way.pace) {
            if !way.advance(now, q, gate.side, town.traffic) {
                (now, still) = (done, true);
            }
        }
        way.done = now as f32;
        if now >= end {
            self.arrive(way, town);
            return Progress { goal: wide(way.p[3]), still, arrived: true };
        }
        self.crossing = Some(way);
        Progress { goal: way.spot(now, zebra), still, arrived: false }
    }
    /// Goes on along the line that its gate leads to.
    fn arrive(&mut self, mut way: Crossing, town: &mut Town) {
        let gate = &town.ways.w[self.line].gates[way.gate];
        let there = &town.lines[gate.to];
        way.hold(None, town.traffic);
        self.line = gate.to;
        self.s = gate.ts as f32;
        self.piece = 0;
        self.dir = way.dir;
        self.lat = (self.dir as f64 * aside(self.group, self.off, there)) as f32;
        self.back = Some(gate.mate);
        self.until = (town.traffic.time + 30.0) as f32;
        self.aim(there, &town.ways.w[gate.to].gates, self.s as f64);
    }

    /// Where somebody who stands still looks: across the road, or to the side of the line.
    fn outlook(&mut self, town: &Town) -> P2 {
        if let Some(way) = &self.crossing {
            let gate = &town.ways.w[self.line].gates[way.gate];
            if let Some(z) = gate.z {
                return town.net.zebras[z].d.map(|d| -gate.side * d);
            }
        } else if self.rest > 0.0 {
            let [hx, hz] = wide(town.lines[self.line].spot(self.s as f64, 0.0, &mut self.piece).h);
            return [-hz * self.turn as f64, hx * self.turn as f64];
        }
        wide(self.h)
    }
    /// The figures follow with a little inertia, which rounds every corner; they may hurry, but they never leap.
    fn follow(&mut self, goal: P3, outlook: Option<P2>, tick: &Tick) {
        let [x, y, z] = wide(self.p);
        let f = tick.place.min(3.0 * tick.dt / or1(hypot(goal[0] - x, goal[2] - z)));
        self.p = narrow([x + (goal[0] - x) * f, y + (goal[1] - y) * tick.height, z + (goal[2] - z) * f]);
        let (dx, dz) = (self.p[0] as f64 - x, self.p[2] as f64 - z);
        let l = hypot(dx, dz);
        let v = l / tick.dt;

        match outlook {
            Some(to) if v < 0.25 => self.turn_to(to, tick.heading * 0.4),
            _ if v > 0.2 => self.turn_to([dx / l, dz / l], tick.heading),
            _ => {}
        }
        self.phase = (self.phase as f64 + l * 4.05 / self.size as f64) as f32;
        if self.phase > 1000.0 {
            self.phase = (self.phase as f64 - TURNS * TAU) as f32;
        }
        self.gait = (self.gait as f64 + ((v / USUAL).min(1.25) - self.gait as f64) * tick.heading) as f32;
    }
    /// Covers a part of the turn towards a direction. An about-turn goes by way of the side, or those who walk beside
    /// the first would change places at once.
    fn turn_to(&mut self, mut to: P2, part: f64) {
        let [hx, hz] = wide(self.h);
        if hx * to[0] + hz * to[1] < 0.0 {
            let k = if hx * to[1] - hz * to[0] < 0.0 { -1.0 } else { 1.0 };
            to = [-hz * k, hx * k];
        }
        let (x, z) = (hx + (to[0] - hx) * part, hz + (to[1] - hz) * part);
        let l = or1(hypot(x, z));
        self.h = narrow([x / l, z / l]);
    }
}
