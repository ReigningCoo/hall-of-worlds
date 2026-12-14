//! Making traps (traps plan PR 10): which craft makes each trap item, and
//! the piece a craft's draft of a trap kind makes. Smithing makes the steel
//! ones (jaw traps, spike traps, caltrops, the arrow trap's mechanism,
//! needles), Woodwork the deadfall and the pressure plate, Leatherwork the
//! cord ones (snares, tripwires). Nets, gas traps and alarms have no craft
//! yet (Claude's choice: a net is Tailoring's knotting, a gas trap Alchemy's
//! spores, an alarm a smith's bell on a leather string, all later).

use super::{Device, TrapPiece, TriggerItem};
use crate::item::ItemKind;

/// A craft that makes trap items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrapCraft {
    Smithing,
    Woodwork,
    Leatherwork,
}

impl TrapPiece {
    /// The craft that makes it, if any.
    pub const fn made_by(self) -> Option<TrapCraft> {
        use TrapCraft::*;
        match self {
            Self::Device(
                Device::JawTrap
                | Device::Spikes
                | Device::Caltrops
                | Device::ArrowTrap
                | Device::Needle,
            ) => Some(Smithing),
            Self::Device(Device::Deadfall) | Self::Trigger(TriggerItem::PressurePlate) => {
                Some(Woodwork)
            }
            Self::Device(Device::Snare) | Self::Trigger(TriggerItem::Tripwire) => Some(Leatherwork),
            _ => None,
        }
    }
}

/// Whether `kind` is a trap item's kind (a device or a trigger).
pub const fn is_trap_kind(kind: ItemKind) -> bool {
    matches!(kind, ItemKind::Trap | ItemKind::TrapTrigger)
}

/// Every piece `craft` makes, in `Device::ALL`'s and `TriggerItem::ALL`'s
/// order: what its draft writer offers.
pub fn pieces_made_by(craft: TrapCraft) -> Vec<TrapPiece> {
    [ItemKind::Trap, ItemKind::TrapTrigger]
        .into_iter()
        .flat_map(TrapPiece::of_kind)
        .filter(|piece| piece.made_by() == Some(craft))
        .collect()
}

/// The piece a draft of `kind` asking `asked` makes in `craft`: the one
/// asked if `craft` makes it, else (none asked) the first of `kind` it
/// makes. `None` when `craft` makes none of `kind`, or another craft's was
/// asked. Not a trap kind: `None` too.
pub fn craft_piece(
    kind: ItemKind,
    asked: Option<TrapPiece>,
    craft: TrapCraft,
) -> Option<TrapPiece> {
    if !is_trap_kind(kind) {
        return None;
    }
    let mine = |piece: &TrapPiece| piece.kind() == kind && piece.made_by() == Some(craft);
    match asked {
        Some(piece) => mine(&piece).then_some(piece),
        None => pieces_made_by(craft).into_iter().find(mine),
    }
}

/// Whether `craft` makes a draft of `kind` asking `asked`: anything not a
/// trap is the craft's own to judge.
pub fn craft_makes(kind: ItemKind, asked: Option<TrapPiece>, craft: TrapCraft) -> bool {
    !is_trap_kind(kind) || craft_piece(kind, asked, craft).is_some()
}
