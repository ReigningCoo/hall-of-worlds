//! A companion's Character panel (companions' home plan PR 8): what its
//! owner is told of it while the panel is open (`CompanionSheet`), and
//! where a thing moved on it comes from and goes (`GearPlace`).

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::id::Id;
use crate::item::{Holder, Inventory, Quality, Rotation};
use crate::sheet::Attributes;
use crate::skill::Skills;
use crate::spell::Spellbook;

/// A place in one of the player's own grids, as `ClientMessage::MoveItem`
/// names one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSpot {
    pub holder: Holder,
    pub x: u8,
    pub y: u8,
    pub rotation: Rotation,
}

/// Where something moved on a companion's panel is, or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GearPlace {
    /// What the player carries: at this place in their grids, else
    /// wherever it fits (from: anywhere they carry it).
    Carried(Option<GridSpot>),
    /// The chest (or any storage) at this cell, its north-west one.
    Chest((i64, i64)),
    /// The companion's pack: as a source, anything it holds, carried or
    /// worn; as a destination, carried (taken off, if worn).
    Pack,
    /// Worn by the companion: what is in the way comes off into its pack.
    /// What its owner puts on it is locked on (`Item::locked`).
    Worn,
}

impl GearPlace {
    /// Whether it is the companion's own.
    pub fn is_theirs(self) -> bool {
        matches!(self, Self::Pack | Self::Worn)
    }
}

/// Health and Mana now and at most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetVitals {
    pub health: u32,
    pub most_health: u32,
    pub mana: u32,
    pub most_mana: u32,
}

/// One of the player's companions as its panel shows it: told when the
/// panel opens (`CompanionAsk::Look`) and whenever it changes until closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionSheet {
    pub who: Id,
    pub creature: CreatureKind,
    pub gender: Gender,
    /// A hireling's quality (Common for the rest).
    pub quality: Quality,
    /// Its attributes with what it wears, and its Health and Mana: only
    /// while it is on a level (`None` kept at the inn with its owner away).
    pub attributes: Option<Attributes>,
    pub vitals: Option<SheetVitals>,
    /// What it wears and carries: a hireling's or escortee's (a pet's pack
    /// comes with PR 9).
    pub gear: Option<Inventory>,
    /// A hireling's own skill sheet.
    pub skills: Option<Skills>,
    /// A hireling's spellbook.
    pub spellbook: Option<Spellbook>,
    /// Whether its things can be changed now: in its owner's room at The
    /// Way Inn, with them there. Otherwise the panel is only to look at.
    pub editable: bool,
}
