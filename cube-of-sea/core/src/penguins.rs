//! Penguins: they stand about, waddle to the edge, dive in, chase through the water and shoot back out onto the ice.
//!
//! The model lies as if it swam, head towards +x and back up, one unit from soles to crown. On land the whole bird is
//! stood on end; its head, flippers and feet turn on joints.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::floes::flat;
use crate::ice::{Deck, Foothold, Ice, RAFTS, off_shelf, seaward};
use crate::math::{M3, V3, clamp01, ease, mix, mix3, random, smooth, v3};
use crate::ocean::{GRAVITY, HALF};
use crate::shape::{Model, Shape, blade, egg, limb, melt, torso};
use crate::swim::{Bounds, Swimmer, keep_in};
use crate::things::{Joint, Kind};
use crate::world::World;

// ---------------------------------------------------------------- model

const HEAD: V3 = v3(0.385, 0.004, 0.0);
const SHOULDER: V3 = v3(0.13, 0.02, 0.112);
const HIP: V3 = v3(-0.455, -0.01, 0.0);
/// Left and right flipper, head, feet.
pub const JOINTS: [Joint; 4] = [(SHOULDER, v3(0.6, 0.8, 0.0)), (v3(SHOULDER.x, SHOULDER.y, -SHOULDER.z), v3(-0.6, -0.8, 0.0)), (HEAD, V3::Z), (HIP, V3::Z)];

