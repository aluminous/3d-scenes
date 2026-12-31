//! What the light does in a picture, worked out from the land alone before anybody draws it. There are three things that make
//! a picture of sand worth looking at: the sun stands in it, or at least the sand glitters; light and shade lie side by side;
//! or there is much of the gold that a low sun gives. One of them is enough. So one can look at many pictures and take the
//! best, for the way of a flight (`flights.rs`), a place at some hour (`day.rs`) or the next shot of a film (`film.rs`).

use crate::lens::{direction, dot, unit, Lens, V3};
use crate::sky::{self, lamps};

/// So much brighter ground is that faces the sun than ground in the shade, against that: what the usual dust leaves (`PLAN.md`).
const STRONG: f32 = 2.8;
/// Ripples are so steep, on the whole.
const RIPPLED: f32 = 0.13;
/// No dune or wall is higher than that, in meters, and nobody sees farther.
const HIGHEST: f32 = 130.;
const FARTHEST: f32 = 3000.;

/// Smoothly from 0 to 1 between two numbers, and from 1 to 0 if the first is the larger one.
fn ramp(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn sat(v: f32) -> f32 {
    v.clamp(0., 1.)
}

/// What lights a picture: the sun, or the moon.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    /// Where it stands.
    pub to: V3,
    /// Where the sun is, and how golden its light, from 0 to 1. That stays in the sky for a while when it has set.
    sun: V3,
    pub gold: f32,
    /// How much brighter than the shade ground is that faces the lamp, against the shade.
    strong: f32,
    /// How well one sees the lamp itself.
    seen: f32,
}

impl Lamp {
    /// `noon`: where the sun is at noon, in degrees from x toward y.
    pub fn new(hour: f32, noon: f32) -> Self {
        let all = lamps(hour, noon.to_radians());
        let to = sky::lamp(&all);
        let [sun, high] = [all.sun, to].map(|v| v[2].asin().to_degrees());
        // photographers speak of a golden hour from when the sun is 6 or 10 degrees high until it is 6 below the horizon
        let gold = ramp(17., 7., sun) * ramp(-6., -1., sun);
        // the moon is pale, and lights nothing, until the sky is dark
        let seen = if to == all.sun { 1. } else { ramp(-3., -9., sun) };
        Self { to, sun: all.sun, gold, strong: STRONG * seen * ramp(-0.5, 6., high), seen }
    }

    /// The same so many degrees farther round.
    pub fn turned(self, by: f32) -> Self {
        let (s, c) = by.to_radians().sin_cos();
        let turned = |[x, y, z]: V3| [x * c - y * s, y * c + x * s, z];
        Self { to: turned(self.to), sun: turned(self.sun), ..self }
    }

    /// How well one sees the lamp in a picture, from 0 to 1: whether it stands there, not too near the edge, and how much of it
    /// the land leaves free.
    pub fn shows(&self, l: &Lens, ground: &impl Fn([f32; 2]) -> [f32; 2]) -> f32 {
        let (to, floor) = (self.to, |p: [f32; 2]| ground(p).iter().sum::<f32>());
        let deep = dot(to, l.ahead);
        if deep < 0.1 {
            return 0.;
        }
        let aside = [dot(to, l.right), dot(to, l.above)].map(|v| (v / deep).abs());
        // with the light round it, it takes up a few degrees
        let room = [0, 1].map(|k| (l.half[k].atan() - aside[k].atan()).to_degrees());
        let inside = ramp(-1.5, 3.5, room[0]) * ramp(-1.5, 3.5, room[1]);
        if inside == 0. {
            return 0.;
        }
        // to one side of the middle it looks better than right there
        let inside = inside * (0.92 + 0.08 * ramp(0., 0.3, aside[0] / l.half[0]));
        // a sun that a crest cuts in half is still a sun
        let some = [-0.7f32, 0., 0.7].map(|up| {
            let high = to[2].asin() + up.to_radians();
            free(l.eye, direction(to[1].atan2(to[0]), high), &floor)
        });
        self.seen * inside * some.iter().filter(|f| **f).count() as f32 / 3.
    }
}

/// Ground at a point of the picture.
struct Spot {
    at: V3,
    /// Which way it faces, and which way the eye is.
    out: V3,
    eye: V3,
    /// So much of it, in meters, lies under one point of a screen.
    wide: f32,
    /// It is sand, which lies in ripples and glitters.
    sand: bool,
}

