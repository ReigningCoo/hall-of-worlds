//! What jewellery wastes and how long it takes (jewellery plan PR 2; Claude's
//! first guesses for the owner to tune): casting loses its sprues, engraving
//! and drawing a little; a step takes 15 to 60 s by its tool, less with its
//! sub-skill; linking a chain three times as long, a slow cut twice.

use super::{Cutting, JewelStep, Tool};
use crate::craft::sub_root;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::skill::Skills;

/// Casting's waste, in percent (the sprues).
pub const CAST_WASTE_PERCENT: u32 = 3;
/// Drawing wire's and engraving's.
pub const DRAW_WASTE_PERCENT: u32 = 1;
pub const ENGRAVE_WASTE_PERCENT: u32 = 1;
/// The least a step takes, however skilled.
pub const LEAST_STEP_SECONDS: u32 = 5;
/// Linking a chain, as many times as a step.
pub const CHAIN_TIMES: u32 = 3;
/// Practice for each step's sub-skill a run gives (as Tailoring's).
pub const JEWEL_PRACTICE: u32 = 8;

impl Tool {
    /// What it loses of the metal, in percent.
    pub fn waste_percent(self) -> u32 {
        match self {
            Self::Crucible => CAST_WASTE_PERCENT,
            Self::DrawPlate => DRAW_WASTE_PERCENT,
            Self::Graver => ENGRAVE_WASTE_PERCENT,
            _ => 0,
        }
    }

    /// Its step's seconds before skill.
    pub fn first_seconds(self) -> u32 {
        match self {
            Self::Crucible => 45,
            Self::DrawPlate => 30,
            Self::Hammer => 25,
            Self::Pliers => 20,
            Self::Blowpipe => 20,
            Self::Graver => 40,
            Self::Burnisher => 15,
            Self::Lap => 60,
        }
    }
}

/// The waste of `tools` on a piece, in percent.
pub fn waste_percent(tools: &[Tool]) -> u32 {
    tools.iter().map(|tool| tool.waste_percent()).sum()
}

/// A process's seconds for a jeweller with `skills`: each step's less twice
/// the ∛ of its sub-skill, never under `LEAST_STEP_SECONDS`; the Pliers
/// linking a `chain` `CHAIN_TIMES` as long, a slow cut's Lap `SLOW_TIMES`.
pub fn run_seconds(
    steps: &[JewelStep],
    chain: bool,
    cutting: Option<Cutting>,
    skills: &Skills,
) -> u32 {
    steps
        .iter()
        .map(|step| {
            let tool = step.tool;
            let less = 2 * sub_root(skills, tool.sub_skill());
            let seconds = tool
                .first_seconds()
                .saturating_sub(less)
                .max(LEAST_STEP_SECONDS);
            match tool {
                Tool::Pliers if chain => seconds * CHAIN_TIMES,
                Tool::Lap if cutting == Some(Cutting::Slow) => seconds * super::SLOW_TIMES,
                _ => seconds,
            }
        })
        .sum()
}

/// `run_seconds` in action ticks.
pub fn run_ticks(
    steps: &[JewelStep],
    chain: bool,
    cutting: Option<Cutting>,
    skills: &Skills,
) -> u64 {
    u64::from(run_seconds(steps, chain, cutting, skills)) * ACTION_TICKS_PER_SECOND as u64
}