pub async fn penguin(cell: f64) -> Model {
    const BLACK: [f64; 3] = [0.020, 0.024, 0.032];
    const WHITE: [f64; 3] = [0.86, 0.88, 0.88];
    const ORANGE: [f64; 3] = [0.90, 0.27, 0.035];
    let mut m = Shape::default();

    let body = torso(
        &[
            [-0.475, 0.030, -0.020, 0.030, 0.01], [-0.44, 0.080, -0.085, 0.090, 0.0], [-0.36, 0.115, -0.140, 0.140, -0.01], [-0.22, 0.135, -0.178, 0.162, -0.02],
            [-0.06, 0.135, -0.172, 0.156, -0.02], [0.08, 0.120, -0.138, 0.130, -0.01], [0.18, 0.096, -0.104, 0.102, 0.0], [0.27, 0.078, -0.080, 0.082, 0.0],
            [0.36, 0.070, -0.070, 0.070, 0.0], [0.41, 0.030, -0.030, 0.030, 0.0],
        ],
        2.0,
    );
    let tail = blade(v3(-0.42, 0.055, 0.0), v3(-0.56, 0.115, 0.0), V3::Z, &[[0.0, 0.05, -0.05, 0.02, 0.0], [1.0, 0.018, -0.018, 0.008, 0.0]]);
    let paint = |p: V3, _, _| {
        let front = -p.y + 0.035 - 0.10 * smooth(-0.32, -0.47, p.x);
        let bib = 0.215 - 1.9 * p.z * p.z - p.x;
        mix3(BLACK, WHITE, smooth(-0.012, 0.012, front.min(bib)))
    };
    m.field(|p| melt(body(p), tail(p), 0.03), [v3(-0.60, -0.22, -0.20), v3(0.46, 0.18, 0.20)], cell, 6.0 * cell, paint, |_| [0.0; 4]).await;

    let head = |p: V3| melt(egg(p - HEAD, v3(0.098, 0.086, 0.079)), limb(p, v3(0.45, -0.008, 0.0), v3(0.580, -0.026, 0.0), 0.030, 0.0105), 0.035);
    let paint = |V3 { x, y, z }: V3, _, _| {
        if x > 0.478 {
            let ridge = y > -0.004 - (x - 0.478) * 0.12 && x < 0.55;
            return if ridge { mix3(BLACK, ORANGE, 0.25) } else { ORANGE };
        }
        let eye = (x - 0.413).hypot(y - 0.018) + if z.abs() < 0.04 { 1.0 } else { 0.0 };
        if eye < 0.011 {
            return [0.004, 0.004, 0.005];
        }
        let patch = smooth(0.034, 0.024, ((x - 0.388) * 1.1).hypot((y - 0.052) * 0.9)) * smooth(0.012, 0.022, z.abs());
        let band = smooth(0.016, 0.009, (x - 0.372).abs()) * smooth(0.062, 0.070, y);
        mix3(BLACK, WHITE, clamp01((patch + band).max(smooth(0.021, 0.0165, eye))))
    };
    let fine = cell * 0.72;
    m.field(head, [v3(0.26, -0.11, -0.10), v3(0.62, 0.11, 0.10)], fine, 6.0 * fine, paint, |_| [3.0, 1.0, 0.0, 0.0]).await;

    for side in [1.0, -1.0] {
        let (root, tip) = (v3(SHOULDER.x, SHOULDER.y, side * SHOULDER.z), v3(-0.235, -0.045, side * 0.215));
        let outline = [[0.0, 0.036, -0.030, 0.020, 0.0], [0.25, 0.050, -0.044, 0.015, 0.0], [0.65, 0.044, -0.048, 0.011, 0.0], [1.0, 0.012, -0.030, 0.008, 0.0]];
        let paint = |p: V3, n: V3, _| if n.z * side > 0.0 { mix3(BLACK, WHITE, smooth(0.030, 0.042, p.y - 0.005)) } else { WHITE };
        let within = [v3(-0.27, -0.12, root.z.min(tip.z) - 0.05), v3(0.19, 0.12, root.z.max(tip.z) + 0.05)];
        let (fine, joint) = (cell * 0.9, if side > 0.0 { 1.0 } else { 2.0 });
        m.field(blade(root, tip, V3::NEG_Y, &outline), within, fine, 6.0 * fine, paint, |_| [joint, 1.0, 0.0, 0.0]).await;

        let foot = |p: V3| {
            let web = limb(p * v3(1.0, 1.9, 1.0), v3(-0.47, 0.0, side * 0.070), v3(-0.575, 0.0, side * 0.082), 0.030, 0.034);
            let mut d = web.max(p.y.abs() - 0.013);
            for toe in [-0.030, 0.0, 0.030] {
                d = melt(d, limb(p, v3(-0.48, 0.0, side * 0.070 + toe * 0.4), v3(-0.600, 0.0, side * 0.082 + toe * 1.25), 0.013, 0.009), 0.015);
            }
            melt(d, p.distance(v3(-0.455, 0.0, side * 0.066)) - 0.032, 0.02)
        };
        let paint = |_, _, _| mix3(ORANGE, [0.95, 0.45, 0.2], 0.4);
        let within = [v3(-0.64, -0.05, 0.16 * side.min(0.0)), v3(-0.41, 0.05, 0.16 * side.max(0.0))];
        let fine = cell * 0.8;
        m.field(foot, within, fine, 6.0 * fine, paint, |_| [4.0, 1.0, 0.0, 0.0]).await;
    }
    m.pack()
}

// ---------------------------------------------------------------- behaviour

/// Height of its middle over the ice, in lengths: upright, and on its belly.
const STAND: f64 = 0.49;
const LIE: f64 = 0.15;

/// Turns from one heading towards another by at most so much.
fn turn_to(a: f64, b: f64, most: f64) -> f64 {
    let (s, c) = (b - a).sin_cos();
    a + s.atan2(c).clamp(-most, most)
}
fn heading(yaw: f64) -> V3 {
    v3(yaw.cos(), 0.0, yaw.sin())
}
/// Keeps a point within the glass. Says whether it had to.
fn inside(p: &mut V3, room: f64) -> bool {
    let most = v3(HALF - room, f64::INFINITY, HALF - room);
    let was = std::mem::replace(p, p.clamp(-most, most));
    was != *p
}

