//! What a net shows. The shader paints by the number of the part and by its style.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    pub look: Look,
    /// See [`super::Vertex::tag`].
    pub tag: u8,
}

pub const fn paint(look: Look) -> Paint {
    Paint { look, tag: 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Skin(Skin),
    Hair(Strands),
    Top(Top),
    Legs(Legs),
    Shoes(Shoes),
    Bag(Bag),
    Extra(Extra),
    /// What shows of a shirt beneath a jacket.
    Shirt(Neck),
    Hard(Hard),
}

impl Look {
    /// The numbers of the part and of its style.
    pub const fn numbers(self) -> (u8, u8) {
        match self {
            Look::Skin(style) => (0, style as u8),
            Look::Hair(style) => (1, style as u8),
            Look::Top(style) => (2, style as u8),
            Look::Legs(style) => (3, style as u8),
            Look::Shoes(style) => (4, style as u8),
            Look::Bag(style) => (5, style as u8),
            Look::Extra(style) => (6, style as u8),
            Look::Shirt(style) => (7, style as u8),
            Look::Hard(style) => (8, style as u8),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Skin {
    Plain,
    /// Hands, and legs, which may be in tights.
    Limb,
    Man,
    Beard,
    Woman,
    Ear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Strands {
    Smooth = 1,
    Gray,
    Curly,
}

/// What people wear on the upper body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Top {
    Jacket = 1,
    Coat,
    Hood,
    Tee,
    Shirt,
    Dress,
    Knit,
    Quilted,
    Trench,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Legs {
    /// Trousers with a crease down the front.
    Pressed = 1,
    Jeans,
    Loose,
    Skirt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shoes {
    Leather = 1,
    Trainers,
    Boots,
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bag {
    Briefcase = 1,
    Shopper,
    Tote,
    Pack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Extra {
    Cap = 1,
    Scarf = 3,
    Brolly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Neck {
    Collar,
    Polo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hard {
    Glasses = 1,
    /// The stick and the ribs of an umbrella.
    Stick,
    Screen,
    Phone,
    Cup,
}
