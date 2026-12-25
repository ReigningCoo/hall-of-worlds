//! Butchery (action feedback plan PR 4, owner 2026-11-28): a killed animal
//! leaves a `Corpse` holding every part its body gives (meat, its hide,
//! organs, fats and other parts from `shared::livestock`'s tables, kept or
//! hunted alike as a `Carcass`), and anyone near takes them one at a time.
//! Each part asks a Butchery percent (`Piece::requirement`): at or above it,
//! quality rises with the margin up to Legendary; up to `POOR_WITHIN` short,
//! it comes damaged as Poor; further short, it can't be taken (`Taking`).
//! Qualities are worked out per taker (`Corpse::offers`); a part taken is gone
//! for everyone. Rare stones are rolled once at death from the animal's id.
//! The server keeps corpses for `CORPSE_LASTS_SECONDS` or until emptied.

mod condition;
mod corpse;
mod item;
mod naming;
mod piece;
mod taking;
mod weights;

pub use condition::Condition;
pub use corpse::{Corpse, CorpsePart, PartOffer};
pub use item::{ButcheredForm, new_part_item};
pub use piece::Piece;
pub use taking::{POOR_WITHIN, Taking, quality_by_margin};

/// The skill butchering trains and goes by.
pub const BUTCHERY: &str = "survival/hunting/butchery";

/// How long a corpse lies, in real seconds, unless emptied first.
pub const CORPSE_LASTS_SECONDS: u64 = 60 * 60;

/// How long a body with nothing left to butcher lies holding what the dead
/// had, in real seconds, before it is only a bag (combat feedback plan PR 6).
pub const BODY_LASTS_SECONDS: u64 = 60;

/// Whether a kind is an animal with nothing to butcher (an eagle, a giant
/// ant): its body lies bare for `BODY_LASTS_SECONDS`, rather than nothing being
/// left where it fell. A person's body is only there for what they had.
pub fn lies_bare(kind: crate::creature::CreatureKind) -> bool {
    !crate::story::is_people(kind) && crate::livestock::Carcass::of_kind(kind).is_none()
}

/// Butchery practice for one part taken (as picking's Foraging).
pub const TAKE_PRACTICE: u32 = 8;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod stack_tests;
