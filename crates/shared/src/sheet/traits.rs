//! The traits creatures of a kind differ by, only to look at.

use serde::{Deserialize, Serialize};

/// Something that differs between creatures of a kind, only to look at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Trait {
    CoatColour,
    FeatherColour,
    HairColour,
    Height,
    SkinShade,
    // New traits go at the end: messages carry a trait by its place in this list.
    HairStyle,
    Beard,
    Markings,
    /// A hive member's caste (`behaviour::Caste`), for its body's shape.
    Caste,
    /// A dragon's form (`sheet::DragonForm`), for its body's shape and its wings.
    Form,
}

impl Trait {
    pub const fn name(self) -> &'static str {
        match self {
            Self::CoatColour => "Coat",
            Self::FeatherColour => "Feathers",
            Self::HairColour => "Hair",
            Self::Height => "Height",
            Self::SkinShade => "Skin",
            Self::HairStyle => "Hair style",
            Self::Beard => "Beard",
            Self::Markings => "Markings",
            Self::Caste => "Caste",
            Self::Form => "Form",
        }
    }
}
