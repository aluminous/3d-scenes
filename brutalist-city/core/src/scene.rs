//! The scene as a whole: where the camera is, what time it is, what the weather is like, and what is there to be seen. A shell
//! around it, in a browser or on a phone, gives it time, stretches of the city that it asks for, and something to draw on.

use crate::builder::Chunk;
use crate::climate::Climate;
use crate::env::environment;
use crate::life::{Life, Me};
use crate::math::{TAU, Vec3, lerp, v3};
use crate::path::{self, cam_at};
use crate::reins::{Reins, TURN, paced};
use crate::render::{Camera, Quality, Renderer, Shot};
use crate::stretch::{Key, wanted, worth_keeping};
use controls::Moves;
use wgpu::TextureView;

/// Hours that go by in a second. A day takes seven minutes, less at night.
const HURRY: f64 = 24. / 420.;
/// The most that `wanted_speed` and `pace` can be set to by hand.
pub const FASTEST_FLIGHT: f64 = 60.;
pub const FASTEST_WALK: f64 = 3.;
/// Meters that a hand can move the camera to the side, and how far it gets together with [`Aside`]: the way is clear up to there.
/// On foot there is only a part of that.
const STEP: f64 = 1.2;
const ROOM: f64 = 1.7;
pub const ROOM_ON_FOOT: f64 = 0.3;

/// `R` is the renderer. Without one, it is what is left of a scene when it moves to another graphics device.
pub struct Scene<R = Renderer> {
    pub renderer: R,
    pub life: Life,
    pub climate: Climate,
    /// Time of day in hours, and whether it runs.
    pub hour: f64,
    pub hour_runs: bool,
    /// Where the camera is along the avenue, in meters, and how fast it goes.
    pub z: f64,
    pub speed: f64,
    /// How fast it should fly.
    pub wanted_speed: f64,
    /// How fast it should walk, in meters a second.
    pub pace: f64,
    /// Whether it goes on foot.
    on_foot: bool,
    /// People who ask for less motion get none that they did not ask for.
    pub calm: bool,
    pub glance: Glance,
    pub aside: Aside,
    reins: Reins,
    /// Stands still here, whatever the rest says. Only for tests.
    pub tripod: Option<Camera>,
    /// Seconds since the scene began.
    clock: f64,
    night: f64,
    /// How far a walker's head is turned.
    turn: f64,
    /// Where the camera was in the frame before.
    last: Option<Vec3>,
}

/// Looking around by hand.
#[derive(Clone, Copy, Debug)]
pub struct Glance {
    pub yaw: f64,
    pub pitch: f64,
    /// Whether the view is being held.
    pub held: bool,
    /// Seconds since it was last moved.
    pub idle: f64,
}

impl Glance {
    /// Nobody has touched it for a while.
    const AWAY: Self = Self { yaw: 0., pitch: 0., held: false, idle: 9. };

    pub fn by(&mut self, yaw: f64, pitch: f64) {
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(-1.2, 1.3);
        self.idle = 0.;
    }

    /// Goes back to where it came from, after a while.
    fn rest(&mut self, dt: f64, after: f64, haste: f64) {
        self.idle += dt;
        if self.idle > after && !self.held {
            let left = (-dt * haste).exp();
            self.yaw *= left;
            self.pitch *= left;
        }
    }
}

/// A small shift of the view for what a shell knows of the hand that holds it: which home screen is shown, how the phone is
/// tilted. To the left and up, in radians and in meters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aside {
    pub turn: [f64; 2],
    pub step: [f64; 2],
}

/// A place and an hour that make a good picture.
pub struct Stop {
    pub name: &'static str,
    pub z: f64,
    pub hour: f64,
    /// A place in `Weather::ALL`.
    pub weather: usize,
    /// On foot, on this side of the street.
    pub walk: Option<f64>,
}