/// A place to climb out, and the way over the water that leads there.
#[derive(Clone, Copy)]
struct Perch {
    place: Foothold,
    way: V3,
}
const RUN: f64 = 1.6; // how fast it goes over the water as it leaps out

impl Perch {
    /// Where that is by now, how fast a bird has to rise to get up there, and how far it flies meanwhile.
    fn leap(&self, ice: &Ice) -> (V3, f64, f64) {
        let (there, _) = ice.at(self.place);
        let rise = (2.0 * GRAVITY * (there.y.max(0.0) + 0.20)).sqrt();
        (there, rise, RUN * (rise / GRAVITY + (2.0 * 0.16 / GRAVITY).sqrt()))
    }
}

enum Doing {
    Stand,
    Walk,
    /// On its belly over the ice, this fast.
    Slide(V3),
    /// This fast, and perhaps towards a place to land.
    Fly(V3, Option<Perch>),
    Swim(Box<Dive>),
}

struct Dive {
    body: Swimmer,
    plan: Plan,
    stay: f64, // time until it thinks of something else
}

#[derive(Clone, Copy)]
enum Plan {
    /// Goes about with the others.
    Play,
    /// To where it can shoot up to a place on the ice.
    Back(Perch),
    /// And up there.
    Leap(Perch),
}

impl Dive {
    /// Picks a place to get out.
    fn choose(&mut self, world: &World, flock: &Flock, p: V3) {
        self.stay = 3.0;
        if let Some(perch) = flock.perch(world, p) {
            (self.plan, self.stay) = (Plan::Back(perch), 0.0);
        }
    }
}

/// What a bird knows about when it moves: the ice, and the birds before and after it in the list.
pub struct Flock<'a> {
    pub ice: &'a Ice,
    pub before: &'a [Penguin],
    pub after: &'a [Penguin],
}

impl Flock<'_> {
    fn others(&self) -> impl Iterator<Item = &Penguin> {
        self.before.iter().chain(self.after)
    }
    /// Where the birds in the water are off to: two loose groups.
    fn lead(&self) -> V3 {
        let t = self.ice.time * 0.4 + (self.before.len() % 2) as f64 * 2.6;
        v3(2.5 * t.sin() - 0.2, -1.35 + 0.55 * (t * 1.37).sin(), 2.6 * (t * 0.83).cos() + 0.9)
    }
    /// A place to climb out for a bird in the water at p, with clear water in front of it.
    fn perch(&self, world: &World, p: V3) -> Option<Perch> {
        let ice = self.ice;
        (0..12).find_map(|_| {
            let raft = (random() < 0.45).then(|| (random() * RAFTS as f64) as usize);
            let perch = if let Some(i) = raft {
                let (f, on) = (&ice.floes()[i], Deck::Raft(i));
                let crowd = self.others().filter(|o| o.body().is_none() && o.foot.on == on).count();
                if f.tilt() > 0.15 || crowd as f64 > 3.2 * f.r {
                    return None; // it tips, or it is full
                }
                Perch { place: Foothold { on, at: [0.0; 2] }, way: flat(f.pos - p).normalize_or_zero() }
            } else {
                let Foothold { on, at: [x, z] } = ice.some(Deck::Shelf);
                let (out, far) = (seaward(x, z), -off_shelf(x, z) - 0.32);
                Perch { place: Foothold { on, at: [x + out.x * far, z + out.z * far] }, way: -out }
            };
            // On its way there it goes down here, and comes up there
            let there = flat(ice.at(perch.place).0);
            let (dip, up) = (there - perch.way * 2.2, there - perch.way * 1.1);
            if dip.abs().max_element() > 4.4 || there.abs().max_element() > 4.6 || off_shelf(dip.x, dip.z) < 0.45 {
                return None;
            }
            let free = |q: V3, room: f64| {
                flat(q - ice.berg.pos).length() > 1.5 + room
                    && world.off_yacht(q) > room + 0.2
                    && ice.floes().iter().enumerate().all(|(i, f)| raft == Some(i) || flat(q - f.pos).length() > f.r + room)
            };
            (free(up, 0.12) && free(dip, 0.0)).then_some(perch)
        })
    }
}

