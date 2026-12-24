//! The list of movements that people can make. How each is worked out is in gait.rs.

/// The table of poses keeps the movements in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[rustfmt::skip]
pub enum Clip {
    // ways to walk
    Walk, Brisk, Easy, Pockets, Carry, Phone, Strap, Brolly, Old,
    // standing
    Stand, Wait, Talk, Listen, Sip, Rest, Read,
    // sitting
    Sit, Cross, Lean, Table, Bow, Drive,
    // on a bicycle: riding, and waiting with a foot on the ground
    Ride, Halt,
}

impl Clip {
    #[rustfmt::skip]
    pub const ALL: [Clip; 24] = {
        use Clip::*;
        [
            Walk, Brisk, Easy, Pockets, Carry, Phone, Strap, Brolly, Old, Stand, Wait, Talk, Listen, Sip, Rest, Read,
            Sit, Cross, Lean, Table, Bow, Drive, Ride, Halt,
        ]
    };

    /// Meters covered in one round, and the pace in meters a second at which it looks right. Both 0 for people who stay
    /// where they are.
    pub const fn stride(self) -> (f64, f64) {
        match self {
            Clip::Walk => (1.46, 1.38),
            Clip::Brisk => (1.62, 1.68),
            Clip::Easy => (1.34, 1.24),
            Clip::Pockets => (1.32, 1.18),
            Clip::Carry => (1.42, 1.32),
            Clip::Phone => (1.18, 0.98),
            Clip::Strap => (1.36, 1.28),
            Clip::Brolly => (1.36, 1.32),
            Clip::Old => (1.02, 0.82),
            Clip::Ride => (4.9, 5.),
            _ => (0., 0.),
        }
    }

    /// Seconds that one round takes, for people who stay where they are.
    pub const fn seconds(self) -> f64 {
        match self {
            Clip::Listen | Clip::Wait => 8.,
            Clip::Talk => 7.,
            Clip::Sip | Clip::Cross => 10.,
            Clip::Rest | Clip::Table => 11.,
            Clip::Bow | Clip::Drive => 12.,
            Clip::Stand | Clip::Read | Clip::Sit | Clip::Lean | Clip::Halt => 9.,
            _ => 0.,
        }
    }
}
