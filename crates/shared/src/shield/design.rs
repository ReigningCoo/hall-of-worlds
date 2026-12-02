//! `Design`: every shield by name, specific or generic. What each may be like
//! is its row in the table (`table.rs`).

use serde::{Deserialize, Serialize};

use super::Family;
use super::table::row;

/// A shield's design, saved by name so new ones can go anywhere. A specific
/// one (Targe) has a generic one (Round Shield) it is called by when made at
/// another size by a roll, as ranged weapons are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Design {
    // Bucklers and fist shields.
    Buckler,
    Targhetta,
    Dhal,
    PeuriseTeumaga,
    PeuriseAwe,
    LanternShield,
    Madu,
    HookShield,
    // Round shields.
    RoundShield,
    VikingShield,
    Targe,
    Rotella,
    Aspis,
    Clipeus,
    Parma,
    Chimalli,
    Taming,
    RattanShield,
    YetholmShield,
    // Ovals, figures-of-eight, notched shields, adargas and peltas.
    OvalShield,
    BoeotianShield,
    FigureOfEightShield,
    Adarga,
    Pelta,
    // Kite and heater shields.
    KiteShield,
    FlatToppedKite,
    HeaterShield,
    Bouche,
    HungarianShield,
    // Body shields.
    TowerShield,
    Scutum,
    OvalScutum,
    Thyreos,
    Isihlangu,
    Umbumbuluzo,
    Kalasag,
    Klebit,
    Baluse,
    Kurabit,
    Kanta,
    Salawaku,
    Qauata,
    Roromaraugi,
    Pavise,
    HandPavise,
}

impl Design {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Buckler => "Buckler",
            Self::Targhetta => "Targhetta",
            Self::Dhal => "Dhal",
            Self::PeuriseTeumaga => "Peurise Teumaga",
            Self::PeuriseAwe => "Peurise Awe",
            Self::LanternShield => "Lantern Shield",
            Self::Madu => "Madu",
            Self::HookShield => "Hook Shield",
            Self::RoundShield => "Round Shield",
            Self::VikingShield => "Viking Shield",
            Self::Targe => "Targe",
            Self::Rotella => "Rotella",
            Self::Aspis => "Aspis",
            Self::Clipeus => "Clipeus",
            Self::Parma => "Parma",
            Self::Chimalli => "Chīmalli",
            Self::Taming => "Taming",
            Self::RattanShield => "Rattan Shield",
            Self::YetholmShield => "Yetholm Shield",
            Self::OvalShield => "Oval Shield",
            Self::BoeotianShield => "Boeotian Shield",
            Self::FigureOfEightShield => "Figure-of-eight Shield",
            Self::Adarga => "Adarga",
            Self::Pelta => "Pelta",
            Self::KiteShield => "Kite Shield",
            Self::FlatToppedKite => "Flat-topped Kite Shield",
            Self::HeaterShield => "Heater Shield",
            Self::Bouche => "Bouche",
            Self::HungarianShield => "Hungarian Shield",
            Self::TowerShield => "Tower Shield",
            Self::Scutum => "Scutum",
            Self::OvalScutum => "Oval Scutum",
            Self::Thyreos => "Thyreos",
            Self::Isihlangu => "Isihlangu",
            Self::Umbumbuluzo => "Umbumbuluzo",
            Self::Kalasag => "Kalasag",
            Self::Klebit => "Klebit",
            Self::Baluse => "Baluse",
            Self::Kurabit => "Kurabit",
            Self::Kanta => "Kanta",
            Self::Salawaku => "Salawaku",
            Self::Qauata => "Qauata",
            Self::Roromaraugi => "Roromaraugi",
            Self::Pavise => "Pavise",
            Self::HandPavise => "Hand Pavise",
        }
    }

    pub fn family(self) -> Family {
        row(self).family
    }

    /// What it is called when made at another size: its generic design, or
    /// itself if it is one.
    pub fn generic(self) -> Self {
        row(self).generic.unwrap_or(self)
    }
}