#[rustfmt::skip]
pub const STOPS: [Stop; 8] = [
    Stop { name: "hall", z: 262., hour: 11.5, weather: 0, walk: None },
    Stop { name: "street", z: 38., hour: 10.6, weather: 0, walk: Some(-1.) },
    Stop { name: "blossom", z: 2905., hour: 10.5, weather: 0, walk: None },
    Stop { name: "canal", z: 4290., hour: 13., weather: 0, walk: None },
    Stop { name: "pale", z: 735., hour: 10.4, weather: 2, walk: None },
    Stop { name: "blue", z: 1775., hour: 18.55, weather: 0, walk: None },
    Stop { name: "ember", z: 1845., hour: 18.62, weather: 1, walk: None },
    Stop { name: "storm", z: 2690., hour: 15.6, weather: 4, walk: None },
];

impl<R> Scene<R> {
    /// The same scene with something else in place of its renderer.
    pub fn with<S>(self, renderer: S) -> Scene<S> {
        Scene {
            renderer,
            life: self.life,
            climate: self.climate,
            hour: self.hour,
            hour_runs: self.hour_runs,
            z: self.z,
            speed: self.speed,
            wanted_speed: self.wanted_speed,
            pace: self.pace,
            on_foot: self.on_foot,
            calm: self.calm,
            glance: self.glance,
            aside: self.aside,
            reins: self.reins,
            tripod: self.tripod,
            clock: self.clock,
            night: self.night,
            turn: self.turn,
            last: self.last,
        }
    }
}

impl Scene {
    pub fn new(renderer: Renderer) -> Self {
        Self {
            life: Life::new(renderer.quality.crowd),
            renderer,
            climate: Climate::new(0),
            hour: 15.8,
            hour_runs: true,
            z: 96.,
            speed: 12.,
            wanted_speed: 12.,
            pace: 1.35,
            on_foot: false,
            calm: false,
            glance: Glance::AWAY,
            aside: Aside::default(),
            reins: Reins::default(),
            tripod: None,
            clock: 0.,
            night: 0.,
            turn: 0.,
            last: None,
        }
    }

    /// Forgets all that has happened so far, so that the next frames depend only on where the camera is.
    pub fn begin_again(&mut self) {
        self.renderer.begin_again();
        self.life = Life::new(self.renderer.quality.crowd);
        self.climate = Climate::new(0);
        (self.speed, self.wanted_speed) = (12., 12.);
        self.on_foot = false;
        self.look_ahead();
        self.tripod = None;
        (self.clock, self.night) = (0., 0.);
    }

    /// Stretches of the city that are needed and not there yet, the most urgent first.
    pub fn missing(&self) -> impl Iterator<Item = Key> {
        wanted(self.z, self.renderer.quality.ahead).filter(|k| !self.renderer.has(*k))
    }

    /// Adds a stretch, unless the camera has gone on in the meantime.
    pub fn add(&mut self, key: Key, chunk: Chunk) {
        if worth_keeping(key, self.z, self.renderer.quality.ahead) && !self.renderer.has(key) {
            self.renderer.add(key, chunk);
        }
    }

    pub fn on_foot(&self) -> bool {
        self.on_foot
    }

    /// Down to the pavement, on one side of the street: 1 is the left one, -1 the right one.
    pub fn land(&mut self, side: Option<f64>) {
        let nearer = if cam_at(self.z).off > 0. { 1. } else { -1. };
        self.life.join(self.z, side.unwrap_or(nearer), self.pace);
        self.on_foot = true;
        self.look_ahead();
    }

    /// Up into the air again.
    pub fn take_off(&mut self) {
        self.life.leave();
        self.speed = self.wanted_speed;
        self.on_foot = false;
        self.look_ahead();
    }

    /// The camera is somewhere else all of a sudden.
    fn look_ahead(&mut self) {
        self.glance = Glance::AWAY;
        self.reins = Reins::default();
        self.turn = 0.;
        self.last = None;
        self.renderer.cut();
    }

