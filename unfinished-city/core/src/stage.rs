//! What happens on the board: which sheet lies there, how much of it is drawn, where the eye is and how it moves on.
use crate::{
    city::Site,
    clocks::Clocks,
    engine::{Engine, Page, Tools},
    grove::Table,
    math::*,
    plan::*,
    sheets::*,
    traffic::*,
    underway::Underway,
};

/// Seconds it takes to draw a sheet, and to rub it out.
const TAKES: f64 = 6.4;
const LEAVES: f64 = 1.1;
/// How much is drawn when nothing is left to do.
const DONE: f64 = 9.0;
/// As far up or down as one can look.
const STEEP: f64 = 1.25;
/// A sheet that stays is drawn afresh after so many seconds.
const LONG: f64 = 600.0;
/// For so many seconds after the reader did something, no sheet turns by itself.
const PATIENCE: f64 = 25.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// The sheet is being rubbed out, drawn, or it is finished.
    Out,
    In,
    On,
}
/// Where the reader steers: from -1 to 1 each way.
#[derive(Clone, Copy, Default)]
pub struct Stick {
    pub ahead: f64,
    pub side: f64,
    pub rise: f64,
    pub fast: bool,
}
/// How far somebody leans who looks at the sheet from the side: metres to the right and up, and radians to turn right and up.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Lean {
    pub right: f64,
    pub up: f64,
    pub turn: f64,
    pub nod: f64,
}
/// The farthest that a lean may go sideways and up or down: tests/paths.rs makes sure that there is room for it on every sheet.
pub const LEAN: P2 = [12.0, 3.0];
/// Something that follows where it is wanted.
#[derive(Clone, Copy)]
struct Eased {
    now: f64,
    to: f64,
}
impl Eased {
    const fn at(x: f64) -> Self {
        Eased { now: x, to: x }
    }
    fn follow(&mut self, k: f64) {
        self.now += (self.to - self.now) * k;
    }
}
/// The sun on its way from one bearing to another.
struct Turn {
    from: f64,
    to: f64,
    t: f64,
}
/// The page on its screen.
#[derive(Clone, Copy)]
pub struct Fit {
    /// Pixels to draw, and how many of them make a reference pixel.
    pub size: [u32; 2],
    pub px: f64,
    /// How fine the paper's grain and the hatching are: as on a page with this many. They would look different after every change of `px`.
    pub grain: f64,
    /// Margins in reference pixels: left, bottom, right, top.
    pub margin: [f64; 4],
    /// Above 1 leaves out more small things.
    pub spare: f64,
}

/// What goes on, for whoever looks on from outside.
#[derive(Debug)]
pub struct State {
    pub phase: Phase,
    /// How much of the drawing is done, and the seconds that have passed in the city.
    pub drawn: f64,
    pub time: f64,
    /// Where the reader turned the head to, and how close they look.
    pub yaw: f64,
    pub zoom: f64,
    pub sun: f64,
    pub turning: bool,
    /// Where the eye is, once it has left the sheet.
    pub free: Option<Camera>,
}

pub struct Stage {
    pub engine: Engine,
    tour: Tour,
    traffic: Traffic,
    moment: Moment,
    clocks: Clocks,
    fit: Fit,
    sheet: usize,
    next: usize,
    phase: Phase,
    /// Seconds in this phase, on this sheet, and altogether.
    clock: f64,
    t: f64,
    world: f64,
    drawn: f64,
    ruled: f64,
    /// How far the border is opened, 0 to 1.
    border: Eased,
    /// Seconds since the reader did something.
    idle: f64,
    yaw: Eased,
    pitch: Eased,
    zoom: Eased,
    sun: P2,
    turn: Option<Turn>,
    /// Having left the sheet's own camera: where the eye is, and how fast.
    free: Option<(Camera, V3)>,
    /// Flies ahead by itself.
    pub flies: bool,
    /// Time stands still. The reader can still look and fly around.
    pub holds: bool,
    night: bool,
    /// It is a flip-book: every line is drawn again, twelve times a second.
    pub boils: bool,
    leaves: Leaves,
    /// The sheet stays, instead of making room for the next one after a while.
    pub stays: bool,
    pub lean: Lean,
    /// How far the sun stands from where a sheet has it.
    day: P2,
    /// No motion that was not asked for.
    calm: bool,
    /// What was drawn last, and for how long it has been the same.
    drew: Option<(Camera, Page, P2)>,
    settled: u32,
}

