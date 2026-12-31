//! Ways along the edge of the tableland (`walls.rs`), where one kind of land goes over into the next: up the sand and through a
//! gap between two walls, along one of them, from the sand up over the top, and from bare ground into the dunes.

use crate::plume::Chance;
use crate::track::{
    ahead, ahead_exactly, between, cruise, eased, far, mix, side, soft, Along, Chart, Draft, Glance, Keeps, Kind,
    Point, Track, Window, EVERY,
};
use crate::work::Work;

/// Where such a way may begin, what it goes through, or what it goes round.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Spot {
    pub at: [f32; 2],
    /// Which way one goes there, in degrees, and on which side the wall is: 1 to the left, -1 to the right.
    pub to: f32,
    pub hand: f32,
    /// How far a rock that stands alone reaches from its middle, where its foot is, and how tall it is.
    pub wide: f32,
    pub foot: f32,
    pub tall: f32,
    pub worth: f32,
}

/// So far from the middle of a site they are looked for, in meters, and in which steps.
const REACH: f32 = 230.;
const STEP: f32 = 6.;
/// Lower rock is no wall.
const WALL: f32 = 9.;
/// From one point of a way between walls to the next, in meters.
const ON: f32 = 4.;

fn sat(v: f32) -> f32 {
    v.clamp(0., 1.)
}

/// All spots that suit a kind of way, the best first.
pub(crate) async fn spots(kind: Kind, chart: &Chart<'_>, about: [f32; 2], work: &mut Work) -> Vec<Spot> {
    let judge: fn(&Chart, [f32; 2]) -> Vec<Spot> = match kind {
        Kind::Pass => gaps,
        Kind::Wall => faces,
        Kind::Rise => feet,
        Kind::Border => borders,
        Kind::Across => tops,
        Kind::Round => return alone(chart, about, work).await,
        _ => return vec![],
    };
    let mut all = vec![];
    let n = (REACH / STEP) as i32;
    for (x, y) in (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))) {
        work.step(24).await;
        all.extend(judge(chart, [about[0] + x as f32 * STEP, about[1] + y as f32 * STEP]));
    }
    all.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    let mut out: Vec<Spot> = vec![];
    for s in all {
        let like = |o: &Spot| far(o.at, s.at) < 24. && ((o.to - s.to + 540.).rem_euclid(360.) - 180.).abs() < 50.;
        if out.len() < 24 && !out.iter().any(like) {
            out.push(s);
        }
    }
    out
}

/// A few of them, as chance will have it, but good ones more often. If one could always take the best, all flights of a kind
/// would go to the same.
pub(crate) fn some(mut spots: Vec<Spot>, c: &mut Chance) -> Vec<Spot> {
    const SOME: usize = 3;
    let mut out = vec![];
    while out.len() < SOME && !spots.is_empty() {
        out.push(spots.remove((c.next().powf(1.6) * spots.len() as f32) as usize));
    }
    out
}

/// Any of them.
pub(crate) fn pick(spots: &[Spot], c: &mut Chance) -> Option<Spot> {
    spots.get((c.next() * spots.len() as f32) as usize).copied()
}

/// How far it is to the next wall in this direction, up to so many meters, and how high that is.
fn wall_at(chart: &Chart, p: [f32; 2], to: f32, most: f32) -> Option<(f32, f32)> {
    let rock = |far: f32| chart.relief.rock(ahead(p, to, far));
    let first = (1..=(most / 2.) as i32).map(|k| k as f32 * 2.).find(|far| rock(*far) > 5.)?;
    Some((first, (0..7).map(|k| rock(first + 2. * k as f32)).fold(0., f32::max)))
}

/// How far one could look from there, a little above the sand, and up to where.
fn sight(chart: &Chart, p: [f32; 2], to: f32, eye: f32) -> f32 {
    let mut far = 8.;
    while far < 900. && chart.floor(ahead(p, to, far)) < eye + 0.02 * far {
        far *= 1.2;
    }
    far
}

