//! Who there is, and what they wear.

use super::paint::{Legs, Shoes, Top};
use crate::people::FIGURES;

/// Somebody. Start from `SOMEBODY`.
#[derive(Clone, Copy, Debug)]
pub struct Who {
    pub woman: bool,
    pub old: bool,
    /// 1 for somebody neither slim nor stout.
    pub girth: f64,
    pub hair: Hair,
    pub beard: bool,
    pub glasses: bool,
    pub top: Top,
    /// A knitted collar shows in the neck of the jacket, not a shirt.
    pub polo_neck: bool,
    pub rolled_sleeves: bool,
    pub scarf: bool,
    /// Without trousers the legs are bare.
    pub trousers: Option<Legs>,
    pub skirt: bool,
    pub shoes: Shoes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    /// As short as it gets.
    Crop,
    /// With a parting.
    Side,
    Short,
    Curl,
    Afro,
    /// Down to the chin.
    Bob,
    /// Down over the shoulders.
    Long,
    Tail,
    Bun,
    Thin,
    /// Little of it shows under a cap.
    Cap,
}

const SOMEBODY: Who = Who {
    woman: false,
    old: false,
    girth: 1.,
    hair: Hair::Short,
    beard: false,
    glasses: false,
    top: Top::Shirt,
    polo_neck: false,
    rolled_sleeves: false,
    scarf: false,
    trousers: None,
    skirt: false,
    shoes: Shoes::Trainers,
};
const MAN: Who = SOMEBODY;
const WOMAN: Who = Who { woman: true, ..SOMEBODY };

/// The figures, in the order of `people::WAYS`.
pub const WHO: [Who; FIGURES] = [
    Who { top: Top::Jacket, trousers: Some(Legs::Pressed), shoes: Shoes::Leather, hair: Hair::Side, ..MAN },
    Who { top: Top::Coat, trousers: Some(Legs::Jeans), shoes: Shoes::Boots, hair: Hair::Long, scarf: true, ..WOMAN },
    Who { top: Top::Hood, trousers: Some(Legs::Jeans), hair: Hair::Crop, girth: 1.02, ..MAN },
    Who { top: Top::Dress, shoes: Shoes::Flat, hair: Hair::Tail, ..WOMAN },
    Who { top: Top::Tee, trousers: Some(Legs::Jeans), hair: Hair::Curl, beard: true, ..MAN },
    Who { top: Top::Knit, trousers: Some(Legs::Loose), hair: Hair::Bun, glasses: true, ..WOMAN },
    Who {
        top: Top::Jacket,
        polo_neck: true,
        trousers: Some(Legs::Pressed),
        shoes: Shoes::Leather,
        hair: Hair::Cap,
        beard: true,
        old: true,
        girth: 1.12,
        ..MAN
    },
    Who { top: Top::Quilted, trousers: Some(Legs::Jeans), hair: Hair::Bob, ..WOMAN },
    Who {
        top: Top::Shirt,
        rolled_sleeves: true,
        trousers: Some(Legs::Pressed),
        shoes: Shoes::Leather,
        glasses: true,
        girth: 1.05,
        ..MAN
    },
    Who { top: Top::Jacket, polo_neck: true, skirt: true, shoes: Shoes::Flat, hair: Hair::Bob, ..WOMAN },
    Who {
        top: Top::Trench,
        trousers: Some(Legs::Pressed),
        shoes: Shoes::Leather,
        hair: Hair::Thin,
        girth: 1.08,
        ..MAN
    },
    Who { top: Top::Shirt, trousers: Some(Legs::Loose), shoes: Shoes::Flat, hair: Hair::Afro, ..WOMAN },
];

/// How a top is cut and what it is like. Lengths are in meters.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    /// How far the cloth is from the body, and how much farther round the waist.
    pub thick: f64,
    pub loose: f64,
    /// The height of its lower edge.
    pub hem: f64,
    /// How far the sleeve is from the arm, and how far down the arm it ends.
    pub sleeve: f64,
    pub cuff: f64,
    /// How deep the creases are, 1 being usual.
    pub soft: f64,
    /// The neckline: how far the last ray over the shoulders is lifted, and how much more in front.
    pub neckline: [f64; 2],
}

/// How far down the arm a long sleeve ends.
const LONG: f64 = 0.543;

impl Cut {
    pub fn of(who: &Who) -> Self {
        let cut =
            |thick, loose, hem, sleeve, cuff, soft, neckline| Cut { thick, loose, hem, sleeve, cuff, soft, neckline };
        let high = [1.17, -0.18];
        match who.top {
            Top::Jacket => cut(0.024, 0.012, 0.775, 0.017, LONG, 0.55, high),
            Top::Coat => cut(0.034, 0.012, 0.50, 0.024, LONG, 0.6, high),
            Top::Hood => cut(0.026, 0.014, 0.865, 0.018, LONG, 1.15, [1.18, -0.24]),
            Top::Tee => cut(0.012, 0.012, 0.86, 0.017, 0.165, 0.8, [1.17, -0.25]),
            Top::Shirt => {
                let cuff = if who.rolled_sleeves { 0.345 } else { 0.533 };
                cut(0.014, 0.014, 0.875, 0.013, cuff, 1., [1.19, -0.22])
            }
            Top::Dress => cut(0.008, 0., 0.56, 0.010, 0.10, 0.5, [1.10, -0.52]),
            Top::Knit => cut(0.021, 0.010, 0.885, 0.015, LONG, 1., [1.19, -0.21]),
            Top::Quilted => cut(0.046, 0.008, 0.84, 0.033, LONG, 0.3, high),
            Top::Trench => cut(0.030, 0.014, 0.52, 0.022, LONG, 0.8, high),
        }
    }

    /// Whether it covers the thighs.
    pub fn is_long(&self) -> bool {
        self.hem < 0.7
    }
}