pub struct Penguin {
    pub size: f64,
    /// Its middle, and the directions of its beak in flight and of its back.
    pub pos: V3,
    fwd: V3,
    up: V3,
    /// Where it stands, or stood last.
    foot: Foothold,
    yaw: f64,
    doing: Doing,
    /// Time until it wants something else.
    pub wait: f64,
    goal: Option<Foothold>, // of its walk. None: to the edge
    look: Option<f64>,      // where it turns to look as it stands, a heading
    haste: f64,             // 1, or more when it is frightened
    fear: Option<f64>,      // time until it runs

    prone: f64, // 0 upright, 1 on its belly or swimming
    step: f64,
    gait: f64,
    nod: f64,
    flap: f64,
    wings: f64,
}

impl Penguin {
    pub fn new(ice: &Ice, foot: Foothold) -> Self {
        let (size, yaw, wait, wings) = (0.40 + 0.06 * random(), random() * TAU, 1.0 + 9.0 * random(), random() * 6.0);
        let pos = ice.at(foot).0 + V3::Y * STAND * size;
        Penguin {
            size, pos, fwd: heading(yaw), up: V3::Y, foot, yaw, doing: Doing::Stand, wait, goal: None, look: None, haste: 1.0, fear: None,
            prone: 0.0, step: 0.0, gait: 0.0, nod: 0.0, flap: 0.2, wings,
        }
    }

    /// Its body in the water, if that is where it is.
    pub fn body(&self) -> Option<&Swimmer> {
        if let Doing::Swim(dive) = &self.doing { Some(&dive.body) } else { None }
    }

    /// Something frightens it: off the ice, by the shortest way.
    pub fn scare(&mut self, after: f64) {
        if !matches!(self.doing, Doing::Swim(_) | Doing::Fly(..)) {
            self.fear = Some(after);
        }
    }

    pub fn live(&mut self, world: &mut World, dt: f64, flock: &Flock) {
        if !matches!(self.doing, Doing::Stand) {
            self.look = None;
        }
        self.wait -= dt;
        self.wings += dt * self.body().map_or(5.0, |b| 7.0 + 4.0 * clamp01(b.speed - 1.0));
        self.fear = self.fear.map(|t| t - dt);
        if self.fear.is_some_and(|t| t < 0.0) {
            self.fear = None;
            if matches!(self.doing, Doing::Stand | Doing::Walk) {
                (self.doing, self.goal, self.haste) = (Doing::Walk, None, 2.4);
            }
        }
        match self.doing {
            Doing::Swim(_) => self.swim(world, dt, flock),
            Doing::Fly(..) => self.fly(world, dt, flock),
            _ => self.land(world, dt, flock),
        }
    }

    // ------------------------------------------------ on the ice

