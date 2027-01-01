//! Decides what the rooms of a plan are. Streets and landmarks are light, and the farther a room lies from them, the darker it gets.
//! But some of those at the very end are bright, or hold something: going on should be worth it.

use super::plan::{Form, Kind, Level, Mood, Plan, Room, Style};
use crate::chance::Chance;
use crate::finish::{paint, Theme, LEAD_ON, THEMES};

/// What the light of a whole block is like.
#[derive(Clone, Copy, PartialEq)]
enum Weather {
    Sunny,
    Day,
    Lamps,
    Gloom,
}

pub fn choose(level: Level, plan: &mut Plan, chance: &mut Chance) {
    // the farther down, the less day there is
    let down = f64::from(level.deep.min(6));
    let weather = chance.weigh(&[
        (Weather::Sunny, 3.2 - 0.3 * down),
        (Weather::Day, 3.2 - 0.2 * down),
        (Weather::Lamps, 1.6 + 0.2 * down),
        (Weather::Gloom, 1.4 + 0.4 * down),
    ]);
    let variant = chance.whole(0, 3) as u8;
    let look = |chance: &mut Chance, often: f64| if chance.yes(often) { variant } else { chance.whole(0, 3) as u8 };
    let themes = plan.themes.map(|t| THEMES[t]);

    let count = plan.rooms.len();
    let leaves: Vec<bool> = (0..count).map(|i| plan.rooms[i].doors <= 1).collect();
    // these have a single opening, so nobody looks into them from another room: the direction in which one passes it
    let only = |i| {
        let mut openings = plan.doors.iter().filter(|d| d.rooms.contains(&Some(i)));
        openings.next().filter(|_| openings.next().is_none()).map(|d| d.way)
    };
    let shut: Vec<Option<usize>> = (0..count).map(only).collect();
    // each street looks the same all along
    let streets = plan.rooms.iter().map(|r| r.street).max().unwrap_or(0) as usize + 1;
    let moods: Vec<Mood> = (0..streets).map(|_| street_light(weather, chance)).collect();
    let paints: Vec<u8> = (0..streets).map(|_| paint(themes[0], look(chance, 0.7)) | LEAD_ON).collect();
    let talls: Vec<i32> = (0..streets).map(|_| chance.whole(16, 20)).collect();
    let styles: Vec<Style> = moods.iter().map(|&m| style(m, chance)).collect();

    // the way from the landmark outwards, so that whatever leads to a room is known before it
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&i| plan.rooms[i].deep);
    for i in order {
        let before = plan.rooms[plan.rooms[i].from].mood;
        let room = &mut plan.rooms[i];
        let street = room.street as usize;
        match room.kind {
            Kind::Street => {
                (room.mood, room.paint, room.tall) = (moods[street], paints[street], talls[street]);
                room.style = styles[street];
                if room.style == Style::Ribs {
                    room.tall = room.tall.max(18);
                }
                room.wet = room.style == Style::Tunnel;
            }
            Kind::Canal => {
                room.mood = match moods[street] {
                    Mood::Sun | Mood::Dark => Mood::Day,
                    mood => mood,
                };
                (room.paint, room.tall) = (paints[street], 27);
                if !matches!(room.mood, Mood::Day | Mood::Dull | Mood::Sun) {
                    room.style = Style::Vault;
                }
            }
            _ if room.kind == plan.landmark => {
                room.mood = hall_light(room.kind, weather, chance);
                let dark = matches!(room.mood, Mood::Glow | Mood::Dark) && chance.yes(0.4);
                room.paint = paint(if dark { Theme::Night } else { themes[0] }, look(chance, 0.7)) | LEAD_ON;
                room.tall = chance.whole(36, 46);
                if matches!(room.kind, Kind::Cistern | Kind::Squares) {
                    room.tall = chance.whole(24, 28);
                }
            }
            _ => {
                room.mood = room_light(weather, room.deep, leaves[i], before, chance);
                room.kind = kind(room, shut[i], chance);
                let theme = match room.mood {
                    Mood::Glow | Mood::Dark if chance.yes(0.35) => Theme::Night,
                    _ if chance.yes(0.35) => themes[1],
                    _ => themes[0],
                };
                room.paint = paint(theme, look(chance, 0.5));
                let least = room.size()[0].min(room.size()[1]);
                room.tall = match least {
                    1 => chance.whole(16, 19),
                    2 => chance.whole(18, 25),
                    _ => chance.whole(22, 32),
                };
                if room.kind == Kind::Baths && chance.yes(0.6) {
                    room.style = Style::Vault;
                }
                room.wet = match room.kind {
                    Kind::Shallow | Kind::Islands | Kind::Showers => true,
                    Kind::Pillars | Kind::Alcoves | Kind::Sunroom => chance.yes(0.4),
                    _ => false,
                };
            }
        }
    }
    // where slides from above end: one such room in every block, rather one with a long way over the water
    let fits = |r: &Room| r.deep > 0 && r.size()[0].min(r.size()[1]) >= 2;
    let suits = |r: &Room| {
        let long = r.size()[0].max(r.size()[1]);
        (r.area() - 8).abs() * 2 + r.deep + if long < 3 { 12 } else { 0 }
    };
    let best = plan.rooms.iter().enumerate().filter(|(_, r)| fits(r)).min_by_key(|(_, r)| suits(r));
    if let Some((i, _)) = best {
        let room = &mut plan.rooms[i];
        // so high that the slide comes in above the doors
        (room.kind, room.wet, room.tall) = (Kind::Landing, false, room.tall.max(31));
        if matches!(room.mood, Mood::Dark) {
            room.mood = Mood::Day;
        }
    }
    // and in some, at the very end of a blind way, one that leads on
    let ends = (0..count).filter(|&i| {
        let r = &plan.rooms[i];
        leaves[i]
            && r.deep > 0
            && r.size()[0].min(r.size()[1]) >= 2
            && r.kind != Kind::Landing
            && r.kind != plan.landmark
    });
    if let Some(i) = ends.max_by_key(|&i| plan.rooms[i].deep).filter(|_| chance.yes(0.6)) {
        let room = &mut plan.rooms[i];
        (room.kind, room.wet) = (Kind::Chute, false);
        if room.mood == Mood::Dark {
            room.mood = Mood::Glow;
        }
    }
    // one comes to alcoves through one of them, and they have round tops
    for door in &mut plan.doors {
        let alcoves = door.rooms.iter().flatten().any(|&i| plan.rooms[i].kind == Kind::Alcoves);
        if alcoves && matches!(door.form, Form::Door | Form::Slot | Form::Open | Form::Moon) {
            door.form = Form::Arch;
        }
    }
}

