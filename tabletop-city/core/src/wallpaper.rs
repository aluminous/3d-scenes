//! The city as a live wallpaper: the calls that `wallpaper-app/INTERFACE.md` asks for.

use controls::Moves;
use tabletop_gen::city::{PlaceId, View, DEFAULT_SEED};
use tabletop_gen::world::World;
use wgpu::*;

use crate::baked::Effort;
use crate::camera::{Camera, Steer};
use crate::gpu::Gpu;
use crate::light::Hour;
use crate::math::*;
use crate::rays::Traced;
use crate::scene::{self, Quality, Scene, Style};

/// What can change from one frame to the next.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    /// Seconds since the last frame. 0 on the first one after the wallpaper was out of sight: then it may jump.
    pub dt: f32,
    /// From 0 to 24.
    pub hour: f32,
    /// In the order of `wallpaper/scene.json`: place, city, look, view, how strongly the lens blurs.
    pub settings: &'a [f32],
    /// Which home screen is shown, from 0, the first, to 1, the last. 0.5 if that is not known.
    pub page: f32,
    /// How far the phone is turned from how it is held, -1 to 1: its right edge down, its top edge back.
    pub tilt: [f32; 2],
    /// Whether GSR 2 puts the pictures together. Only `new` looks at it.
    pub gsr2: bool,
    /// Whether Apple's MetalFX does that in its place. Only `new` looks at it, too.
    pub metalfx: bool,
    /// What is found out with rays, if the device can trace them. Only `new` looks at it, as well.
    pub traced: Traced,
    /// What the visitor does. On a home screen, where `on` is 0, the city only plays.
    pub moves: Moves,
}

/// How far a drag of one dp turns the city, sideways and up, as on the web page.
const DRAG: [f64; 2] = [0.0045, 0.0036];
/// Keys and sticks turn it more calmly: so far where a drag of the same length goes by 1.
const KEYS: f64 = 0.7;

/// The cities to choose from: the first one was tuned by hand.
const SEEDS: [f64; 5] = [DEFAULT_SEED, 3.0, 11.0, 21.0, 42.0];
/// On a round trip, the camera stays this many seconds at each view.
const STAY: f64 = 24.0;
/// After so many seconds the clouds have drifted away from the side on which the sun was when they were traced. The clock
/// goes back as soon as nobody looks.
const REWIND: f64 = 1800.0;

/// How much further ahead the camera looks in a tall window, as a share of its distance.
const AHEAD: f64 = 0.2;
/// How many metres further right it looks there. Otherwise the edges would cut the towers of some places off.
fn aside(place: PlaceId) -> f64 {
    match place {
        PlaceId::Harbour => -300.0,
        PlaceId::Hills => 90.0,
        _ => 0.0,
    }
}

/// Settings that decide which city there is.
type Choice = (PlaceId, f64);
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tour {
    /// always the overview
    Afar,
    /// a different view each time the wallpaper comes into sight
    Jumps,
    /// from view to view
    Flies,
}

/// `S` is the scene, or what it leaves to the next one.
pub struct Wallpaper<S = Scene> {
    scene: S,
    quality: Quality,
    /// the window in pixels, how many the picture has for each of them along an edge if nobody wants fewer, and the share
    /// that is wanted: of that, or of the window
    window: [f64; 2],
    sharp: f64,
    share: (f64, bool),
    choice: Choice,
    tour: Tour,
    /// number of the view, and for how long it has been shown
    view: usize,
    stayed: f64,
    /// page and tilt as they are followed, a little behind
    page: f64,
    tilt: [f64; 2],
    /// 0 for a window that is as wide as high, 1 for one that is twice as high or more
    tall: f64,
    /// the length that the hands count as 1: in dp, and as a share of the height of the picture
    unit: [f64; 2],
    /// the visitor has taken over: the camera goes nowhere by itself until another view is chosen
    by_hand: bool,
    /// a finger or a mouse button was down in the frame before
    held: bool,
    /// it goes on from where another one was, and has not drawn yet
    goes_on: bool,
}
/// What a wallpaper leaves to the one that takes its place on another graphics device.
pub type Moment = Wallpaper<scene::Moment>;

impl<S> Wallpaper<S> {
    /// The same with another scene, made of this one.
    fn with<T>(self, quality: Quality, make: impl FnOnce(S) -> T) -> Wallpaper<T> {
        Wallpaper {
            scene: make(self.scene),
            quality,
            // `resize` and `scale` come before the next frame
            window: self.window,
            sharp: self.sharp,
            share: (1.0, false),
            choice: self.choice,
            tour: self.tour,
            view: self.view,
            stayed: self.stayed,
            page: self.page,
            tilt: self.tilt,
            tall: self.tall,
            unit: self.unit,
            by_hand: self.by_hand,
            held: self.held,
            goes_on: true,
        }
    }
}

