//! Who sees the scene, and from where: from the viewpoint of a place, from wherever a film leads (`film.rs`), or from wherever a
//! hand has gone (`camera.rs`). The page and the wallpaper both have one of these.

use crate::camera::Camera;
use crate::film::{self, Film, Ride, Shot};
use crate::lens::Stand;
use crate::scene::Scene;
use controls::Moves;

pub struct Guide {
    film: Film,
    /// Nobody: we are at the viewpoint, or as far from it as the home screen that is shown.
    camera: Option<Camera>,
    /// There always is somebody, as on the page, which knows no home screens. When a film ends they stay where it has led them.
    roams: bool,
    /// Through which lens they look: `closer` of `Now`.
    closer: f32,
}

impl Guide {
    pub fn new(roams: bool) -> Self {
        Self { film: Film::default(), camera: None, roams, closer: 0. }
    }

    /// How the camera moves by itself, as long as nobody has taken over.
    pub fn ride(&self) -> Ride {
        self.film.ride
    }

    /// Whether a hand has taken over, and we are wherever that has gone.
    pub fn taken(&self) -> bool {
        self.camera.as_ref().is_some_and(|c| !c.led())
    }

    /// They look through another lens from now on, so a hand turns the view more or less: `closer` of `Now`.
    pub fn zoom(&mut self, closer: f32) {
        self.closer = closer;
    }

    /// `size`: of the picture.
    pub fn resize(&mut self, size: [u32; 2]) {
        if let Some(c) = &mut self.camera {
            c.resize(size.map(|n| n as f32));
        }
    }

    /// We come to the place that the scene shows, and see it in its best light. Wide shots of a film find that on their own.
    /// `ride`: how the camera moves by itself from now on.
    pub fn arrive(&mut self, scene: &mut Scene, ride: Ride, hour: f32) {
        self.film.ride = ride;
        if ride == Ride::Not || !film::flown(scene.place()) {
            scene.look(hour);
        }
        self.film.enter();
        self.camera = self.roams.then(|| there(scene));
        if self.roams && ride != Ride::Not {
            self.lead(scene, hour, 0., 0.);
        }
    }

    /// Somebody at this place wants to see it from its viewpoint again. Whoever is in a film sees that from its beginning.
    pub fn go_back(&mut self, scene: &mut Scene, hour: f32) {
        self.film.enter();
        if self.film.ride != Ride::Not {
            return;
        }
        // at another hour than before that may be somewhere else
        if scene.look(hour) {
            self.arrive(scene, Ride::Not, hour);
        } else if let Some(c) = &mut self.camera {
            c.go_back();
        }
    }

    /// Somebody chooses how the camera is to move by itself. It takes over from any hand, and nobody is taken elsewhere all at
    /// once.
    pub fn choose(&mut self, scene: &Scene, ride: Ride, hour: f32) {
        self.film.start(ride, true);
        if ride != Ride::Not {
            self.lead(scene, hour, 0., 0.);
        } else if !self.roams && !self.taken() {
            self.camera = None;
        }
    }

    /// Does what a hand has done since the last picture. The view stays where that leaves it. `glide`: see `Camera::obey`.
    pub fn obey(&mut self, scene: &mut Scene, m: &Moves, dt: f32, glide: bool) {
        if m.on == 0 {
            return;
        }
        // a finger that only taps does not take over
        let acts = m.turns() || m.travels() || m.pan != [0.; 2] || m.zoom != 1. || m.tap[2] >= 2.;
        let own = self.camera.is_some() || acts;
        let mut camera = self.camera.take().unwrap_or_else(|| there(scene));
        camera.zoom(self.closer);
        scene.obey(m, &mut camera, dt, glide);
        self.camera = own.then_some(camera);
    }

    /// Lets the film go on, if there is one, until a hand takes over. `hour`: of the day; `aside`: which home screen is shown, see
    /// `Now`. Returns whether it is time to go on to the next place.
    pub fn run(&mut self, scene: &Scene, hour: f32, aside: f32, dt: f32) -> bool {
        // nobody sees anything of it while a new land is shown from above
        if self.film.ride == Ride::Not || scene.above() {
            return false;
        }
        if self.taken() {
            self.film.start(Ride::Not, true);
            return false;
        }
        self.lead(scene, hour, aside, dt)
    }

    fn lead(&mut self, scene: &Scene, hour: f32, aside: f32, dt: f32) -> bool {
        let (p, land, size) = (scene.as_it_is(), scene.land(), scene.size().map(|n| n as f32));
        let mut shot = self.film.go_on(scene.place(), p, land, hour, size, dt);
        if let Shot::To(to) | Shot::At { stand: to, .. } = &mut shot {
            to.to -= aside * p.page[1];
        }
        self.camera.get_or_insert_with(|| there(scene)).lead(land, shot, dt);
        matches!(shot, Shot::Over)
    }

    /// Lets time pass. Returns where we are and the height of the eye, or nothing at the viewpoint, and how much light to show:
    /// `stand` and `light` of `Now`.
    pub fn step(&mut self, scene: &Scene, dt: f32) -> (Option<(Stand, f64)>, f32) {
        (self.camera.as_mut().map(|c| c.step(scene.land(), dt)), self.film.light())
    }
}

/// Somebody at the viewpoint.
fn there(scene: &Scene) -> Camera {
    Camera::new(scene.as_it_is(), scene.land(), scene.size().map(|n| n as f32))
}