/// What a picture shows, whatever light falls on it: a few points of it, evenly spread. `None`: the sky, or haze.
pub struct Sight {
    lens: Lens,
    points: Vec<(V3, Option<Spot>)>,
}

/// What the light does there, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mood {
    /// The sun stands in the picture, and nothing hides it.
    pub sun: f32,
    /// Sand throws its light at us as a mirror does, and close by one sees single grains do so.
    pub glitter: f32,
    /// How far light and shade are apart: of dunes, of their slopes, and of the ripples before us.
    pub shade: f32,
    /// How much gold there is, on the ground and in the sky.
    pub gold: f32,
}

impl Mood {
    /// How good all of that is together. Any of the three is enough for a good picture, and more of them make it better.
    pub fn worth(&self) -> f32 {
        let without = [0.6 * self.sun, 0.4 * self.glitter, 0.7 * self.shade, 0.5 * self.gold].map(|good| 1. - good);
        1. - without.iter().product::<f32>()
    }
}

impl Sight {
    /// `eye` and the ground are given on the same map. `ground`: how high the sand lies at a point, and how high rock stands
    /// above that.
    pub fn new(lens: &Lens, ground: &impl Fn([f32; 2]) -> [f32; 2]) -> Self {
        // as many across as up, or nearly
        let [w, h] = lens.half;
        let n = [w, h].map(|v| ((v / (w * h).sqrt() * 9.5).round() as usize).clamp(5, 15));
        let floor = |p: [f32; 2]| ground(p).iter().sum::<f32>();
        let mut points = vec![];
        for x in 0..n[0] {
            // a ray that looks up more meets the ground farther away
            let mut from = 0.3 * (lens.eye[2] - floor([lens.eye[0], lens.eye[1]])).max(0.01);
            for y in (0..n[1]).rev() {
                let ray = lens.ray([(x as f32 + 0.5) / n[0] as f32, (y as f32 + 0.5) / n[1] as f32]);
                let far = meets(lens.eye, ray, from, &floor);
                from = far.map_or(from, |f| 0.7 * f);
                points.push((ray, far.map(|far| Spot::new(lens, ray, far, ground))));
            }
        }
        Self { lens: *lens, points }
    }

    /// `wind`: which way it blows, as ripples lie across it.
    pub fn mood(&self, lamp: &Lamp, wind: [f32; 2], ground: &impl Fn([f32; 2]) -> [f32; 2]) -> Mood {
        let floor = |p: [f32; 2]| ground(p).iter().sum::<f32>();
        let to = lamp.to;
        // light that ripples get from the side makes one of their slopes brighter, and the other darker
        let raking = RIPPLED * (to[0] * wind[0] + to[1] * wind[1]).abs();
        let (mut all, mut sum, mut squares, mut fine) = (0f32, 0., 0., 0.);
        let (mut glitter, mut gold, mut brim) = (0., 0., 0f32);
        for (ray, spot) in &self.points {
            let Some(s) = spot else {
                // the sky glows round the sun
                let glow = (-dot(*ray, lamp.sun).clamp(-1., 1.).acos().to_degrees() / 22.).exp();
                gold += glow;
                brim = brim.max(glow);
                continue;
            };
            all += 1.;
            let facing = dot(s.out, to);
            let lit = facing > -raking && free(s.at, to, &floor);
            let shine = if s.sand && lit { s.shine(to) } else { 0. };
            // steep ground sees less of the sky
            let dark = 0.55 + 0.45 * s.out[2];
            let bright = |facing: f32| dark + lamp.strong * facing.max(0.) * (1. + shine);
            let light = if lit { bright(facing) } else { dark };
            let v = light.ln();
            sum += v;
            squares += v * v;
            if !lit {
                continue;
            }
            gold += 1. - dark / light;
            if s.sand {
                let near = ramp(0.06, 0.02, s.wide);
                fine += near * (0.5 * (bright(facing + raking) / bright(facing - raking)).ln()).powi(2);
                glitter += sat(shine / 1.2) * (0.35 + 0.65 * ramp(0.08, 0.02, s.wide));
            }
        }
        let many = self.points.len() as f32;
        let all = all.max(1.);
        // little ground in a picture has little to show
        let much = ramp(0., 0.35, all / many);
        let apart = (squares / all - (sum / all).powi(2)).max(0.) + fine / all;
        Mood {
            sun: lamp.shows(&self.lens, ground),
            // a lamp that hardly lights the ground hardly makes it glitter
            glitter: ramp(0., 0.35 * STRONG, lamp.strong) * sat(glitter / many / 0.25),
            shade: much * sat(apart.sqrt() / 0.45),
            // a little of the sky is enough if the sun is right behind the crest under it
            gold: lamp.gold * sat(gold / many / 0.32).max(ramp(0.35, 0.85, brim)),
        }
    }
}