/// A gap between two walls, through which one sees the open land.
fn gaps(chart: &Chart, p: [f32; 2]) -> Vec<Spot> {
    if !(4. ..20.).contains(&chart.relief.gap(p)) {
        return vec![];
    }
    // the walls stand closest to each other across the way
    let across = |k: i32| {
        let to = k as f32 * 15.;
        let [left, right] = [90., -90.].map(|by| wall_at(chart, p, to + by, 34.));
        let (left, right) = (left?, right?);
        ((left.0 - right.0).abs() < 9.).then_some((left.0 + right.0, left.1.min(right.1), to))
    };
    let Some((wide, high, to)) = (0..12).filter_map(across).min_by(|a, b| a.0.total_cmp(&b.0)) else {
        return vec![];
    };
    if wide < 9. || high < WALL {
        return vec![];
    }
    let ends = [0., 180.].map(|by| {
        let line = follow(chart, p, to + by, 190.);
        let far = (line.len() - 1) as f32 * ON;
        // from where the sand is highest one looks out
        let top = line[saddle(chart, &line, 0)];
        let here = chart.high(top);
        let sees = [-7., 0., 7.].map(|turn| sight(chart, top, to + by + turn, here + 3.)).iter().sum::<f32>() / 3.;
        let deep = [60f32, 110., 180.].map(|d| chart.high(ahead(top, to + by, d))).iter().sum::<f32>() / 3.;
        (far, sees, here - deep)
    });
    let one = |k: usize| {
        let ((before, _, _), (after, sees, falls)) = (ends[1 - k], ends[k]);
        let worth = sat((high - 6.) / 20.)
            + 0.6 * sat((44. - wide) / 26.)
            + 1.1 * sat((sees / 70.).ln() / 2.2)
            + 1.2 * (falls / 12.).clamp(-1., 1.)
            - 2. * sat((80. - before) / 30.)
            - 2. * sat((110. - after) / 30.);
        Spot { at: p, to: to + 180. * k as f32, worth, ..Spot::default() }
    };
    (0..2).map(one).filter(|s| s.worth > 0.9).collect()
}

/// Where the sand between the walls is highest: near this point of a line.
fn saddle(chart: &Chart, line: &[[f32; 2]], near: usize) -> usize {
    let some = near.saturating_sub(12)..(near + 13).min(line.len());
    let between = some.filter(|k| *k == near || chart.relief.gap(line[*k]) < 20.);
    between.max_by(|a, b| chart.high(line[*a]).total_cmp(&chart.high(line[*b]))).unwrap_or(near)
}

/// A way that goes on from there between the rocks, as far as it can.
fn follow(chart: &Chart, from: [f32; 2], to: f32, long: f32) -> Vec<[f32; 2]> {
    let (mut at, mut to) = (from, to);
    let mut all = vec![at];
    for _ in 0..(long / ON) as usize {
        let good = |turn: f32| {
            let near = chart.relief.gap(ahead(at, to + turn, 9.)).min(13.);
            let next = chart.relief.gap(ahead(at, to + 1.5 * turn, 24.)).min(20.);
            near + 0.6 * next - 0.004 * turn * turn
        };
        let turn = [-24f32, -16., -8., 0., 8., 16., 24.].map(|t| (good(t), t));
        to += 0.45 * turn.iter().fold((f32::MIN, 0.), |a, b| if b.0 > a.0 { *b } else { a }).1;
        let next = ahead(at, to, ON);
        let climbs = (chart.high(next) - chart.high(at)).abs() > 0.62 * ON;
        if chart.relief.gap(next) < 3.2 || climbs {
            break;
        }
        at = next;
        all.push(at);
    }
    all
}

/// Beside a wall, on the way along it.
fn faces(chart: &Chart, p: [f32; 2]) -> Vec<Spot> {
    if !(8. ..15.).contains(&chart.relief.gap(p)) {
        return vec![];
    }
    let one = |hand: f32| {
        let spot = |to, worth| Spot { at: p, to, hand, worth, ..Spot::default() };
        let first = aside(chart, p, hand)?;
        let (line, high) = beside(chart, spot(first, 0.), 180.);
        let long = (line.len() - 1) as f32 * ON;
        let worth = 1.2 * sat((long - 60.) / 110.) + sat((high - 6.) / 22.);
        (long > 90. && high > WALL).then_some(spot(first, worth))
    };
    [-1., 1.].into_iter().filter_map(one).collect()
}

/// Which way leads along the next wall, if that is to the left (1) or to the right (-1). Nothing: there is none, or two.
fn aside(chart: &Chart, p: [f32; 2], hand: f32) -> Option<f32> {
    let [x, y] = chart.relief.away(p);
    (x.hypot(y) > 0.45).then(|| y.atan2(x).to_degrees() + 90. * hand)
}

