//! `Outline`: the shape of a shield's face, seen from the front.

use serde::{Deserialize, Serialize};

/// The shape of a shield's face (the research's shapes). Height is as held,
/// top to bottom; a round one's height and width are its diameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Outline {
    Round,
    /// A square or oblong fist shield (targhetta, lantern shield, hook shield).
    Square,
    Oval,
    /// Two lobes, Mycenaean.
    FigureOfEight,
    /// An oval with a scoop cut from each side (Boeotian).
    Notched,
    /// A crescent with a notch (pelta).
    Crescent,
    /// Two overlapping ovals (adarga).
    Adarga,
    Kite,
    FlatToppedKite,
    Heater,
    /// A heater with a notch in the upper corner for a lance.
    Bouche,
    /// Square at the bottom, sweeping up into a wing at the top.
    Hungarian,
    /// A flat rectangle (pavises).
    Rectangle,
    /// A rectangle curved round the bearer (scutum).
    CurvedRectangle,
    /// Longer than an oval, a body's length (isihlangu, thyreos).
    LongOval,
    /// Long, narrow and six-sided (klebit).
    Hexagonal,
    /// Long and narrow like a banana leaf (baluse, kurabit, qauata).
    Leaf,
    /// Long and narrow, waisted (salawaku).
    Hourglass,
    /// Long and narrow, folded along its length (kanta).
    VShaped,
    /// Long and narrow, with prongs top and bottom (kalasag).
    Pronged,
    /// Two horns joined by crossbars, tip to tip (madu).
    Horns,
}

impl Outline {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Round => "Round",
            Self::Square => "Square",
            Self::Oval => "Oval",
            Self::FigureOfEight => "Figure-of-eight",
            Self::Notched => "Notched",
            Self::Crescent => "Crescent",
            Self::Adarga => "Adarga",
            Self::Kite => "Kite",
            Self::FlatToppedKite => "Flat-topped Kite",
            Self::Heater => "Heater",
            Self::Bouche => "Bouche",
            Self::Hungarian => "Hungarian",
            Self::Rectangle => "Rectangle",
            Self::CurvedRectangle => "Curved Rectangle",
            Self::LongOval => "Long Oval",
            Self::Hexagonal => "Hexagonal",
            Self::Leaf => "Leaf",
            Self::Hourglass => "Hourglass",
            Self::VShaped => "V-shaped",
            Self::Pronged => "Pronged",
            Self::Horns => "Horns",
        }
    }

    /// How much of its height × width the face fills, per mille: a circle
    /// about 785, a rectangle all of it; a madu's horns hardly any.
    pub const fn fill(self) -> u32 {
        match self {
            Self::Square | Self::Rectangle | Self::CurvedRectangle => 1000,
            Self::Round | Self::Oval | Self::LongOval => 785,
            Self::VShaped => 900,
            Self::Pronged => 850,
            Self::Heater | Self::Hungarian | Self::Hexagonal => 750,
            Self::Bouche => 720,
            Self::FigureOfEight | Self::Notched | Self::Adarga => 700,
            Self::FlatToppedKite | Self::Leaf => 650,
            Self::Kite | Self::Crescent | Self::Hourglass => 600,
            Self::Horns => 150,
        }
    }

    /// Its edge's length per mm of height plus width, per mille: π/2 for a
    /// circle, 2 for a rectangle, between for the rest. For rims.
    pub const fn edge(self) -> u32 {
        match self {
            Self::Square | Self::Rectangle | Self::CurvedRectangle | Self::Hexagonal => 2000,
            Self::Round | Self::Oval | Self::LongOval => 1571,
            Self::Horns => 0,
            _ => 1800,
        }
    }

    /// How much more face a shield curved round its bearer has than its flat
    /// width shows, per mille.
    pub const fn curve(self) -> u32 {
        match self {
            Self::CurvedRectangle => 1150,
            _ => 1000,
        }
    }
}
