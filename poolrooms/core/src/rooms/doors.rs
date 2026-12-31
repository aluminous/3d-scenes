//! What leads through the walls between two rooms.

use super::Gap;
use crate::finish::{paint, skin, Role, Theme, NIGHT, SMOOTH};
use crate::maze::{Door, Form, Kind, Room, Style};
use crate::site::{Frame, Site, Works};
use crate::tiles::*;

impl Form {
    /// How wide an opening is, half of it. `wide`: over how many cells it goes.
    pub fn half(self, wide: i32) -> i32 {
        match self {
            Form::Door => 4,
            Form::Arch => 5,
            Form::Slot => 3,
            Form::Open | Form::Porthole => 6,
            Form::Moon => 7,
            Form::Wide | Form::Water => 8 * wide - 2,
            Form::Window => 8 * wide - 3,
        }
    }
}

/// The opening as one of its rooms sees it, in the directions of the maze.
pub fn gap(door: &Door, room: &Room, low: bool) -> Gap {
    let inside = room.inside();
    // the tiles around something round need room, too
    let half = door.form.half(door.wide) + if door.form == Form::Moon { 2 } else { 0 };
    let mid = door.cell[1 - door.way] * CELL + door.wide * CELL / 2 - inside[1 - door.way];
    let side = match (door.way, low) {
        (0, true) => 1,
        (0, false) => 3,
        (_, true) => 2,
        _ => 0,
    };
    Gap { side, at: [mid - half, mid + half], form: door.form }
}

/// Builds one. `rooms`: those before and behind the wall.
pub fn open(works: &mut Works, door: &Door, rooms: [&Room; 2]) {
    let mid = door.cell[1 - door.way] * CELL + door.wide * CELL / 2;
    let at = door.cell[door.way] * CELL - WALL / 2;
    // `u` goes along the wall, `v` through it
    let frame = match door.way {
        0 => Frame { at: [at, mid], u: [0, 1], v: [1, 0] },
        _ => Frame { at: [mid, at], u: [1, 0], v: [0, 1] },
    };
    // it is covered like the room one comes from
    let first = usize::from(rooms[1].deep < rooms[0].deep);
    let mut s = works.site(frame, rooms[first].paint);
    // the niches of a room with alcoves stand in front of its walls, but not of its corners
    let trims = |lane: i32| {
        rooms.map(|r| {
            let inside = r.inside();
            let along = mid + lane - inside[1 - door.way];
            let long = inside[3 - door.way] - inside[1 - door.way];
            let hidden = r.kind == Kind::Alcoves && door.form != Form::Porthole && !super::small::corner(along, long);
            (!hidden).then_some(r.paint)
        })
    };
    let roof = rooms.map(|r| r.roof(door.way)).into_iter().min().unwrap_or(HIGH);
    let floor = if rooms.iter().all(|r| r.wet) { WADE } else { door.floor };
    let half = door.form.half(door.wide);
    let lanes = (0..door.wide).map(|i| (2 * i + 1 - door.wide) * CELL / 2);
    let round = rooms.iter().any(|r| r.kind == Kind::Alcoves);
    match door.form {
        Form::Open => s.carve([-half, floor, 0], [half, roof, WALL]),
        Form::Door => s.carve([-half, floor, 0], [half, roof.min(floor + 14), WALL]),
        Form::Slot => s.carve([-half, floor, 0], [half, (roof - 2).clamp(15, 26), WALL]),
        Form::Arch => arch(&mut s, 0, floor, trims(0)),
        // so large that nobody hits their head, if nothing stands beside it
        Form::Moon if roof >= floor + 15 && !rooms.iter().any(|r| narrow(r)) => {
            s.tunnel([0., f64::from(floor) + 6.6], 7.2, floor, [0, WALL], trims(0));
        }
        Form::Moon => arch(&mut s, 0, floor, trims(0)),
        Form::Wide if !round && roof >= 15 && (door.cell[0] + door.cell[1]) % 2 == 0 => {
            s.carve([-half, floor, 0], [half, 15, WALL]);
            for lane in lanes.skip(1) {
                s.column([f64::from(lane - CELL / 2), 2.], 1.5, [floor, 15], Role::Wall);
            }
        }
        Form::Wide => {
            for lane in lanes {
                arch(&mut s, lane, floor, trims(lane));
            }
        }
        Form::Water => {
            s.carve([-7, -9, 0], [7, 1, WALL]);
            if roof >= 25 {
                s.arch([-13, 13], [1, 11], [0, WALL], trims(0));
            } else {
                // under a low roof an arch as wide as this would begin at one's knees: a beam on two columns in the water
                s.carve([-13, 1, 0], [13, 14, WALL]);
                for u in [-5., 5.] {
                    s.column([u, 2.], 1.5, [-9, 14], Role::Wall);
                }
            }
        }
        Form::Window => {
            for lane in lanes {
                s.carve([lane - 5, 6, 0], [lane + 5, roof.min(15), WALL]);
            }
        }
        Form::Porthole => {
            s.porthole([0., 9.], 3.2, [0, WALL], trims(0));
        }
    }
    // a step where one comes down into the water
    if door.form.lets_through() && door.form != Form::Water && floor > 0 {
        let wide = half + 1;
        if rooms[0].wet {
            s.painted(rooms[0].paint).fill([-wide, WADE - 1, -3], [wide, -1, 0]);
        }
        if rooms[1].wet {
            s.painted(rooms[1].paint).fill([-wide, WADE - 1, WALL], [wide, -1, WALL + 3]);
        }
    }
}

/// Whether something stands against the walls of a room between its lanes.
fn narrow(room: &Room) -> bool {
    room.kind == Kind::Arcades || (room.kind, room.style) == (Kind::Street, Style::Ribs)
}

/// They all are equally high, also those that one wades through.
fn arch(s: &mut Site, u: i32, floor: i32, trims: [Option<u8>; 2]) {
    s.arch([u - 5, u + 5], [floor, 10], [0, WALL], trims);
}

/// The dark at the end of a slide.
pub const INSIDE: crate::finish::Skin = skin(NIGHT, SMOOTH);

/// What nobody has planned: a wall of the dark.
pub fn nothing() -> u8 {
    paint(Theme::Night, 0)
}