fn street_light(weather: Weather, chance: &mut Chance) -> Mood {
    chance.weigh(match weather {
        Weather::Sunny => &[(Mood::Day, 5.), (Mood::Sun, 4.), (Mood::Dim, 1.)][..],
        Weather::Day => &[(Mood::Day, 5.), (Mood::Dull, 3.), (Mood::Bright, 1.), (Mood::Glow, 1.)],
        Weather::Lamps => &[(Mood::Bright, 6.), (Mood::Dim, 3.), (Mood::Glow, 1.)],
        Weather::Gloom => &[(Mood::Dim, 4.), (Mood::Glow, 4.), (Mood::Dull, 2.)],
    })
}

fn style(mood: Mood, chance: &mut Chance) -> Style {
    use Style::*;
    chance.weigh(match mood {
        Mood::Glow => &[(Tunnel, 3.), (Vault, 1.)][..],
        Mood::Dark | Mood::Dim => &[(Vault, 2.), (Ribs, 2.), (Tunnel, 2.), (Plain, 1.)],
        _ => &[(Plain, 2.), (Ribs, 3.), (Vault, 1.5), (Rill, 2.)],
    })
}

fn hall_light(kind: Kind, weather: Weather, chance: &mut Chance) -> Mood {
    let light = match weather {
        Weather::Sunny => &[(Mood::Sun, 1.)][..],
        Weather::Day => &[(Mood::Sun, 3.), (Mood::Day, 5.), (Mood::Dull, 2.)],
        Weather::Lamps => &[(Mood::Bright, 4.), (Mood::Day, 2.), (Mood::Glow, 2.)],
        Weather::Gloom => &[(Mood::Glow, 5.), (Mood::Dull, 2.), (Mood::Dim, 2.)],
    };
    match kind {
        Kind::Court => Mood::Sun,
        Kind::Cistern => chance.weigh(&[(Mood::Glow, 6.), (Mood::Dim, 3.), (Mood::Sun, 1.5)]),
        _ => chance.weigh(light),
    }
}

