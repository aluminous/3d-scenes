//! The harbour.

use super::*;

pub struct Harbour {
    facts: Facts,
}
impl Harbour {
    pub fn make(rng: &mut Rng, tuned: bool) -> Self {
        let _ = (rng, tuned);
        Self { facts: Facts::default() }
    }
}
impl Place for Harbour {
    fn facts(&self) -> &Facts {
        &self.facts
    }
    fn dens(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}

/// A long bridge that carries a stretch of an expressway or a railway.
pub struct Span {
    /// whether the columns of the line are left out at a point of it, s metres along
    pub skip: Box<dyn Fn(P3, f64) -> bool>,
    /// its middle
    pub c: P3,
    pub dir: P2,
}
impl Default for Span {
    fn default() -> Self {
        Self { skip: Box::new(|_, _| false), c: [0.0; 3], dir: [0.0; 2] }
    }
}
/// A suspension bridge from s0 to s1 along a line; h is the height of its towers (104 as a rule), w half its width (13.4).
pub fn suspend(city: &mut City, cx: &Ctx, path: &Line, s0: f64, s1: f64, h: f64, w: f64) -> Span {
    let _ = (city, cx, path, s0, s1, h, w);
    unported!("suspend", Span::default())
}
/// A cable-stayed bridge with two leaf-shaped towers (176 m as a rule).
pub fn stayed(city: &mut City, cx: &Ctx, path: &Line, s0: f64, s1: f64, h: f64, w: f64) -> Span {
    let _ = (city, cx, path, s0, s1, h, w);
    unported!("stayed", Span::default())
}
/// Piers with a hall on each, at the points `at` of a shore; usually 118 m long and 26 m wide.
pub fn finger_piers(city: &mut City, cx: &Ctx, shore: &Shore, at: &[i32], len: f64, wide: f64) {
    let _ = (city, cx, shore, at, len, wide);
    unported!("fingerPiers")
}
/// Jetties with yachts: n of them, `gap` metres apart (62 as a rule), at most `max` long (250).
pub fn marina(city: &mut City, cx: &Ctx, c: P2, to_shore: P2, n: usize, gap: f64, max: f64) {
    let _ = (city, cx, c, to_shore, n, gap, max);
    unported!("marina")
}
/// A lighthouse, red and white or white; with a name it becomes one of the views.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub h: f64,
    pub red: bool,
    pub name: Option<&'static str>,
}
impl Default for Light {
    fn default() -> Self {
        Self { h: 34.0, red: true, name: None }
    }
}
pub fn lighthouse(city: &mut City, c: P2, y: f64, light: Light) {
    let _ = (city, c, y, light);
    unported!("lighthouse")
}
/// Colour of a container, from a random number.
pub fn box_paint(r: f64) -> Mat {
    let _ = r;
    unported!("boxPaint", plain([128.0; 3]))
}
