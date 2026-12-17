//! Abilities that come from a skill: known by whoever knows the skill.

use super::Ability;
use crate::skill::{SkillId, Skills};

/// Alchemy's path in the skill tree: Press Oil, Press Juice and Alchemy come
/// from it.
pub const ALCHEMY: &str = "crafting/alchemy";

/// Traps' branch in the skill tree: Detect Traps, Disarm Trap and Set Trap
/// come from it.
pub const TRAPS: &str = "stealth/traps";

/// Skills whose abilities everyone knows for now, skill or not: Traps (traps
/// plan PR 6, until something teaches it), Alchemy, until
/// it can be learned (TODO `todo-learn-alchemy`), and Fermenting and Cooking,
/// until something teaches them, and Woodwork, Smithing, Leatherwork, Tailoring, Jewellery,
/// Glassblowing and Pottery likewise, and Taming (companions plan PR 8).
const GIVEN_FOR_NOW: &[&str] = &[
    TRAPS,
    ALCHEMY,
    crate::ferment::FERMENTING,
    crate::cooking::COOKING,
    crate::woodwork::WOODWORK,
    crate::smithing::SMITHING,
    crate::tanning::LEATHERWORK,
    crate::tailoring::TAILORING,
    crate::jewellery::JEWELLERY,
    crate::glassblowing::GLASSBLOWING,
    crate::pottery::POTTERY,
    crate::companion::tame::TAMING,
];

impl Ability {
    /// The skill it comes from, by path, if any.
    pub const fn skill(self) -> Option<&'static str> {
        match self {
            Self::PressOil | Self::PressJuice | Self::Alchemy => Some(ALCHEMY),
            Self::Ferment => Some(crate::ferment::FERMENTING),
            Self::Cook => Some(crate::cooking::COOKING),
            Self::Woodwork => Some(crate::woodwork::WOODWORK),
            Self::Smith => Some(crate::smithing::SMITHING),
            Self::Leatherwork => Some(crate::tanning::LEATHERWORK),
            Self::Tailor => Some(crate::tailoring::TAILORING),
            Self::Jewellery => Some(crate::jewellery::JEWELLERY),
            Self::Glassblowing => Some(crate::glassblowing::GLASSBLOWING),
            Self::Pottery => Some(crate::pottery::POTTERY),
            Self::DetectTraps | Self::DisarmTrap | Self::SetTrap => Some(TRAPS),
            Self::Tame => Some(crate::companion::tame::TAMING),
            _ => None,
        }
    }

    /// Whether these skills give it: its skill is known (or given to everyone
    /// for now).
    pub(super) fn known_from_skill(self, skills: &Skills) -> bool {
        self.skill().is_some_and(|path| {
            GIVEN_FOR_NOW.contains(&path) || SkillId::find(path).is_some_and(|id| skills.knows(id))
        })
    }
}
