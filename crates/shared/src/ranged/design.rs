//! `Design`: every ranged weapon by name, specific or generic. What each may
//! be like is its row in the table (`table.rs`).

use serde::{Deserialize, Serialize};

use super::Family;
use super::table::row;

/// A ranged weapon's design, saved by name so new ones can go anywhere. A
/// specific one (English Longbow) has a generic one (Longbow) it is called by
/// when made at another size by a roll, as blades are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Design {
    // Bows.
    Bow,
    ShortBow,
    Longbow,
    Flatbow,
    CompositeBow,
    RecurveBow,
    EnglishLongbow,
    WelshBow,
    HolmegaardBow,
    TurkishBow,
    MongolBow,
    ManchuBow,
    Gakgung,
    Yumi,
    SteelBow,
    // Crossbows.
    Crossbow,
    LightCrossbow,
    HeavyCrossbow,
    Arbalest,
    Gastraphetes,
    RepeatingCrossbow,
    BulletCrossbow,
    Lockbow,
    Slurbow,
    // Slings.
    Sling,
    StaffSling,
    // Darts.
    ThrowingDart,
    Plumbata,
    ThrowingStar,
    Shuriken,
    Chakram,
    ThrowingIron,
    // Throwing sticks.
    ThrowingStick,
    /// Old saves only: these four are blunt clubs now (blunt weapons plan
    /// PR 4), and have no row. An item saved as one loads as the blunt club of
    /// its name (`item/saved.rs`), so nothing else ever sees them.
    ThrowingClub,
    Kylie,
    /// Old saves only (see `ThrowingClub`).
    Knobkerrie,
    /// Old saves only (see `ThrowingClub`).
    Rungu,
    /// Old saves only (see `ThrowingClub`).
    Waddy,
    Valari,
    // The rest.
    Boomerang,
    Bolas,
    ThrowingNet,
    Lasso,
    Reata,
    Blowgun,
    Sumpitan,
    SpearThrower,
    Atlatl,
    Woomera,
}

impl Design {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bow => "Bow",
            Self::ShortBow => "Short Bow",
            Self::Longbow => "Longbow",
            Self::Flatbow => "Flatbow",
            Self::CompositeBow => "Composite Bow",
            Self::RecurveBow => "Recurve Bow",
            Self::EnglishLongbow => "English Longbow",
            Self::WelshBow => "Welsh Bow",
            Self::HolmegaardBow => "Holmegaard Bow",
            Self::TurkishBow => "Turkish Bow",
            Self::MongolBow => "Mongol Bow",
            Self::ManchuBow => "Manchu Bow",
            Self::Gakgung => "Gakgung",
            Self::Yumi => "Yumi",
            Self::SteelBow => "Steel Bow",
            Self::Crossbow => "Crossbow",
            Self::LightCrossbow => "Light Crossbow",
            Self::HeavyCrossbow => "Heavy Crossbow",
            Self::Arbalest => "Arbalest",
            Self::Gastraphetes => "Gastraphetes",
            Self::RepeatingCrossbow => "Repeating Crossbow",
            Self::BulletCrossbow => "Bullet Crossbow",
            Self::Lockbow => "Lockbow",
            Self::Slurbow => "Slurbow",
            Self::Sling => "Sling",
            Self::StaffSling => "Staff Sling",
            Self::ThrowingDart => "Throwing Dart",
            Self::Plumbata => "Plumbata",
            Self::ThrowingStar => "Throwing Star",
            Self::Shuriken => "Shuriken",
            Self::Chakram => "Chakram",
            Self::ThrowingIron => "Throwing Iron",
            Self::ThrowingStick => "Throwing Stick",
            Self::ThrowingClub => "Throwing Club",
            Self::Kylie => "Kylie",
            Self::Knobkerrie => "Knobkerrie",
            Self::Rungu => "Rungu",
            Self::Waddy => "Waddy",
            Self::Valari => "Valari",
            Self::Boomerang => "Boomerang",
            Self::Bolas => "Bolas",
            Self::ThrowingNet => "Throwing Net",
            Self::Lasso => "Lasso",
            Self::Reata => "Reata",
            Self::Blowgun => "Blowgun",
            Self::Sumpitan => "Sumpitan",
            Self::SpearThrower => "Spear-thrower",
            Self::Atlatl => "Atlatl",
            Self::Woomera => "Woomera",
        }
    }

    /// Its family.
    pub fn family(self) -> Family {
        row(self).family
    }

    /// The generic design it is called by when it may not keep its own name:
    /// itself, if it is generic.
    pub fn generic(self) -> Self {
        row(self).generic.unwrap_or(self)
    }

    /// Whether it is a generic design: a kind of weapon, not one by name.
    pub fn is_generic(self) -> bool {
        row(self).generic.is_none()
    }
}
