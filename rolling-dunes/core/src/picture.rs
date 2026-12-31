//! Which triangles of the rocks are in the picture, and how finely each of them has to be cut there. That is found out one by
//! one, as it spares the graphics card seven of eight.

use crate::ahead::Gaze;
use crate::crowd::{less, middle, Crowd, Form, Rock, FAR, NEAR};
use crate::lens::{dot, V3};
use crate::rocks::{Ball, Balls, Part};
use std::ops::Range;

/// Triangles can be cut into so many along each side, at most 16.
pub const CUTS: [usize; 7] = [1, 2, 3, 4, 6, 8, 12];
/// Then a side takes about so many pixels.
const PIXELS: f32 = 18.;
/// What is in the picture is found out anew when the eye has moved by such a share of the way to the nearest rock, or turned by
/// such an angle.
const MOVED: f32 = 0.04;
const TURNED: f32 = 0.025;
/// What is near is all that is no farther away than so many times the nearest, or at least so many meters.
const TIMES: f32 = 4.;
const AROUND: f32 = 40.;

/// So many rocks go over from one kind into another at once.
pub const CHANGES: usize = 4;
/// So many numbers `Draw::code` can be.
const CODES: usize = 1 + 2 * CHANGES;

/// A rock that goes over from one kind into another. How much of that is done: for so many pixels the new one shows already, and
/// for the others the old one.
#[derive(Clone, Copy)]
pub struct Change {
    pub rock: usize,
    pub from: usize,
    pub done: f32,
}

/// Some triangles from one buffer that are cut up in the same way. `list`: which of those in the picture, or in the shadow.
/// `code`: 0, or for a rock that changes 1 more than twice the number of its `Change` for the new kind, and 2 more for the old.
pub struct Draw {
    pub page: usize,
    pub cuts: usize,
    pub code: usize,
    pub list: Range<u32>,
}

/// Which triangles are to be drawn, and how each of their sides is cut (`cut`): for each buffer, and for each way to cut.
#[derive(Default)]
pub struct Lists(Vec<[Vec<u32>; CUTS.len()]>);

impl Lists {
    fn clear(&mut self) {
        self.0.iter_mut().flatten().for_each(Vec::clear);
    }

    /// Those of this buffer.
    pub fn page(&mut self, page: usize) -> &mut [Vec<u32>; CUTS.len()] {
        let many = self.0.len().max(page + 1);
        self.0.resize_with(many, Default::default);
        &mut self.0[page]
    }

    /// Puts all of them one after the other behind those that are there. What is cut into the most pieces is nearest, and hides
    /// others.
    pub fn join(&self, code: usize, all: &mut Vec<u32>, draws: &mut Vec<Draw>) {
        for cuts in (0..CUTS.len()).rev() {
            for (page, lists) in self.0.iter().enumerate().filter(|(_, l)| !l[cuts].is_empty()) {
                let first = all.len() as u32;
                all.extend_from_slice(&lists[cuts]);
                draws.push(Draw { page, cuts, code, list: first..all.len() as u32 });
            }
        }
    }
}

/// Into how many pieces each side of a triangle goes: `wants` tells the square of that for the way from one corner to another.
/// All that hangs on that side alone, so its neighbor cuts it at the same points, and no gap opens. Returns what `CUTS` the
/// triangle needs, and what the graphics card has to know: its number, and the three sides.
///
/// Between two corners that are `hidden` (one bit for each) nobody sees anything.
pub fn cut(number: u32, corners: &[V3; 3], hidden: u8, wants: impl Fn(V3, V3) -> f32) -> (usize, u32) {
    let sides = [(0, 1), (1, 2), (2, 0)].map(|(p, q)| {
        if hidden >> p & hidden >> q & 1 == 1 {
            return 0;
        }
        let wants = wants(corners[p], corners[q]);
        CUTS.iter().position(|n| (n * n) as f32 >= wants).unwrap_or(CUTS.len() - 1)
    });
    let most = sides[0].max(sides[1]).max(sides[2]);
    if most == 0 {
        return (0, number << 12);
    }
    (most, number << 12 | (0..).zip(sides).map(|(k, s)| (CUTS[s] as u32 - 1) << (4 * k)).sum::<u32>())
}

