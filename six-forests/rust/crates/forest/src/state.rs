//! What the scene is set to: the hour, the weather and what it leaves on the ground, and how much work goes into the
//! picture.
use grow::noise::{clamp01, lerp, smooth};

/// The share of the way to a goal that is covered in `dt` seconds. The same at any frame rate.
pub(crate) fn ease(rate: f64, dt: f64) -> f64 {
    1.0 - (-rate * dt).exp()
}

/// Cloud, air, falling water and wind at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air {
    /// Share of the sky under cloud.
    pub cover: f64,
    /// Density of the fog, and the height in metres over which it thins out.
    pub fog: f64,
    pub fog_height: f64,
    /// Fog that gathers low over the ground, and haze over long distances.
    pub mist: f64,
    pub haze: f64,
    pub rain: f64,
    pub snow: f64,
    pub wind: f64,
}

impl From<[f64; 8]> for Air {
    /// In the order the fields are listed.
    fn from([cover, fog, fog_height, mist, haze, rain, snow, wind]: [f64; 8]) -> Self {
        Air { cover, fog, fog_height, mist, haze, rain, snow, wind }
    }
}

impl Air {
    /// Drifts towards `goal`. Wind arrives first; rain and snow wait until the clouds have gathered, and stop quickly.
    fn follow(&mut self, goal: Air, dt: f64) {
        let near = |now: f64, goal: f64, rate: f64| lerp(now, goal, ease(rate, dt));
        let gathered = smooth(goal.cover * 0.6, goal.cover * 0.85, self.cover);
        let falling = |now: f64, goal: f64, rate: f64| near(now, goal * gathered, if goal < now { 0.6 } else { rate });
        *self = Air {
            cover: near(self.cover, goal.cover, 0.3),
            fog: near(self.fog, goal.fog, 0.42),
            fog_height: near(self.fog_height, goal.fog_height, 0.42),
            mist: near(self.mist, goal.mist, 0.42),
            haze: near(self.haze, goal.haze, 0.42),
            rain: falling(self.rain, goal.rain, 0.4),
            snow: falling(self.snow, goal.snow, 0.35),
            wind: near(self.wind, goal.wind, 0.55),
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weather {
    Clear,
    Broken,
    Windy,
    Mist,
    Shower,
    Rain,
    Storm,
    Snow,
    Blizzard,
}

impl Weather {
    pub const ALL: [Weather; 9] = {
        use Weather::*;
        [Clear, Broken, Windy, Mist, Shower, Rain, Storm, Snow, Blizzard]
    };

    /// The name in saved settings and links, and the one people see.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Weather::Clear => ("clear", "Clear"),
            Weather::Broken => ("broken", "Cloudy"),
            Weather::Windy => ("windy", "Windy"),
            Weather::Mist => ("mist", "Mist"),
            Weather::Shower => ("shower", "Shower"),
            Weather::Rain => ("rain", "Rain"),
            Weather::Storm => ("storm", "Storm"),
            Weather::Snow => ("snow", "Snow"),
            Weather::Blizzard => ("blizzard", "Blizzard"),
        }
    }

    pub fn id(self) -> &'static str {
        self.names().0
    }

    pub fn name(self) -> &'static str {
        self.names().1
    }

    pub fn from_id(id: &str) -> Option<Weather> {
        Self::ALL.into_iter().find(|w| w.id() == id)
    }

    /// The air once this weather has settled in.
    #[rustfmt::skip]
    pub fn air(self) -> Air {
        Air::from(match self {
            //                    cover fog      top   mist    haze    rain  snow  wind
            Weather::Clear =>    [0.33, 0.00045, 80.0, 0.0016, 0.0022, 0.0,  0.0,  0.3],
            Weather::Broken =>   [0.56, 0.0006,  80.0, 0.0018, 0.0022, 0.0,  0.0,  0.5],
            Weather::Windy =>    [0.5,  0.0005,  80.0, 0.001,  0.0018, 0.0,  0.0,  1.15],
            Weather::Mist =>     [0.42, 0.0024,  42.0, 0.0065, 0.005,  0.0,  0.0,  0.12],
            Weather::Shower =>   [0.5,  0.0011,  80.0, 0.003,  0.002,  0.5,  0.0,  0.4],
            Weather::Rain =>     [0.88, 0.0012,  70.0, 0.0026, 0.002,  0.78, 0.0,  0.5],
            Weather::Storm =>    [0.98, 0.0013,  80.0, 0.0022, 0.002,  1.0,  0.0,  1.2],
            Weather::Snow =>     [0.84, 0.0034,  70.0, 0.003,  0.002,  0.0,  0.85, 0.25],
            Weather::Blizzard => [0.97, 0.0165,  70.0, 0.004,  0.002,  0.0,  1.0,  1.5],
        })
    }

    /// What it may turn into when the weather is left to itself.
    pub fn next(self) -> &'static [Weather] {
        use Weather::*;
        match self {
            Clear => &[Broken, Mist, Windy],
            Broken => &[Shower, Rain, Clear, Windy],
            Windy => &[Broken, Storm, Clear],
            Mist => &[Clear, Broken],
            Shower => &[Clear, Rain],
            Rain => &[Storm, Shower, Mist],
            Storm => &[Shower, Rain],
            Snow => &[Blizzard, Broken, Clear],
            Blizzard => &[Snow],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    Low,
    Medium,
    High,
}

