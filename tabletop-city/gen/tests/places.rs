//! Builds every place a few times and lets it live for a while. Nothing may panic, all numbers must be finite, all
//! triangles must have their corners, and no list may outgrow its limit.

use std::iter::once;

use tabletop_gen::draw::{Crowd, Eye};
use tabletop_gen::land::shore_map;
use tabletop_gen::prelude::*;
use tabletop_gen::world::{Amount, World};

/// Seeds, and how much there is of everything: as on a large screen, as on a phone, and next to nothing.
const CITIES: [(f64, Amount); 3] = [
    (7.0, Amount { trees: 1.0, cars: 1.0, people: 1.0, card: 1.0 }),
    (3.0, Amount { trees: 0.6, cars: 0.6, people: 0.5, card: 1.6 }),
    (11.0, Amount { trees: 0.01, cars: 0.01, people: 0.01, card: 4.0 }),
];
/// So many frames are shown, and the camera goes to another view after so many.
const FRAMES: usize = 330;
const STAY: usize = 22;
const MONTH: f64 = 30.0 * 86400.0;

#[test]
fn river() {
    try_out(PlaceId::River);
}
#[test]
fn harbour() {
    try_out(PlaceId::Harbour);
}
#[test]
fn hills() {
    try_out(PlaceId::Hills);
}
#[test]
fn islands() {
    try_out(PlaceId::Islands);
}
#[test]
fn canals() {
    try_out(PlaceId::Canals);
}
#[test]
fn mountains() {
    try_out(PlaceId::Mountains);
}

fn try_out(place: PlaceId) {
    for (seed, much) in CITIES {
        let mut world = World::build(place, seed, much);
        check_shapes(&world);
        live(&mut world);
    }
}

/// Lets time pass in steps from 0 to 0.1 s, the last third of it a month later, while the camera visits all views.
fn live(w: &mut World) {
    let views: Vec<View> = w.scenes.values().chain(w.city.views.values()).cloned().collect();
    let mut time = 0.0;
    for i in 0..FRAMES {
        let dt = (i % 11) as f64 * 0.01;
        if i == FRAMES / 3 * 2 {
            time += MONTH;
            w.traffic.time += MONTH;
        }
        time += dt;
        let eye = eye(&views[i / STAY % views.len()], i);
        w.traffic.step(&w.net, dt);
        w.cars.update(&w.net, &w.traffic, &eye);
        w.people.update(&w.net, &w.ways, &mut w.traffic, &eye, dt);
        w.furniture.update(&w.net, &w.traffic, &eye);
        w.leaves.update(&eye);
        w.actors.update(&w.city, &w.cx, time);
        check_lists(w);
    }
    assert!(w.people.n == 0 || w.people.figures >= w.people.n);
    finite("traffic", w.traffic.vehicles.iter().flat_map(|c| [&c.s, &c.v, &c.wait]));
}
/// The camera at a view. It turns and backs off a little with every frame, through pictures of any shape.
fn eye(v: &View, frame: usize) -> Eye {
    let step = (frame % STAY) as f64;
    let (az, dist) = (v.az + step * 0.02, v.dist * (1.0 + step * 0.03));
    let (fov, aspect): (f64, f64) = if (frame / STAY).is_multiple_of(2) { (28.0, 2.2) } else { (50.0, 0.45) };
    let back = [sin(az) * cos(v.el), sin(v.el), cos(az) * cos(v.el)];
    let p = [0, 1, 2].map(|k| v.target[k] + back[k] * dist);
    let dir = back.map(|c| -c);
    let right = unit3(cross3(dir, [0.0, 1.0, 0.0]));
    let up = cross3(right, dir);
    let half = tan(fov.to_radians() / 2.0);
    // the plane through the camera that leaves out what lies further to this side
    let plane = |side: P3, sign: f64, half: f64| {
        let n = unit3([0, 1, 2].map(|k| dir[k] * half - side[k] * sign));
        [n[0], n[1], n[2], -(n[0] * p[0] + n[1] * p[1] + n[2] * p[2])]
    };
    let across = half * aspect;
    let planes = [plane(right, 1.0, across), plane(right, -1.0, across), plane(up, -1.0, half), plane(up, 1.0, half)];
    Eye { p, dir, fov, aspect, planes }
}

