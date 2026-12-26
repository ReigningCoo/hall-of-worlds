//! Learning runes: each is a hidden skill (`skill/branches/runes.rs`), known
//! once it has ever reached `KNOWN_PERCENT` (owner), so rust never takes one
//! away. Gates and stones give to a rune alone; only practice flows up to
//! Runes itself.

use super::KnownRunes;
use crate::hall::{GateCode, RUNES};
use crate::skill::{SkillId, Skills, practice_for};

/// A rune is known from this percentage on (owner).
pub const KNOWN_PERCENT: u32 = 50;

/// The points a relit gate gives each rune of its address but the one it
/// teaches, and the percentage it stops at (owner): more takes writing.
const GATE_POINTS: u32 = 5;
const GATE_MOST: u32 = 75;

/// The hidden skill of a rune (its index in `RUNES`). `None` for what isn't one.
pub fn skill_of(rune: u8) -> Option<SkillId> {
    let runes = SkillId::find("runes")?;
    runes.children().get(usize::from(rune)).copied()
}

impl KnownRunes {
    /// The runes someone with these skills knows: by the best each has been.
    pub fn of(skills: &Skills) -> Self {
        let mut known = Self::default();
        for rune in 0..RUNES.len() as u8 {
            let best = skill_of(rune).map_or(0, |skill| skills.best(skill));
            if best >= practice_for(KNOWN_PERCENT) {
                known.learn(rune);
            }
        }
        known
    }
}

/// Teaches a whole rune: it is known from now on, at `KNOWN_PERCENT` or more.
pub fn teach(skills: &mut Skills, rune: u8) {
    if let Some(skill) = skill_of(rune) {
        skills.give(skill, KNOWN_PERCENT, KNOWN_PERCENT);
    }
}

/// Crossing back through a relit gate of this address: teaches its first rune
/// not known yet, which is returned, and gives every other a few points, known
/// or not (owner).
pub fn learn_from_gate(skills: &mut Skills, address: GateCode) -> Option<u8> {
    let taught = KnownRunes::of(skills).first_unknown(address);
    for (at, &rune) in address.0.iter().enumerate() {
        // A rune in the address twice gains once.
        if Some(rune) == taught || address.0[..at].contains(&rune) {
            continue;
        }
        if let Some(skill) = skill_of(rune) {
            skills.give(skill, GATE_POINTS, GATE_MOST);
        }
    }
    if let Some(rune) = taught {
        teach(skills, rune);
    }
    taught
}

#[cfg(test)]
mod tests;
