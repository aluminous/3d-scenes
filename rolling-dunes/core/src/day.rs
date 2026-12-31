//! How the places look through the day. Each of them was chosen for the light of one hour. At another one it may be better to
//! turn round there, or to see the same dune from its other side. And whoever wants to see another place each time gets one
//! that looks good just then.

use crate::land::Land;
use crate::lens::{fit, Lens};
use crate::mood::{Lamp, Sight};
use crate::places::{Place, PLACES};

/// The eye of somebody who looks from there.
fn lens(p: &Place, size: [f32; 2], ground: &impl Fn([f32; 2]) -> [f32; 2]) -> Lens {
    let foot = ground(p.at);
    let foot = foot[0] + if p.on_rock { foot[1] } else { 0. };
    let eye = [p.at[0], p.at[1], foot + p.high(size)].map(f64::from);
    Lens::new(eye, p.to, fit(p.pitch, size), p.view, size)
}

/// A place as it looks best at this hour, and what such a picture is worth. That is the way it is known, unless there is a
/// really good view somewhere else, and a much better one. If the sun stands right beside a picture, or its edge cuts it, one
/// turns a little toward it. `size`: of the picture.
pub fn seen(first: &Place, land: &Land, hour: f32, size: [f32; 2]) -> (Place, f32) {
    const GOOD: f32 = 0.4;
    const BETTER: f32 = 0.2;
    /// So many degrees, and what the picture has to be worth more for each.
    const LITTLE: [f32; 6] = [-2., 2., -4., 4., -6., 6.];
    const DEGREE: f32 = 0.006;
    /// One has to see so much more of the sun then.
    const MORE: f32 = 0.1;
    let (lamp, ground) = (Lamp::new(hour, first.noon), land.relief(0.));
    let lens = |p: &Place| lens(p, size, &ground);
    let worth = |p: &Place| Sight::new(&lens(p), &ground).mood(&lamp, land.wind, &ground).worth();
    let sun = |p: &Place| lamp.shows(&lens(p), &ground);
    let toward = |(from, good): (Place, f32)| {
        let (before, mut best, mut least) = (sun(&from), (from, good), good);
        for by in LITTLE {
            let p = from.turned(by);
            if sun(&p) > before + MORE {
                let good = worth(&p);
                if good - DEGREE * by.abs() > least {
                    (best, least) = ((p, good), good - DEGREE * by.abs());
                }
            }
        }
        best
    };
    // what the place is known for stays in the picture that way
    let own = toward((*first, worth(first)));
    let (mut best, mut least) = (None, GOOD.max(own.1 + BETTER));
    for other in first.others {
        let p = first.elsewhere(*other);
        // on a new land there may be a rock
        if other.0 != [0.; 2] && ground(p.at)[1] > 0.1 {
            continue;
        }
        let good = worth(&p);
        if good > least {
            (best, least) = (Some((p, good)), good);
        }
    }
    best.map_or(own, toward)
}

/// So often a day it is known what the places are worth.
const OFTEN: usize = 48;

/// What `seen` says about each place on the land of the scene at every half hour from midnight on, in hundredths: one row for
/// each. The program has to know it before it loads their land. `worths` makes it.
static WORTHS: &[u8; PLACES.len() * OFTEN] = include_bytes!("../data/worths.bin");

/// What `WORTHS` holds. `land`: that of a place, with the rocks that are near it.
pub fn worths(land: impl Fn(&Place) -> Land) -> Vec<u8> {
    /// As phones have it.
    const TALL: [f32; 2] = [1080., 2340.];
    /// Flights look for good light by themselves, whatever the hour. When there is little of it they do better than all others.
    const FLIGHTS: f32 = 0.6;
    let row = |p: &Place| {
        let land = land(p);
        let at = |k: usize| if p.flies { FLIGHTS } else { seen(p, &land, k as f32 * 24. / OFTEN as f32, TALL).1 };
        (0..OFTEN).map(|k| (at(k) * 100.).round() as u8).collect::<Vec<_>>()
    };
    PLACES.iter().flat_map(row).collect()
}