fn room_light(weather: Weather, deep: i32, leaf: bool, before: Mood, chance: &mut Chance) -> Mood {
    if leaf && deep >= 2 && chance.yes(0.3) {
        return Mood::Sun;
    }
    let deep = f64::from(deep.min(5));
    let [sun, day, dull, bright, dim, glow, dark] = match weather {
        Weather::Sunny => [3., 4., 0.5, 0.3, 0.3, 0.5, 0.3],
        Weather::Day => [1.2, 4., 2., 0.7, 0.4, 0.7, 0.3],
        Weather::Lamps => [0.3, 0.8, 0.6, 4., 1.5, 1.2, 0.5],
        Weather::Gloom => [0.4, 0.7, 1., 0.8, 2., 3., 1.2],
    };
    let mood = chance.weigh(&[
        (Mood::Sun, sun),
        (Mood::Day, day),
        (Mood::Dull, dull),
        (Mood::Bright, bright),
        (Mood::Dim, dim + 0.4 * deep),
        (Mood::Glow, glow + 0.6 * deep),
        (Mood::Dark, dark + 0.35 * deep),
    ]);
    match (mood, before) {
        // two dark rooms in a row would only be black
        (Mood::Dark, Mood::Dark | Mood::Dim) => Mood::Glow,
        _ => mood,
    }
}

/// `shut`: the direction in which one passes its opening, if there is only one.
fn kind(room: &Room, shut: Option<usize>, chance: &mut Chance) -> Kind {
    use Kind::*;
    let [w, d] = room.size();
    let dark = matches!(room.mood, Mood::Glow | Mood::Dark | Mood::Dim);
    let sun = room.mood == Mood::Sun;
    let if_ = |yes: bool, weight: f64| if yes { weight } else { 0. };
    // one comes in at an end of it, and has all of its length ahead
    let ahead = shut == Some(usize::from(w < d));
    match (w.min(d), w.max(d)) {
        (1, 1) => chance.weigh(&[(Nook, 3.), (Well, if dark { 4. } else { 1.5 }), (Showers, 1.2)]),
        (1, 2) => chance.weigh(&[
            (Showers, 2.),
            (Shallow, 2.),
            (Benches, 1.5),
            (Well, if_(dark, 1.5)),
            (Stairs, if_(ahead, 7.)),
            (Nook, 1.),
        ]),
        (1, _) => chance.weigh(&[(Shallow, 2.), (Showers, 1.), (Benches, 2.)]),
        (2, 2) => chance.weigh(&[
            (Plunge, 3.),
            (Ring, 3.),
            (Shallow, 1.3),
            (Benches, 1.2),
            (Steps, 1.5),
            (Alcoves, 1.5),
            (Islands, 1.),
            (DarkPool, if_(dark, 4.)),
            (Sunroom, if_(sun, 5.)),
        ]),
        (2, _) => chance.weigh(&[
            (Baths, 2.5),
            (Bridge, 2.),
            (Plunge, 2.),
            (Shallow, 1.),
            (Pillars, 1.5),
            (Alcoves, 1.),
            (DarkPool, if_(dark, 4.)),
            (Sunroom, if_(sun, 4.)),
        ]),
        _ => chance.weigh(&[
            (Ring, 2.),
            (Steps, 2.),
            (Pillars, 2.5),
            (Plunge, 1.5),
            (Islands, 1.8),
            (Baths, 1.),
            (DarkPool, if_(dark, 3.)),
            (Sunroom, if_(sun, 4.)),
        ]),
    }
}
