//! A beast's body at each stage of its life (livestock plan PR 6): young
//! (`young.rs`), juvenile halfway to grown (`lasting.rs`), and grown by its gender, a Neutral
//! one with a castrate's look where it has one (`castrates.rs`). For looks
//! only, as `Layout::of_gender` is.

use super::super::Layout;
use super::Beast;
use super::castrates::castrate_body;
use super::lasting::between;
use super::young::Young;
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::livestock::Stage;

/// How far a juvenile is from its young body to its grown one, in thousandths.
pub const JUVENILE_GROWN: i32 = 500;

impl Layout {
    /// A kind's body for a creature of this gender at this stage of its life:
    /// a beast's young and juvenile bodies, and a castrate's for a Neutral one
    /// where it has a look; anything else as `Layout::of_gender`.
    pub fn of_stage(kind: CreatureKind, gender: Gender, stage: Stage) -> Option<Layout> {
        let grown = match gender {
            Gender::Neutral => castrate_body(kind).or_else(|| Layout::of(kind)),
            _ => Layout::of_gender(kind, gender),
        }?;
        match Beast::of(kind) {
            Some(beast) => Some(beast.at_stage(kind, grown, stage)),
            None => Some(grown),
        }
    }
}

impl Beast {
    /// Its body at a stage of its life, `grown` as this one will be.
    pub(super) fn at_stage(&self, kind: CreatureKind, grown: Layout, stage: Stage) -> Layout {
        let young = || Young::of(kind, self).body(&self.layout());
        match stage {
            Stage::Adult => grown,
            Stage::Young => young(),
            Stage::Juvenile => {
                let mut half = between(&young(), &grown, JUVENILE_GROWN);
                if kind == CreatureKind::MuteSwan {
                    // Its bill still grey, with nothing over it.
                    half.parts.knob = 0;
                }
                half
            }
        }
    }
}

#[cfg(test)]
mod tests;