/// A way along a wall, always as far from it as at first, and how high that is on the whole.
fn beside(chart: &Chart, from: Spot, long: f32) -> (Vec<[f32; 2]>, f32) {
    let (mut at, mut to) = (from.at, from.to);
    let keep = chart.relief.gap(at);
    let (mut all, mut sum, mut bare) = (vec![at], 0., 0);
    for _ in 0..(long / ON) as usize {
        let gap = chart.relief.gap(at);
        // toward the wall if it goes back, and away from it if it comes near
        let wants = aside(chart, at, from.hand).map_or(to, |a| a + from.hand * ((gap - keep) * 5.).clamp(-45., 45.));
        to += (((wants - to + 540.).rem_euclid(360.) - 180.) * 0.45).clamp(-22., 22.);
        let next = ahead(at, to, ON);
        let high = wall_at(chart, next, to + 90. * from.hand, keep + 16.).map_or(0., |w| w.1);
        bare = if high < WALL { bare + 1 } else { 0 };
        let climbs = (chart.high(next) - chart.high(at)).abs() > 0.62 * ON;
        if chart.relief.gap(next) < 3.2 || bare > 7 || climbs {
            break;
        }
        at = next;
        all.push(at);
        sum += high;
    }
    let many = (all.len() - 1).max(1) as f32;
    (all, sum / many)
}

/// The foot of a wall with sand before it, on which one could come up to it.
fn feet(chart: &Chart, p: [f32; 2]) -> Vec<Spot> {
    if !(1. ..9.).contains(&chart.relief.gap(p)) {
        return vec![];
    }
    let [x, y] = chart.relief.away(p);
    if x.hypot(y) < 0.6 {
        return vec![];
    }
    let to = (-y).atan2(-x).to_degrees();
    let Some((_, high)) = wall_at(chart, p, to, 20.) else { return vec![] };
    if high < 1.4 * WALL {
        return vec![];
    }
    let one = |turn: f32| {
        let to = to + turn;
        // nothing but sand on the way there
        let free = (1..=12).map(|k| chart.relief.rock(ahead(p, to + 180., k as f32 * 15.)));
        let before = 1. - free.filter(|r| *r > 3.).count() as f32 / 2.;
        // and behind it one looks out again
        let top = (1..=8).map(|k| chart.floor(ahead(p, to, k as f32 * 6.))).fold(f32::MIN, f32::max);
        let open = (4..=16).map(|k| top + 4. - chart.floor(ahead(p, to, k as f32 * 20.)));
        let deep = open.map(|d| d.clamp(-10., 30.)).sum::<f32>() / 13.;
        let sees = sight(chart, ahead(p, to, 24.), to, top + 7.);
        let worth = sat((high - 10.) / 24.) + 1.2 * before + sat(deep / 20.) + 0.7 * sat((sees / 90.).ln() / 2.);
        Spot { at: p, to, worth, ..Spot::default() }
    };
    [-24., 0., 24.].map(one).into_iter().filter(|s| s.worth > 1.6).collect()
}

/// Where bare ground ends and sand begins.
fn borders(chart: &Chart, p: [f32; 2]) -> Vec<Spot> {
    let bare = |q: [f32; 2]| chart.land.levels[0].bare(q);
    if !(0.15..0.85).contains(&bare(p)) {
        return vec![];
    }
    let one = |k: i32| {
        let to = k as f32 * 30.;
        let share = |from: i32, by: f32| {
            let some = (from..from + 6).map(|k| ahead(p, to + by, k as f32 * 20.));
            some.map(|q| bare(q) - if chart.relief.rock(q) > 4. { 0.6 } else { 0. }).sum::<f32>() / 6.
        };
        // stones on one side, and dunes that rise on the other
        let (stony, sandy) = (share(1, 180.), share(2, 0.));
        let high = (3..12).map(|k| chart.high(ahead(p, to, k as f32 * 20.)) - chart.high(p));
        let rises = high.fold(0., f32::max);
        let worth = 2. * (stony - sandy.max(0.)) + 0.8 * sat(rises / 9.) + sandy.min(0.) * 2.;
        Spot { at: p, to, worth, ..Spot::default() }
    };
    (0..12).map(one).filter(|s| s.worth > 0.7).collect()
}

/// The top of a wall.
fn tops(chart: &Chart, p: [f32; 2]) -> Vec<Spot> {
    let high = chart.relief.rock(p);
    let spot = Spot { at: p, worth: high, ..Spot::default() };
    if high > WALL {
        vec![spot]
    } else {
        vec![]
    }
}

