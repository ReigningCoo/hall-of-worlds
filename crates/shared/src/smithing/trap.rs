//! Traps a smith makes (traps plan PR 10): jaw traps, spike traps,
//! caltrops, the arrow trap's mechanism and needles, each worked from a Bar
//! of iron or steel (`HARDWARE`'s Trap) and finished by its own steps. Which
//! steps are Claude's first guesses.

use super::{SmithRefused, Step};
use crate::craft::Draft;
use crate::creature::Size;
use crate::trap::{Device, TrapCraft, TrapPiece, craft_piece, is_trap_kind};

use Step::{Fit, Harden, Sharpen, Swage};

/// The finishing steps a smithed trap must have, besides the Bar's: a jaw
/// trap's spring hardened and its jaws fitted, spikes and caltrops pointed,
/// spikes fitted to their plate, the arrow trap's spring and catch fitted.
pub fn trap_finish(piece: TrapPiece) -> &'static [Step] {
    match piece {
        TrapPiece::Device(Device::JawTrap) => &[Swage, Harden, Fit],
        TrapPiece::Device(Device::Spikes) => &[Sharpen, Fit],
        TrapPiece::Device(Device::Caltrops) => &[Sharpen],
        TrapPiece::Device(Device::ArrowTrap) => &[Harden, Fit],
        TrapPiece::Device(Device::Needle) => &[Sharpen, Harden],
        _ => &[],
    }
}

/// `draft` as Smithing makes it: a trap's piece filled in (the first it
/// makes when none is asked); a weapon asked for within limits but at no
/// size at Medium, so the limits never make it another kind. Refused as not
/// made for another craft's piece or a trigger.
pub(super) fn smith_draft(draft: &Draft) -> Result<Draft, SmithRefused> {
    if !is_trap_kind(draft.kind) {
        let mut draft = *draft;
        if draft.request.limits.is_some() {
            draft.size = draft.size.or(Some(Size::Medium));
        }
        return Ok(draft);
    }
    let piece = craft_piece(draft.kind, draft.request.trap, TrapCraft::Smithing)
        .ok_or(SmithRefused::NotMade)?;
    let mut draft = *draft;
    draft.request.trap = Some(piece);
    Ok(draft)
}

/// Whether a trap's finishing row has every step its piece needs.
pub(super) fn check_trap_finishing(draft: &Draft, steps: &[Step]) -> Result<(), SmithRefused> {
    let Some(piece) = draft.request.trap.filter(|_| is_trap_kind(draft.kind)) else {
        return Ok(());
    };
    match trap_finish(piece).iter().find(|step| !steps.contains(step)) {
        Some(&missing) => Err(SmithRefused::MissingStep(missing)),
        None => Ok(()),
    }
}