/// How much work goes into the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quality {
    /// The most pixels that the picture may spend on one point of the page.
    pub dpr: f64,
    /// The same for the scene, from which the picture is made, and its share of what the screen has. When it has fewer
    /// pixels than the picture, that is filled in over several frames, each of which looks at slightly other places.
    pub scene_dpr: f64,
    pub scale: f64,
    /// Share of the grass and litter.
    pub grass: f32,
    /// Trees have every leaf up to `d0` metres away, fewer and larger ones up to `d1`, and are flat pictures beyond.
    pub d0: f32,
    pub d1: f32,
    /// Twigs up to so many metres away have leaves of their own, and not just a picture of them.
    pub twigs: f32,
    /// The near shadow map is redrawn once in so many frames, the far one once in `far` frames. It takes that long to
    /// draw it, a part at a time, between two turns of the near one.
    pub near: u32,
    pub far: u32,
    /// Whether the mountains on the horizon show every crest.
    pub crests: bool,
    /// Steps on the way through sunlit air.
    pub vol: u32,
    /// Lens blur; and corner shade together with relief on bark and soil.
    pub dof: bool,
    pub ao: bool,
    /// The clouds are redrawn in so many strips, one a frame.
    pub cloud: u32,
    /// Texels across a shadow map, the cloud map and a leaf or bark picture.
    pub shadow_size: u32,
    pub cloud_size: u32,
    pub texture_size: u32,
    /// Share of the raindrops and snowflakes.
    pub effects: f32,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Low, Tier::Medium, Tier::High];

    pub fn quality(self) -> Quality {
        let high = Quality {
            dpr: 2.0,
            scene_dpr: 1.25,
            scale: 1.0,
            grass: 1.0,
            d0: 38.0,
            d1: 120.0,
            twigs: 11.0,
            near: 1,
            far: 4,
            crests: true,
            vol: 28,
            dof: true,
            ao: true,
            cloud: 3,
            shadow_size: 2048,
            cloud_size: 960,
            texture_size: 1024,
            effects: 1.0,
        };
        let medium = Quality {
            dpr: 1.5,
            scene_dpr: 1.0,
            scale: 0.85,
            grass: 0.6,
            d0: 30.0,
            d1: 92.0,
            twigs: 7.0,
            far: 6,
            vol: 18,
            cloud: 4,
            texture_size: 512,
            ..high
        };
        match self {
            Tier::High => high,
            Tier::Medium => medium,
            Tier::Low => Quality {
                scale: 0.7,
                grass: 0.3,
                d0: 24.0,
                d1: 66.0,
                twigs: 0.0,
                near: 2,
                far: 8,
                crests: false,
                vol: 12,
                dof: false,
                ao: false,
                shadow_size: 1024,
                cloud_size: 384,
                effects: 0.5,
                ..medium
            },
        }
    }

    pub fn lower(self) -> Option<Tier> {
        match self {
            Tier::High => Some(Tier::Medium),
            Tier::Medium => Some(Tier::Low),
            Tier::Low => None,
        }
    }
}

