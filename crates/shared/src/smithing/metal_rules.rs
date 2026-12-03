//! How each metal behaves under the hammer and in the slack tub (smithing
//! plan PR 2, from the research): wrought iron can't be hardened by
//! quenching; steel hardens and must then be tempered; copper, its alloys
//! and the soft precious metals harden only by cold hammering, cracking when
//! worked too far without a hot step to anneal them; copper alloys weld
//! poorly.

use super::Step;
use crate::material::Material;

/// How a metal is hardened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hardening {
    /// Quenched in the slack tub, then tempered: steel and the magical
    /// metals.
    Quench,
    /// Hammered cold (work hardening): copper, bronze, brass, gold, silver.
    ColdWork,
    /// Not at all: wrought iron, tin, lead, zinc.
    None,
}

/// How `metal` is hardened (a metal not listed as iron).
pub fn hardening(metal: Material) -> Hardening {
    match metal {
        Material::Steel | Material::Mithril | Material::Adamantine => Hardening::Quench,
        Material::Copper
        | Material::Bronze
        | Material::Brass
        | Material::Gold
        | Material::Silver => Hardening::ColdWork,
        _ => Hardening::None,
    }
}

/// Copper and its alloys: they forge weld poorly (a pattern-welded pair
/// with one is weaker, `pattern.rs`).
pub fn is_copper_family(metal: Material) -> bool {
    matches!(metal, Material::Copper | Material::Bronze | Material::Brass)
}

/// The cold working steps that work-harden a metal: hammering or pulling it
/// cold (raising, drawing wire, weaving mail). Filing, grinding and fitting
/// don't move the metal.
pub fn works_cold(step: Step) -> bool {
    matches!(step, Step::Raise | Step::Draw | Step::WeaveMail)
}

/// How many cold working steps a cold-hardening metal takes in a row; one
/// more cracks it unless a hot step anneals it between (Claude's first
/// guess, after mail wire's "about three draws between anneals").
pub const COLD_WORK_LIMIT: u32 = 3;

/// The place in `steps` where a cold-hardening `metal` cracks (one cold
/// working step past `COLD_WORK_LIMIT` with no hot step between). Each
/// process starts annealed: a blank cools and rests between processes.
pub fn cracks_at(metal: Material, steps: &[Step]) -> Option<usize> {
    if hardening(metal) != Hardening::ColdWork {
        return None;
    }
    let mut cold = 0;
    for (at, &step) in steps.iter().enumerate() {
        if step.is_hot() {
            cold = 0;
        } else if works_cold(step) {
            cold += 1;
            if cold > COLD_WORK_LIMIT {
                return Some(at);
            }
        }
    }
    None
}

/// Whether `steps` leave a cold-hardening `metal` work-hardened: a cold
/// working step after the last hot one.
pub fn work_hardened(metal: Material, steps: &[Step]) -> bool {
    hardening(metal) == Hardening::ColdWork
        && (steps.iter().rev())
            .take_while(|step| !step.is_hot())
            .any(|&step| works_cold(step))
}