/// An hour that is worth seeing. `place`: where somebody is, or nothing if they go where it is best then; `luck`: from 0 to 1, left
/// to chance. Most of them are close to sunrise and sunset, and the others mostly by moonlight, as noon is flat and pale.
pub fn lucky(place: Option<usize>, luck: f32) -> f32 {
    /// What light counts that is not golden.
    const PLAIN: f32 = 0.03;
    let long = 24. / OFTEN as f32;
    let good = |p: usize, k: usize| f32::from(WORTHS[p * OFTEN + k]) / 100.;
    let weight = |k: usize| {
        let good = place.map_or_else(|| (0..PLACES.len()).map(|p| good(p, k)).fold(0., f32::max), |p| good(p, k));
        // the sun stands as high at that hour wherever it is at noon
        good * good * (PLAIN + Lamp::new(k as f32 * long, 0.).gold)
    };
    let all: [f32; OFTEN] = std::array::from_fn(weight);
    let mut left = luck.clamp(0., 1.) * all.iter().sum::<f32>();
    for (k, w) in all.into_iter().enumerate() {
        if left < w {
            // anywhere in the half hour round it
            return ((k as f32 - 0.5 + left / w) * long).rem_euclid(24.);
        }
        left -= w;
    }
    PLACES[place.unwrap_or(0)].hour
}

/// Goes from one place to another.
pub struct Round {
    /// How many there were, and when each was there for the last time.
    many: u32,
    last: [u32; PLACES.len()],
}

impl Round {
    /// As if somebody had been everywhere before, on another day in another order. A phone may begin anew at any time, and is
    /// not to show the same place each time then.
    pub fn new(day: u32) -> Self {
        const N: u32 = PLACES.len() as u32;
        Self { many: N, last: std::array::from_fn(|p| (p as u32 * (day % (N - 1) + 1) + day / (N - 1)) % N) }
    }