/// What the page shows and lets people change.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// Time of day, 0 to 24. While it runs, `rate` hours pass in a minute.
    pub hour: f64,
    pub play: bool,
    pub rate: f64,
    /// The weather asked for, whether it changes by itself, and the air on its way there.
    pub weather: Weather,
    pub auto: bool,
    pub air: Air,
    /// On the ground, 0 to 1: how wet it is, how full the puddles are, lying snow.
    pub wet: f64,
    pub pool: f64,
    pub snow: f64,
    /// What is left of the last flash of lightning.
    pub flash: f64,
    /// Exposure in stops, on top of what the camera chooses.
    pub ev: f64,
    /// Changed with `Engine::set_tier`; with `auto_tier` the engine lowers it when the machine cannot keep up.
    pub tier: Tier,
    pub auto_tier: bool,
    /// The viewer asked for less motion: the camera holds still and lightning is faint.
    pub calm: bool,
    /// The country the camera is in, as an index into `grow::world::BIOMES`.
    pub biome: usize,
}

impl State {
    pub fn new(tier: Tier) -> Self {
        State {
            hour: 6.9,
            play: true,
            rate: 2.0,
            weather: Weather::Clear,
            auto: false,
            air: Weather::Clear.air(),
            wet: 0.1,
            pool: 0.0,
            snow: 0.0,
            flash: 0.0,
            ev: 0.0,
            tier,
            auto_tier: true,
            calm: false,
            biome: 0,
        }
    }

    /// Lets `dt` seconds pass over the sky and the land.
    pub fn pass(&mut self, dt: f64) {
        if self.play {
            self.hour = (self.hour + dt * self.rate / 60.0) % 24.0;
        }
        self.air.follow(self.weather.air(), dt);
        self.soak(dt);
        self.flash *= (-dt * if self.flash > 0.4 { 9.0 } else { 5.0 }).exp();
    }

    /// Has the chosen weather, and all it does to the ground, at once.
    pub fn settle(&mut self) {
        self.air = self.weather.air();
        self.soak(300.0);
    }

    /// Rain wets the ground and fills the puddles, snow settles, and all of it goes again, sooner under an open sky.
    fn soak(&mut self, dt: f64) {
        let Air { cover, rain, snow, .. } = self.air;
        let drying = 1.0 + (1.0 - cover).max(0.0);
        let thaw = if self.snow > 0.02 && snow < 0.1 { 0.03 } else { 0.0 };
        let wet = rain * 0.075 - if rain < 0.1 { 0.013 * drying } else { 0.0 };
        let pool = if rain > 0.05 { 0.022 * rain } else { -0.007 * drying };
        let settle = if snow > 0.3 { 0.05 * snow } else { -0.045 * (1.0 + rain * 2.0) };
        self.wet = clamp01(self.wet + dt * (wet + thaw));
        self.pool = clamp01(self.pool + dt * pool);
        self.snow = clamp01(self.snow + dt * settle);
    }
}

/// Keeps the picture moving smoothly: draws fewer pixels when frames take too long, and asks for a lower tier when that
/// is not enough.
#[derive(Clone, Debug)]
pub struct Pace {
    /// Share of the tier's pixels in use for the scene.
    pub scale: f64,
    /// Typical time between two frames, in milliseconds, and what the shell would like it to be.
    pub frame_ms: f64,
    pub wanted_ms: f64,
    /// Frames seen so far (the first ones say little), seconds since the last change, and how often the resolution may
    /// still go up again.
    frames: u32,
    since: f64,
    raises: u32,
}

impl Default for Pace {
    fn default() -> Self {
        Pace { scale: 1.0, frame_ms: 16.0, wanted_ms: 1000.0 / 60.0, frames: 0, since: f64::INFINITY, raises: 2 }
    }
}