    fn land(&mut self, world: &World, dt: f64, flock: &Flock) {
        let (ice, on) = (flock.ice, self.foot.on);
        let (here, up) = ice.at(self.foot);
        let mut speed = 0.0;
        // On a floe that tips it loses its footing
        let slope = flat(up).length();
        if slope > 0.24 && !matches!(self.doing, Doing::Slide(_)) {
            self.doing = Doing::Slide(V3::ZERO);
        }
        if let Doing::Stand = self.doing {
            if self.wait < 0.0 {
                let (all, swimming) = (1 + flock.others().count(), flock.others().filter(|o| o.body().is_some()).count());
                if random() < 0.45 && (swimming as f64) < all as f64 * 0.45 {
                    (self.doing, self.goal, self.haste) = (Doing::Walk, None, 1.0);
                } else if random() < 0.7 {
                    (self.doing, self.goal, self.haste) = (Doing::Walk, Some(ice.some(on)), 1.0);
                } else {
                    self.look = Some(self.yaw + (random() - 0.5) * 2.6);
                }
                self.wait = 3.0 + 9.0 * random();
            }
            if let Some(look) = self.look {
                self.yaw = turn_to(self.yaw, look, 1.6 * dt);
            }
        }
        if let Doing::Walk = self.doing {
            let (edge, run, most) = if self.haste > 1.0 { (0.18, 1.9, 9.0) } else { (0.10, 1.5, 3.2) };
            let to = if let Some(goal) = self.goal { flat(ice.at(goal).0 - here) } else { ice.out(self.foot) };
            if self.goal.is_none() && ice.room(self.foot) < edge {
                // Hop in, head first
                self.doing = Doing::Fly(ice.speed(on) + to * run + V3::Y * (1.35 + 0.4 * random()), None);
                self.fwd = to;
                self.wait = 0.0;
                return;
            }
            if self.goal.is_some() && (to.length() < 0.07 || self.wait < -9.0) {
                (self.doing, self.wait) = (Doing::Stand, 2.0 + 8.0 * random());
            }
            let way = to.z.atan2(to.x);
            self.yaw = turn_to(self.yaw, way, most * dt);
            speed = 0.27 * self.haste * clamp01(1.2 - turn_to(0.0, way - self.yaw, PI).abs());
        }
        if let Doing::Slide(v) = &mut self.doing {
            // Down the slope on its belly, with the brakes on once the ground is level again
            let (fast, steep) = (v.length(), slope > 0.10);
            if fast > 0.01 {
                *v -= v.clamp_length_max(if steep { 0.25 } else { 2.4 } * dt);
            }
            if steep {
                *v += (world.gravity - up * world.gravity.dot(up)) * 0.8 * dt;
            }
            if fast > 0.15 {
                self.yaw = turn_to(self.yaw, v.z.atan2(v.x), 5.0 * dt);
            }
            let next = here + *v * dt;
            self.foot = ice.foothold(on, next.x, next.z);
            if ice.room(self.foot) < 0.03 {
                self.fwd = (heading(self.yaw) - V3::Y * 0.1).normalize();
                self.doing = Doing::Fly(ice.speed(on) + *v, None);
                return;
            }
            if fast < 0.06 && slope < 0.12 {
                self.doing = Doing::Stand;
                self.wait = 1.5 + 3.0 * random();
            }
        } else {
            // Nobody likes to be stepped on
            let mut next = here + heading(self.yaw) * speed * dt;
            for o in flock.others().filter(|o| o.body().is_none() && o.foot.on == on) {
                let apart = flat(self.pos - o.pos);
                let d = apart.length();
                if d < 0.21 && d > 1e-3 {
                    next += apart / d * (0.21 - d) * 4.0 * dt;
                }
            }
            let foot = ice.foothold(on, next.x, next.z);
            if ice.room(foot) > if self.goal.is_some() { 0.05 } else { 0.02 } {
                self.foot = foot;
            } else if self.goal.take().is_some() {
                self.doing = Doing::Stand;
            }
        }

        let (lying, still) = (matches!(self.doing, Doing::Slide(_)), matches!(self.doing, Doing::Stand));
        let (here, up) = ice.at(self.foot);
        self.step += speed * dt / (0.17 * self.size) * PI;
        self.gait = mix(self.gait, clamp01(speed / 0.2), ease(dt, 0.15));
        let (prone, tau) = if lying { (1.0, 0.12) } else { (0.0, 0.32) };
        self.prone = mix(self.prone, prone, ease(dt, tau));
        let sway = 0.15 * self.gait * self.step.sin() * (1.0 - self.prone);
        let (up, ahead) = (V3::Y.lerp(up, self.prone).normalize(), heading(self.yaw));
        self.fwd = (ahead - up * ahead.dot(up)).normalize_or_zero();
        self.up = (up + self.fwd.cross(up) * sway).normalize_or_zero();
        self.pos = here + self.up * mix(STAND, LIE, smooth(0.0, 1.0, self.prone)) * self.size;
        self.nod = mix(self.nod, if still { 0.35 * (self.wings * 0.13 + self.size * 90.0).sin() } else { -0.15 }, ease(dt, 0.4));
        let shake = still && (self.wings * 0.11 + self.size * 300.0).sin() > 0.96;
        let flap = if lying {
            0.9
        } else if shake {
            1.0 + 0.5 * (self.wings * 4.0).sin()
        } else {
            0.16 + if self.haste > 1.0 { 0.5 } else { 0.24 } * self.gait
        };
        self.flap = mix(self.flap, flap, ease(dt, 0.1));
    }

