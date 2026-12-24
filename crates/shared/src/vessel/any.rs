//! "Any vessel": which one a craft's run makes when its draft asks for none.

use super::VesselKind;
use crate::craft::finish_seed;
use crate::id::Id;

/// One of a craft's own `kinds` that `can` be made with what the run has,
/// rolled from `rolls` (`craft::roll_id`); `None` when none can.
pub fn any_vessel(
    kinds: &[VesselKind],
    rolls: Id,
    can: impl Fn(VesselKind) -> bool,
) -> Option<VesselKind> {
    let kinds: Vec<VesselKind> = kinds.iter().copied().filter(|&kind| can(kind)).collect();
    let mut rng = finish_seed(rolls).derive("any vessel").rng();
    (!kinds.is_empty()).then(|| kinds[rng.range_u64(0, kinds.len() as u64) as usize])
}