/// Which of these triangles do not look away from the eye, nor will before it has moved `more` meters. That is said with some
/// room to spare, as chips turn a face a little. It is asked for so many that nothing here may hang on the answer before the
/// last line.
fn facing(balls: &[Ball], all: &Balls, more: f32, some: &mut Vec<u32>) {
    some.clear();
    some.resize(balls.len(), 0);
    let mut n = 0;
    for (i, ball) in (0..).zip(balls) {
        let to = all.to(ball);
        // from here on it is more than 0.37 of the way there
        let away = dot(to, ball.face()) - 0.65 * all.radius(ball) - more;
        some[n] = i;
        n += usize::from((away <= 0.) | (away * away <= 0.137 * dot(to, to)));
    }
    some.truncate(n);
}

/// How far away the nearest point of a box is, but at least 0.3 m. `to`: the way to its middle.
fn nearest(to: V3, half: V3) -> f32 {
    let out = [0, 1, 2].map(|k| (to[k].abs() - half[k]).max(0.));
    dot(out, out).sqrt().max(0.3)
}

/// Which triangles are in the picture, and how finely each has to be cut there. That is found out one by one, as it spares the
/// graphics card seven of eight: those that look away, those beside the picture, and all the cuts that a triangle far away got
/// because of a near one. It holds until the eye has moved or turned a little. What is near has to be looked at far more often
/// than the rest, and is only a small part of all: so there are two halves.
pub struct Picture {
    /// Where the eye was when all was looked at. What is nearer to that point than `reach` belongs to the first half, and `near`
    /// are the rocks that have any of it.
    from: V3,
    reach: f32,
    near: Vec<usize>,
    pub halves: [Half; 2],
}

#[derive(Default)]
pub struct Half {
    /// For which picture it is, how much of the view a pixel takes there, and how many meters the eye may move from there.
    seen: Option<(Gaze, f32, f32)>,
    /// What is on its lists is at least so far away.
    nearest: f32,
    /// One for each `Draw::code`.
    pub lists: [Lists; CODES],
}

/// A part that is in the picture: how far away it is, what kind of rock it belongs to, where the eye is for that, and how the
/// shader finds that place (`Rock::moved`). And its `Draw::code`.
struct Seen<'a> {
    far: f32,
    kind: usize,
    eye: V3,
    bits: u32,
    code: usize,
    form: &'a Form,
    part: &'a Part,
}

impl Half {
    /// Whether it will still do for this picture.
    fn holds(&self, gaze: &Gaze, pixel: f32) -> bool {
        self.seen.is_some_and(|(before, size, most)| {
            let off = |a: V3, b: V3| dot(less(a, b), less(a, b)).sqrt();
            off(before.eye, gaze.eye) < most
                && gaze.planes.iter().zip(before.planes).all(|(a, b)| off(*a, b) < TURNED)
                && (pixel / size - 1.).abs() < 0.02
        })
    }

    /// Puts all triangles of these parts on its lists that may be seen before the eye has moved by `most` meters.
    fn fill(&mut self, parts: &[Seen], gaze: Gaze, pixel: f32, most: f32) {
        self.nearest = FAR;
        self.lists.iter_mut().for_each(Lists::clear);
        let mut some = vec![];
        for Seen { far: at_least, kind, eye, bits, code, form, part } in parts {
            let lists = self.lists[*code].page(form.room.page);
            let balls = part.balls(*eye);
            facing(&form.balls[part.first as usize..][..part.count as usize], &balls, most, &mut some);
            let first = form.room.first + part.first;
            let small = |ball: f32, far: f32| *kind >= NEAR || 2. * ball <= (far - ball) * pixel * PIXELS;
            // of most of them all is in the picture, and none has to be cut
            let to = less(part.middle, *eye);
            let inside = |n: &V3| (0..3).map(|k| n[k] * to[k] - n[k].abs() * part.half[k]).sum::<f32>() > 0.;
            let (inside, uncut) = (gaze.planes.iter().all(inside), small(part.ball, *at_least));
            if inside && uncut {
                self.nearest = self.nearest.min(*at_least);
                lists[0].extend(some.iter().map(|i| (first + i) << 12 | bits));
                continue;
            }
            for i in &some {
                let number = part.first + i;
                let ball = &form.balls[number as usize];
                let (to, radius) = (balls.to(ball), balls.radius(ball));
                let away = dot(to, to).sqrt();
                let more = radius + ball.chips() + TURNED * away + most.max(MOVED * away);
                if !inside && gaze.planes.iter().any(|n| dot(to, *n) < -more) {
                    continue;
                }
                self.nearest = self.nearest.min((away - radius).max(*at_least));
                if uncut || small(radius, away) {
                    lists[0].push((first + i) << 12 | bits);
                    continue;
                }
                let (cuts, what) = cut(first + i, &form.points.of(number), ball.hidden(), |p, q| {
                    // the point of that side which is nearest
                    let (p, way) = (less(p, *eye), less(q, p));
                    let long = dot(way, way);
                    let k = (-dot(p, way) / long.max(1e-9)).clamp(0., 1.);
                    let at = [0, 1, 2].map(|i| p[i] + way[i] * k);
                    long / dot(at, at).max(0.09) / (pixel * PIXELS).powi(2)
                });
                lists[cuts].push(what);
            }
        }
        self.seen = Some((gaze, pixel, most.min(MOVED * self.nearest)));
    }
}

