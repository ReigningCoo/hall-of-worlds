//! The eleven steps a smithing process is built from (owner, 2026-12-01),
//! each a tool, and the mix of general sub-skills each draws on (Claude's,
//! accepted with the plan). What each step does to a piece is PR 2's.

use serde::{Deserialize, Serialize};

use super::skills::{ENDURANCE, POWER, PRECISION};
use crate::item::ItemKind;

/// One smithing step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Step {
    /// Hammering hot metal on an anvil (the Forge's, or the Small Anvil for
    /// small pieces).
    Forge,
    /// Two pieces welded and folded on an anvil.
    Weld,
    /// Shaping in a swage block with fullers.
    Swage,
    /// Raising sheet over stakes.
    Raise,
    /// Drawing wire through a draw plate.
    Draw,
    /// Weaving mail with pliers and a rivet set.
    WeaveMail,
    /// Quenching in the slack tub.
    Harden,
    /// Grinding and honing on the grindstone.
    Sharpen,
    /// Filing and polishing.
    Finish,
    /// Fitting parts together in a vise.
    Fit,
    /// Melting in a crucible and casting in moulds.
    Found,
    // New steps go at the end: messages carry one by its place in this list.
}

impl Step {
    pub const ALL: [Self; 11] = [
        Self::Forge,
        Self::Weld,
        Self::Swage,
        Self::Raise,
        Self::Draw,
        Self::WeaveMail,
        Self::Harden,
        Self::Sharpen,
        Self::Finish,
        Self::Fit,
        Self::Found,
    ];

    /// "Forge", "Weld and fold", ...
    pub fn name(self) -> &'static str {
        match self {
            Self::Forge => "Forge",
            Self::Weld => "Weld and fold",
            Self::Swage => "Swage",
            Self::Raise => "Raise",
            Self::Draw => "Draw",
            Self::WeaveMail => "Weave mail",
            Self::Harden => "Harden",
            Self::Sharpen => "Sharpen",
            Self::Finish => "Finish",
            Self::Fit => "Fit",
            Self::Found => "Found",
        }
    }

    /// The general sub-skills it draws on, the first the most: practice goes
    /// to these.
    pub fn skills(self) -> &'static [&'static str] {
        match self {
            Self::Forge => &[POWER, PRECISION],
            Self::Weld | Self::Draw | Self::WeaveMail => &[ENDURANCE, PRECISION],
            Self::Swage | Self::Harden | Self::Finish | Self::Fit => &[PRECISION],
            Self::Raise | Self::Found => &[POWER, ENDURANCE],
            Self::Sharpen => &[PRECISION, ENDURANCE],
        }
    }

    /// The tools it needs, besides a hammer and tongs for a hot one. The
    /// anvil steps take either anvil: the Forge's full one (`ItemKind::Anvil`)
    /// or a carried Small Anvil for small pieces (`SMALL_ANVIL_GRAMS`).
    pub fn tools(self) -> &'static [ItemKind] {
        match self {
            Self::Forge | Self::Weld => &[ItemKind::Anvil],
            Self::Swage => &[ItemKind::SwageBlock],
            Self::Raise => &[ItemKind::Stakes],
            Self::Draw => &[ItemKind::DrawPlate],
            Self::WeaveMail => &[ItemKind::MailPliers],
            Self::Harden => &[ItemKind::SlackTub],
            Self::Sharpen => &[ItemKind::Grindstone],
            Self::Finish => &[ItemKind::Files],
            Self::Fit => &[ItemKind::Vise],
            Self::Found => &[ItemKind::SmithsCrucible, ItemKind::Moulds],
        }
    }

    /// Whether it needs a lit forge's heat (a campfire is too cool): the
    /// owner's hot steps. Cold ones work anywhere with the tools.
    pub fn is_hot(self) -> bool {
        matches!(
            self,
            Self::Forge | Self::Weld | Self::Swage | Self::Harden | Self::Found
        )
    }

    /// Its place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}