/// With GSR 2, a picture has so many times as many pixels along an edge, and this share of them is drawn. It looks about as
/// sharp then, and is less work.
const FINER: f64 = 1.2;
const DRAWN: f64 = 0.5;
/// It makes no good picture of less than this share, and MetalFX, which can take its place, none of less than a third. So if fewer are to be drawn, the picture gets smaller as well, which
/// also saves work on the blur.
const FEWEST: f64 = 0.35;

/// How much work goes into a picture, and how many of its pixels go to a dp.
fn effort(quality: u32) -> (Quality, f64) {
    let small = Quality::SMALL;
    match quality {
        0 => (Quality { samples: 1, ..small }, 1.0),
        1 => (small, 1.5),
        _ => (Quality { maps: 512, sky: [4096, 1024], baked: Effort { pages: 4, texels: 4096 }, ..small }, 2.0),
    }
}
/// A setting, or its default if there is none.
fn setting(all: &[f32], i: usize, default: f64) -> f64 {
    all.get(i).map(|v| f64::from(*v)).filter(|v| v.is_finite()).unwrap_or(default)
}
/// A number between two others, whatever comes.
fn within(v: f32, low: f64, high: f64) -> f64 {
    clamp(if v.is_finite() { f64::from(v) } else { (low + high) / 2.0 }, low, high)
}
/// The light goes on by a small step every ten minutes, for most steps need clouds of their own.
pub fn light(hour: f32) -> Hour {
    let hour = if hour.is_finite() { hour.rem_euclid(24.0) } else { 12.0 };
    match f64::from(hour) {
        h if (5.0..20.0).contains(&h) => Hour::At((h * 6.0).round() / 6.0),
        _ => Hour::Night,
    }
}
fn choice(settings: &[f32]) -> Choice {
    let pick = |i, n: usize| (setting(settings, i, 0.0).max(0.0) as usize).min(n - 1);
    (PlaceId::ALL[pick(0, PlaceId::ALL.len())], SEEDS[pick(1, SEEDS.len())])
}
fn style(settings: &[f32]) -> Style {
    if setting(settings, 2, 0.0) >= 0.5 {
        Style::Real
    } else {
        Style::Paper
    }
}
fn tour(settings: &[f32]) -> Tour {
    match setting(settings, 3, 0.0).max(0.0) as usize {
        1 => Tour::Jumps,
        2 => Tour::Flies,
        _ => Tour::Afar,
    }
}

