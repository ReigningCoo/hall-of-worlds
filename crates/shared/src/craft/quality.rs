//! A crafted thing's least quality (owner): the least quality of its
//! materials, plus its steps × the mean ∛ of the sub-skills used ÷ 10 (as
//! Alchemy and Cooking) and the tools' own quality, × 110% at a crafting
//! bench (`crafting_bench::BENCH_PERCENT`), counted only when the chance is
//! certain; luck is the server's on success (`plan::outcome`).

use super::{CERTAIN, WorkHistory, moved};
use crate::crafting_bench::BENCH_PERCENT;
use crate::item::Quality;

/// Tenths of a quality step a step's tool adds by its own quality (Claude's
/// first guess): Common nothing, a tenth more for each step above it, a
/// tenth less for Poor; a kind without quality as Common.
pub fn tool_tenths(quality: Option<Quality>) -> i32 {
    let at = |q: Quality| Quality::ALL.iter().position(|&it| it == q).unwrap_or(1) as i32;
    at(quality.unwrap_or(Quality::Common)) - at(Quality::Common)
}

/// The least quality, what a preview shows: `materials` (their least) moved
/// by whole steps from `history` (sub-skills and tools, in tenths, × 110% at
/// a bench, rounded down once) when `chance` is at least `CERTAIN`; a
/// shortfall from poor tools counts whatever the chance. Poor to Legendary.
pub fn least_quality(
    materials: Quality,
    chance: u32,
    history: &WorkHistory,
    bench: bool,
) -> Quality {
    let roots = history.root_values();
    // In hundredths of a step, rounded down once at the end: the sub-skills'
    // steps × mean root ÷ 10, and the tools' tenths.
    let skill = match roots.is_empty() {
        true => 0,
        false => (history.steps * roots.iter().sum::<u32>() * 10 / roots.len() as u32) as i32,
    };
    let mut hundredths = skill + history.tool_tenths * 10;
    if bench {
        hundredths = hundredths * (100 + BENCH_PERCENT) / 100;
    }
    let by = match chance >= CERTAIN {
        true => hundredths.div_euclid(100),
        false => hundredths.min(0).div_euclid(100),
    };
    moved(materials, by)
}
