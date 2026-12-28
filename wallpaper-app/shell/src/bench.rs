//! Finds out how fast a scene can be drawn: out of sight, frame after frame without waiting for the display.
//! Everything happens on the thread that calls, which must stay the same one.
use crate::abi::*;
use crate::player::{library, text, why, Files, Scene};
use std::time::{Duration, Instant};

/// How a scene is to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct Case { pub quality: u32, pub hour: f32, pub settings: [f32; MAX_SETTINGS], pub extras: u32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct Found {
    /// Milliseconds from one finished frame to the next, and how many of them the processor was busy handing out work.
    pub frame: f32,
    pub cpu: f32,
    pub width: u32,
    pub height: u32,
    /// Seconds until the first picture. 0 if the scene was there already.
    pub load: f32,
}

pub struct Bench { api: &'static Api, files: Files, width: u32, height: u32, density: f32, scene: Option<Scene> }

/// What is said of a scene that is to do what this graphics chip can't. GSR 2 can be had anywhere.
pub const NO_RAYS: &str = "This graphics chip can't trace rays, or its driver doesn't say so.";
pub const NO_METALFX: &str = "MetalFX is not to be had here.";
pub fn without(missing: u32) -> &'static str { if missing == METALFX { NO_METALFX } else { NO_RAYS } }

const SHORT: u32 = 2;
/// The time that passes in the scene per frame, the same for every case, so that all see the same.
const DT: f32 = 1.0 / 30.0;

/// Leaves out the slowest and the fastest quarter: a phone always has something else to do now and then.
fn middle(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    let cut = v.len() / 4;
    let v = &v[cut..v.len() - cut];
    v.iter().sum::<f32>() / v.len() as f32
}

impl Bench {
    pub fn open(name: &str, files: Files, width: u32, height: u32, density: f32) -> Result<Self, String> { Ok(Self::with(library(name)?, files, width, height, density)) }
    pub fn with(api: &'static Api, files: Files, width: u32, height: u32, density: f32) -> Self { Bench { api, files, width, height, density, scene: None } }

    /// Measures for about this many seconds, after getting the scene ready.
    pub fn measure(&mut self, case: &Case, seconds: f32) -> Result<Found, String> {
        let api = self.api;
        let gone = || why(api, "The graphics device stopped.");
        let mut input = Input { hour: case.hour, settings: case.settings, extras: case.extras, ..Default::default() };
        let mut found = Found::default();
        for _ in 0..2 {
            let start = Instant::now();
            let fresh = self.scene.is_none();
            // Safety: as in player.rs. No window is ever passed on.
            unsafe {
                if fresh {
                    let p = (api.open)(self.files.crash.as_ptr(), self.files.keep.as_ptr(), case.extras);
                    if p.is_null() { return Err(why(api, "The graphics device did not start.")); }
                    let scene = Scene { api, p, ready: true };
                    let missing = case.extras & !(api.extras)(p);
                    if missing != 0 { return Err(without(missing).into()); }
                    if !(api.load)(p, case.quality, &input) { return Err(gone()); }
                    let missing = why(api, ""); // it runs, but a time without all of it says nothing
                    if !missing.is_empty() { return Err(missing); }
                    self.scene = Some(scene);
                }
                let p = self.scene.as_ref().unwrap().p;
                if !(api.attach)(p, std::ptr::null_mut(), self.width, self.height, self.density, case.quality) { self.scene = None; return Err(gone()); }
                // the first frame has no time passed: the scene may jump to where it is asked to be
                input.dt = 0.0;
                let answer = (api.frame)(p, &input);
                if answer == RENEW { (api.detach)(p); self.scene = None; continue; } // it is made for one quality and its extras
                (api.wait)(p);
                if fresh { found.load = start.elapsed().as_secs_f32(); }
                input.dt = DT;
                let result = if answer == DRAWN { self.time(&input, seconds) } else { None };
                let mut cost = Cost::default();
                (api.cost)(p, &mut cost);
                (api.detach)(p);
                let Some((frame, cpu)) = result else { self.scene = None; return Err(gone()); };
                return Ok(Found { frame, cpu, width: cost.width, height: cost.height, ..found });
            }
        }
        Err("The scene can't be drawn at this detail.".into())
    }

    unsafe fn time(&self, input: &Input, seconds: f32) -> Option<(f32, f32)> {
        let (api, p) = (self.api, self.scene.as_ref()?.p);
        // how long n frames take, and how much of that the processor was busy, in milliseconds
        let batch = |n: u32| -> Option<(f32, f32)> {
            let (start, mut busy) = (Instant::now(), Duration::ZERO);
            for _ in 0..n {
                let t = Instant::now();
                if (api.frame)(p, input) != DRAWN { return None; }
                busy += t.elapsed();
            }
            (api.wait)(p);
            Some((start.elapsed().as_secs_f32() * 1e3, busy.as_secs_f32() * 1e3))
        };
        // lets the scene settle and the chip get up to speed
        let start = Instant::now();
        let (mut n, mut one);
        n = 0;
        loop {
            one = batch(SHORT)?.0 / SHORT as f32;
            n += SHORT;
            let t = start.elapsed().as_secs_f32();
            if n >= 8 && t > 0.7 || t > 4.0 { break; }
        }
        // A long batch less a short one leaves only drawing: the wait at the end is in both. Fours, because some work is done every second or fourth frame.
        let more = 4 * (300.0 / one.max(0.1) / 4.0).round().clamp(1.0, 8.0) as u32;
        let (mut frame, mut cpu) = (vec![], vec![]);
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < seconds {
            let (a, b) = (batch(SHORT)?, batch(SHORT + more)?);
            // a driver that is about to give up can take longer for a few frames than for many
            let (less, n) = if b.0 > a.0 { (a, more) } else { ((0.0, 0.0), SHORT + more) };
            frame.push((b.0 - less.0) / n as f32);
            cpu.push((b.1 - less.1) / n as f32);
        }
        Some((middle(frame), middle(cpu)))
    }

    /// What the scene had to say while it was measured. Mostly nothing.
    pub fn note(&self) -> String { self.scene.as_ref().map_or(String::new(), |s| why(self.api, "")) }

    /// The names of the graphics chip and its driver, once something was measured.
    pub fn chip(&self) -> String {
        let Some(s) = &self.scene else { return String::new() };
        text(|t, n| unsafe { (self.api.chip)(s.p, t, n) })
    }
}