    /// The place to see after this one at an hour: one that looks good then, but the longer it was not there the sooner.
    pub fn next(&mut self, here: usize, hour: f32) -> usize {
        /// What one is worth more for each that was there since then.
        const WAITED: f32 = 0.06;
        self.many += 1;
        self.last[here] = self.many;
        let k = (hour * OFTEN as f32 / 24.).round() as usize % OFTEN;
        let good = |p: usize| {
            f32::from(WORTHS[p * OFTEN + k]) / 100.
                + WAITED * (self.many - self.last[p]).min(2 * PLACES.len() as u32) as f32
        };
        (0..PLACES.len()).filter(|p| *p != here).max_by(|a, b| good(*a).total_cmp(&good(*b))).expect("another place")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A land with the rocks that are near a place.
    fn there(p: &Place) -> Land {
        let mut land = crate::scene::load(p.land);
        land.rocks = crate::crowd::tops(&land, p.at);
        land
    }

    /// At its own hour a place is shown as it is known. In the morning somebody who stands there turns round to the sun.
    #[test]
    fn places_turn_to_the_light() {
        for (i, p) in PLACES.iter().enumerate().filter(|(_, p)| !p.flies) {
            let land = there(p);
            for size in [[300., 620.], [412., 915.], [768., 1024.], [800., 800.], [1280., 800.], [2560., 1080.]] {
                assert!(seen(p, &land, p.hour, size).0.known.is_none(), "{} in {size:?}", p.name);
            }
            for size in [[1080., 2340.], [1920., 1080.]] {
                let (evening, own) = seen(p, &land, p.hour, size);
                assert!(evening.known.is_none() && own > 0.4, "{} at {} h: worth {own}", p.name, p.hour);
                let (morning, best) = seen(p, &land, 6.8, size);
                println!(
                    "{}: worth {own:.2}, and {best:.2} in the morning, turned by {:.0}",
                    p.name,
                    morning.to - p.to
                );
                // of a dune one sees the side that lies in the light then
                let turns = [1, 2, 4, 5].contains(&i);
                assert!(!turns || best > 0.85 && morning.known.is_some(), "{} in the morning", p.name);
                let back = morning.as_known();
                assert!(back.at == p.at && back.to == p.to);
            }
        }
    }

    /// Where the sun stands at a place was chosen by eye. Hardly any other way would make its evenings better.
    #[test]
    fn the_sun_stands_where_it_should() {
        for p in PLACES.iter().filter(|p| !p.flies) {
            let land = there(p);
            let ground = land.relief(0.);
            let sights = [([1080., 2340.], 0.7), ([1920., 1080.], 0.3)]
                .map(|(size, much)| (Sight::new(&lens(p, size, &ground), &ground), much));
            // the page shows a place at its own hour, so that matters most
            let hours = [(p.hour, 0.4), (16.3, 0.15), (16.8, 0.15), (17.2, 0.15), (17.6, 0.15)];
            let worth = |by: f32| {
                let all = hours.iter().flat_map(|h| sights.iter().map(move |s| (h, s)));
                let worth = |((hour, often), (sight, much)): (&(f32, f32), &(Sight, f32))| {
                    often * much * sight.mood(&Lamp::new(*hour, p.noon + by), land.wind, &ground).worth()
                };
                all.map(worth).sum::<f32>()
            };
            let others = (-6..=6).map(|k| 6. * k as f32).map(|by| (worth(by), by));
            let (own, best) = (worth(0.), others.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap());
            println!("{}: {own:.2}, and {:.2} with the sun {} degrees farther round", p.name, best.0, best.1);
            assert!(best.0 < own + 0.08, "{}", p.name);
        }
    }

    /// What the program holds about the places is still true.
    #[test]
    fn worths_are_up_to_date() {
        let off = worths(there).iter().zip(WORTHS).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(off < Some(3), "run: blow worths");
    }

    /// Whoever sees another place each time sees all of them, and better pictures than if one came after the other.
    #[test]
    fn rounds_go_everywhere() {
        for hours in [[7., 8., 12.5], [16., 17., 18.], [20., 22., 0.], [7.5, 13., 21.]] {
            let (mut round, mut here) = (Round::new(3), 0);
            let (mut seen, mut sum, mut mean) = ([0; PLACES.len()], 0., 0.);
            let many = 300;
            for i in 0..many {
                let hour: f32 = hours[i / 4 % 3];
                let next = round.next(here, hour);
                assert!(next != here);
                here = next;
                seen[here] += 1;
                let worth = |p: usize| f32::from(WORTHS[p * OFTEN + (hour * 2.) as usize]) / 100.;
                sum += worth(here) / many as f32;
                mean += (0..PLACES.len()).map(worth).sum::<f32>() / PLACES.len() as f32 / many as f32;
            }
            println!("{hours:?}: {seen:?}, {sum:.2} instead of {mean:.2}");
            assert!(seen.iter().all(|n| *n > many / 40) && sum > mean + 0.05);
        }
        // and does not begin with the same one every day
        let first: std::collections::HashSet<_> = (0..30).map(|day| Round::new(day).next(0, 17.)).collect();
        println!("they begin with {first:?}");
        assert!(first.len() > 3);
    }

    /// Hardly ever the sun stands right beside a picture, or its edge cuts it, where one would only have to turn a little.
    #[test]
    fn the_edge_does_not_cut_the_sun() {
        const SIZE: [f32; 2] = [1080., 2340.];
        let (mut all, mut cut) = (0, 0);
        for p in PLACES.iter().filter(|p| !p.flies) {
            let land = there(p);
            let ground = land.relief(0.);
            for hour in (0..11).map(|k| 6.2 + 0.2 * k as f32).chain((0..16).map(|k| 15.5 + 0.2 * k as f32)) {
                let lamp = Lamp::new(hour, p.noon);
                let sun = |p: &Place| lamp.shows(&lens(p, SIZE, &ground), &ground);
                let (is, worth) = seen(p, &land, hour, SIZE);
                let most = [-5., 5.].map(|by| sun(&is.turned(by))).into_iter().fold(0., f32::max);
                all += 1;
                if most > sun(&is) + 0.5 {
                    println!(
                        "{} at {hour:.1} h, worth {worth:.2}: {:.2} of the sun and not {most:.2}",
                        p.name,
                        sun(&is)
                    );
                    cut += 1;
                }
            }
        }
        println!("{cut} of {all}");
        assert!(cut * 50 < all);
    }

    /// Wherever somebody is, most hours left to chance have a low sun, some are at night, and few are around noon.
    #[test]
    fn chance_likes_a_low_sun() {
        const MANY: usize = 2000;
        for place in (0..PLACES.len()).map(Some).chain([None]) {
            let hours: Vec<f32> = (0..MANY).map(|i| lucky(place, (i as f32 + 0.5) / MANY as f32)).collect();
            assert!(hours.iter().all(|h| (0. ..24.).contains(h)));
            let share = |fits: &dyn Fn(f32) -> bool| hours.iter().filter(|h| fits(**h)).count() as f32 / MANY as f32;
            let (low, noon) = (share(&|h| Lamp::new(h, 0.).gold > 0.1), share(&|h| (10. ..14.).contains(&h)));
            let (morning, night) = (share(&|h| (5. ..10.).contains(&h)), share(&|h| !(5. ..19.).contains(&h)));
            let name = place.map_or("Another each time", |p| PLACES[p].name);
            println!("{name}: low sun {low:.2}, in the morning {morning:.2}; night {night:.2}, noon {noon:.2}");
            assert!(low > 0.6 && noon < 0.15, "{name}: low sun {low}, noon {noon}");
        }
    }
}