fn finite<'a>(what: &str, mut numbers: impl Iterator<Item = &'a f32>) {
    assert!(numbers.all(|v| v.is_finite()), "{what}: a number that is not finite");
}
fn corners_exist(what: &str, corners: usize, idx: &[u32]) {
    assert!(
        idx.len().is_multiple_of(3) && idx.iter().all(|&i| (i as usize) < corners),
        "{what}: a corner that does not exist"
    );
}
fn check_buf(what: &str, b: &Buf) {
    corners_exist(what, b.v.len(), &b.idx);
    finite(what, b.v.iter().flat_map(|v| v.pos.iter().chain(&v.uv)));
}
/// Everything that is made once.
fn check_shapes(w: &World) {
    let builders =
        [("walls", Some(&w.city.b)), ("ground", Some(&w.city.g)), ("card", w.land.as_ref().map(|l| &l.cards))];
    for (what, b) in builders {
        b.iter().flat_map(|b| &b.chunks).for_each(|(_, b)| check_buf(what, b));
    }
    check_buf("water", &w.water);
    w.land.iter().for_each(|l| check_buf("land", &l.soft));
    w.horizon.iter().for_each(|b| check_buf("horizon", b));
    let furniture = w.furniture.sets.iter().flat_map(|s| once(&s.near).chain(&s.far));
    furniture.chain(w.cars.sets.iter().flatten()).for_each(|c| check_buf("things", &c.mesh));
    w.actors.sets.iter().for_each(|c| check_buf("actors", &c.mesh));
    let people = &w.people.sets;
    [&people.fine, &people.plain, &people.dog].iter().for_each(|c| check_buf("people", &c.mesh));
    for c in w.leaves.sets.iter().flatten() {
        corners_exist("leaves", c.mesh.v.len(), &c.mesh.idx);
        finite("leaves", c.mesh.v.iter().flat_map(|v| v.pos.iter().chain(&v.off).chain(&v.nor).chain(&v.uv)));
    }
    finite("groves", w.groves.iter().flat_map(|g| &g.list).flat_map(|t| t.m.iter().flatten().chain(&t.own)));
    finite("heights", w.heights.roof.iter());
    for v in w.scenes.values().chain(w.city.views.values()) {
        assert!(v.target.iter().chain([&v.az, &v.el, &v.dist]).all(|v| v.is_finite()), "view {}", v.label);
    }
    let shore = shore_map(&w.cx);
    assert_eq!(shore.data.len(), shore.nx * shore.nz * 2);
}
/// Everything that is listed anew for each frame.
fn check_lists(w: &World) {
    fn fits<T, M>(what: &str, c: &Crowd<T, M>) {
        assert!(c.list.len() <= c.max, "{what}: {} in a list for {}", c.list.len(), c.max);
    }
    let furniture = w.furniture.sets.iter().flat_map(|s| once(&s.near).chain(&s.far));
    for c in furniture.chain(w.cars.sets.iter().flatten()) {
        fits("things", c);
        finite("things", c.list.iter().flat_map(|t| t.a.iter().chain(&t.b)));
    }
    let people = &w.people.sets;
    for c in [&people.fine, &people.plain, &people.dog] {
        fits("people", c);
        finite("people", c.list.iter().flat_map(|f| f.a.iter().chain(&f.b)));
    }
    for c in &w.actors.sets {
        fits("actors", c);
        finite("actors", c.list.iter().flat_map(|t| t.m.iter().flatten().chain(&t.own)));
    }
    for c in w.leaves.sets.iter().flatten() {
        fits("leaves", c);
        finite("leaves", c.list.iter().flat_map(|t| t.m.iter().flatten().chain(&t.own)));
    }
    let wakes = w.actors.wakes.iter().flat_map(|w| [w.middle, w.ahead, w.half, [w.force, 0.0]]);
    finite("wakes", wakes.flatten().collect::<Vec<_>>().iter());
}
