//! Who walks together.

/// Somebody in a group.
#[derive(Clone, Copy, Debug)]
pub struct Member {
    /// how far to the right of the middle of the group, and how far ahead
    pub side: f64,
    pub ahead: f64,
    pub size: f64,
    /// gives everybody clothes and a rhythm of their own
    pub number: usize,
    /// how fast the steps are, compared with those of the first
    pub steps: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Group {
    /// half its width
    pub wide: f64,
    pub members: &'static [Member],
}

/// One, two, one with a child, three, and one with a dog.
pub const GROUPS: [Group; 5] = [
    Group { wide: 0.34, members: &[first(0.0)] },
    Group {
        wide: 0.63,
        members: &[first(-0.36), Member { side: 0.36, ahead: 0.06, size: 0.95, number: 1, steps: 1.04 }],
    },
    Group { wide: 0.6, members: &[first(-0.3), Member { side: 0.34, ahead: 0.08, size: 0.64, number: 2, steps: 1.5 }] },
    Group {
        wide: 0.9,
        members: &[
            first(-0.62),
            Member { side: 0.02, ahead: -0.12, size: 0.96, number: 1, steps: 1.02 },
            Member { side: 0.64, ahead: 0.05, size: 1.02, number: 3, steps: 0.98 },
        ],
    },
    Group { wide: 0.52, members: &[first(-0.1)] },
];
/// Numbers of the first and the last one of the list.
pub const ALONE: usize = 0;
pub const WITH_DOG: usize = 4;
/// How fast the steps of a dog are, compared with those of its owner.
pub const DOG_STEPS: f64 = 2.2;
/// After so many turns of the first in a group, all the others and dogs have made whole turns too, so that the phase
/// can go back by that much without anybody's legs jumping.
pub const TURNS: f64 = 150.0;

const fn first(side: f64) -> Member {
    Member { side, ahead: 0.0, size: 1.0, number: 0, steps: 1.0 }
}

#[test]
fn turns_are_whole_for_everybody() {
    let members = GROUPS.iter().flat_map(|g| g.members).map(|m| m.steps);
    for steps in members.chain([DOG_STEPS]) {
        let turns = steps * TURNS;
        assert!((turns - turns.round()).abs() < 1e-9, "{steps} steps");
    }
}
