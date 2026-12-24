//! The kinds of things that stand about in numbers. How each is made is in props.rs and cars.rs.

/// The renderer keeps the meshes in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
#[rustfmt::skip]
pub enum Kind {
    // trees and plants, some in several variants
    Plane0, Plane1, Plane2, Birch0, Birch1, Pine0, Pine1, Cherry0, Cherry1, Column0, Column1, Ficus, Ball,
    Bush0, Bush1, Hedge, Fern, Grass, Flowers, Trail, Palm,
    // vehicles
    Saloon, Estate, Hatch, Coupe, Van, Taxi, Lorry, Bus, Bike,
    // furniture and street things
    Bench, Chair, Round, Parasol, Shell, Table, SlabTable, Sofa, Pot, Box, Bin, Board, Beacon, BusFlag, Boat,
}

impl Kind {
    #[rustfmt::skip]
    pub const ALL: [Kind; 45] = {
        use Kind::*;
        [
            Plane0, Plane1, Plane2, Birch0, Birch1, Pine0, Pine1, Cherry0, Cherry1, Column0, Column1, Ficus, Ball,
            Bush0, Bush1, Hedge, Fern, Grass, Flowers, Trail, Palm,
            Saloon, Estate, Hatch, Coupe, Van, Taxi, Lorry, Bus, Bike,
            Bench, Chair, Round, Parasol, Shell, Table, SlabTable, Sofa, Pot, Box, Bin, Board, Beacon, BusFlag, Boat,
        ]
    };
}

/// Sorts of trees and plants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plant {
    Plane,
    Birch,
    Pine,
    Cherry,
    Column,
    Ficus,
    Ball,
    Bush,
    Hedge,
    Fern,
    Grass,
    Flowers,
    Trail,
    Palm,
}

impl Plant {
    pub const fn variants(self) -> &'static [Kind] {
        use Kind::*;
        match self {
            Plant::Plane => &[Plane0, Plane1, Plane2],
            Plant::Birch => &[Birch0, Birch1],
            Plant::Pine => &[Pine0, Pine1],
            Plant::Cherry => &[Cherry0, Cherry1],
            Plant::Column => &[Column0, Column1],
            Plant::Ficus => &[Ficus],
            Plant::Ball => &[Ball],
            Plant::Bush => &[Bush0, Bush1],
            Plant::Hedge => &[Hedge],
            Plant::Fern => &[Fern],
            Plant::Grass => &[Grass],
            Plant::Flowers => &[Flowers],
            Plant::Trail => &[Trail],
            Plant::Palm => &[Palm],
        }
    }

    /// One of its variants. `r` is a random number.
    pub fn any(self, r: f64) -> Kind {
        let all = self.variants();
        all[(r * all.len() as f64) as usize]
    }
}
