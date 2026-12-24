//! How the weather changes, and lightning.

use crate::env::Weather;
use crate::math::{Rng, Vec3, modulo, v3};

/// The order in which the weather changes by itself: places in `Weather::ALL`.
const ROUND: [usize; 13] = [0, 1, 0, 2, 3, 1, 0, 6, 0, 5, 0, 4, 1];
/// Seconds that it stays the same.
const STAYS: f64 = 75.;
/// The rain is the same again after this many meters, see shaders/rain.wgsl.
const RAIN_BOX: f64 = 32.;

pub struct Climate {
    /// What it is like now, on the way to what is wanted.
    pub now: Weather,
    /// How much snow lies, 0 to 1.
    pub snow: f64,
    /// How far the wind has carried the clouds, in kilometers, and the rain, in meters. Both are added up bit by bit, so that a
    /// change of the wind does not move all that has gone before.
    pub clouds: [f64; 2],
    pub rain: [f64; 2],
    /// Which weather it is or will be soon: a place in `Weather::ALL`.
    pub kind: usize,
    /// Whether it changes by itself.
    pub changes: bool,
    /// No lightning, for people who ask for less motion.
    pub calm: bool,
    /// Seconds since it last changed by itself, and which turn it was.
    since: f64,
    turn: usize,
    pub lightning: Lightning,
}

pub struct Lightning {
    /// How bright the sky is from it just now, and from where.
    pub flash: f64,
    pub from: Vec3,
    /// How loud the thunder is. A shell that plays sound takes it from here.
    pub thunder: Option<f64>,
    /// Seconds until the next one, and what is left of this one.
    next: f64,
    left: f64,
    power: f64,
    rng: Rng,
}

impl Default for Lightning {
    fn default() -> Self {
        let from = v3(0., 0.4, 1.);
        Self { flash: 0., from, thunder: None, next: 6., left: 0., power: 0., rng: Rng::new(0) }
    }
}

impl Climate {
    pub fn new(kind: usize) -> Self {
        let now = Weather::ALL[kind].1;
        Self {
            now,
            snow: now.snow,
            clouds: [0.; 2],
            rain: [0.; 2],
            kind,
            changes: true,
            calm: false,
            since: 0.,
            turn: 0,
            lightning: Lightning::default(),
        }
    }

    /// It is like this from one moment to the next.
    pub fn jump(&mut self, kind: usize) {
        self.kind = kind;
        self.now = Weather::ALL[kind].1;
        self.snow = self.now.snow;
        self.lightning.next = 1.2;
    }

    /// Lets it change by itself again, soon for the first time.
    pub fn let_go(&mut self) {
        self.changes = true;
        self.since = STAYS - 15.;
    }

    /// How fast the wind carries the rain, in meters a second: across the avenue and along it.
    pub fn rain_wind(&self) -> [f64; 2] {
        [self.now.wind * 1.6, self.now.wind * -1.1]
    }

    pub fn update(&mut self, dt: f64) {
        if self.changes {
            self.since += dt;
            if self.since > STAYS {
                self.since = 0.;
                self.turn = (self.turn + 1) % ROUND.len();
                self.kind = ROUND[self.turn];
            }
        }
        let next = &Weather::ALL[self.kind].1;
        self.now.approach(next, 1. - (-dt / 5.).exp());
        self.snow += (next.snow - self.snow) * (1. - (-dt / 9.).exp());
        self.clouds[0] += dt * 0.0009 * (0.5 + self.now.wind);
        self.clouds[1] += dt * 0.0005;
        let wind = self.rain_wind();
        self.rain = std::array::from_fn(|i| modulo(self.rain[i] + dt * wind[i], RAIN_BOX));
        let storm = self.now.storm > 0.5 && !self.calm;
        self.lightning.update(dt, storm);
    }
}

/// Seconds that one lasts.
const LASTS: f64 = 0.28;

impl Lightning {
    /// Soft edged, and well apart.
    fn update(&mut self, dt: f64, storm: bool) {
        self.thunder = None;
        self.flash *= (-dt * 5.5).exp();
        if storm {
            self.next -= dt;
            if self.next < 0. {
                let strength = self.rng.unit();
                let to_the_side = self.rng.range(-0.9, 0.9);
                self.next = self.rng.range(5., 16.);
                self.left = LASTS;
                self.power = 0.5 + strength;
                self.from = v3(to_the_side.sin() * 0.9, 0.32, to_the_side.cos() * 0.9);
                self.thunder = Some(0.4 + strength * 0.6);
            }
        }
        if self.left > 0. {
            self.left -= dt;
            let rises = ((LASTS - self.left) / 0.1).min(1.);
            self.flash = self.flash.max((rises * 1.57).sin() * self.power * 0.55);
        }
    }
}