/// Rocks and towers that stand alone, so that one can get round them.
async fn alone(chart: &Chart<'_>, about: [f32; 2], work: &mut Work) -> Vec<Spot> {
    let side = chart.land.levels[0].side();
    let mut all = vec![];
    for o in chart.land.outcrops.iter() {
        work.step(2).await;
        // where it is near the site, as the land goes round
        let at = [0, 1].map(|k| o.at[k] + ((about[k] - o.at[k]) / side).round() * side);
        let reach = o.mesa.map_or(o.half[0].max(o.half[1]), |m| m.reach());
        if far(at, about) > REACH || reach > 80. {
            continue;
        }
        // as it is drawn
        let last =
            |to: f32| (0..=24).map(|k| reach * k as f32 / 24.).rfind(|r| chart.relief.rock(ahead(at, to, *r)) > 2.);
        let wide = (0..24).filter_map(|k| last(k as f32 * 15.)).fold(0., f32::max);
        if !(2. ..48.).contains(&wide) {
            continue;
        }
        let round = |k: usize, by: f32| ahead(at, k as f32 * 15., wide + by);
        let foot = (0..24).map(|k| chart.high(round(k, 4.))).sum::<f32>() / 24.;
        let tall = (0..25).map(|k| ahead(at, k as f32 * 45., 0.12 * wide * (k / 8) as f32));
        let tall = tall.map(|p| chart.floor(p)).fold(f32::MIN, f32::max) - foot;
        let free = |by: f32| (0..24).filter(|k| chart.relief.rock(round(*k, by)) < 2.).count() as f32 / 24.;
        let free = 0.5 * (free(0.5 * tall.max(8.)) + free(tall.max(8.)));
        // like a tower, or at least as large as a house
        let much = if o.mesa.is_some() { sat((tall - 9.) / 24.) } else { sat((tall - 2.) / 9.) };
        let slim = sat(tall / wide / 1.6);
        let worth = 1.3 * much + 0.8 * slim + 1.2 * (free - 1.);
        if much > 0. && free > 0.55 {
            all.push(Spot { at, wide, foot, tall, worth, ..Spot::default() });
        }
    }
    all.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    all.truncate(8);
    all
}

/// How one goes along a line that is so long, slower at one point of it: where one is at each time. `at`: that point, and when
/// one is there; `slow`: so many meters a second there; `fast`: so many times as fast far from it.
fn paced(line: f32, at: f32, heart: f32, long: f32, slow: f32, fast: f32) -> Option<Vec<f32>> {
    let n = (long / EVERY) as usize + 4;
    let i = (heart / EVERY) as usize;
    // it has to do with what there is
    let one = |haste: f32| {
        let speed = |s: f32| haste * slow * (1. + (fast - 1.) * soft((s - at).abs() / 110.));
        let mut all = vec![at; n];
        for k in (0..i).rev() {
            all[k] = all[k + 1] - speed(all[k + 1]) * EVERY;
        }
        for k in i + 1..n {
            all[k] = all[k - 1] + speed(all[k - 1]) * EVERY;
        }
        all
    };
    [1., 0.88, 0.76, 0.65, 0.55, 0.47].map(one).into_iter().find(|all| all[0] > 2. && all[n - 1] < line - 3.)
}

/// Up the sand and through a gap, and out over the land behind.
pub(crate) fn pass(chart: &Chart, spot: Spot, c: &mut Chance) -> Option<Draft> {
    let mut line = follow(chart, spot.at, spot.to + 180., 230.);
    let before = line.len() - 1;
    line.reverse();
    line.extend(&follow(chart, spot.at, spot.to, 300.)[1..]);
    let before = saddle(chart, &line, before);
    let line = Along::new(eased(&line, 5));
    let long = between(c, 42., 50.);
    let heart = long * between(c, 0.40, 0.55);
    let (slow, fast) = (between(c, 3.6, 4.8), between(c, 1.5, 1.9));
    let on = paced(line.long(), line.until[before], heart, long, slow, fast)?;
    let (low, first) = (between(c, 2.2, 3.4), between(c, 3.4, 5.5));
    let points = on.iter().enumerate().map(|(i, s)| {
        let after = i as f32 * EVERY - heart;
        Point {
            at: line.at(*s).map(f64::from),
            height: 0.,
            up: mix(first, low, soft((after + 13.) / 12.)),
            to: line.to(*s + 9.),
            pitch: mix(0., -7., soft((after + 2.) / 13.)),
            view: 60.,
        }
    });
    let points = one_way_round(points.collect());
    Some(Draft { points, aim: None, keeps: Keeps::UpUntil { calm: 2., then: heart + 2. }, heart })
}

