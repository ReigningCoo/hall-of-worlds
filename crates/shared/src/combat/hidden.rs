//! Hidden parts (blunt weapons plan PR 9, owner 2026-12-01): the makila's
//! spike under its top, the blade in a jitte or a walking stick. The weapon
//! stays blunt as it looks, so a hidden part is never in its split
//! (`Weapon::hidden`); it comes up only by aim. Once the weapon skill is at
//! least `HIDDEN_LEAST_PERCENT`, a blow aimed at the weakest place there is
//! uses the hidden part when its type gets more through that place's armour
//! than any type in sight. The first time against someone in a fight it is a
//! critical (`Critical::Hidden`); after that they know of it, and it is an
//! ordinary blow (`Revealed`).

use super::{DamageType, Weapon};
use crate::id::Id;
use crate::protection::{Guard, expected_through};
use crate::vitals::CALM_AFTER;

/// The least weapon skill, as a percentage, a hidden part is used at (owner,
/// 2026-12-01).
pub const HIDDEN_LEAST_PERCENT: u64 = 25;

/// How many attackers one creature remembers the hidden parts of at once.
pub const REVEALED_KEPT: usize = 4;

/// How a blow harms by `weapon`'s hidden part, if it does: at `skill_percent`
/// weapon skill, landing on the weakest place (`weakest`) behind `guards`,
/// where the best type in sight gets `visible` of 1000 through.
pub fn hidden_strike(
    weapon: &Weapon,
    skill_percent: u64,
    weakest: bool,
    guards: &[Guard],
    visible: u64,
) -> Option<DamageType> {
    let kind = weapon.hidden?;
    let skilled = skill_percent >= HIDDEN_LEAST_PERCENT;
    (skilled && weakest && expected_through(guards, kind, 1000) > visible).then_some(kind)
}

/// Whose hidden parts a creature has met in the fight it is in: an attacker
/// and the tick that fight with them ends by (`CALM_AFTER` after their last
/// blow). Kept by the server, never saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Revealed([Option<(Id, u64)>; REVEALED_KEPT]);

impl Revealed {
    /// A blow by `attacker` lands at `tick`, by its hidden part or not:
    /// whether this is the first time its hidden part is used this fight
    /// (`hidden` and not met since the fight began). Any blow keeps a fight
    /// with someone met going.
    pub fn struck(&mut self, attacker: Id, hidden: bool, tick: u64) -> bool {
        let until = tick + CALM_AFTER;
        let known = self.0.iter_mut().flatten().find(|(id, _)| *id == attacker);
        if let Some(known) = known {
            let first = hidden && known.1 < tick;
            if hidden || known.1 >= tick {
                known.1 = until;
            }
            return first;
        }
        if hidden {
            // A free place, or the fight over soonest.
            let place = self
                .0
                .iter_mut()
                .min_by_key(|one| one.map_or(0, |(_, u)| u));
            if let Some(place) = place {
                *place = Some((attacker, until));
            }
        }
        hidden
    }
}
