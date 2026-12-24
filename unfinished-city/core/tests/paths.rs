//! No sheet's camera ever comes so close to a wall that the page would cut into it, however far somebody leans. Birds fly in the open too.
mod walls;
use unfinished_city_core::{city::Site, flocks::Round, grove::Table, math::*, sheets::*, stage::LEAN};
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