    /// Puts more or less work into the next pictures. With another share of people, the street fills anew.
    pub fn set_quality(&mut self, quality: Quality) {
        if quality.crowd != self.renderer.quality.crowd {
            self.fill_anew(quality.crowd);
        }
        self.renderer.set_quality(quality);
    }

    /// Fills the street with others, of whom there are more or fewer: see [`Life::new`].
    pub fn fill_anew(&mut self, few: f64) {
        let side = self.life.me().map(|me| me.side);
        self.life = Life::new(few);
        if self.on_foot {
            self.land(side);
        }
    }

    /// Goes to another place, where it stays the same hour and the same weather.
    pub fn visit(&mut self, stop: &Stop) {
        self.z = stop.z;
        self.hour = stop.hour;
        self.hour_runs = false;
        self.climate.changes = false;
        self.climate.jump(stop.weather);
        match stop.walk {
            Some(side) => self.land(Some(side)),
            None => self.take_off(),
        }
    }

    /// Name of the part of the city where the camera is.
    pub fn place_name(&self) -> &'static str {
        path::place_name(path::chunk(self.z))
    }

    /// 0 by day, 1 at night.
    pub fn night(&self) -> f64 {
        self.night
    }

    /// Does what a hand has done in the last `dt` seconds. To be called before each frame, as long as there may be a hand.
    pub fn obey(&mut self, moves: &Moves, dt: f64) {
        let [right, up] = moves.look.map(f64::from);
        if moves.turns() {
            // what looks closer moves farther
            let far = TURN / self.reins.closer();
            self.glance.by(-right * far, up * far);
        }
        self.reins.take(moves);
        self.glance.held = moves.held > 0 || self.paused();
        if self.paused() {
            return;
        }
        if self.on_foot {
            self.pace = paced(self.pace, self.speed, FASTEST_WALK, moves, dt);
        } else {
            self.wanted_speed = paced(self.wanted_speed, self.speed, FASTEST_FLIGHT, moves, dt);
        }
    }

    /// Whether everything stands still until a hand lets it go on.
    pub fn paused(&self) -> bool {
        self.reins.paused()
    }

    /// Moves everything on by `dt` seconds and draws it.
    pub fn frame(&mut self, to: &TextureView, dt: f64) {
        // the hand goes on when all else stands still
        let since = dt;
        let dt = if self.paused() { 0. } else { dt };
        self.reins.follow(since);
        self.clock += dt;
        let foot = self.on_foot && self.tripod.is_none();
        if foot {
            self.life.set_pace(self.reins.hurried(self.pace, FASTEST_WALK));
        } else {
            let wanted = self.reins.hurried(self.wanted_speed, FASTEST_FLIGHT);
            self.speed += (wanted - self.speed) * (1. - (-dt * 1.4).exp());
            if self.speed.abs() < 0.01 && wanted == 0. {
                self.speed = 0.;
            }
            self.z += self.speed * dt;
        }
        if self.hour_runs {
            // nights go by faster than days
            self.hour = (self.hour + dt * HURRY * (1. + 1.6 * self.night)) % 24.;
        }
        self.climate.calm = self.calm;
        self.climate.update(dt);
        let (z, ahead) = (self.z, self.renderer.quality.ahead);
        self.renderer.keep(|k| worth_keeping(k, z, ahead));

        let env = environment(self.hour, &self.climate.now);
        self.night = env.night;
        // a phone that is held upright shows more of what is above and below
        let angle = self.reins.angle(if self.renderer.aspect() < 1. { 1.28 } else { 0.98 });
        if self.tripod.is_none() {
            let [after, haste] = if foot { [5., 0.6] } else { [3.5, 0.8] };
            self.glance.rest(since, after, haste);
        }
        let mut camera = match (self.tripod, foot) {
            (Some(camera), _) => camera,
            (None, false) => self.fly(dt),
            // everybody moves first, then it follows
            (None, true) => {
                let at = self.last.unwrap_or(v3(0., 2., self.z));
                Camera { at, ahead: Vec3::Z, up: Vec3::Y, velocity: Vec3::ZERO, angle }
            }
        };
        camera.angle = angle;
        let weather = &self.climate.now;
        self.life.step(camera.at, dt, weather, &env);
        if let Some(me) = self.life.me().filter(|_| foot) {
            camera = Camera { angle, ..self.stroll(&me, dt) };
            (self.z, self.speed) = (me.z, me.speed);
        }
        self.life.show(camera.at, self.clock, dt, &env, self.renderer.near_stretches());

        let bend = (self.z / 900.).floor() * 900. + 620.;
        let over = cam_at(bend);
        let shot = Shot {
            camera,
            time: self.clock,
            dt: since,
            still: self.paused(),
            climate: &self.climate,
            env: &env,
            movers: self.life.movers(),
            beams: self.life.beams(),
            birds: v3(over.x, over.y + 34., bend),
        };
        self.renderer.render(to, &shot);
    }

    /// Along the avenue in the air, looking into its bends.
    fn fly(&mut self, dt: f64) -> Camera {
        let here = cam_at(self.z);
        let [near, far] = [34., 80.].map(|d| cam_at(self.z + d));
        let ahead = [lerp(near.x, far.x, 0.4) - here.x, lerp(near.z, far.z, 0.4) - here.z];
        let slope = (near.y - here.y).atan2(34.) * 0.55;
        let yaw = ahead[0].atan2(ahead[1]) + here.yaw * 0.55 + self.glance.yaw;
        let pitch = slope + here.pitch + self.glance.pitch;
        let bend = cam_at(self.z + 24.).heading - cam_at(self.z - 6.).heading;
        let t = self.clock;
        let sway = v3((t * 0.37).sin() * 0.12, (t * 0.51).sin() * 0.1, 0.);
        self.aim(v3(here.x, here.y, here.z) + sway, yaw, pitch, (bend * 0.32).clamp(-0.07, 0.07), dt)
    }

    /// On foot: eyes 1.64 m above the pavement, a hint of the step in them, looking along the street and a little towards the
    /// road.
    fn stroll(&mut self, me: &Me, dt: f64) -> Camera {
        let step = if self.calm { 0. } else { (me.speed / 1.2).min(1.) };
        let foot = me.step * TAU;
        self.turn += (me.drift[0].atan2(me.drift[1].max(0.6)) * 0.35 - self.turn) * (1. - (-dt * 1.4).exp());
        let yaw = me.heading + self.turn - me.side * 0.15 + self.glance.yaw;
        let sway = foot.sin() * 0.006 * step;
        let eyes = v3(yaw.cos() * sway, 1.64 + (foot * 2.).cos() * 0.010 * step, -yaw.sin() * sway);
        self.aim(me.feet + eyes, yaw, self.glance.pitch - 0.03, 0., dt)
    }

    fn aim(&mut self, at: Vec3, yaw: f64, pitch: f64, roll: f64, dt: f64) -> Camera {
        let Aside { turn, step } = self.aside;
        let (yaw, pitch) = (yaw + turn[0], pitch + turn[1]);
        let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.clamp(-1.35, 1.4).sin_cos());
        let right = v3(-cy, 0., sy);
        let up = v3(-sp * sy, cp, -sp * cy);
        let room = if self.on_foot { ROOM_ON_FOOT } else { 1. };
        let left = (step[0] - self.reins.side() * STEP * room).clamp(-ROOM * room, ROOM * room);
        let at = at - right * left + Vec3::Y * step[1];
        let velocity = self.last.filter(|_| dt > 0.).map_or(Vec3::ZERO, |last| (at - last) / dt);
        // it has been put somewhere else
        let jumped = velocity.abs().max_element() > 200.;
        self.last = Some(at);
        Camera {
            at,
            ahead: v3(sy * cp, sp, cy * cp),
            up: up * roll.cos() - right * roll.sin(),
            velocity: if jumped { Vec3::ZERO } else { velocity },
            angle: 0.,
        }
    }
}