/// The leaves of a flip-book.
#[derive(Default)]
struct Leaves {
    now: u8,
    /// Seconds since the last one was due.
    age: f64,
}

impl Leaves {
    /// How long one lasts, and how much sooner the next one may come. The page and the app draw about as often as there are
    /// leaves, never quite evenly, and each of their pictures is to be a new one.
    const LAST: f64 = 1.0 / 12.0;
    const EARLY: f64 = 0.02;

    fn pass(&mut self, dt: f64) {
        self.age += dt;
        if self.age > Self::LAST - Self::EARLY {
            self.now = (self.now + 1) % 5;
            // not much sooner again and again, or one of them would be skipped by and by
            self.age = (self.age - Self::LAST).clamp(-0.6 * Self::EARLY, 0.0);
        }
    }
}

/// How far a drawing has got after so many seconds.
fn progress(clock: f64) -> f64 {
    let k = clock / TAKES;
    if k < 0.15 {
        k / 0.15 * 0.26
    } else if k < 0.82 {
        0.26 + (k - 0.15) / 0.67 * 0.62
    } else {
        0.88 + (k - 0.82) / 0.18 * 0.5
    }
}

impl Stage {
    /// Builds the city, which takes a moment. `calm` shows finished sheets that change only when asked to.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, sheet: usize, calm: bool) -> Self {
        let city = Underway::new(|| {
            let mut site = Site::new(7);
            let mut table = Table::new(&site.b.plots, &site.b.r);
            let (clocks, traffic) = (Clocks::new(&site.clocks, &mut table), site.traffic());
            (table, clocks, traffic, Tour::new(site)) // that was the last use of the plots, which are large
        });
        let tools = Tools::new(device, queue, format);
        let (table, clocks, traffic, tour) = city.done();
        let mut stage = Stage {
            engine: Engine::new(tools, table),
            tour,
            traffic,
            moment: Moment::default(),
            clocks,
            fit: Fit { size: [2, 2], px: 1.0, grain: 1.0, margin: [0.0; 4], spare: 1.0 },
            sheet: 0,
            next: sheet % SHEETS.len(),
            phase: if calm { Phase::On } else { Phase::In },
            clock: 0.0,
            t: 0.0,
            world: 3.0,
            drawn: if calm { DONE } else { 0.0 },
            ruled: if calm { 1.1 } else { 0.0 },
            border: Eased::at(1.0),
            idle: 0.0,
            yaw: Eased::at(0.0),
            pitch: Eased::at(0.0),
            zoom: Eased::at(1.0),
            sun: [0.0; 2],
            turn: None,
            free: None,
            flies: false,
            holds: calm,
            night: false,
            boils: false,
            leaves: Leaves::default(),
            stays: false,
            lean: Lean::default(),
            day: [0.0; 2],
            calm,
            drew: None,
            settled: 0,
        };
        stage.arrive();
        stage
    }

    pub fn resize(&mut self, fit: Fit) {
        self.fit = fit;
        (self.engine.spare, self.engine.grain) = (fit.spare, fit.grain);
        self.engine.resize(fit.size, fit.px);
        self.drew = None; // nothing has been drawn at this size, even if everything else is the same
    }
    pub fn fit(&self) -> Fit {
        self.fit
    }

    /* ---------------- turning sheets ---------------- */

    /// The sheet on the board, and the one that is to lie there next.
    pub fn sheet(&self) -> usize {
        self.sheet
    }
    pub fn turning_to(&self) -> usize {
        self.next
    }
    pub fn state(&self) -> State {
        State {
            phase: self.phase,
            drawn: self.drawn,
            time: self.world,
            yaw: self.yaw.to,
            zoom: self.zoom.to,
            sun: self.sun[0],
            turning: self.turn.is_some(),
            free: self.free.map(|_| self.camera()),
        }
    }
    pub fn turn_to(&mut self, sheet: usize) {
        self.next = sheet % SHEETS.len();
        if self.calm {
            self.arrive();
        } else {
            self.phase = Phase::Out;
            self.clock = (LEAVES * (1.0 - self.drawn / 1.15)).max(0.0);
        }
    }
    /// Lays a sheet on the board at once, still bare, for when nobody is looking.
    pub fn begin(&mut self, sheet: usize) {
        self.next = sheet % SHEETS.len();
        self.arrive();
        (self.phase, self.clock, self.drawn, self.ruled) = (Phase::In, 0.0, 0.0, 0.0);
    }
    /// Has everything on this sheet been seen?
    pub fn seen(&self) -> bool {
        self.phase == Phase::On && self.t > SHEETS[self.sheet].stay
    }
    /// Has the reader flown off?
    pub fn roams(&self) -> bool {
        self.free.is_some()
    }
    /// Is nobody there, or has nobody done anything for a good while?
    pub fn left_alone(&self) -> bool {
        !self.roams() && self.idle > PATIENCE
    }
    /// Lays the next sheet on the board.
    fn arrive(&mut self) {
        (self.sheet, self.t, self.idle) = (self.next, 0.0, 0.0);
        (self.free, self.flies, self.turn) = (None, false, None);
        (self.yaw, self.pitch, self.zoom) = (Eased::at(0.0), Eased::at(0.0), Eased::at(1.0));
        self.sun = self.own_sun();
        self.engine.sunlight.shine(self.sun);
        // the page is bare: nobody sees the world begin again, and numbers stay small
        if self.world > 3600.0 {
            self.world = 3.0;
        }
    }
    /// Jumps to a sheet, so many seconds in and so far drawn (from 2 on it is finished), and holds it there.
    pub fn show(&mut self, sheet: usize, t: f64, drawn: f64) {
        self.next = sheet % SHEETS.len();
        self.arrive();
        (self.t, self.world, self.drawn, self.ruled) = (t, 9.0 + t, drawn, drawn.min(1.1));
        (self.phase, self.holds) = (Phase::On, true);
    }
    /// Draws the sheet again, from so many seconds in.
    fn redraw(&mut self, from: f64) {
        if !self.calm && self.phase != Phase::Out {
            let from = if self.phase == Phase::In { from.min(self.clock) } else { from };
            (self.phase, self.clock) = (Phase::In, from);
        }
    }
    fn own_sun(&self) -> P2 {
        let ([bearing, height], [on, up]) = (SHEETS[self.sheet].sun, self.day);
        [bearing + on, height + up]
    }

    /* ---------------- controls ---------------- */

    /// The reader did something: the sheet will not turn by itself for a while.
    pub fn touch(&mut self) {
        self.idle = 0.0;
    }
    /// Turns the drawing to white on black, or back.
    pub fn set_night(&mut self, night: bool) {
        if night != self.night {
            self.night = night;
            self.redraw(1.3);
        }
    }
    pub fn night(&self) -> bool {
        self.night
    }
    /// Has the clocks of the station show the right time, from 0 to 24.
    pub fn tell_time(&mut self, hour: f64) {
        for (hand, end) in self.clocks.show(hour) {
            self.engine.redirect(hand, end);
            self.drew = None; // a sheet that is held still has to be drawn once more
        }
    }
    /// Moves the sun on by a fixed step.
    pub fn move_sun(&mut self) {
        let from = self.sun[0];
        let turn = Turn { from, to: self.turn.as_ref().map_or(from, |t| t.to) + 0.95, t: if self.calm { 1.0 } else { 0.0 } };
        self.turn = Some(turn);
    }
    /// Has the sun stand so far, in bearing and height, from where the sheets have it. From the next sheet on, or at once.
    pub fn set_day(&mut self, day: P2, at_once: bool) {
        self.day = day;
        let sun = self.own_sun();
        if at_once && sun != self.sun {
            (self.sun, self.turn) = (sun, None);
            self.engine.sunlight.shine(sun);
        }
    }
    /// Shows or hides the border.
    pub fn set_border(&mut self, on: bool) {
        self.border.to = on as u8 as f64;
        if self.drew.is_none() {
            self.border.now = self.border.to;
        }
    }
    /// Lets the great flocks of birds out, or leaves them out, as in the first version of the scene.
    pub fn set_flocks(&mut self, on: bool) {
        self.engine.flocks.out = on;
        self.drew = None;
    }
    /// Turns the head, by radians across and up.
    pub fn look(&mut self, across: f64, up: f64) {
        self.touch();
        self.yaw.to += across;
        self.pitch.to += up;
    }
    /// Below 1 looks closer.
    pub fn zoom(&mut self, by: f64) {
        self.touch();
        self.zoom.to = clamp(self.zoom.to * by, 0.12, 1.3);
    }
    /// Leaves the sheet's own camera and carries on from exactly here. False if that has long happened.
    pub fn loosen(&mut self) -> bool {
        if self.free.is_some() {
            return false;
        }
        // a lean ends here, so the eye stays where it has taken it
        self.free = Some((Camera { p: self.view().p, ..self.camera() }, [0.0; 3]));
        (self.yaw, self.pitch) = (Eased::at(0.0), Eased::at(0.0));
        true
    }

    /* ---------------- the eye ---------------- */

    /// Where the eye is, with the lens as the sheet asks for it.
    fn camera(&self) -> Camera {
        let c = self.free.map_or_else(|| self.tour.pose(self.sheet, self.t), |(c, _)| c);
        Camera { yaw: c.yaw + self.yaw.now, pitch: clamp(c.pitch + self.pitch.now, -STEEP, STEEP), ..c }
    }
    /// The same, leaning, and with the lens for this page.
    fn view(&self) -> Camera {
        let (c, l) = (self.camera(), self.lean);
        let k = if self.free.is_some() { [0.0; 2] } else { room(self.sheet, c.p[2]) };
        let [right, up] = [clamp(l.right, -LEAN[0], LEAN[0]) * k[0], clamp(l.up, -LEAN[1], LEAN[1]) * k[1]];
        let p = add(c.p, [-c.yaw.cos() * right, up, c.yaw.sin() * right]);
        Camera { p, yaw: c.yaw - l.turn, pitch: clamp(c.pitch + l.nod, -STEEP, STEEP), fov: self.lens(c.fov) }
    }
    /// The lens for this page: a taller one gets a taller lens.
    fn lens(&self, fov: f64) -> f64 {
        let aspect = self.fit.size[0] as f64 / self.fit.size[1] as f64;
        let tall = if aspect < 1.5 { (1.5 / aspect).powf(0.52) } else { 1.0 };
        2.0 * ((fov / 2.0).tan() * tall * self.zoom.now).atan()
    }
    /// How much of the city the page shows from top to bottom, in radians.
    pub fn fov(&self) -> f64 {
        self.lens(self.camera().fov)
    }

    /// Puts the eye, in free flight, somewhere else in the city.
    pub fn place(&mut self, p: V3, yaw: f64, pitch: f64) {
        self.free = Some((Camera { p, yaw, pitch, ..self.camera() }, [0.0; 3]));
        (self.yaw, self.pitch) = (Eased::at(0.0), Eased::at(0.0));
    }

    fn steer(&mut self, dt: f64, stick: &Stick) {
        let k = 1.0 - (-dt * 13.0).exp();
        if self.free.is_none() && SHEETS[self.sheet].flies && self.idle > 3.5 && !self.holds {
            let back = (-dt * 0.7).exp();
            self.yaw.to *= back;
            self.pitch.to *= back;
        }
        let own = self.free.map_or_else(|| self.tour.pose(self.sheet, self.t), |(c, _)| c).pitch;
        self.pitch.to = clamp(self.pitch.to, -STEEP - own, STEEP - own);
        self.yaw.follow(k);
        self.pitch.follow(k);
        self.zoom.now *= (self.zoom.to / self.zoom.now).powf(k);

        let c = self.camera();
        let Some((free, speed)) = &mut self.free else { return };
        let ((sy, cy), (sp, cp)) = (c.yaw.sin_cos(), c.pitch.sin_cos());
        let (ahead, across) = ([sy * cp, sp, cy * cp], [-cy, 0.0, sy]);
        // what lies ahead decides how fast it is safe to go
        let (room, fast) = (self.engine.ahead(), if stick.fast { 3.4 } else { 1.0 });
        let own = if self.flies && !self.holds && stick.ahead >= 0.0 { 1.0 } else { stick.ahead };
        let mut want = mul(ahead, own * clamp(room * 0.42, 16.0, 90.0) * fast);
        want = mad(want, across, stick.side * 26.0 * fast);
        want[1] += stick.rise * 26.0 * fast;
        *speed = mix(*speed, want, 1.0 - (-dt * 2.6).exp());
        let (into, most) = (dot(*speed, ahead), ((room - 7.0) * 1.5).max(0.0));
        if into > most {
            *speed = mad(*speed, ahead, most - into);
        }
        let p = mad(free.p, *speed, dt);
        free.p = [p[0], clamp(p[1], ground(wrap(p[0], P), wrap(p[2], P)) + 7.0, 2300.0), p[2]];
    }

    /* ---------------- a frame ---------------- */

    /// Lets some time pass.
    pub fn step(&mut self, dt: f64, stick: &Stick) {
        self.clock += dt;
        match self.phase {
            Phase::Out => {
                self.drawn = 1.15 * (1.0 - self.clock / LEAVES);
                if self.drawn <= 0.0 {
                    self.arrive();
                    (self.drawn, self.phase, self.clock) = (0.0, Phase::In, 0.0);
                }
            }
            Phase::In if self.clock > TAKES => (self.drawn, self.phase) = (DONE, Phase::On),
            Phase::In => self.drawn = progress(self.clock),
            Phase::On => {}
        }
        if let Some(turn) = &mut self.turn {
            turn.t += dt / 2.6;
            self.sun[0] = lerp(turn.from, turn.to, ease(0.0, 1.0, turn.t));
            if turn.t >= 1.0 {
                self.turn = None;
            }
            self.engine.sunlight.shine(self.sun);
        }
        self.idle += dt;
        if !self.holds {
            self.world += dt;
            self.leaves.pass(dt);
            if self.free.is_none() {
                self.t += dt * smooth(0.2, 1.1, self.drawn);
                if self.seen() && self.left_alone() && (!self.stays || self.t > LONG) {
                    self.turn_to(self.sheet + !self.stays as usize);
                }
            }
        }
        self.border.follow(1.0 - (-dt * 9.0).exp());
        if (self.border.to - self.border.now).abs() < 0.004 {
            self.border.now = self.border.to;
        }
        self.ruled = (self.ruled + dt * 1.3).min(1.1);
        self.steer(dt, stick);
    }

    fn page(&self) -> Page {
        let z = self.camera().p[2];
        Page {
            time: self.world,
            drawn: self.drawn,
            ruled: self.ruled,
            margin: self.fit.margin.map(|m| m * self.border.now),
            night: self.night,
            leaf: if self.boils { self.leaves.now } else { 0 },
            heading: (gx(z + 300.0) - gx(z)).atan2(300.0),
        }
    }
    pub fn draw(&mut self, to: &wgpu::TextureView) {
        let (c, page) = (self.view(), self.page());
        self.traffic.at(self.world, &c, &mut self.moment);
        self.engine.draw(to, &c, &page, &self.moment);
        self.drew = Some((c, page, self.sun));
    }
    /// A finished sheet that is held still can be left alone: is the last drawing of it as good as a new one?
    pub fn still(&mut self) -> bool {
        let c = self.view();
        let same = self.holds
            && self.phase != Phase::Out
            && !self.engine.sunlight.busy()
            && self.drew.as_ref().is_some_and(|(d, page, sun)| d.like(&c) && *page == self.page() && *sun == self.sun);
        // a few more, until what is hidden has been sorted out
        self.settled = if same { self.settled + 1 } else { 0 };
        self.settled > 5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flip_book_has_twelve_leaves_a_second() {
        let turned = |dt: f64, seconds: f64| {
            let (mut leaves, mut turned) = (Leaves::default(), 0);
            for _ in 0..(seconds / dt).round() as usize {
                let before = leaves.now;
                leaves.pass(dt);
                turned += usize::from(leaves.now != before);
            }
            turned
        };
        // drawn more often than that
        for rate in [24.0, 30.0, 60.0, 120.0] {
            let leaves = turned(1.0 / rate, 10.0);
            assert!((119..=121).contains(&leaves), "{leaves} in ten seconds at {rate} pictures a second");
        }
        // drawn as the page and the app do it, each picture is a new leaf
        for dt in [0.08, 1.0 / 12.0, 0.0834, 0.0889, 0.1, 0.12] {
            assert_eq!(turned(dt, 100.0 * dt), 100, "every {dt} s");
        }
    }
}
