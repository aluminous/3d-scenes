//! What stands in the way along the lines. People see it in time and step aside.

use super::lines::Line;
use crate::prelude::*;
use crate::street::Kit;
use crate::walks::Ways;

/// Street furniture that people have to walk round, with half its width and half its length.
const SOLID: [(&str, f64, f64); 10] = [
    ("lamp", 0.12, 0.12),
    ("banner", 0.12, 0.12),
    ("post", 0.12, 0.12),
    ("mast", 0.16, 0.16),
    ("mastL", 0.16, 0.16),
    ("stand", 0.1, 0.1),
    ("bench", 0.45, 0.95),
    ("cafe", 1.1, 1.1),
    ("stop", 0.75, 2.1),
    ("kiosk", 1.6, 1.6),
];
/// How far along the line people look for things.
const SIGHT: f64 = 4.6;

/// Something on or beside a line: how far along and how far to the side it stands, half its width and half its length.
#[derive(Clone, Copy, Debug)]
pub struct Obstacle {
    s: f32,
    side: f32,
    wide: f32,
    long: f32,
}

/// Gives every line the list of what stands in the way there.
pub fn set_out(lines: &mut [Line], city: &City, ways: &Ways, kit: &Kit) {
    let furniture = SOLID.iter().flat_map(|&(kind, wide, long)| {
        let things = kit.list.get(kind).into_iter().flatten();
        things.map(move |o| ([o.p[0], o.p[1] + 0.05, o.p[2]], wide, long))
    });
    let trees = city.trees.iter().filter(|t| !t.gone).map(|t| ([t.x, t.y() + 0.2, t.z], 0.27 * t.s, 0.27 * t.s));
    let mut found = Vec::new();
    for (p, wide, long) in furniture.chain(trees) {
        // it may be in the way on two lines
        let mut first = None;
        for _ in 0..2 {
            let Some(near) = ways.nearest(p, SIGHT, first) else { break };
            first = Some(near.w);
            if near.d < lines[near.w].half as f64 + wide + 1.2 {
                found.push((near, wide, long));
            }
        }
    }
    found.sort_by(|(a, ..), (b, ..)| a.s.total_cmp(&b.s));
    for (near, wide, long) in found {
        let thing = Obstacle { s: near.s as f32, side: (near.e * near.d) as f32, wide: wide as f32, long: long as f32 };
        lines[near.w].things.push(thing);
    }
}

impl Line {
    /// How far to the side a group should walk that would like to be `want` metres to the side, but has to get past
    /// what stands ahead. It is `wide` metres wide to either side, `s` metres along, and goes in direction `dir`.
    pub fn dodge(&self, s: f64, dir: f64, want: f64, wide: f64) -> f64 {
        let seen = self.things.partition_point(|o| (o.s as f64) < s - SIGHT);
        let things = &self.things[seen..];
        // the first free spot to one side
        let free = |k: f64| {
            let mut x = want;
            for _ in 0..5 {
                let mut hit = false;
                for o in things.iter().take_while(|o| (o.s as f64) < s + SIGHT) {
                    let (ahead, long) = ((o.s as f64 - s) * dir, o.long as f64);
                    let (side, room) = (o.side as f64, o.wide as f64 + wide);
                    if ahead < long + 2.4 && ahead > -long - 0.3 && (x - side).abs() < room - 1e-3 {
                        x = side + k * room;
                        hit = true;
                    }
                }
                if !hit {
                    break;
                }
            }
            x
        };
        let right = free(1.0);
        if right == want {
            return want;
        }
        let left = free(-1.0);
        let (near, far) = if right - want < want - left { (right, left) } else { (left, right) };
        let half = self.half as f64;
        let x = if near.abs() <= half || near.abs() <= far.abs() { near } else { far };
        if x.abs() > half + 1.2 {
            want
        } else {
            x
        }
    }
}