    // ------------------------------------------------ in the air

    fn fly(&mut self, world: &mut World, dt: f64, flock: &Flock) {
        let Doing::Fly(v, to) = &mut self.doing else { return };
        *v += world.gravity * dt;
        self.pos += *v * dt;
        if inside(&mut self.pos, 0.1) {
            *v *= v3(-0.4, 1.0, -0.4);
        }
        let (v, to, p, k) = (*v, *to, self.pos, ease(dt, 0.09));
        let mut way = v.normalize_or_zero();
        if to.is_some() {
            way.y = way.y.max(-0.35);
        }
        self.fwd = self.fwd.lerp(way, k).normalize_or_zero();
        self.up = (V3::Y - self.fwd * self.fwd.y).normalize_or_zero();
        self.prone = mix(self.prone, 1.0, ease(dt, 0.10));
        self.flap = mix(self.flap, 0.75, k);
        if v.y >= 0.0 {
            return;
        }
        let ice = flock.ice;
        let there = to.map(|t| ice.foothold(t.place.on, p.x, p.z)).filter(|f| ice.room(*f) > 0.02 && p.y < ice.at(*f).0.y + LIE * self.size);
        if let Some(foot) = ice.under(p, self.size).or(there) {
            // Down on its belly, and it slides on for a bit
            self.foot = foot;
            self.yaw = v.z.atan2(v.x);
            self.doing = Doing::Slide(flat(v) * 0.8);
            return;
        }
        let h = world.height_at(p.x, p.z);
        if p.y + self.fwd.y * self.size * 0.4 >= h - 0.02 {
            return;
        }
        if (world.ground)(p.x, p.z) > h - 0.1 {
            // Missed: there is ice here after all
            self.foot = ice.nearest(p.x, p.z);
            self.doing = Doing::Stand;
            return;
        }
        let speed = v.length();
        world.ocean.drop(p.x, p.z, 0.10, 0.05);
        world.spray.crown(v3(p.x, h, p.z), 0.10 + 0.05 * speed.min(3.0), 0.06, flat(v) * 0.2);
        world.splash(p.x, p.z, 0.17, 0.45);
        let mut body = Swimmer::new(self.size, 0.26, p + self.fwd * self.size * 0.5, v3(self.fwd.x, self.fwd.y.clamp(-0.8, -0.4), self.fwd.z));
        body.speed = speed.min(2.6);
        self.doing = Doing::Swim(Box::new(Dive { body, plan: Plan::Play, stay: 9.0 + 16.0 * random() }));
    }

    // ------------------------------------------------ in the water

