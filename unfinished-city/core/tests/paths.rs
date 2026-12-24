//! No sheet's camera ever comes so close to a wall that the page would cut into it, however far somebody leans. Birds and craft fly in the open
//! too.
mod walls;
use unfinished_city_core::{city::Site, flocks::Round, grove::Table, math::*, plan::*, sheets::*, stage::LEAN, traffic::*};
use walls::*;

/// Metres that have to stay free around the eye: the corners of the page are drawn from up to 1.3 m away.
const FREE: f64 = 1.5;

#[test]
fn there_is_room_to_lean() {
    let site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r));
    let tour = Tour::new(site);
    for (i, sheet) in SHEETS.iter().enumerate() {
        // a sheet can be asked to stay. The first goes on until it rests before a tower; all that fly join one long flight, and the last
        // is followed once through the whole canyon
        let end = if i == 0 || i == SHEETS.len() - 1 { 330.0 } else { sheet.stay + 40.0 };
        let (mut t, mut before, mut tightest) = (0.0, None, (f64::INFINITY, 0.0));
        while t < end {
            let c = tour.pose(i, t);
            // a step of at most FREE, so that nothing thin is missed, but no longer than a second
            if before.is_none_or(|p| dist(p, c.p) > FREE * 0.7) || t % 1.0 == 0.0 {
                before = Some(c.p);
                let (across, reach) = ([-c.yaw.cos(), 0.0, c.yaw.sin()], hypot(LEAN) + FREE);
                let [side, up] = [0, 1].map(|x| LEAN[x] * room(i, c.p[2])[x]);
                let faces = walls.around(c.p, reach);
                for (x, y) in (-8..=8).flat_map(|x| (-2..=2).map(move |y| (x as f64 / 8.0, y as f64 / 2.0))) {
                    let free = nearest(&faces, mad([0.0, y * up, 0.0], across, x * side));
                    if free < tightest.0 {
                        tightest = (free, t);
                    }
                }
            }
            t += 1.0 / 16.0;
        }
        println!("{}: at least {:.1} m, after {:.0} s", sheet.name, tightest.0.min(hypot(LEAN)), tightest.1);
        assert!(tightest.0 > FREE, "{}: {:.2} m from a wall after {:.1} s", sheet.name, tightest.0, tightest.1);
    }
}

#[test]
fn flocks_have_room_to_fly() {
    let site = Site::new(7);
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r));
    for (sheet, round) in SHEETS.iter().zip(Round::all()) {
        let free = |i: usize| nearest(&walls.around(round.at(i as f64 / 128.0 * TAU), round.wide), [0.0; 3]).min(round.wide);
        let tightest = (0..128).map(free).fold(f64::INFINITY, f64::min);
        println!("{}: a flock {:.0} m wide has at least {tightest:.0} m to every side", sheet.name, round.wide);
        assert!(tightest > round.wide * 0.6, "{}: {tightest:.1} m", sheet.name);
    }
}

#[test]
fn craft_have_room_to_fly() {
    let mut site = Site::new(7);
    // trains are walls as well: each track gets one as high as a coach
    let trains = site.rails.iter().flat_map(|rail| {
        rail.path.windows(2).flat_map(|w| {
            let side = norm([w[1][2] - w[0][2], 0.0, w[0][0] - w[1][0]]);
            [-rail.gauge, rail.gauge].map(|off| {
                let [a, b] = [w[0], w[1]].map(|p| mad(p, side, off));
                [a, b, add(b, [0.0, 5.7, 0.0]), add(a, [0.0, 5.7, 0.0])]
            })
        })
    });
    let walls = Walls::new(&Table::new(&site.b.plots, &site.b.r)).and(trains);
    let (traffic, tour) = (site.traffic(), Tour::new(site));
    let here = Camera { p: [0.0; 3], yaw: 0.0, pitch: 0.0, fov: 1.0 };
    let (mut now, models) = (Moment::default(), models());
    let mut flown: Vec<V3> = vec![];
    // the name of each kind, how long it takes at most to go around once, and how often to look
    for (kind, name, round, step) in [(2, "skiffs", 170.0, 0.2), (3, "freighters", 170.0, 0.6), (4, "airships", 860.0, 3.0)] {
        let ends = |x: usize, end: fn(f32, f32) -> f32| models[kind].corners.iter().map(|c| c.p[x]).reduce(end).unwrap() as f64;
        let [wide, high] = [0, 1].map(|x| ends(x, f32::max).max(-ends(x, f32::min)));
        let [back, front] = [ends(2, f32::min), ends(2, f32::max)];
        let mut tightest = (f64::INFINITY, [0.0; 3]);
        for t in 0..(round / step) as usize {
            traffic.at(t as f64 * step, &here, &mut now);
            for place in &now.places[kind] {
                let (p, scale) = (place.p.map(|x| x as f64), place.scale as f64);
                let [cy, sy, sp, cp] = place.turn.map(|x| x as f64);
                // heights are stretched until the craft is round
                let tall = |q: V3| [q[0], q[1] * wide / high, q[2]];
                let faces: Vec<_> = walls.around(p, (front - back) * scale).iter().map(|f| f.map(tall)).collect();
                let looks = ((front - back) / wide).ceil();
                for i in 0..=looks as usize {
                    let along = lerp(back, front, i as f64 / looks) * scale;
                    let free = nearest(&faces, tall([sy * cp * along, -sp * along, cy * cp * along])) - wide * scale;
                    if free < tightest.0 {
                        tightest = (free, p.map(f64::round));
                    }
                }
                flown.push(p);
            }
        }
        println!("{name}: at least {:.1} m free, at {:?}", tightest.0, tightest.1);
        assert!(tightest.0 > 0.5, "{name}: {:.2} m from a wall or train at {:?}", tightest.0, tightest.1);
    }
    for (i, sheet) in SHEETS.iter().enumerate() {
        let near = |t: usize| {
            let eye = tour.pose(i, t as f64 / 2.0).p;
            flown.iter().map(|p| hypot([apart(p[0], eye[0]), p[1] - eye[1], apart(p[2], eye[2])])).fold(f64::INFINITY, f64::min)
        };
        let nearest = (0..(sheet.stay * 2.0) as usize).map(near).fold(f64::INFINITY, f64::min);
        println!("{}: craft pass {nearest:.0} m from the reader", sheet.name);
        assert!(nearest > 10.0, "{}: {nearest:.1} m", sheet.name);
    }
}