impl Spot {
    fn new(lens: &Lens, ray: V3, far: f32, ground: &impl Fn([f32; 2]) -> [f32; 2]) -> Self {
        let on = [0, 1].map(|i| lens.eye[i] + ray[i] * far);
        let [sand, rock] = ground(on);
        // as smooth as it looks from there
        let d = (0.03 * far).clamp(0.5, 12.);
        let high = |x: f32, y: f32| ground([on[0] + x, on[1] + y]).iter().sum::<f32>();
        let out = unit([high(-d, 0.) - high(d, 0.), high(0., -d) - high(0., d), 2. * d]);
        let eye = ray.map(|v| -v);
        // of a screen with 2400 points along its longer side
        let point = 2. * lens.half[0].max(lens.half[1]) / 2400. * far;
        Self {
            at: [on[0], on[1], sand + rock],
            out,
            eye,
            wide: point / dot(out, eye).max(0.05).sqrt(),
            sand: rock < 0.5,
        }
    }

    /// How much light the faces of the grains mirror at us, against what the sand scatters, as in `ground.wgsl`. That is much
    /// where one looks toward a low sun, and almost nothing elsewhere.
    fn shine(&self, to: V3) -> f32 {
        const ROUGH: f32 = 0.4;
        const COLOR: f32 = 0.35;
        let half = unit([0, 1, 2].map(|i| to[i] + self.eye[i]));
        let q = dot(half, self.out).max(0.).powi(2) * (ROUGH - 1.) + 1.;
        let edge = 0.04 + 0.96 * (1. - sat(dot(half, to))).powi(5);
        // how much of it the sand scatters
        let facing = dot(self.out, to).max(0.) + 0.05;
        edge * ROUGH / (q * q) * 0.25 * sat(3. * facing) / (COLOR * facing)
    }
}

/// How far a ray goes until it meets the ground. `None`: it does not.
fn meets(eye: V3, ray: V3, from: f32, floor: &impl Fn([f32; 2]) -> f32) -> Option<f32> {
    let over = |far: f32| eye[2] + ray[2] * far - floor([eye[0] + ray[0] * far, eye[1] + ray[1] * far]);
    let (mut far, mut before) = (from, 0.);
    while far < FARTHEST {
        let high = over(far);
        if high < 0. {
            let (mut a, mut b) = (before, far);
            for _ in 0..4 {
                let mid = (a + b) / 2.;
                if over(mid) < 0. {
                    b = mid;
                } else {
                    a = mid;
                }
            }
            return Some(b);
        }
        if ray[2] > 0. && ray[2] * far > HIGHEST {
            return None;
        }
        before = far;
        far += (high * 0.8).max(far * 0.07);
    }
    None
}