/// Along a wall, which stays on one side.
pub(crate) fn wall(chart: &Chart, spot: Spot, c: &mut Chance) -> Option<Draft> {
    let mut line = beside(chart, Spot { to: spot.to + 180., hand: -spot.hand, ..spot }, between(c, 30., 120.)).0;
    line.reverse();
    line.extend(&beside(chart, spot, 230.).0[1..]);
    let line = Along::new(eased(&line, 5));
    let long = between(c, 40., 48.);
    let fast = ((line.long() - 14.) / long).min(between(c, 3.4, 5.));
    if fast < 2.2 {
        return None;
    }
    let low = between(c, 1.7, 3.4);
    // how far one turns toward the wall
    let (look, swing) = (between(c, 12., 26.), between(c, 0., 7.) * side(c));
    let up = between(c, -1., 5.);
    let n = (long / EVERY) as usize + 4;
    let points = (0..n).map(|i| {
        let t = i as f32 * EVERY;
        let s = 3. + fast * t;
        let turn = (t / long * std::f32::consts::TAU).sin();
        Point {
            at: line.at(s).map(f64::from),
            height: 0.,
            up: low * (1. + 0.2 * turn),
            to: line.to(s + 8.) + spot.hand * look + swing * turn,
            pitch: up,
            view: 60.,
        }
    });
    let points = one_way_round(points.collect());
    Some(Draft { points, aim: None, keeps: Keeps::Up { calm: 2., sink: 1.5 }, heart: long * 0.4 })
}

/// Low over the sand toward a wall, up before it, and over its top. Behind that the land lies far below.
pub(crate) fn rise(spot: Spot, c: &mut Chance) -> Option<Draft> {
    let to = spot.to + between(c, -10., 10.);
    let long = between(c, 44., 52.);
    let heart = long * between(c, 0.46, 0.58);
    let (slow, fast) = (between(c, 4.4, 5.4), between(c, 1.3, 1.7));
    let on = paced(1e4, 5e3, heart, long, slow, fast)?;
    let (low, high) = (between(c, 2.4, 4.), between(c, 6., 10.));
    let look = side(c) * between(c, 0., 9.);
    let points = on.iter().enumerate().map(|(i, s)| {
        let after = i as f32 * EVERY - heart;
        // one looks up to it, then down on it, and then out
        let down = soft((after + 13.) / 12.);
        let out = soft((after - 5.) / 10.);
        Point {
            at: ahead_exactly(spot.at.map(f64::from), to, s - 5e3),
            height: 0.,
            up: mix(low, high, soft((after + 9.) / 8.)),
            to: to + look * (1. - soft((after + 16.) / 20.)),
            pitch: mix(mix(3., -13., down), -8., out),
            view: 60.,
        }
    });
    let points = points.collect();
    let climb = between(c, 3.4, 4.8);
    Some(Draft { points, aim: None, keeps: Keeps::Climb { climb, sink: 0.5 }, heart: heart - 6. })
}

/// Over the edge of bare ground, straight on and at one height, as a small airplane goes.
pub(crate) fn border(chart: &Chart, spot: Spot, window: Window, c: &mut Chance) -> Draft {
    // into the dunes, or out of them
    let to = spot.to + if c.next() < 0.6 { 0. } else { 180. } + between(c, -20., 20.);
    let over = between(c, 8., 24.);
    let aside = side(c) * if window == Window::Side { between(c, 35., 62.) } else { between(c, 0., 16.) };
    let long = between(c, 34., 44.);
    let heart = long * between(c, 0.38, 0.55);
    let (mut fast, mut from) = (10., spot.at);
    for _ in 0..3 {
        from = ahead(spot.at, to, -fast * heart);
        let ground = (0..=24).map(|k| chart.floor(ahead(from, to, fast * long * k as f32 / 24.)));
        let (most, sum) = ground.fold((f32::MIN, 0.), |(most, sum), h| (most.max(h), sum + h));
        fast = cruise(most + over - sum / 25., over);
    }
    let (swing, pitch) = (side(c) * between(c, 0., 8.), -between(c, 9., 16.));
    let n = (long / EVERY) as usize + 4;
    let points = (0..n).map(|i| {
        let t = i as f32 * EVERY;
        let at = ahead_exactly(from.map(f64::from), to, fast * t);
        Point { at, height: 0., up: over, to: to + aside + swing * (t / long - 0.5), pitch, view: 60. }
    });
    Draft { points: points.collect(), aim: None, keeps: Keeps::Level, heart }
}