    fn swim(&mut self, world: &mut World, dt: f64, flock: &Flock) {
        let Doing::Swim(dive) = &mut self.doing else { return };
        let (ice, p, dir) = (flock.ice, dive.body.pos, dive.body.dir);
        dive.stay -= dt;
        let (mut want, pace) = match dive.plan {
            Plan::Play => {
                if dive.stay < 0.0 {
                    dive.choose(world, flock, self.pos);
                }
                let way = flock.lead() - p;
                let far = way.length();
                let mut want = way / far.max(0.5) + dir * 0.6;
                for o in flock.others().filter_map(Penguin::body) {
                    let d = p.distance(o.pos);
                    if d < 0.4 {
                        want += (p - o.pos) * ((0.4 - d) * 5.0 / d.max(0.08));
                    }
                }
                (want, (0.7 + 0.8 * far).clamp(0.8, 2.1))
            }
            Plan::Back(perch) => {
                let (there, _, fly) = perch.leap(ice);
                let way = v3(there.x, -1.05, there.z) - perch.way * (1.15 + fly) - p;
                let far = way.length();
                if far < 0.28 {
                    (dive.plan, dive.stay) = (Plan::Leap(perch), 2.0);
                } else if dive.stay < -14.0 {
                    dive.choose(world, flock, self.pos);
                }
                (way / far.max(0.01), (1.0 + far).clamp(1.2, 2.4))
            }
            Plan::Leap(perch) => {
                let (there, rise, fly) = perch.leap(ice);
                let way = v3(there.x, 0.1, there.z) - perch.way * fly - p;
                let up = perch.way * RUN + V3::Y * rise;
                if dive.stay < 0.0 {
                    dive.plan = Plan::Back(perch);
                }
                (way.normalize_or_zero().lerp(up.normalize(), smooth(-0.7, -0.15, p.y)).normalize_or_zero(), 4.0)
            }
        };
        let leaps = matches!(dive.plan, Plan::Leap(_));
        if !leaps {
            let bounds = Bounds { wall: 4.75, reach: 0.8, look: 0.25, top: -0.12 };
            want = keep_in(&dive.body, ice.clear(world, p, want.normalize_or_zero()), bounds, world.ground);
        }
        let (tau, radius) = if leaps { (0.16, 0.18) } else { (0.35, 0.26) };
        let pace = mix(dive.body.speed, pace, ease(dt, tau));
        dive.body.swim(dt, want, pace, radius, 0.6);
        inside(&mut dive.body.pos, 0.06);
        let (p, dir) = (dive.body.pos, dive.body.dir);
        self.fwd = dir;
        self.up = dive.body.back();
        self.pos = p - dir * self.size * 0.5;
        self.prone = 1.0;
        self.nod = mix(self.nod, 0.0, ease(dt, 0.2));
        self.flap = 1.15 + 0.62 * (self.wings * 1.6).sin() * clamp01(pace);

        let h = world.height_at(p.x, p.z);
        if p.y <= h + 0.03 {
            return;
        }
        let (v, to) = if let Plan::Leap(perch) = dive.plan {
            // Aim well: it always makes it
            let (there, rise, _) = perch.leap(ice);
            let fall = self.pos.y + rise * rise / (2.0 * GRAVITY) - (there.y + LIE * self.size);
            let time = rise / GRAVITY + (2.0 * fall.max(0.02) / GRAVITY).sqrt();
            ((flat(there - self.pos) / time).clamp_length_max(2.4) + V3::Y * rise, Some(perch))
        } else {
            (dir * pace, None)
        };
        self.doing = Doing::Fly(v, to);
        self.haste = 1.0;
        world.spray.crown(v3(p.x, h, p.z), 0.10, 0.05, flat(v) * 0.3);
        world.splash(p.x, p.z, 0.14, 0.3);
    }

    // ------------------------------------------------ drawing

    /// Adds itself to the copies of the model.
    pub fn show(&self, kind: &mut Kind, ahead: f64) {
        let (s, c) = (self.prone * FRAC_PI_2).sin_cos();
        let (x, y) = (self.up * c + self.fwd * s, self.up * s - self.fwd * c);
        let v = match &self.doing {
            Doing::Swim(dive) => self.fwd * dive.body.speed,
            Doing::Fly(v, _) => *v,
            _ => V3::ZERO,
        };
        let (head, feet) = ((self.nod - FRAC_PI_2) * (1.0 - self.prone), FRAC_PI_2 * (1.0 - smooth(0.2, 0.9, self.prone)));
        kind.solid(&M3::from_cols(x, y, x.cross(y)), self.pos + v * ahead, V3::splat(self.size), [self.flap, self.flap, head, feet], [0.0; 4]);
    }
}