/// Whether light that comes from there reaches a point.
fn free(at: V3, to: V3, floor: &impl Fn([f32; 2]) -> f32) -> bool {
    let flat = to[0].hypot(to[1]).max(1e-3);
    let (x, y, steep) = (to[0] / flat, to[1] / flat, to[2] / flat);
    let mut far = 1.5;
    while far < FARTHEST && far * steep < HIGHEST {
        if floor([at[0] + x * far, at[1] + y * far]) > at[2] + far * steep + 0.05 + 0.005 * far {
            return false;
        }
        far *= 1.4;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const TALL: [f32; 2] = [1080., 2340.];

    fn plain(_: [f32; 2]) -> [f32; 2] {
        [0.; 2]
    }

    /// Rows of dunes 14 m high that go from south to north, 90 m apart.
    fn dunes(p: [f32; 2]) -> [f32; 2] {
        [7. * (p[0] * std::f32::consts::TAU / 90.).sin(), 0.]
    }

    /// What somebody sees who looks that way, in degrees from x toward y. At noon the sun stands in the south, so it sets where
    /// they look if that is 170.
    fn mood(ground: impl Fn([f32; 2]) -> [f32; 2], up: f64, to: f32, hour: f32) -> Mood {
        let eye = [0., 0., f64::from(ground([0.; 2])[0]) + up];
        let sight = Sight::new(&Lens::new(eye, to, -4., 50., TALL), &ground);
        sight.mood(&Lamp::new(hour, 270.), [1., 0.], &ground)
    }

    /// The sun counts as far as one sees it: whole ahead, half on a crest, and not beside the picture or behind a wall.
    #[test]
    fn the_sun_counts_where_one_sees_it() {
        let to = Lamp::new(17., 270.).to;
        let (toward, high) = (to[1].atan2(to[0]).to_degrees(), to[2] / to[0].hypot(to[1]));
        assert!(mood(plain, 2., toward, 17.).sun > 0.9);
        assert!(mood(plain, 2., toward + 8., 17.).sun > 0.9);
        assert_eq!(mood(plain, 2., toward + 40., 17.).sun, 0.);
        assert_eq!(mood(plain, 2., toward + 180., 17.).sun, 0.);
        // a wall across the view, 100 m away, that comes up so high
        let wall = |top: f32| {
            let (s, c) = toward.to_radians().sin_cos();
            move |p: [f32; 2]| [0., if (100. ..160.).contains(&(p[0] * c + p[1] * s)) { 2. + 100. * top } else { 0. }]
        };
        assert_eq!(mood(wall(1.6 * high), 2., toward, 17.).sun, 0.);
        let half = mood(wall(1.2 * high), 2., toward, 17.).sun;
        assert!((0.2..0.8).contains(&half), "{half}");
        // and the glow above a wall that hides it is still there
        assert!(mood(wall(1.6 * high), 2., toward, 17.).gold > 0.8);
    }

    /// Dunes are worth looking at when the sun is low and light and shade lie side by side, and hardly at noon. An empty plain
    /// never has any shade.
    #[test]
    fn shade_comes_with_a_low_sun() {
        let across = [9., 12., 15., 17.].map(|hour| mood(dunes, 20., 80., hour));
        println!("{across:.2?}");
        assert!(across[3].shade > 0.6 && across[1].shade < 0.1 && across[2].shade < 0.5 * across[3].shade);
        assert!(across[1].worth() < 0.3 && across[3].worth() > 0.6);
        assert!(mood(plain, 20., 80., 12.).worth() < 0.1);
        assert!(mood(plain, 20., 80., 17.).shade < 0.4);
    }

    /// Sand glitters when one looks toward a low sun, and not with the sun behind.
    #[test]
    fn sand_glitters_toward_the_sun() {
        let [toward, across, behind] = [170., 80., -10.].map(|to| mood(plain, 2., to, 17.).glitter);
        println!("{toward:.2} {across:.2} {behind:.2}");
        assert!(toward > 0.8 && across < 0.5 * toward && behind < 0.1);
        assert!(mood(plain, 2., 170., 12.).glitter < 0.2);
    }

    /// The hour is golden from when the sun gets low until the glow is gone from where it has set. That is only there.
    #[test]
    fn an_hour_is_golden() {
        let gold = |to: f32, hour: f32| mood(dunes, 20., to, hour).gold;
        let day = [12., 15., 16.5, 17.3, 18.2, 19.2, 0.].map(|hour| gold(170., hour));
        println!("{day:.2?}");
        assert!(
            day[0] == 0.
                && day[1] < 0.05
                && day[2] > 0.1
                && day[3] > 0.9
                && day[4] > 0.6
                && day[5] < 0.05
                && day[6] == 0.
        );
        assert!(gold(-10., 18.2) < 0.2);
    }

    /// The moon stands in the sky long before it is dark. Nobody turns to it until it is bright.
    #[test]
    fn the_moon_counts_in_the_dark() {
        let toward = |hour: f32| {
            let to = Lamp::new(hour, 270.).to;
            mood(dunes, 20., to[1].atan2(to[0]).to_degrees(), hour)
        };
        let (dusk, night) = (toward(18.3), toward(20.));
        println!("{dusk:.2?} {night:.2?}");
        assert!(dusk.sun < 0.1 && dusk.glitter < 0.1 && night.sun > 0.8 && night.worth() > 0.6 && night.gold == 0.);
    }
}
