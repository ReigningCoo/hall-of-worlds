//! Why a companion ask came to nothing, worded by the client from
//! `companion.ftl`.

use serde::{Deserialize, Serialize};

/// Why an ask about companions was refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompanionRefusal {
    /// Animals allows no more pets with you.
    TooManyPets {
        most: u8,
    },
    /// Leading allows no more hirelings with you.
    TooManyHirelings {
        most: u8,
    },
    /// No more companions with you than a group's size.
    TooManyWithYou {
        most: u8,
    },
    /// The group's slots (players, invites and hirelings) are full.
    GroupFull {
        size: u8,
    },
    /// That companion isn't the player's.
    NotYours,
    /// Only hirelings have scripts and toggles.
    NotHireling,
    /// That name can't be used.
    BadName,
    /// No bed is free for another hireling in their rooms at The Way Inn.
    NoBed,
    /// No basket is free for another pet in their rooms at The Way Inn.
    NoPetBed,
    /// Escortees are never kept at The Way Inn.
    NotKept,
    /// Calling and leaving companions is only done at The Way Inn.
    NotAtInn,
    /// Neither with them nor in a bed at the inn is there room for another
    /// hireling.
    NoRoomForHireling,
    /// Nor for another pet.
    NoRoomForPet,
    /// Only pets learn tricks (PR 9).
    NotPet,
    /// It knows that trick already.
    KnowsTrick,
    /// Its Intellect allows it no more tricks.
    TooManyTricks {
        most: u8,
    },
    /// It hasn't learned that trick.
    UnknownTrick,
    /// Training needs it beside you, with you, and up.
    NotBeside,
    /// Something else is being done already.
    Busy,
    /// Hiring is done beside a town Inn's or Tavern's door (PR 10).
    NotAtBoard,
    /// They have been hired already, or aren't on today's board.
    HirelingGone,
    /// Not enough coins carried for the first day's wage.
    TooDear {
        wage: u32,
    },
    /// No room in the pack for the change.
    NoRoomForChange,
    /// Someone escorted can't be let go: giving up the quest does that.
    EscortStays,
    /// It won't eat or use that (PR 7 of the companions' home plan).
    WontEat,
    /// Too far away to hand it over.
    TooFar,
    /// Knocked out: it can take nothing.
    Unconscious,
    /// Its recipe book has that recipe.
    KnowsRecipe,
    /// Its spellbook has that spell, or is full.
    KnowsSpell,
    SpellbookFull,
    /// Its Magic skills can't cast that spell yet.
    CantCastYet,
    /// It drank a potion like it too lately.
    StillCooling,
    /// Its things are changed only in your room at The Way Inn, while it is
    /// there with you (PR 8 of the companions' home plan).
    NotInRoom,
    /// Taking that would leave its morale too low: it won't give it up.
    TooUnhappy,
    /// There is no room there for it.
    NoRoomThere,
    /// It can't wear that.
    CantWear,
    /// Work is asked only of a hireling with you on your level, or at The
    /// Way Inn (PR 11 of the companions' home plan).
    CantWorkThere,
    /// It lacks what that needs: ingredients, tools, the skill or a fire.
    LacksThings,
    /// There is nothing it can mend there.
    NothingToRepair,
    /// It is owed this share of coins picked up, more than its owner carries:
    /// it is let go once that is paid.
    OwedShare {
        copper: u64,
    },
}