impl Wallpaper {
    /// Builds the city and traces its first clouds. What `quality` says about detail counts until the end.
    pub fn new(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> Self {
        let (scene, quality) = Self::scene(device, queue, format, quality, first);
        let mut w = Self {
            scene,
            quality,
            window: [1.0; 2],
            sharp: 1.0,
            share: (1.0, false),
            choice: choice(first.settings),
            tour: tour(first.settings),
            view: 0,
            stayed: 0.0,
            page: 0.5,
            tilt: [0.0; 2],
            tall: 1.0,
            unit: [400.0, 1.0],
            by_hand: false,
            held: false,
            goes_on: false,
        };
        w.jump();
        w
    }

    /// The same, but goes on from where another one was: with the same view, traffic and people. If another city is asked
    /// for by now, it begins there.
    pub fn again(
        device: Device,
        queue: Queue,
        format: TextureFormat,
        quality: u32,
        first: &Input,
        moment: Moment,
    ) -> Self {
        if choice(first.settings) != moment.choice {
            return Self::new(device, queue, format, quality, first);
        }
        let (mut scene, quality) = Self::scene(device, queue, format, quality, first);
        moment.with(quality, |was| {
            scene.go_on(was);
            scene
        })
    }
    pub fn leave(self) -> Moment {
        let quality = self.quality;
        self.with(quality, Scene::leave)
    }

    fn scene(device: Device, queue: Queue, format: TextureFormat, quality: u32, first: &Input) -> (Scene, Quality) {
        let (gsr2, traced) = (first.gsr2 || first.metalfx, first.traced);
        let quality = Quality { gsr2, metalfx: first.metalfx, traced, ..effort(quality).0 };
        let choice = choice(first.settings);
        let world = World::build(choice.0, choice.1, quality.much);
        let mut scene = Scene::new(Gpu { device, queue, brief: true, timer: None }, format, world, quality);
        scene.begin_at(light(first.hour));
        scene.set_style(style(first.settings), true);
        while scene.load() < 1.0 {}
        (scene, quality)
    }

    /// `width` and `height`: of the window, in pixels. `density`: how many of them go to a dp. Returns the size of the
    /// picture. The share given to `scale` stays as it is.
    pub fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32) {
        let [w, h] = [width, height].map(|n| f64::from(n.max(1)));
        self.window = [w, h];
        self.sharp = effort(quality).1 / within(density, 0.5, 10.0);
        let size = self.fit();
        self.scene.camera.set_aspect(w / h);
        let tall = clamp(2.0 - 2.0 * w / h, 0.0, 1.0);
        let stays = self.goes_on && tall == self.tall;
        self.tall = tall;
        let unit = controls::drag_length(w, h);
        self.unit = [unit / within(density, 0.5, 10.0), unit / h];
        if !self.by_hand && !stays {
            self.jump();
        }
        size
    }
    /// From now on so much of the picture is drawn, along an edge: a share of what the quality says, or, if `native`, of the
    /// window. Returns the size of the picture. The city and the camera do not notice.
    pub fn scale(&mut self, share: f32, native: bool) -> (u32, u32) {
        self.share = (within(share, 0.2, 1.0), native);
        self.fit()
    }
    /// Makes the pictures as large as window, quality and share ask for.
    fn fit(&mut self) -> (u32, u32) {
        let ([w, h], (share, native)) = (self.window, self.share);
        let most = (f64::from(self.scene.gpu.device.limits().max_texture_dimension_2d) / w.max(h)).min(1.0);
        // for each pixel of the window along an edge: how many are shown at best, and how many are drawn
        let (mut shown, drawn) = match (self.quality.gsr2, native) {
            (_, true) => (most, most * share),
            (false, _) => (most, most.min(self.sharp) * share),
            // where the window has fewer pixels than wanted, no fewer are drawn for that
            (true, _) => {
                let shown = most.min(FINER * self.sharp);
                (shown, shown.min(DRAWN * FINER * self.sharp) * share)
            }
        };
        shown = shown.min(if self.quality.gsr2 { drawn / FEWEST } else { drawn });
        let [w, h] = [w, h].map(|n| (n * shown).round().max(2.0) as u32);
        self.scene.draw_from(drawn / shown, [w, h]);
        (w, h)
    }
    /// For tests: how many pixels of the picture are drawn.
    pub fn drawn(&self) -> [u32; 2] {
        self.scene.drawn()
    }

    /// Draws one frame.
    pub fn frame(&mut self, target: &TextureView, input: &Input) {
        let dt = within(input.dt, 0.0, 0.1);
        // somebody who switches something on or off wants to see the same as before
        let back = dt == 0.0 && !std::mem::take(&mut self.goes_on);
        if back && self.scene.time() > REWIND {
            self.scene.rewind();
        }
        let choice = choice(input.settings);
        if choice != self.choice {
            self.choice = choice;
            self.view = 0;
            self.scene.show(World::build(choice.0, choice.1, self.quality.much));
        }
        self.scene.set_hour(light(input.hour));
        self.scene.set_style(style(input.settings), back);
        self.scene.blur = clamp(setting(input.settings, 4, 0.4), 0.0, 1.0) * 32.0;
        self.obey(&input.moves);
        self.travel(tour(input.settings), dt, back, input.moves.on > 0);
        self.follow(input, dt);
        self.scene.frame(target, dt);
    }

    /// For tests: the camera, and the seconds that have passed in the city.
    pub fn camera(&self) -> &Camera {
        &self.scene.camera
    }
    pub fn time(&self) -> f64 {
        self.scene.time()
    }