impl Pace {
    /// Takes note of the seconds since the last frame. If it may change things (`auto`), it does so now and then, and
    /// returns true when the machine needs a lower tier.
    pub fn tick(&mut self, seconds: f64, auto: bool) -> bool {
        // One long gap is a page that was hidden or a forest that grew. Only many in a row are a slow machine
        let ms = (seconds * 1000.0).max(1.0).min(self.frame_ms * 4.0);
        self.frame_ms = lerp(self.frame_ms, ms, 0.06);
        self.frames = self.frames.saturating_add(1);
        self.since += seconds.min(0.1);
        if !auto || self.frames <= 50 {
            return false;
        }
        if self.frame_ms > self.wanted_ms * 1.5 && self.since > 2.5 {
            self.since = 0.0;
            if self.scale <= 0.62 {
                return true;
            }
            self.scale *= 0.86;
            // it has gone up already, and that was too much: leave it at that, or it might go back and forth for ever
            if self.raises < 2 {
                self.raises = 0;
            }
        } else if self.frame_ms < self.wanted_ms * 1.1 && self.since > 8.0 && self.scale < 1.0 && self.raises > 0 {
            self.since = 0.0;
            self.raises -= 1;
            self.scale = (self.scale * 1.12).min(1.0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_weather_is_found_by_its_id() {
        for weather in Weather::ALL {
            assert_eq!(Weather::from_id(weather.id()), Some(weather));
        }
        assert_eq!(Weather::from_id("frogs"), None);
    }

    #[test]
    fn weather_can_be_had_at_once() {
        let after = |weather| {
            let mut state = State { weather, ..State::new(Tier::Low) };
            state.settle();
            (state.air == weather.air(), state.wet, state.pool, state.snow)
        };
        assert_eq!(after(Weather::Clear), (true, 0.0, 0.0, 0.0));
        assert_eq!(after(Weather::Rain), (true, 1.0, 1.0, 0.0));
        assert_eq!(after(Weather::Snow).3, 1.0);
    }

    #[test]
    fn weather_comes_at_the_same_speed_at_any_frame_rate() {
        let after_ten_seconds = |fps: u32| {
            let mut state = State { weather: Weather::Storm, ..State::new(Tier::High) };
            (0..10 * fps).for_each(|_| state.pass(1.0 / f64::from(fps)));
            (state.air.rain, state.wet, state.hour)
        };
        let (slow, fast) = (after_ten_seconds(30), after_ten_seconds(120));
        assert!((slow.0 - fast.0).abs() < 0.01, "rain {slow:?} {fast:?}");
        assert!((slow.1 - fast.1).abs() < 0.01, "wet {slow:?} {fast:?}");
        assert!((slow.2 - fast.2).abs() < 1e-9, "hour {slow:?} {fast:?}");
    }

    #[test]
    fn pace_gives_up_pixels_before_detail() {
        let mut pace = Pace::default();
        let frames = (1..).find(|_| pace.tick(0.04, true)).unwrap();
        assert!(pace.scale < 0.62);
        assert!((100..500).contains(&frames), "{frames} frames");
    }

    #[test]
    fn pace_forgives_a_page_that_was_hidden() {
        let mut pace = Pace::default();
        for i in 0..5000 {
            assert!(!pace.tick(if i % 500 == 499 { 60.0 } else { 0.0167 }, true));
        }
        assert_eq!(pace.scale, 1.0);
    }

    #[test]
    fn pace_forgives_a_hitch() {
        let mut pace = Pace::default();
        for i in 0..600 {
            assert!(!pace.tick(if i % 100 == 60 { 0.12 } else { 0.016 }, true));
        }
        assert_eq!(pace.scale, 1.0);
        for i in 0..6000 {
            assert!(!pace.tick([10.0, 0.2, 0.0167][(i % 1000).min(2)], true)); // slow to get going after a pause
        }
        assert_eq!(pace.scale, 1.0);
    }

    /// Slow for a while, then fast enough again: the pixels come back, but only until that turns out to be too much.
    #[test]
    fn pace_tries_again() {
        let mut pace = Pace::default();
        let mut run = |ms: f64, seconds: f64| {
            for _ in 0..(seconds * 1000.0 / ms) as u32 {
                assert!(!pace.tick(ms / 1000.0, true));
            }
            pace.scale
        };
        let least = run(33.0, 3.0);
        assert!(least < 0.9);
        let more = run(16.7, 12.0);
        assert!(more > least);
        let less = run(33.0, 4.0);
        assert!(less < more);
        assert_eq!(run(16.7, 60.0), less);
    }

    /// A wallpaper that shows thirty pictures a second on purpose is not a slow machine.
    #[test]
    fn pace_knows_what_is_wanted() {
        let mut pace = Pace { wanted_ms: 1000.0 / 30.0, ..Pace::default() };
        assert!((0..3000).all(|_| !pace.tick(1.0 / 30.0, true)));
        assert_eq!(pace.scale, 1.0);
    }
}
