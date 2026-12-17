//! A hireling's job (companions follow-up, owner 2026-12-17): what a town
//! board says they do, so players can hire to fill a gap in their party. It
//! decides the script they start on and, for the spell jobs, the style their
//! magic is rolled in; the fighting jobs come with the job's weapon.

use serde::{Deserialize, Serialize};

use super::Script;
use crate::grimoire::{MagicStyle, Role};
use crate::item::{ItemKind, Quality};
use crate::rng::Rng;

/// What a hireling on a board does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Job {
    Archer,
    Guardian,
    Skirmisher,
    Berserker,
    /// Always casts, in the Healer style.
    Healer,
    /// Always casts, in the Striker style.
    Caster,
    /// Always casts, in the Warder style.
    Warder,
}

impl Job {
    /// Every job, as rolled and listed.
    pub const ALL: [Self; 7] = [
        Self::Archer,
        Self::Guardian,
        Self::Skirmisher,
        Self::Berserker,
        Self::Healer,
        Self::Caster,
        Self::Warder,
    ];

    /// A job, all equally likely (Claude's guess, to check).
    pub fn roll(rng: &mut Rng) -> Self {
        Self::ALL[rng.range_u64(0, Self::ALL.len() as u64) as usize]
    }

    /// Its key in `companion.ftl` (`hireling-job-<key>`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Archer => "archer",
            Self::Guardian => "guardian",
            Self::Skirmisher => "skirmisher",
            Self::Berserker => "berserker",
            Self::Healer => "healer",
            Self::Caster => "caster",
            Self::Warder => "warder",
        }
    }

    /// The script it starts on.
    pub fn script(self) -> Script {
        match self {
            Self::Archer => Script::Archer,
            Self::Guardian => Script::Guardian,
            Self::Skirmisher => Script::Skirmisher,
            Self::Berserker => Script::Berserker,
            Self::Healer => Script::Healer,
            Self::Caster => Script::Caster,
            Self::Warder => Script::Warder,
        }
    }

    /// The style a spell job's magic is rolled in, and the role its first
    /// spell is picked from, so it always has what its script needs; `None`
    /// for the fighting jobs, whose magic rolls as anyone's.
    pub fn magic(self) -> Option<(MagicStyle, Role)> {
        match self {
            Self::Healer => Some((MagicStyle::Healer, Role::HealFriend)),
            Self::Caster => Some((MagicStyle::Striker, Role::Harm)),
            Self::Warder => Some((MagicStyle::Warder, Role::Ward)),
            _ => None,
        }
    }

    /// What a fighting job is given besides what its body rolls, in the
    /// order it goes into its gear: a bow (held first), a short sword, an
    /// axe, or a sword and a shield (Common, or of the hireling's quality's
    /// make as any of its gear). Nothing for the spell jobs.
    pub fn gear(self) -> &'static [ItemKind] {
        match self {
            Self::Archer => &[ItemKind::Bow],
            Self::Guardian => &[ItemKind::Sword, ItemKind::Shield],
            Self::Skirmisher => &[ItemKind::ShortSword],
            Self::Berserker => &[ItemKind::Axe],
            _ => &[],
        }
    }

    /// `gear` with the job's things added: a bow first so it is held, the
    /// rest after what the body rolled but before its potions (a shield
    /// after the sword, as `shared::mob` puts them).
    pub fn with_gear(self, gear: &mut Vec<(ItemKind, Option<Quality>)>) {
        for &kind in self.gear() {
            let at = match kind {
                ItemKind::Bow => 0,
                _ => (gear.iter())
                    .position(|(kind, _)| *kind == ItemKind::Bottle)
                    .unwrap_or(gear.len()),
            };
            gear.insert(at, (kind, None));
        }
    }
}