impl CompanionRefusal {
    /// Every kind, with sample values (tests).
    pub const SAMPLES: [Self; 40] = [
        Self::TooManyPets { most: 1 },
        Self::TooManyHirelings { most: 2 },
        Self::TooManyWithYou { most: 6 },
        Self::GroupFull { size: 6 },
        Self::NotYours,
        Self::NotHireling,
        Self::BadName,
        Self::NoBed,
        Self::NoPetBed,
        Self::NotKept,
        Self::NotAtInn,
        Self::NoRoomForHireling,
        Self::NoRoomForPet,
        Self::NotPet,
        Self::KnowsTrick,
        Self::TooManyTricks { most: 2 },
        Self::UnknownTrick,
        Self::NotBeside,
        Self::Busy,
        Self::NotAtBoard,
        Self::HirelingGone,
        Self::TooDear { wage: 20 },
        Self::NoRoomForChange,
        Self::EscortStays,
        Self::WontEat,
        Self::TooFar,
        Self::Unconscious,
        Self::KnowsRecipe,
        Self::KnowsSpell,
        Self::SpellbookFull,
        Self::CantCastYet,
        Self::StillCooling,
        Self::NotInRoom,
        Self::TooUnhappy,
        Self::NoRoomThere,
        Self::CantWear,
        Self::CantWorkThere,
        Self::LacksThings,
        Self::NothingToRepair,
        Self::OwedShare { copper: 12 },
    ];

    /// Its message in `companion.ftl`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::TooManyPets { .. } => "companion-too-many-pets",
            Self::TooManyHirelings { .. } => "companion-too-many-hirelings",
            Self::TooManyWithYou { .. } => "companion-too-many-with-you",
            Self::GroupFull { .. } => "companion-group-full",
            Self::NotYours => "companion-not-yours",
            Self::NotHireling => "companion-not-hireling",
            Self::BadName => "companion-bad-name",
            Self::NoBed => "companion-no-bed",
            Self::NoPetBed => "companion-no-pet-bed",
            Self::NotKept => "companion-not-kept",
            Self::NotAtInn => "companion-not-at-inn",
            Self::NoRoomForHireling => "companion-no-room-hireling",
            Self::NoRoomForPet => "companion-no-room-pet",
            Self::NotPet => "companion-not-pet",
            Self::KnowsTrick => "companion-knows-trick",
            Self::TooManyTricks { .. } => "companion-too-many-tricks",
            Self::UnknownTrick => "companion-unknown-trick",
            Self::NotBeside => "companion-not-beside",
            Self::Busy => "companion-busy",
            Self::NotAtBoard => "companion-not-at-board",
            Self::HirelingGone => "companion-hireling-gone",
            Self::TooDear { .. } => "companion-too-dear",
            Self::NoRoomForChange => "companion-no-room-change",
            Self::EscortStays => "companion-escort-stays",
            Self::WontEat => "companion-wont-eat",
            Self::TooFar => "companion-too-far",
            Self::Unconscious => "companion-unconscious",
            Self::KnowsRecipe => "companion-knows-recipe",
            Self::KnowsSpell => "companion-knows-spell",
            Self::SpellbookFull => "companion-spellbook-full",
            Self::CantCastYet => "companion-cant-cast-yet",
            Self::StillCooling => "companion-still-cooling",
            Self::NotInRoom => "companion-not-in-room",
            Self::TooUnhappy => "companion-too-unhappy",
            Self::NoRoomThere => "companion-no-room-there",
            Self::CantWear => "companion-cant-wear",
            Self::CantWorkThere => "companion-cant-work-there",
            Self::LacksThings => "companion-lacks-things",
            Self::NothingToRepair => "companion-nothing-to-repair",
            Self::OwedShare { .. } => "companion-owed-share",
        }
    }

    /// Its values by name, as the message uses them.
    pub fn args(&self) -> Vec<(String, String)> {
        match self {
            Self::TooManyPets { most }
            | Self::TooManyHirelings { most }
            | Self::TooManyWithYou { most }
            | Self::TooManyTricks { most } => vec![("most".into(), most.to_string())],
            Self::GroupFull { size } => vec![("size".into(), size.to_string())],
            Self::TooDear { wage } => vec![("wage".into(), wage.to_string())],
            Self::OwedShare { copper } => vec![("copper".into(), copper.to_string())],
            _ => Vec::new(),
        }
    }
}