/// Turns the same way round from one point to the next, so that nothing between them looks back.
fn one_way_round(mut points: Vec<Point>) -> Vec<Point> {
    for i in 1..points.len() {
        let by = ((points[i].to - points[i - 1].to) / 360.).round() * 360.;
        points[i].to -= by;
    }
    points
}

/// How far a way misses what its kind is for, 0 if it does not: whether there is a wall when there should be one, and whether
/// the land opens up behind it.
pub(crate) fn misses(t: &Track, chart: &Chart) -> f32 {
    use Kind::*;
    let Some(kind @ (Round | Pass | Wall | Rise | Border | Across)) = t.kind else { return 0. };
    let many = (t.long() / 2.) as usize;
    let seen: Vec<(f32, Point, Glance)> = (0..many)
        .map(|k| {
            let time = (k as f32 + 0.5) * 2.;
            let p = t.at(time);
            (time - t.heart, p, chart.glance(&p))
        })
        .collect();
    let mean = |from: f32, to: f32, what: &dyn Fn(&Glance) -> f32| {
        let some = seen.iter().filter(|s| (from..to).contains(&s.0));
        let (sum, all) = some.fold((0., 0.), |(sum, all), s| (sum + what(&s.2), all + 1.));
        sum / f32::max(all, 1.)
    };
    // how much higher it is than it should be, against that
    let high = |from: f32, to: f32, than: f32| {
        let some = seen.iter().filter(|s| (from..to).contains(&s.0));
        let (sum, all) = some.fold((0., 0.), |(sum, all), s| (sum + (s.1.up / than - 1.).max(0.), all + 1.));
        sum / f32::max(all, 1.)
    };
    let rock = |g: &Glance| g.rock;
    let open = |g: &Glance| g.dunes + g.bare + 0.5 * g.sand;
    let close = seen.iter().map(|s| (6. - s.2.close).max(0.) / 6.).sum::<f32>() / many as f32;
    let less = |v: f32, than: f32| (than - v).max(0.);
    let bad = match kind {
        // it is always there, but never all there is, and one looks up to it
        Round => {
            let least = seen.iter().map(|s| s.2.rock).fold(1., f32::min);
            let over = seen.iter().filter(|s| chart.relief.rock(s.1.spot()) > 3.).count() as f32 / many as f32;
            less(least, 0.12) * 5.
                + less(0.55, mean(-99., 99., &rock)) * 2.5
                + less(mean(-99., 99., &open), 0.2) * 2.
                + 0.5 * over
        }
        // walls to both sides, and then none
        Pass => {
            less(mean(-14., 0., &rock), 0.24) * 3.
                + high(-99., 0., 9.)
                + less(0.30, mean(8., 99., &rock)) * 1.5
                + less(mean(8., 99., &open), 0.25) * 2.
        }
        // it fills much of the picture, but never all of it
        Wall => {
            let much = mean(-99., 99., &rock);
            less(much, 0.30) * 3. + less(0.55, much) * 2.5 + less(mean(-99., 99., &open), 0.15) * 2.
        }
        // it grows, and one looks out over it
        Rise => {
            less(mean(-99., -6., &rock), 0.12) * 3.
                + high(-99., -15., 9.)
                + less(mean(9., 99., &open), 0.28) * 2.5
                + less(0.30, mean(12., 99., &rock)) * 1.5
        }
        Border => {
            let (before, after) = (mean(-99., -4., &|g| g.bare), mean(5., 99., &|g| g.bare));
            // so low that one sees the stones
            less((before - after).abs(), 0.24) * 3. + less(mean(-99., 99., &open), 0.3) + 0.5 * high(-99., 99., 30.)
        }
        // over the walls, but not only over them
        _ => {
            let most = seen.iter().map(|s| s.2.rock).fold(0., f32::max);
            less(most, 0.30) * 2. + less(mean(-99., 99., &rock), 0.10) * 2. + less(mean(-99., 99., &open), 0.3) * 2.
        }
    };
    bad + close
}