impl Default for Picture {
    fn default() -> Self {
        Self { from: [0.; 3], reach: 0., near: vec![], halves: Default::default() }
    }
}

impl Picture {
    pub fn holds(&self, gaze: &Gaze, pixel: f32) -> bool {
        self.halves.iter().all(|h| h.holds(gaze, pixel))
    }

    /// All has to be looked at anew.
    pub fn forget(&mut self) {
        self.halves.iter_mut().for_each(|h| h.seen = None);
    }

    /// Closer to the eye than this nothing of it is in the picture.
    pub fn clear(&self) -> f32 {
        self.halves.iter().map(|h| h.nearest).fold(FAR, f32::min) * (1. - MOVED)
    }

    /// Looks at all, or if that will do only at what is near. Returns which halves are new.
    pub fn look(&mut self, crowd: &Crowd, changes: &[Option<Change>; CHANGES], gaze: Gaze, pixel: f32) -> [bool; 2] {
        let all = !self.halves[1].holds(&gaze, pixel);
        let off = |r: &Rock| {
            let (middle, half) = middle(r.from, r.to);
            r.shows.map_or(FAR, |_| nearest(less(middle, gaze.eye), half))
        };
        if all {
            let far: Vec<f32> = crowd.rocks.iter().map(off).collect();
            self.from = gaze.eye;
            self.reach = (TIMES * far.iter().copied().fold(FAR, f32::min)).max(AROUND);
            self.near.clear();
            self.near.extend((0..far.len()).filter(|i| far[*i] < self.reach));
        }
        let (from, reach) = (self.from, self.reach);
        // nothing is closer than this, whether it is in the picture or not
        let first = self.near.iter().map(|i| off(&crowd.rocks[*i])).fold((1. - MOVED) * reach, f32::min);
        let most = [first.max(AROUND), reach].map(|far| MOVED * far);

        // whether a box, or more than that, reaches into the picture, or will before the eye has moved as far as it may
        let seen = |to: V3, half: V3, more: f32| {
            let far = dot(to, to).sqrt();
            let more = more + TURNED * (far + dot(half, half).sqrt()) + MOVED * far.max(AROUND);
            let edge = |n: &V3| (0..3).map(|k| n[k] * to[k] + n[k].abs() * half[k]).sum::<f32>();
            gaze.planes.iter().all(|n| edge(n) > -more)
        };
        let mut parts: [Vec<Seen>; 2] = Default::default();
        let mut find = |i: usize| {
            let r = &crowd.rocks[i];
            let (middle, half) = middle(r.from, r.to);
            let Some(kind) = r.shows.filter(|_| seen(less(middle, gaze.eye), half, 1.)) else { return };
            // what shows, and what goes
            let k = changes.iter().position(|c| c.is_some_and(|c| c.rock == i));
            let old = k.and_then(|k| Some((2 * k + 2, changes[k]?.from)));
            for (code, kind) in [Some((k.map_or(0, |k| 2 * k + 1), kind)), old].into_iter().flatten() {
                let Some((_, form)) = r.of(kind) else { continue };
                // it stays where it was made, and the eye goes there
                let (moved, bits) = r.moved(kind, crowd.side);
                let (eye, from) = (less(gaze.eye, moved), less(from, moved));
                for part in &form.parts {
                    let half = usize::from(nearest(less(part.middle, from), part.half) >= reach);
                    if half == 1 && !all {
                        continue;
                    }
                    let to = less(part.middle, eye);
                    let far = nearest(to, part.half);
                    // small stones are gone from some distance on, and those smaller than two pixels only flicker
                    let there = far <= part.gone + most[half] && part.largest * 1.1 > 1.2 * far * pixel;
                    if there && seen(to, part.half, 0.1 * part.largest) {
                        parts[half].push(Seen { far, kind, eye, bits, code, form, part });
                    }
                }
            }
        };
        if all {
            (0..crowd.rocks.len()).for_each(find);
        } else {
            self.near.iter().for_each(|i| find(*i));
        }
        let many = if all { 2 } else { 1 };
        for ((half, mut parts), most) in self.halves.iter_mut().zip(parts).zip(most).take(many) {
            // what stands in front hides the rest, if it comes first
            parts.sort_unstable_by(|a, b| a.far.total_cmp(&b.far));
            half.fill(&parts, gaze, pixel, most);
        }
        [true, all]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crowd::{finish, Broken};
    use crate::places::{Which, PLACES};
    use crate::pool::Room;
    use crate::scene::load;
    use crate::work::{now, Work};
    use std::collections::HashSet;
    use std::rc::Rc;

    /// Whoever walks among rocks sees all of them, also where the lists are still those of a few steps before.
    #[test]
    fn nothing_is_missed() {
        use crate::lens::Lens;
        let place = PLACES.iter().find(|p| p.land == Which::Rocks).expect("rocks");
        let land = load(place.land);
        let mut crowd = now(Crowd::new(&land, place.at, &mut Work::default()));
        let jobs = crowd.jobs();
        let bodies = finish(jobs.iter().map(|j| crowd.begin(*j, &land)).collect());
        let (mut page, mut first) = (0, 0);
        for (job, body) in jobs.into_iter().zip(bodies) {
            let count = body.triangles.len() as u32;
            if first + count > 1 << 20 {
                (page, first) = (page + 1, 0);
            }
            crowd.give_all(job, body, Room { page, first, count });
            first += count;
        }
        for r in &mut crowd.rocks {
            r.shows = r.best;
        }
        let (size, view) = ([1080., 2400.], 60f32);
        let pixel = view.to_radians() / size[1];
        let ground = land.height(place.at[0], place.at[1]);
        let (mut picture, mut on) = (Picture::default(), HashSet::new());
        let (mut looked, mut checked) = ([0; 2], 0);
        for i in 0..200 {
            // round a circle, up and down, and looking around
            let t = i as f32 * 0.002;
            let (s, c) = (t * 1.3).sin_cos();
            let eye = [60. * s, 60. * c, ground + 16. + 8. * (9. * t).sin()].map(f64::from);
            let lens = Lens::new(eye, 90. * t, 20. * (9. * t).sin() - 10., view, size);
            let gaze = Gaze { eye: lens.eye, planes: lens.planes() };
            if !picture.holds(&gaze, pixel) {
                for (sum, new) in looked.iter_mut().zip(picture.look(&crowd, &[None; CHANGES], gaze, pixel)) {
                    *sum += usize::from(new);
                }
                on.clear();
                for (page, lists) in picture.halves.iter().flat_map(|h| h.lists[0].0.iter().enumerate()) {
                    for (cuts, list) in lists.iter().enumerate() {
                        let before = on.len();
                        let rest = |what: &u32| if cuts == 0 { what & 0xfff } else { 0 };
                        on.extend(list.iter().map(|what| (page, what >> 12, rest(what))));
                        assert_eq!(on.len(), before + list.len(), "some are there twice");
                    }
                }
            }
            for r in &crowd.rocks {
                let Some((kind, form)) = r.shows.and_then(|kind| r.of(kind)) else { continue };
                let (moved, bits) = r.moved(*kind, crowd.side);
                let eye = less(gaze.eye, moved);
                let inside = |p: V3| gaze.planes.iter().all(|n| dot(less(p, eye), *n) > 0.);
                for part in &form.parts {
                    let balls = part.balls(eye);
                    for number in part.first..part.first + part.count {
                        let ball = &form.balls[number as usize];
                        let to = balls.to(ball);
                        let far = dot(to, to).sqrt();
                        let small = part.largest < 1.3 * far * pixel || far > 0.95 * part.gone;
                        if small || dot(to, ball.face()) > 0. {
                            continue;
                        }
                        let corners = (*kind < NEAR).then(|| form.points.of(number));
                        if corners.is_some_and(|c| c.into_iter().any(inside))
                            || inside([0, 1, 2].map(|k| eye[k] + to[k]))
                        {
                            checked += 1;
                            let there = on.contains(&(form.room.page, form.room.first + number, bits));
                            assert!(there, "picture {i}: one of kind {kind}, {far} m away");
                        }
                    }
                }
            }
        }
        println!("{looked:?} looks at 200 pictures, {} triangles in each", checked / 200);
        assert!(looked[1] < looked[0] && looked[0] < 150, "{looked:?}");
    }

    /// How long it takes to find out what is in the picture, for somebody who flies between walls with a large phone.
    #[test]
    #[ignore = "only tells numbers"]
    fn how_busy() {
        use crate::flights::Plan;
        use crate::relief::Relief;
        use crate::sites::{self, What};
        use crate::track::Kind as Sort;
        const SIZE: [f32; 2] = [1080., 2400.];
        for (which, what, sort) in [(Which::Rocks, What::Ridge, Sort::Pass), (Which::Star, What::Ridge, Sort::Wall)] {
            let mut land = load(which);
            let site = now(sites::find(what, &land, &mut Work::default()))[0];
            let mut broken = now(Broken::new(&land, site.flat, &mut Work::default()));
            land.rocks = broken.tops();
            let relief = Rc::new(now(Relief::new(&land, site.at, &mut Work::default())));
            let plan = Plan::new(land.bare(), relief, site, sort, [0.; 3], (15., [9., 20.]), 3, (30, f32::MAX));
            let plan = now(plan).expect("there is a way");
            let way = |t: f32| plan.gaze(t, site.flat, SIZE);
            now(broken.ahead(&land, (0..20).map(|t| way(t as f32)), &mut Work::default()));
            let Broken { mut crowd, bodies, .. } = broken;
            let mut first = 0;
            for (job, body) in bodies {
                let count = body.triangles.len() as u32;
                crowd.give_all(job, body, Room { page: 0, first, count });
                first += count;
            }
            let mut picture = Picture::default();
            let mut took: [Vec<f32>; 2] = Default::default();
            // between two pictures others need the memory that is close to the processor
            let mut others = vec![0u64; 1 << 23];
            let mut sums = [0; 2];
            for i in 0..600 {
                let gaze = way(i as f32 / 30.);
                others.iter_mut().for_each(|n| *n += i);
                let start = std::time::Instant::now();
                crowd.judge(gaze.eye);
                took[0].push(start.elapsed().as_secs_f32() * 1000.);
                for r in &mut crowd.rocks {
                    r.shows = r.best;
                }
                let start = std::time::Instant::now();
                picture.look(&crowd, &[None; CHANGES], gaze, plan.track.at(0.).view.to_radians() / SIZE[1]);
                took[1].push(start.elapsed().as_secs_f32() * 1000.);
                for (cuts, list) in picture.halves.iter().flat_map(|h| h.lists[0].0[0].iter().enumerate()) {
                    sums[0] += list.len();
                    sums[1] += list.len() * CUTS[cuts].pow(2);
                }
            }
            println!(
                "{which:?}: {} rocks, {first} triangles, in the picture {:?}",
                crowd.rocks.len(),
                sums.map(|s| s / 600)
            );
            for (what, mut t) in ["judge", "look"].into_iter().zip(took) {
                t.sort_by(f32::total_cmp);
                let mean = t.iter().sum::<f32>() / t.len() as f32;
                println!(
                    "  {what}: {mean:.2} ms, 99 of 100 {:.2}, at most {:.2}",
                    t[t.len() * 99 / 100],
                    t[t.len() - 1]
                );
            }
        }
    }
}
