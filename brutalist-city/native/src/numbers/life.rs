//! Everything that moves, at several places, hours and kinds of weather, from the air and on foot.

use super::Out;
use brutalist_city::builder::{Chunk, Way};
use brutalist_city::env::{Weather, environment};
use brutalist_city::life::Life;
use brutalist_city::math::{hash, v3};
use brutalist_city::path::{L, cam_at, chunk};

struct Scene {
    name: &'static str,
    parts: Vec<Part>,
    /// Meters a second in the air.
    speed: f64,
    /// When it begins.
    hour: f64,
    weather: Weather,
    /// The weather from 20 to 60 s.
    then: Weather,
    few: f64,
    seconds: f64,
}

/// A part of a visit.
struct Part {
    /// Seconds from the beginning of the visit.
    from: f64,
    /// Where, if not where the last one ended.
    z: Option<f64>,
    /// On which side of the street, if on foot.
    side: Option<f64>,
}

fn part(from: f64, z: Option<f64>, side: Option<f64>) -> Part {
    Part { from, z, side }
}

fn fly(z: f64) -> Vec<Part> {
    vec![part(0., Some(z), None)]
}

fn walk(z: f64) -> Vec<Part> {
    vec![part(0., Some(z), None), part(5., None, Some(1.)), part(60., None, None), part(75., None, Some(-1.))]
}

fn jump() -> Vec<Part> {
    vec![
        part(0., Some(38.), Some(-1.)),
        part(20., Some(4290.), None),
        part(40., Some(2905.), Some(1.)),
        part(60., Some(735.), None),
        part(80., Some(640.), Some(1.)),
        part(100., Some(262.), None),
        part(120., Some(300.), None),
    ]
}

fn scenes() -> Vec<Scene> {
    const CLEAR: Weather = Weather::CLEAR;
    let scene = |name, parts, [speed, hour]: [f64; 2], weather, then, [few, seconds]: [f64; 2]| Scene {
        name,
        parts,
        speed,
        hour,
        weather,
        then,
        few,
        seconds,
    };
    vec![
        scene("street", fly(60.), [0., 11.], CLEAR, CLEAR, [1., 160.]),
        scene("crossing", fly(80.), [0., 17.6], CLEAR, Weather::RAIN, [1., 160.]),
        scene("stops", fly(640.), [0., 8.6], CLEAR, CLEAR, [1., 200.]),
        scene("stops in the rain", fly(740.), [0., 20.], Weather::HAZE, Weather::RAIN, [1., 200.]),
        scene("hall", fly(230.), [0.7, 14.], Weather::OVERCAST, Weather::STORM, [1., 100.]),
        scene("canal", fly(4290.), [0., 19.], Weather::HAZE, Weather::MIST, [1., 60.]),
        scene("garden", fly(2905.), [0., 12.], CLEAR, CLEAR, [1., 120.]),
        scene("flight", fly(60.), [12., 16.5], CLEAR, Weather::RAIN, [1., 300.]),
        scene("flight at night", fly(900.), [12., 22.5], Weather::STORM, CLEAR, [1., 120.]),
        scene("fast flight in the snow", fly(1500.), [60., 7.], Weather::SNOW, Weather::SNOW, [0.6, 100.]),
        scene("on foot", walk(60.), [12., 11.], CLEAR, CLEAR, [1., 200.]),
        scene("on foot at the stops", walk(650.), [12., 17.], CLEAR, Weather::RAIN, [1., 200.]),
        scene("on foot in the garden", walk(2905.), [3., 13.], CLEAR, CLEAR, [0.6, 120.]),
        scene("from place to place", jump(), [5., 10.6], CLEAR, Weather::RAIN, [1., 140.]),
    ]
}

/// Made-up set routes: two flyovers and two ways for people in every stretch.
fn stretch(i: i32) -> Chunk {
    let way = |feet, from, to, speed, gap, n, light| Way { feet, from, to, speed, gap, seed: hash(i, n), light };
    let ways = vec![
        way(0., [-66., 7.2, 20.], [66., 7.2, 20.], 9., 21., 1, [-1., 0.]),
        way(0., [66., 7.2, 24.], [-66., 8.4, 30.], 7.5, 17., 2, [-1., 0.]),
        way(1., [14., 4.5, 3.], [14., 4.5, 61.], 1.1, 8., 3, [0.3, 0.6]),
        way(1., [-13., 1., 30.], [-20., 5., 40.], 0.9, 3., 4, [-1., 0.]),
    ];
    Chunk { ways, ..Chunk::default() }
}

fn play(out: &mut Out, s: &Scene) {
    let mut life = Life::new(s.few);
    let (mut weather, mut z, mut t) = (s.weather, 0., 0.);
    let mut head = None;
    let mut parts = s.parts.iter().peekable();
    let (mut list, mut piece) = (Vec::new(), 0.);
    for frame in 0.. {
        if t >= s.seconds {
            break;
        }
        let dt = [1. / 60., 1. / 30., 0.05, 0.13][frame % 4];
        let target = if t > 20. && t < 60. { &s.then } else { &s.weather };
        t += dt;
        weather.approach(target, 1. - f64::exp(-dt / 2.));
        if let Some(part) = parts.next_if(|p| t >= p.from) {
            z = part.z.or(life.me().map(|me| me.z)).unwrap_or(z);
            life.leave();
            if let Some(side) = part.side {
                life.join(z, side, 1.35);
            }
            head = None;
        }
        if life.me().is_some() {
            let pace = [1.35, 1.35, 2.6, 0.][(t % 40. / 10.) as usize];
            life.set_pace(pace);
        } else {
            z += s.speed * dt;
        }
        let p = cam_at(z);
        let env = environment((s.hour + t / 300.) % 24., &weather);
        let eye = head.unwrap_or(v3(p.x, p.y, p.z));
        life.step(eye, dt, &weather, &env);
        head = life.me().map(|me| me.feet + v3(0., 1.66, 0.));
        let near: Vec<_> = (chunk(z) - 3..chunk(z) + 9).map(|i| (f64::from(i) * L, stretch(i))).collect();
        life.show(head.unwrap_or(eye), t, dt, &env, near.iter().map(|(start, chunk)| (*start, chunk)));

        if frame % 9 == 0 {
            list.extend([life.movers().len() as f64, life.beams().len() as f64]);
            list.extend(bytemuck::cast_slice::<_, f32>(life.movers()).iter().map(|&v| f64::from(v)));
            list.extend(bytemuck::cast_slice::<_, f32>(life.beams()).iter().map(|&v| f64::from(v)));
            if let Some(me) = life.me() {
                list.extend(me.feet.to_array());
                list.extend([me.heading, me.speed, me.step, me.drift[0], me.drift[1]]);
            }
        }
        if (t / 20.).floor() > piece {
            out.floats(&format!("{}, from {} s", s.name, piece * 20.), std::mem::take(&mut list));
            piece += 1.;
        }
    }
}

/// `args`: the name of one scene, or nothing for all.
pub fn numbers(out: &mut Out, args: &str) {
    for s in scenes().iter().filter(|s| args.is_empty() || s.name == args) {
        play(out, s);
    }
}