    /// The view that is due.
    fn due(&self) -> View {
        // people on a crossing seen from close by are for the page: here they would be hidden behind the icons
        let views = self.scene.views.iter().filter(|(k, _)| !matches!(k.as_str(), "street" | "cross"));
        let views: Vec<_> = views.map(|(_, v)| v).collect();
        let number = self.view % views.len();
        let mut view = views[number].clone();
        if number == 0 {
            // a tall picture shows much of the water before most places: look further ahead
            let [ahead, right] = [view.dist * AHEAD, aside(self.choice.0)].map(|v| v * self.tall);
            let (sin, cos) = view.az.sin_cos();
            view.target[0] += right * cos - ahead * sin;
            view.target[2] -= right * sin + ahead * cos;
        }
        view
    }
    fn jump(&mut self) {
        let view = self.due();
        self.scene.camera.settle_at(&view);
        self.stayed = 0.0;
    }
    /// Does what the visitor wants.
    fn obey(&mut self, m: &Moves) {
        if m.on == 0 {
            if self.by_hand {
                self.by_hand = false;
                self.jump();
            }
        } else if m.busy() {
            self.by_hand = true;
        }
        let [right, ahead] = m.walk.map(f64::from);
        self.scene.paused = m.on > 0 && m.pause > 0;
        let (camera, world) = (&mut self.scene.camera, &self.scene.world);
        camera.drifts = !self.by_hand;
        camera.held = m.held > 0;
        camera.steer = Steer { ahead, right, up: m.rise.into(), fast: m.run > 0, ..Steer::default() };
        if m.on == 0 {
            self.held = false;
            return;
        }
        let [dp, share] = self.unit;
        // what a finger did just before it let go is still a drag
        let by_drag = self.held || m.held > 0 || m.flick != [0.0; 2];
        self.held = m.held > 0;
        if m.look != [0.0; 2] {
            // keys go equally fast in a window of any size
            let far = if by_drag { [DRAG[0] * dp, DRAG[1] * dp] } else { [KEYS; 2] };
            camera.orbit(world, f64::from(m.look[0]) * far[0], f64::from(m.look[1]) * far[1]);
        }
        if m.pan != [0.0; 2] {
            camera.pan(world, f64::from(m.pan[0]) * share, f64::from(m.pan[1]) * share);
        }
        if m.zoom != 1.0 && m.zoom > 0.0 {
            camera.zoom(world, 1.0 / f64::from(m.zoom), m.at.map(f64::from));
        }
        let spot = [m.tap[0], m.tap[1]].map(f64::from);
        if m.tap[2] >= 2.0 {
            camera.visit(world, spot);
        } else if m.tap[2] > 0.0 {
            camera.pick = camera.hit(world, spot).or(camera.pick);
        }
    }
    /// `shown`: the app itself is in front, so whoever chooses a way to look at the city sees it at once.
    fn travel(&mut self, tour: Tour, dt: f64, back: bool, shown: bool) {
        if tour != self.tour {
            self.tour = tour;
            self.stayed = STAY;
            self.by_hand = false;
            self.scene.camera.drifts = true;
            if tour == Tour::Afar {
                self.view = 0;
                self.scene.camera.fly(&self.due(), 2.6);
            } else if tour == Tour::Jumps && shown && !back {
                self.view += 1;
                self.scene.camera.fly(&self.due(), 2.6);
            }
        }
        if self.by_hand || self.scene.paused {
            return;
        }
        self.stayed += dt;
        match tour {
            Tour::Afar => {}
            Tour::Jumps if back => {
                self.view += 1;
                self.jump();
            }
            Tour::Jumps => {}
            Tour::Flies if self.stayed > STAY => {
                self.view += 1;
                self.stayed = 0.0;
                self.scene.camera.fly(&self.due(), 6.0);
            }
            Tour::Flies => {}
        }
    }
    /// Follows the home screens and the hand: the camera goes round the city a little.
    fn follow(&mut self, input: &Input, dt: f64) {
        let share = |rate: f64| if dt == 0.0 { 1.0 } else { 1.0 - (-dt * rate).exp() };
        self.page += (within(input.page, 0.0, 1.0) - self.page) * share(10.0);
        for (is, to) in self.tilt.iter_mut().zip(input.tilt) {
            *is += (within(to, -1.0, 1.0) - *is) * share(10.0);
        }
        let [right, back] = self.tilt;
        self.scene.camera.lean = [(self.page * 2.0 - 1.0) * 0.34 + right * 0.10, back * 0.06];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_listed_in_order() {
        let json = include_str!("../../wallpaper/scene.json");
        let mut at = 0;
        let names = ["River", "Harbour", "Hills", "Islands", "Canals", "Mountains", "City", "Paper", "Realistic"];
        for name in names.into_iter().chain(["From afar", "Another each time", "Round trip", "Miniature"]) {
            at +=
                json[at..].find(&format!("\"{name}\"")).unwrap_or_else(|| panic!("{name} is missing or out of order"));
        }
    }
    #[test]
    fn odd_input_is_fine() {
        assert!(choice(&[f32::NAN, 99.0]) == (PlaceId::River, SEEDS[4]));
        assert!(choice(&[-3.0]) == (PlaceId::River, SEEDS[0]));
        assert!([-1.0, 0.0, 24.0, 47.5].iter().all(|h| light(*h) == Hour::Night));
        assert!(light(12.0) == Hour::At(12.0) && light(f32::INFINITY) == Hour::At(12.0));
        assert!(light(18.92) == light(18.95) && light(18.92) != light(19.1));
    }
}
