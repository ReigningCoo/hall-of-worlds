//! The Pelican (Alchemy plan PR 7): circulation in a reflux vessel. It changes
//! nothing in the batch but uses a step, and the product's purity score
//! (`brewing::purity`) is raised by `CIRCULATION_PERCENT` before it becomes a
//! quality, so it helps a product close to the next quality.

use super::Refused;
use super::batch::Batch;
use crate::brewing::{purity, quality_of_purity};
use crate::crafting_bench::BENCH_PERCENT;
use crate::item::Quality;
use crate::potion::Contents;

/// Percent each Pelican adds to the purity score (the owner's 20%); two
/// Pelicans add 40%.
pub const CIRCULATION_PERCENT: i32 = 20;

/// Circulates `batch` once.
pub(super) fn pelican(batch: &mut Batch) -> Result<(), Refused> {
    if batch.is_empty() {
        return Err(Refused::NothingToCirculate);
    }
    batch.circulated += 1;
    Ok(())
}

/// The purity quality of `contents` after `circulated` Pelicans: the purity
/// score × (100% + `CIRCULATION_PERCENT` each), rounded down, then banded.
pub fn circulated_quality(contents: &Contents, circulated: u32) -> Quality {
    worked_quality(contents, circulated, false)
}

/// The same, also × (100% + `crafting_bench::BENCH_PERCENT`) when worked at
/// a bench: the two multiplied, rounded down once.
pub fn worked_quality(contents: &Contents, circulated: u32, at_bench: bool) -> Quality {
    worked_score(purity(contents), circulated, at_bench)
}

/// `worked_quality` from a purity score already known (a dye's
/// `DYE_PURITY`).
pub(super) fn worked_score(score: i32, circulated: u32, at_bench: bool) -> Quality {
    let percent = 100 + CIRCULATION_PERCENT * circulated as i32;
    let bench = 100 + if at_bench { BENCH_PERCENT } else { 0 };
    quality_of_purity(score * percent * bench / 10_000)
}
